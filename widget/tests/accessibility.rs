//! Behavioral tests for the focus of the keyboard and for the tree that assistive
//! technology reads.
use iced_test::runtime::accessibility::{ActionRequest, Builder, TreeUpdate};
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_widget::core::accessibility::{Live, Role};
use iced_widget::core::keyboard::{self, Key, Modifiers, key::Named};
use iced_widget::core::shell::{self, Bus};
use iced_widget::core::widget::{Id, operation};
use iced_widget::core::window::{self, Headless};
use iced_widget::core::{Event, Length, Point, Size, Theme, mouse, time::Instant};
use iced_widget::{Element, Renderer, Widget as _, accessible, button, column, text, text_input};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open,
    Edit,
    Close,
}

const SIZE: Size = Size::new(400.0, 400.0);

/// An application with a dialog that can be opened.
#[derive(Default)]
struct App {
    is_dialog_open: bool,
    cache: Option<Cache>,
}

impl App {
    fn with_ui<T>(
        &mut self,
        f: impl FnOnce(&mut UserInterface<'_, Message, Theme, Renderer>) -> T,
    ) -> T {
        let mut renderer = renderer();

        let dialog = self.is_dialog_open.then(|| {
            accessible(
                Role::Dialog,
                column![
                    button("Yes").id("yes").on_press(Message::Close),
                    button("No").id("no").on_press(Message::Close),
                ],
            )
            .label("Sure?")
            .describe(|node| node.set_modal())
        });

        let view: Element<'_, Message> = column![
            button("Open").id("open").on_press(Message::Open),
            button("Disabled").id("disabled"),
            text_input("Type", "Hi\nthere")
                .id("field")
                .label("Name")
                .on_input(|_| Message::Edit),
            accessible(Role::Status, text("Saved")).describe(|node| node.set_live(Live::Polite)),
            text(""),
            text("A passage").focusable(true),
            dialog,
        ]
        .width(Length::Fill)
        .boxed();

        let mut ui = UserInterface::build(
            view,
            SIZE,
            self.cache.take().unwrap_or_default(),
            &mut renderer,
        );

        let output = f(&mut ui);
        self.cache = Some(ui.into_cache());

        output
    }

    fn update(&mut self, event: Event, cursor: mouse::Cursor) -> Vec<Message> {
        self.with_ui(|ui| {
            let mut messages = Bus::new();

            let _ = ui.update(
                &Headless,
                &shell::Waker::noop(),
                &[event],
                cursor,
                &mut renderer(),
                &mut messages,
            );

            messages.into_iter().collect()
        })
    }

    fn redraw(&mut self) {
        let _ = self.update(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            mouse::Cursor::Unavailable,
        );
    }

    fn press(&mut self, key: Named, modifiers: Modifiers) -> Vec<Message> {
        self.update(
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modified_key: Key::Named(key),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            }),
            mouse::Cursor::Unavailable,
        )
    }

    fn click(&mut self, position: Point) {
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            let _ = self.update(Event::Mouse(event), mouse::Cursor::Available(position));
        }
    }

    /// Returns how many widgets are focused, and the [`Id`] of the last of them.
    fn focused(&mut self) -> (usize, Option<Id>) {
        struct Find(usize, Option<Id>);

        impl operation::Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn operation::Operation)) {
                operate(self);
            }

            fn focusable(
                &mut self,
                id: Option<&Id>,
                _bounds: iced_widget::core::Rectangle,
                state: &mut dyn operation::Focusable,
            ) {
                if state.is_focused() {
                    self.0 += 1;
                    self.1 = id.cloned();
                }
            }
        }

        let mut find = Find(0, None);
        self.with_ui(|ui| ui.operate(&renderer(), &mut find));

        (find.0, find.1)
    }

    fn tree(&mut self) -> TreeUpdate {
        let mut builder = Builder::new();
        self.with_ui(|ui| ui.operate(&renderer(), &mut builder));

        builder.finish("Test", SIZE, 1.0)
    }
}

fn renderer() -> Renderer {
    use iced_widget::core::renderer::{Headless, Settings};

    iced_test::futures::futures::executor::block_on(<Renderer as Headless>::new(
        Settings::default(),
        Some("vello-cpu"),
    ))
    .expect("Create renderer")
}

fn one(id: &'static str) -> (usize, Option<Id>) {
    (1, Some(Id::new(id)))
}

#[test]
fn tab_visits_every_widget_in_one_order() {
    let mut app = App::default();

    for _ in 0..2 {
        for expected in [one("open"), one("field"), (1, None)] {
            let _ = app.press(Named::Tab, Modifiers::empty());
            assert_eq!(app.focused(), expected);
        }
    }

    for expected in [one("field"), one("open"), (1, None)] {
        let _ = app.press(Named::Tab, Modifiers::SHIFT);
        assert_eq!(app.focused(), expected);
    }
}

