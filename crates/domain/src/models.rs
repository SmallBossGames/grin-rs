//! Shared data models (C# `Grin.Domain.Models`).

/// An RGBA color, mirroring the Avalonia `Color` used throughout the C#
/// domain. The C# original takes the color type from `Avalonia.Media`; this
/// crate keeps a plain struct so the domain stays UI-free.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Alpha component (0..255).
    pub a: u8,
    /// Red component (0..255).
    pub r: u8,
    /// Green component (0..255).
    pub g: u8,
    /// Blue component (0..255).
    pub b: u8,
}

impl Color {
    /// Fully transparent black (Avalonia `Colors.Transparent`).
    pub const TRANSPARENT: Color = Color {
        a: 0,
        r: 0,
        g: 0,
        b: 0,
    };
    /// Opaque black (Avalonia `Colors.Black`).
    pub const BLACK: Color = Color {
        a: 255,
        r: 0,
        g: 0,
        b: 0,
    };
    /// Opaque red (Avalonia `Colors.Red`).
    pub const RED: Color = Color {
        a: 255,
        r: 255,
        g: 0,
        b: 0,
    };
    /// Opaque blue (Avalonia `Colors.Blue`).
    pub const BLUE: Color = Color {
        a: 255,
        r: 0,
        g: 0,
        b: 255,
    };

    /// Creates an opaque color (Avalonia `Color.FromRgb`).
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Color { a: 255, r, g, b }
    }
}

impl Default for Color {
    /// Transparent black, like the default Avalonia `Color`.
    fn default() -> Self {
        Color::TRANSPARENT
    }
}

/// A point in a data series with mutable coordinates (C# `Point` class).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// The x coordinate.
    pub x: f64,
    /// The y coordinate.
    pub y: f64,
}

impl Point {
    /// The proximity delta used by [`Point::is_near_by`] (C# private const).
    const DELTA: f64 = 5.0;

    /// The origin point (C# `Point.Zero`).
    pub const ZERO: Point = Point { x: 0.0, y: 0.0 };

    /// Creates a point at the given coordinates.
    pub const fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Checks whether two points are within the proximity delta
    /// (C# `Point.IsNearBy`).
    pub fn is_near_by(x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
        (x1 - x2).abs() < Self::DELTA && (y1 - y2).abs() < Self::DELTA
    }

    /// Estimates the squared distance between two points
    /// (C# `Point.EstimateDistance`).
    pub fn estimate_distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
        let x_offset = x2 - x1;
        let y_offset = y2 - y1;
        x_offset * x_offset + y_offset * y_offset
    }
}

/// The drawing area of a cartesian space (C# `DrawSize` record).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawSize {
    /// Minimal x value.
    pub min_x: f64,
    /// Maximal x value.
    pub max_x: f64,
    /// Minimal y value.
    pub min_y: f64,
    /// Maximal y value.
    pub max_y: f64,
}

/// A named data series (C# `FunctionModel` record).
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionModel {
    /// The series name.
    pub name: String,
    /// The series points.
    pub points: Vec<Point>,
}

kotlinx_enum! {
    /// The rendering style of a function line (C# `LineType`, serialized by
    /// `EnumMember` name in project files).
    pub enum LineType {
        Polynom = "POLYNOM" ("Polynom"),
        RectFillDotes = "RECT_FILL_DOTES" ("RectFillDotes"),
        RectUnfilDotes = "RECT_UNFIL_DOTES" ("RectUnfilDotes"),
        CircleFillDotes = "CIRCLE_FILL_DOTES" ("CircleFillDotes"),
        CircleUnfilDotes = "CIRCLE_UNFILL_DOTES" ("CircleUnfilDotes"),
        Segments = "SEGMENTS" ("Segments"),
    }
}

/// The way a function is provided to the application (C# `ChooseFunctionWay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChooseFunctionWay {
    /// Loaded from a file.
    File,
    /// Typed into the UI.
    Input,
    /// Given as an analytic expression.
    Analytic,
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/PointTests.cs.

    #[test]
    fn is_near_by_within_delta_is_true() {
        assert!(Point::is_near_by(0.0, 0.0, 4.9, 4.9));
        assert!(!Point::is_near_by(0.0, 0.0, 5.1, 0.0));
    }

    #[test]
    fn estimate_distance_is_squared_distance() {
        assert_eq!(Point::estimate_distance(0.0, 0.0, 3.0, 4.0), 25.0);
    }
}
