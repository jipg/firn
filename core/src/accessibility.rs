//! Describe widgets to assistive technology.
use crate::text;
use crate::text::editor;
use crate::widget::Id;

pub use accesskit::{Live, Node, NodeId, Role, Toggled};

use std::hash::{DefaultHasher, Hash, Hasher};

/// The state of a widget that assistive technology can read and operate.
pub trait Accessible {
    /// Returns the description of the widget.
    ///
    /// The runtime sets its bounds, its children, and its actions.
    fn node(&self) -> Node;

    /// Returns the [`Content`] of the widget, if its text can be read by parts.
    fn content(&self) -> Option<Content> {
        None
    }

    /// Returns whether the widget has the focus of the keyboard; or `None`, if it
    /// cannot be focused.
    fn is_focused(&self) -> Option<bool> {
        None
    }

    /// Returns whether the widget can be pressed.
    fn is_pressable(&self) -> bool {
        false
    }

    /// Returns whether the widget speaks for its children, which are then hidden.
    fn is_leaf(&self) -> bool {
        false
    }

    /// Applies the given [`Command`] to the widget.
    fn perform(&mut self, _command: Command) {}
}

/// The text of a widget and the cursor in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    /// The text.
    pub text: String,
    /// The cursor in the text, if any.
    pub cursor: Option<editor::Cursor>,
}

/// Something that assistive technology asks of a widget.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Focus the widget.
    Focus,
    /// Press the widget.
    Press,
    /// Move the cursor in the text of the widget.
    Select(text::editor::Cursor),
}

/// Returns the [`NodeId`] of the widget with the given [`Id`].
///
/// It lets a [`Node`] refer to another one.
pub fn node_id(id: &Id) -> NodeId {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);

    NodeId(hasher.finish())
}