#[test]
fn the_focus_has_one_owner() {
    let mut app = App::default();

    let _ = app.press(Named::Tab, Modifiers::empty());
    assert_eq!(app.focused(), one("open"));

    let field = app
        .tree()
        .nodes
        .into_iter()
        .find(|(_, node)| node.role() == Role::TextInput)
        .and_then(|(_, node)| node.bounds())
        .expect("Find field");

    app.click(Point::new(field.x0 as f32 + 2.0, field.y0 as f32 + 2.0));
    app.redraw();

    assert_eq!(app.focused(), one("field"));
}

#[test]
fn a_dialog_takes_keeps_and_returns_the_focus() {
    let mut app = App::default();

    let _ = app.press(Named::Tab, Modifiers::empty());
    assert_eq!(
        app.press(Named::Enter, Modifiers::empty()),
        [Message::Open],
        "the keyboard presses the button"
    );

    app.is_dialog_open = true;
    app.redraw();
    assert_eq!(app.focused(), one("yes"));

    for expected in [one("no"), one("yes"), one("no")] {
        let _ = app.press(Named::Tab, Modifiers::empty());
        assert_eq!(app.focused(), expected);
    }

    app.click(Point::new(390.0, 390.0));
    app.redraw();
    assert_eq!(app.focused(), one("no"));

    app.is_dialog_open = false;
    app.redraw();
    assert_eq!(app.focused(), one("open"));
}

#[test]
fn the_tree_describes_every_widget() {
    let mut app = App::default();
    let _ = app.press(Named::Tab, Modifiers::empty());
    let _ = app.press(Named::Tab, Modifiers::empty());

    let tree = app.tree();

    let find = |role| {
        tree.nodes
            .iter()
            .filter(move |(_, node)| node.role() == role)
            .map(|(id, node)| (*id, node))
    };

    let buttons: Vec<_> = find(Role::Button).collect();
    assert_eq!(buttons.len(), 2);
    assert!(!buttons[0].1.is_disabled());
    assert!(buttons[1].1.is_disabled());
    assert_eq!(buttons[0].1.label(), Some("Open"));
    assert!(buttons[0].1.children().is_empty());

    let (id, field) = find(Role::TextInput).next().expect("Find field");
    assert_eq!(field.label(), Some("Name"));
    assert_eq!(tree.focus, id);
    assert_eq!(
        field.text_selection().map(|selection| selection.focus.node),
        field.children().first().copied(),
    );

    assert!(find(Role::Label).all(|(_, label)| label.value() != Some("")));

    assert!(
        tree.nodes
            .iter()
            .all(|(id, _)| tree.nodes.iter().filter(|(other, _)| other == id).count() == 1)
    );
}

#[test]
fn a_dialog_hides_everything_but_the_announcements() {
    let mut app = App {
        is_dialog_open: true,
        ..App::default()
    };

    app.redraw();
    let tree = app.tree();

    let labels: Vec<_> = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Label)
        .filter_map(|(_, node)| node.value())
        .collect();

    assert_eq!(labels, ["Saved"]);
}

#[test]
fn assistive_technology_presses_a_button() {
    let mut app = App::default();

    let (id, _) = app
        .tree()
        .nodes
        .into_iter()
        .find(|(_, node)| node.role() == Role::Button)
        .expect("Find button");

    let mut request = Builder::perform(ActionRequest {
        action: iced_test::runtime::accessibility::Action::Click,
        target_tree: iced_test::runtime::accessibility::TreeId::ROOT,
        target_node: id,
        data: None,
    });

    app.with_ui(|ui| ui.operate(&renderer(), &mut request));

    assert_eq!(
        app.update(Event::Waken, mouse::Cursor::Unavailable),
        [Message::Open]
    );
    assert_eq!(app.focused(), one("open"));
}

#[test]
fn a_passage_is_selected_and_copied_with_the_keyboard() {
    let mut app = App::default();

    for _ in 0..3 {
        let _ = app.press(Named::Tab, Modifiers::empty());
    }

    let _ = app.press(Named::ArrowRight, Modifiers::empty());
    let _ = app.press(Named::ArrowRight, Modifiers::empty());

    for _ in 0..4 {
        let _ = app.press(Named::ArrowRight, Modifiers::SHIFT);
    }

    let mut copy = operation::text::copy();
    app.with_ui(|ui| ui.operate(&renderer(), &mut operation::black_box(&mut copy)));

    let operation::Outcome::Some(text) = operation::Operation::finish(&copy) else {
        panic!("nothing was copied");
    };

    assert_eq!(text, "pass");
}
