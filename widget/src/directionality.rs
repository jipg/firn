//! Lay out some content from left to right or from right to left.
//!
//! # Example
//! ```no_run
//! # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::Renderer; pub use iced_widget::core::*; }
//! # use iced::widget::Widget;
//! # pub type State = ();
//! use iced::layout::Direction;
//! use iced::widget::{directionality, row, text};
//!
//! enum Message {
//!     // ...
//! }
//!
//! fn view(state: &State) -> impl Widget<Message> {
//!     // The first text is placed on the right, and the second on its left.
//!     directionality(
//!         Direction::RightToLeft,
//!         row![text("الأول"), text("الثاني")].spacing(10),
//!     )
//! }
//! ```
use crate::core::layout;
use crate::core::mouse;
use crate::core::overlay;
use crate::core::renderer;
use crate::core::widget::tree::{self, Tree};
use crate::core::widget::{Meta, Operation};
use crate::core::{Element, Event, Layout, Length, Rectangle, Shell, Size, Vector, Widget};

/// A widget that lays out its content, and everything inside it, in a
/// [`layout::Direction`].
///
/// In a right-to-left layout, every widget inside places its children from
/// its right edge: a row starts on the right, an alignment or a padding to
/// the left applies to the right, and the parts of a control that sit on a
/// side, such as the box of a checkbox or the filled part of a slider, move
/// to the other side. Text, images, and canvases are drawn as they are.
///
/// A [`Directionality`] inside another one sets the direction of its own
/// content, such as a part of a right-to-left interface that is laid out
/// from left to right.
pub struct Directionality<'a, Message, Theme, Renderer = crate::Renderer> {
    direction: layout::Direction,
    content: Element<'a, Message, Theme, Renderer>,
}

impl<'a, Message, Theme, Renderer> Directionality<'a, Message, Theme, Renderer> {
    /// Creates a [`Directionality`] that lays out the given content in the
    /// given [`layout::Direction`].
    pub fn new(
        direction: layout::Direction,
        content: impl Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        Self {
            direction,
            content: content._boxed(),
        }
    }
}

impl<Message, Theme, Renderer> Meta for Directionality<'_, Message, Theme, Renderer> {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Directionality<'_, Message, Theme, Renderer>
where
    Renderer: crate::core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> tree::State {
        self.content.state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        // The direction is set before the content reconciles its tree, so
        // that a `Directionality` inside the content sets its own after.
        tree.set_direction(self.direction);

        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        tree.set_direction(self.direction);

        self.content.layout(tree, renderer, limits);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .operate(tree, layout, viewport, renderer, operation);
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
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
