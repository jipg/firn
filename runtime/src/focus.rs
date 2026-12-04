//! Give the focus of the keyboard a single owner.
use crate::core::Rectangle;
use crate::core::widget::Id;
use crate::core::widget::operation::{Focusable, Operation};

use std::hash::{DefaultHasher, Hash, Hasher};

/// The focus of the keyboard of a user interface.
///
/// Every widget keeps whether it is focused in its own state. The [`Focus`]
/// makes sure that only one of them is, and that it is inside of the last focus
/// scope, if there is any.
#[derive(Debug, Default)]
pub struct Focus {
    owner: Option<Key>,
    scopes: Vec<Scope>,
}

/// The direction the focus moves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Towards the next widget.
    Next,
    /// Towards the previous widget.
    Previous,
}

#[derive(Debug)]
struct Scope {
    key: Key,
    opener: Option<Key>,
}

/// The place of a widget in the widget tree; or its [`Id`], if it has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key(u64);

impl Focus {
    /// Makes sure that the focus has a single owner.
    ///
    /// The provided function must apply an [`Operation`] to the user interface.
    pub fn reconcile(&mut self, mut operate: impl FnMut(&mut dyn Operation)) {
        let mut survey = Survey::default();
        operate(&mut survey);

        // A widget that was just focused takes the focus from its last owner
        let focused = survey
            .widgets
            .iter()
            .filter(|widget| widget.is_focused)
            .map(|widget| widget.key);

        let current = focused
            .clone()
            .find(|key| Some(*key) != self.owner)
            .or_else(|| focused.clone().next());

        let is_alone = focused.count() < 2;

        let mut target = current;
        let mut opener = current.or(self.owner);

        // The first scope that was closed knows the widget outside of all of them
        if let Some(closed) = self
            .scopes
            .iter()
            .position(|scope| !survey.scopes.contains(&scope.key))
        {
            target = self.scopes[closed].opener;
            opener = target;

            self.scopes
                .retain(|scope| survey.scopes.contains(&scope.key));
        }

        for key in &survey.scopes {
            if self.scopes.iter().any(|scope| scope.key == *key) {
                continue;
            }

            self.scopes.push(Scope { key: *key, opener });

            target = survey.inside(Some(*key)).next();
            opener = target;
        }

        if let Some(scope) = self.scopes.last() {
            let is_inside = |target: Option<Key>| {
                survey
                    .inside(Some(scope.key))
                    .any(|key| Some(key) == target)
            };

            if !is_inside(target) {
                target = if is_inside(self.owner) {
                    self.owner
                } else {
                    survey.inside(Some(scope.key)).next()
                };
            }
        }

        if target != current || !is_alone {
            operate(&mut Give::new(target));
        }

        self.owner = target;
    }

    /// Moves the focus in the given [`Direction`], and returns whether there is
    /// a widget to focus.
    ///
    /// The widget after the last one is the first one.
    pub fn advance(
        &mut self,
        direction: Direction,
        mut operate: impl FnMut(&mut dyn Operation),
    ) -> bool {
        self.reconcile(&mut operate);

        let mut survey = Survey::default();
        operate(&mut survey);

        let widgets: Vec<_> = survey
            .inside(self.scopes.last().map(|scope| scope.key))
            .collect();

        if widgets.is_empty() {
            return false;
        }

        let current = widgets.iter().position(|key| Some(*key) == self.owner);

        let target = match (current, direction) {
            (None, Direction::Next) => 0,
            (None, Direction::Previous) => widgets.len() - 1,
            (Some(current), Direction::Next) => (current + 1) % widgets.len(),
            (Some(current), Direction::Previous) => (current + widgets.len() - 1) % widgets.len(),
        };

        self.owner = Some(widgets[target]);
        operate(&mut Give::new(self.owner));

        true
    }
}

/// A position in the widget tree that is kept while it is traversed.
#[derive(Debug, Clone, Copy, Default)]
struct Path {
    parent: u64,
    next: u64,
}

impl Path {
    fn key(&mut self, id: Option<&Id>) -> Key {
        let mut hasher = DefaultHasher::new();

        if let Some(id) = id {
            id.hash(&mut hasher);
        } else {
            (self.parent, self.next).hash(&mut hasher);
        }

        self.next += 1;

        Key(hasher.finish())
    }

    fn enter(&mut self) -> Self {
        Self {
            parent: self.key(None).0,
            next: 0,
        }
    }
}

/// Finds the widgets that can be focused and the focus scopes.
#[derive(Default)]
struct Survey {
    path: Path,
    /// The scopes that are being traversed.
    ancestors: Vec<Key>,
    /// The scope that the next traversal enters.
    entering: Option<Key>,
    scopes: Vec<Key>,
    widgets: Vec<Surveyed>,
}

struct Surveyed {
    key: Key,
    scopes: Vec<Key>,
    is_focused: bool,
}

impl Survey {
    fn inside(&self, scope: Option<Key>) -> impl Iterator<Item = Key> {
        self.widgets
            .iter()
            .filter(move |widget| scope.is_none_or(|scope| widget.scopes.contains(&scope)))
            .map(|widget| widget.key)
    }
}

impl Operation for Survey {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let inner = self.path.enter();
        let outer = std::mem::replace(&mut self.path, inner);
        let depth = self.ancestors.len();
        self.ancestors.extend(self.entering.take());

        operate(self);

        self.ancestors.truncate(depth);
        self.path = outer;
    }

    fn focus_scope(&mut self, id: Option<&Id>, _bounds: Rectangle) {
        let key = self.path.key(id);

        self.scopes.push(key);
        self.entering = Some(key);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.widgets.push(Surveyed {
            key: self.path.key(id),
            scopes: self.ancestors.clone(),
            is_focused: state.is_focused(),
        });
    }
}

/// Focuses a widget and unfocuses all the others.
struct Give {
    path: Path,
    target: Option<Key>,
}

impl Give {
    fn new(target: Option<Key>) -> Self {
        Self {
            path: Path::default(),
            target,
        }
    }
}

impl Operation for Give {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let inner = self.path.enter();
        let outer = std::mem::replace(&mut self.path, inner);

        operate(self);

        self.path = outer;
    }

    fn focus_scope(&mut self, id: Option<&Id>, _bounds: Rectangle) {
        let _ = self.path.key(id);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if Some(self.path.key(id)) == self.target {
            if !state.is_focused() {
                state.focus();
            }
        } else {
            state.unfocus();
        }
    }
}
