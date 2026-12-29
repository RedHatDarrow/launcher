//! Minimal geometry primitives shared across the launcher.
//!
//! The Iced implementation borrowed `iced::Size` and `iced::Rectangle`. Rune
//! has no direct equivalent in its public surface, so the launcher keeps its
//! own tiny value types. They are plain data (no rendering) and therefore stay
//! unit-testable without a window.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

// `Rectangle` is the bounds primitive consumed by the compositor's layer model;
// its constructor is only exercised by tests and the compositor path.
#[allow(dead_code)]
impl Rectangle {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_and_rectangle_round_trip() {
        let size = Size::new(10.0, 20.0);
        assert_eq!(size.width, 10.0);
        assert_eq!(size.height, 20.0);

        let rect = Rectangle::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(rect.x, 1.0);
        assert_eq!(rect.y, 2.0);
        assert_eq!(rect.width, 3.0);
        assert_eq!(rect.height, 4.0);
    }
}