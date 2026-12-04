//! Describe some content to assistive technology.
//!
//! # Example
//! ```no_run
//! # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::core; }
//! # use iced::widget::Widget;
//! # pub type State = ();
//! # pub type Message = ();
//! use iced::core::accessibility::Role;
//! use iced::widget::{accessible, text};
//!
//! fn view(state: &State) -> impl Widget<Message> {
//!     accessible(Role::Image, text("★")).label("Favorite").leaf()
//! }
//! ```
use crate::core::accessibility::{self, Node, Role};
use crate::core::layout;
use crate::core::mouse;
use crate::core::overlay;
use crate::core::renderer;
use crate::core::widget::tree::{self, Tree};
use crate::core::widget::{self, Operation, Widget};
use crate::core::{Element, Event, Layout, Length, Rectangle, Shell, Size, Vector};

/// Some content described to assistive technology.
pub struct Accessible<W> {
    id: Option<widget::Id>,
    content: W,
    node: Node,
    is_leaf: bool,
}

impl<W> Accessible<W> {
    /// Creates a new [`Accessible`] with the given [`Role`] and content.
    pub fn new(role: Role, content: W) -> Self {
        Self {
            id: None,
            content,
            node: Node::new(role),
            is_leaf: false,
        }
    }

    /// Sets the [`widget::Id`] of the [`Accessible`].
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the name of the [`Accessible`].
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.node.set_label(label.into());
        self
    }

    /// Hides the content of the [`Accessible`], since its label already says what
    /// it is.
    pub fn leaf(mut self) -> Self {
        self.is_leaf = true;
        self
    }

    /// Changes the [`Node`] of the [`Accessible`].
    ///
    /// A modal [`Node`] keeps the focus of the keyboard for as long as it exists.
    pub fn describe(mut self, f: impl FnOnce(&mut Node)) -> Self {
        f(&mut self.node);
        self
    }
}

impl<W> accessibility::Accessible for Accessible<W> {
    fn node(&self) -> Node {
        self.node.clone()
    }

    fn is_leaf(&self) -> bool {
        self.is_leaf
    }
}

impl<W> widget::Meta for Accessible<W> {}

impl<W, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Accessible<W>
where
    W: Widget<Message, Theme, Renderer>,
{
    fn tag(&self) -> tree::Tag {
        struct State;

        tree::Tag::of::<State>()
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);

        tree.size = tree.children[0].size;
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (layout, tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let id = self.id.clone();
        let bounds = layout.bounds();

        operation.container(id.as_ref(), bounds, viewport);
        operation.accessible(id.as_ref(), bounds, self);

        if self.node.is_modal() {
            operation.focus_scope(id.as_ref(), bounds);
        }

        operation.traverse(&mut |operation| {
            let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

            self.content
                .operate(tree, layout, viewport, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (layout, tree) = layout.iter(&tree.children).next().unwrap();

        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let (layout, tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

impl<'a, W, Message, Theme, Renderer> From<Accessible<W>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: 'a,
    W: Widget<Message, Theme, Renderer> + 'a,
{
    fn from(accessible: Accessible<W>) -> Element<'a, Message, Theme, Renderer> {
        accessible._boxed()
    }
}
