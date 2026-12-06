use crate::alignment;
use crate::border;
use crate::text;
use crate::{Padding, Point, Rectangle};

/// The direction in which a layout flows horizontally.
///
/// Widgets lay out their children from the start of the horizontal axis. In
/// a [`Direction::LeftToRight`] layout the start is the left edge; in a
/// [`Direction::RightToLeft`] layout it is the right edge, so a row places
/// its first child on the right, and a padding or an alignment to the left
/// applies to the right.
///
/// What a widget draws, such as text, an image, or a canvas, keeps its own
/// orientation; only where it is placed changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// The layout flows from left to right.
    #[default]
    LeftToRight,

    /// The layout flows from right to left.
    RightToLeft,
}

impl Direction {
    /// Returns `true` if the [`Direction`] is [`Direction::RightToLeft`].
    pub const fn is_right_to_left(self) -> bool {
        matches!(self, Self::RightToLeft)
    }

    /// Places a span of the given `width`, which starts at `x` from the start
    /// of a container of the given `extent` that starts at `origin`, and
    /// returns its left edge.
    pub fn place(self, origin: f32, extent: f32, x: f32, width: f32) -> f32 {
        match self {
            Self::LeftToRight => origin + x,
            Self::RightToLeft => origin + extent - x - width,
        }
    }

    /// Mirrors the given [`Rectangle`] inside the `container` it belongs to,
    /// if the [`Direction`] is [`Direction::RightToLeft`].
    pub fn mirror(self, rectangle: Rectangle, container: Rectangle) -> Rectangle {
        match self {
            Self::LeftToRight => rectangle,
            Self::RightToLeft => Rectangle {
                x: container.x + container.x + container.width - rectangle.x - rectangle.width,
                ..rectangle
            },
        }
    }

    /// Mirrors the given [`Point`] inside the `container` it belongs to, if
    /// the [`Direction`] is [`Direction::RightToLeft`].
    pub fn mirror_point(self, point: Point, container: Rectangle) -> Point {
        match self {
            Self::LeftToRight => point,
            Self::RightToLeft => Point::new(
                container.x + container.x + container.width - point.x,
                point.y,
            ),
        }
    }

    /// Resolves a horizontal alignment that starts from the left in a
    /// left-to-right layout to the side it means in this [`Direction`].
    pub fn horizontal(self, alignment: alignment::Horizontal) -> alignment::Horizontal {
        match (self, alignment) {
            (Self::RightToLeft, alignment::Horizontal::Left) => alignment::Horizontal::Right,
            (Self::RightToLeft, alignment::Horizontal::Right) => alignment::Horizontal::Left,
            (_, alignment) => alignment,
        }
    }

    /// Resolves the horizontal alignment of a text to the side it means in
    /// this [`Direction`].
    ///
    /// In a right-to-left layout, [`text::Alignment::Default`] aligns every
    /// line to the right, the start of the layout, and left and right swap.
    pub fn text(self, alignment: text::Alignment) -> text::Alignment {
        match (self, alignment) {
            (Self::RightToLeft, text::Alignment::Default | text::Alignment::Left) => {
                text::Alignment::Right
            }
            (Self::RightToLeft, text::Alignment::Right) => text::Alignment::Left,
            (_, alignment) => alignment,
        }
    }

    /// Resolves a [`Padding`] whose left side is the start of the layout to
    /// the sides it means in this [`Direction`].
    pub fn padding(self, padding: Padding) -> Padding {
        match self {
            Self::LeftToRight => padding,
            Self::RightToLeft => Padding {
                left: padding.right,
                right: padding.left,
                ..padding
            },
        }
    }

    /// Resolves a [`border::Radius`] whose left corners are at the start of
    /// the layout to the corners it means in this [`Direction`].
    pub fn radius(self, radius: border::Radius) -> border::Radius {
        match self {
            Self::LeftToRight => radius,
            Self::RightToLeft => border::Radius {
                top_left: radius.top_right,
                top_right: radius.top_left,
                bottom_right: radius.bottom_left,
                bottom_left: radius.bottom_right,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;

    const CONTAINER: Rectangle = Rectangle::new(Point::new(10.0, 0.0), Size::new(100.0, 20.0));

    #[test]
    fn a_span_at_the_start_is_placed_on_the_right_from_right_to_left() {
        assert_eq!(Direction::LeftToRight.place(10.0, 100.0, 5.0, 20.0), 15.0);
        assert_eq!(Direction::RightToLeft.place(10.0, 100.0, 5.0, 20.0), 85.0);
    }

    #[test]
    fn mirroring_twice_gives_the_rectangle_back() {
        let rectangle = Rectangle::new(Point::new(20.0, 5.0), Size::new(30.0, 10.0));
        let mirrored = Direction::RightToLeft.mirror(rectangle, CONTAINER);

        assert_eq!(mirrored.x, 70.0);
        assert_eq!(
            Direction::RightToLeft.mirror(mirrored, CONTAINER),
            rectangle
        );
        assert_eq!(
            Direction::LeftToRight.mirror(rectangle, CONTAINER),
            rectangle
        );
    }

    #[test]
    fn a_point_is_mirrored_inside_its_container() {
        let point = Point::new(20.0, 5.0);

        assert_eq!(
            Direction::RightToLeft.mirror_point(point, CONTAINER),
            Point::new(100.0, 5.0)
        );
    }

    #[test]
    fn left_and_right_swap_from_right_to_left() {
        let rtl = Direction::RightToLeft;

        assert_eq!(
            rtl.horizontal(alignment::Horizontal::Left),
            alignment::Horizontal::Right
        );
        assert_eq!(
            rtl.horizontal(alignment::Horizontal::Center),
            alignment::Horizontal::Center
        );
        assert_eq!(rtl.text(text::Alignment::Default), text::Alignment::Right);
        assert_eq!(rtl.text(text::Alignment::Right), text::Alignment::Left);
        assert_eq!(
            rtl.text(text::Alignment::Justified),
            text::Alignment::Justified
        );
        assert_eq!(
            Direction::LeftToRight.text(text::Alignment::Default),
            text::Alignment::Default
        );

        let padding = rtl.padding(Padding {
            top: 1.0,
            right: 2.0,
            bottom: 3.0,
            left: 4.0,
        });

        assert_eq!((padding.left, padding.right, padding.top), (2.0, 4.0, 1.0));

        let radius = rtl.radius(border::Radius {
            top_left: 1.0,
            top_right: 2.0,
            bottom_right: 3.0,
            bottom_left: 4.0,
        });

        assert_eq!(
            (
                radius.top_left,
                radius.top_right,
                radius.bottom_right,
                radius.bottom_left
            ),
            (2.0, 1.0, 4.0, 3.0)
        );
    }
}
