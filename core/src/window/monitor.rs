use crate::{Point, Rectangle, Size};

/// A screen that a window may be placed on.
///
/// Its position and its size are in logical pixels, at the scale factor of
/// the monitor itself, in the coordinates that place a window with
/// [`Position::Specific`](crate::window::Position::Specific).
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// The name the operating system gives the monitor, if it gives one.
    pub name: Option<String>,

    /// The position of the top-left corner of the monitor.
    ///
    /// Some platforms, such as Wayland, do not tell where a monitor is, and
    /// give the origin for every monitor.
    pub position: Point,

    /// The size of the monitor.
    pub size: Size,

    /// The scale factor of the monitor.
    pub scale_factor: f32,

    /// Whether the operating system names the monitor its primary one.
    pub is_primary: bool,
}

impl Monitor {
    /// The bounds of the [`Monitor`], in the coordinates of its position.
    pub fn bounds(&self) -> Rectangle {
        Rectangle::new(self.position, self.size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bounds_start_at_the_position() {
        let monitor = Monitor {
            name: None,
            position: Point::new(1512.0, -200.0),
            size: Size::new(1920.0, 1080.0),
            scale_factor: 1.0,
            is_primary: false,
        };

        assert_eq!(
            monitor.bounds(),
            Rectangle {
                x: 1512.0,
                y: -200.0,
                width: 1920.0,
                height: 1080.0,
            }
        );
    }
}
