//! Build the tree that assistive technology reads.
use crate::core::accessibility::{Accessible, Command, Content, Live, Node, NodeId, Role, node_id};
use crate::core::text::Position;
use crate::core::text::editor::Cursor;
use crate::core::widget::Id;
use crate::core::widget::operation::{Operation, Scrollable};
use crate::core::{Rectangle, Size, Vector};

use accesskit::{ActionData, Affine, Rect, TextPosition, TextSelection, TreeInfo};
use unicode_segmentation::UnicodeSegmentation;

pub use accesskit::{Action, ActionRequest, TreeId, TreeUpdate};

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

const ROOT: NodeId = NodeId(0);

/// The maximum number of characters in a run of text. Their indices are bytes.
const MAX_RUN: usize = 255;

/// An [`Operation`] that builds the tree of a user interface, and that applies an
/// [`ActionRequest`] to it, if there is any.
#[derive(Default)]
pub struct Builder {
    request: Option<ActionRequest>,
    place: Place,
    pending: Pending,
    /// The number of focus scopes, which is also the last one.
    scopes: usize,
    entries: Vec<Entry>,
    ids: HashSet<NodeId>,
    focus: Option<NodeId>,
}

/// A place in the widget tree.
#[derive(Debug, Clone, Copy, Default)]
struct Place {
    path: u64,
    next: u64,
    parent: Option<usize>,
    scope: usize,
    translation: Vector,
    /// The button whose name is being read.
    button: Option<usize>,
}

/// What the next traversal will enter.
#[derive(Debug, Clone, Copy, Default)]
struct Pending {
    parent: Option<usize>,
    scope: Option<usize>,
    translation: Vector,
    is_scrollable: bool,
    is_leaf: bool,
}

struct Entry {
    id: NodeId,
    node: Node,
    parent: Option<usize>,
    scope: usize,
    is_live: bool,
}

impl Builder {
    /// Creates a new [`Builder`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new [`Builder`] that applies the given [`ActionRequest`].
    pub fn perform(request: ActionRequest) -> Self {
        Self {
            request: Some(request),
            ..Self::default()
        }
    }

    /// Finishes the tree of a window with the given title, size, and scale factor.
    pub fn finish(self, title: &str, size: Size, scale_factor: f32) -> TreeUpdate {
        let mut root = Node::new(Role::Window);
        root.set_label(title);
        root.set_bounds(rect(Rectangle::with_size(size)));
        root.set_transform(Affine::scale(f64::from(scale_factor)));

        // Nothing outside of a focus scope can be used while the scope exists, but a
        // live region is still announced
        let is_usable = |entry: &Entry| entry.scope == self.scopes || entry.is_live;

        let mut entries = self.entries;

        for i in (0..entries.len()).rev() {
            if !is_usable(&entries[i]) {
                continue;
            }

            let mut parent = entries[i].parent;

            while let Some(candidate) = parent
                && !is_usable(&entries[candidate])
            {
                parent = entries[candidate].parent;
            }

            let id = entries[i].id;
            let parent = parent.map_or(&mut root, |parent| &mut entries[parent].node);

            let mut children = vec![id];
            children.extend_from_slice(parent.children());
            parent.set_children(children);
        }

        let mut nodes = vec![(ROOT, root)];

        nodes.extend(
            entries
                .into_iter()
                .filter(is_usable)
                .map(|entry| (entry.id, entry.node)),
        );

        let focus = self
            .focus
            .filter(|focus| nodes.iter().any(|(id, _)| id == focus));

        TreeUpdate {
            nodes,
            tree: Some(TreeInfo {
                root: ROOT,
                toolkit_name: Some(String::from("iced")),
                toolkit_version: Some(String::from(env!("CARGO_PKG_VERSION"))),
            }),
            tree_id: TreeId::ROOT,
            focus: focus.unwrap_or(ROOT),
        }
    }

    fn push(&mut self, id: Option<&Id>, mut node: Node, bounds: Rectangle) -> usize {
        let next = self.place.next();

        let id = id
            .map(node_id)
            .filter(|id| !self.ids.contains(id))
            .unwrap_or(NodeId(next));

        node.set_bounds(rect(bounds - self.place.translation));

        let is_live = matches!(node.live(), Some(Live::Polite | Live::Assertive))
            || self
                .place
                .parent
                .is_some_and(|parent| self.entries[parent].is_live);

        let _ = self.ids.insert(id);

        self.entries.push(Entry {
            id,
            node,
            parent: self.place.parent,
            scope: self.place.scope,
            is_live,
        });

        self.entries.len() - 1
    }

    /// Adds the text of the given entry, so it can be read by parts.
    fn push_content(&mut self, parent: usize, content: &Content) {
        let id = self.entries[parent].id;
        let runs = runs(id, &content.text);

        if let Some(cursor) = content.cursor {
            let focus = locate(&runs, cursor.position);

            self.entries[parent].node.set_text_selection(TextSelection {
                anchor: cursor
                    .selection
                    .map_or(focus, |selection| locate(&runs, selection)),
                focus,
            });
        }

        let Entry {
            scope,
            is_live,
            ref node,
            ..
        } = self.entries[parent];

        let bounds = node.bounds();

        for (i, run) in runs.iter().enumerate() {
            let mut node = Node::new(Role::TextRun);
            node.set_value(run.text.as_str());
            node.set_character_lengths(run.lengths.as_slice());
            node.set_word_starts(run.words.as_slice());

            if let Some(bounds) = bounds {
                node.set_bounds(bounds);
            }

            if i > 0 && runs[i - 1].line == run.line {
                node.set_previous_on_line(runs[i - 1].id);
            }

            if let Some(next) = runs.get(i + 1)
                && next.line == run.line
            {
                node.set_next_on_line(next.id);
            }

            self.entries.push(Entry {
                id: run.id,
                node,
                parent: Some(parent),
                scope,
                is_live,
            });
        }
    }
}

impl Operation for Builder {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let pending = std::mem::take(&mut self.pending);

        if pending.is_leaf {
            return;
        }

        let inner = Place {
            path: self.place.next(),
            next: 0,
            parent: pending.parent.or(self.place.parent),
            scope: pending.scope.unwrap_or(self.place.scope),
            translation: self.place.translation + pending.translation,
            button: self.place.button.or(pending.parent.filter(|parent| {
                let node = &self.entries[*parent].node;

                node.role() == Role::Button && node.label().is_none()
            })),
        };

        let outer = std::mem::replace(&mut self.place, inner);
        operate(self);
        self.place = outer;
        self.pending = Pending::default();
    }

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle, _viewport: &Rectangle) {
        // A scrollable is also a container
        if self.pending.is_scrollable {
            self.pending.is_scrollable = false;
        } else {
            self.pending = Pending::default();
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _content: Size,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        let mut node = Node::new(Role::ScrollView);
        node.set_clips_children();

        self.pending = Pending {
            parent: Some(self.push(id, node, bounds)),
            translation,
            is_scrollable: true,
            ..Pending::default()
        };
    }

    fn focus_scope(&mut self, _id: Option<&Id>, _bounds: Rectangle) {
        self.scopes += 1;
        self.pending.scope = Some(self.scopes);

        if let Some(scope) = self.pending.parent {
            self.entries[scope].scope = self.scopes;
        }
    }

    fn accessible(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Accessible) {
        let mut node = state.node();

        // A button is named by what it contains
        if let Some(button) = self.place.button {
            let button = &mut self.entries[button].node;

            if let Some(name) = node.label().or(node.value()) {
                button.set_label(match button.label() {
                    Some(label) => format!("{label} {name}"),
                    None => name.to_owned(),
                });
            }

            self.pending.is_leaf = state.is_leaf();

            return;
        }

        let content = state.content();

        // There is nothing to read, but the widgets that follow keep their place
        if node.role() == Role::Label
            && state.is_focused().is_none()
            && content
                .as_ref()
                .map_or(node.value(), |content| Some(content.text.as_str()))
                == Some("")
        {
            let _ = self.place.next();

            return;
        }

        if state.is_focused().is_some() {
            node.add_action(Action::Focus);
        }

        if state.is_pressable() {
            node.add_action(Action::Click);
        }

        if content
            .as_ref()
            .is_some_and(|content| content.cursor.is_some())
        {
            node.add_action(Action::SetTextSelection);
        }

        let entry = self.push(id, node, bounds);
        let id = self.entries[entry].id;

        if let Some(request) = self
            .request
            .take_if(|request| request.target_node == id)
            .and_then(|request| command(id, &request, content.as_ref()))
        {
            state.perform(request);
        }

        if state.is_focused() == Some(true) {
            self.focus = Some(id);
        }

        if let Some(content) = content {
            self.push_content(entry, &content);
        }

        self.pending = Pending {
            parent: Some(entry),
            is_leaf: state.is_leaf(),
            ..Pending::default()
        };
    }
}

impl Place {
    /// Returns the key of the next widget in this [`Place`].
    fn next(&mut self) -> u64 {
        let mut hasher = DefaultHasher::new();
        (self.path, self.next).hash(&mut hasher);
        self.next += 1;

        hasher.finish()
    }
}

/// Some text in a single line.
struct Run {
    id: NodeId,
    line: usize,
    /// The index of the first byte in the line.
    start: usize,
    text: String,
    lengths: Vec<u8>,
    words: Vec<u8>,
}

fn runs(parent: NodeId, text: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();

    for (line, text) in text.split_inclusive('\n').enumerate() {
        let words: HashSet<_> = text
            .split_word_bound_indices()
            .filter(|(_, word)| !word.trim().is_empty())
            .map(|(i, _)| i)
            .collect();

        for (i, (start, character)) in text.grapheme_indices(true).enumerate() {
            if i % MAX_RUN == 0 {
                runs.push(Run::new(parent, runs.len(), line, start));
            }

            let run = runs.last_mut().expect("Get last run");

            if words.contains(&start) {
                run.words.push((i % MAX_RUN) as u8);
            }

            run.text.push_str(character);
            run.lengths.push(character.len() as u8);
        }
    }

    // There is always a place for the cursor
    if text.is_empty() || text.ends_with('\n') {
        runs.push(Run::new(parent, runs.len(), text.matches('\n').count(), 0));
    }

    runs
}

impl Run {
    fn new(parent: NodeId, index: usize, line: usize, start: usize) -> Self {
        let mut hasher = DefaultHasher::new();
        (parent, index).hash(&mut hasher);

        Self {
            id: NodeId(hasher.finish()),
            line,
            start,
            text: String::new(),
            lengths: Vec::new(),
            words: Vec::new(),
        }
    }
}

fn locate(runs: &[Run], position: Position) -> TextPosition {
    let run = runs
        .iter()
        .rfind(|run| (run.line, run.start) <= (position.line, position.index))
        .unwrap_or(&runs[0]);

    let mut end = run.start;

    TextPosition {
        node: run.id,
        character_index: run
            .lengths
            .iter()
            .take_while(|length| {
                end += usize::from(**length);
                end <= position.index
            })
            .count(),
    }
}

fn command(id: NodeId, request: &ActionRequest, content: Option<&Content>) -> Option<Command> {
    match request.action {
        Action::Focus => Some(Command::Focus),
        Action::Click => Some(Command::Press),
        Action::SetTextSelection => {
            let Some(ActionData::SetTextSelection(selection)) = request.data else {
                return None;
            };

            let runs = runs(id, &content?.text);

            let position = |position: TextPosition| {
                let run = runs.iter().find(|run| run.id == position.node)?;

                Some(Position {
                    line: run.line,
                    index: run.start
                        + run.lengths[..position.character_index.min(run.lengths.len())]
                            .iter()
                            .map(|length| usize::from(*length))
                            .sum::<usize>(),
                })
            };

            let anchor = position(selection.anchor)?;
            let focus = position(selection.focus)?;

            Some(Command::Select(Cursor {
                position: focus,
                selection: (anchor != focus).then_some(anchor),
            }))
        }
        _ => None,
    }
}

fn rect(bounds: Rectangle) -> Rect {
    Rect::new(
        f64::from(bounds.x),
        f64::from(bounds.y),
        f64::from(bounds.x + bounds.width),
        f64::from(bounds.y + bounds.height),
    )
}
