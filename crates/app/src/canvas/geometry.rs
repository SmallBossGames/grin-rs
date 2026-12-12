//! Pixel ↔ unit transformations and canvas area geometry
//! (C# `MatrixTransformer` + `AxisExtensions`).

use grin_domain::canvas::{AxisScaleProperties, CartesianSpace, Direction, Offsets};

/// The canvas area available for functions: the canvas minus the axis strips
/// (C# `ConcatenationCanvasViewModel.FunctionsArea`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FunctionsArea {
    /// The left edge.
    pub x: f64,
    /// The top edge.
    pub y: f64,
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
}

impl FunctionsArea {
    /// The top edge (C# `FunctionsArea.Top` as used by the grid).
    pub fn top(&self) -> f64 {
        self.y
    }
    /// The bottom edge.
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
    /// The left edge.
    pub fn left(&self) -> f64 {
        self.x
    }
    /// The right edge.
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
}

/// Computes the functions area from the visible axes
/// (C# `AxisExtensions.FindFunctionsArea`).
///
/// Preserved original quirk: the `IsVisible` flag is inverted — axes are
/// counted when `IsVisible == false`.
pub fn find_functions_area(
    spaces: &[CartesianSpace],
    canvas_width: f64,
    canvas_height: f64,
) -> FunctionsArea {
    let mut offsets = Offsets::default();
    for space in spaces {
        for axis in space.axes() {
            if !axis.style_properties.is_visible {
                offsets.increase(axis.style_properties.border_height, axis.direction);
            }
        }
    }
    FunctionsArea {
        x: offsets.left,
        y: offsets.top,
        width: canvas_width - offsets.left - offsets.right,
        height: canvas_height - offsets.top - offsets.bottom,
    }
}

/// Moves the area by `origin`: the area edges are canvas-local, while canvas
/// painting and mouse handling work in window coordinates (gpui
/// `Style::paint` does not translate the paint origin to the element).
pub fn shifted_area(area: &FunctionsArea, origin_x: f64, origin_y: f64) -> FunctionsArea {
    FunctionsArea {
        x: area.x + origin_x,
        y: area.y + origin_y,
        width: area.width,
        height: area.height,
    }
}

/// Finds the axis located under the given point
/// (C# `AxisExtensions.FindLocatedAxisOrNull`).
///
/// Returns the (space index, x-axis flag) of the first axis whose strip
/// contains the point, or `None`.
pub fn find_located_axis(
    spaces: &[CartesianSpace],
    x: f64,
    y: f64,
    canvas_width: f64,
    canvas_height: f64,
) -> Option<(usize, bool)> {
    let mut offsets = Offsets::default();
    for (space_ix, space) in spaces.iter().enumerate() {
        for (is_x, axis) in space.axes().into_iter().enumerate() {
            // The flag is inverted (JFX `isVisible == true` skips): drawn
            // axes are the ones with the flag false.
            if axis.style_properties.is_visible {
                continue;
            }
            let axis_height = axis.style_properties.border_height;
            let found = match axis.direction {
                Direction::Left => x < offsets.left + axis_height && x > offsets.left,
                Direction::Right => {
                    x < canvas_width - offsets.right
                        && x > canvas_width - offsets.right - axis_height
                }
                Direction::Top => y < offsets.top + axis_height && y > offsets.top,
                Direction::Bottom => {
                    y < canvas_height - offsets.bottom
                        && y > canvas_height - offsets.bottom - axis_height
                }
            };
            if found {
                return Some((space_ix, is_x == 0));
            }
            offsets.increase(axis_height, axis.direction);
        }
    }
    None
}

/// Linear, direction-aware unit ↔ pixel transformation
/// (C# `MatrixTransformer`).
///
/// The C# original is linear-only; logarithmic axes still transform through
/// it (the log behavior lives in the mark labels), and the port keeps that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatrixTransformer {
    /// The drawing area the transformation maps into.
    pub area: FunctionsArea,
}

impl MatrixTransformer {
    /// Creates the transformer for the given area.
    pub fn new(area: FunctionsArea) -> Self {
        MatrixTransformer { area }
    }

    /// The pixel range of the window excluding the axes
    /// (C# `GetMinMaxPixel`).
    pub fn min_max_pixel(&self, direction: Direction) -> (f64, f64) {
        match direction {
            Direction::Left | Direction::Right => (self.area.y, self.area.y + self.area.height),
            Direction::Top | Direction::Bottom => (self.area.x, self.area.x + self.area.width),
        }
    }

    /// The vertical pixel range (C# `GetMinMaxPixelVertical`).
    pub fn min_max_pixel_vertical(&self) -> (f64, f64) {
        (self.area.y, self.area.y + self.area.height)
    }

    /// The horizontal pixel range (C# `GetMinMaxPixelHorizontal`).
    pub fn min_max_pixel_horizontal(&self) -> (f64, f64) {
        (self.area.x, self.area.x + self.area.width)
    }

    /// Transforms a unit value to a pixel coordinate
    /// (C# `TransformUnitsToPixel`).
    pub fn transform_units_to_pixel(
        &self,
        number: f64,
        scale_properties: &AxisScaleProperties,
        direction: Direction,
    ) -> f64 {
        let min = scale_properties.min_value;
        let max = scale_properties.max_value;
        let sum_units = (max - min).abs();

        let (min_pixel, max_pixel) = self.min_max_pixel(direction);
        let sum_pixel = max_pixel - min_pixel;
        let unit_price = sum_pixel / sum_units;

        match direction {
            Direction::Left | Direction::Right => max_pixel - (number - min) * unit_price,
            Direction::Top | Direction::Bottom => min_pixel + (number - min) * unit_price,
        }
    }

    /// Transforms a pixel coordinate to a unit value
    /// (C# `TransformPixelToUnits`).
    pub fn transform_pixel_to_units(
        &self,
        number: f64,
        scale_properties: &AxisScaleProperties,
        direction: Direction,
    ) -> f64 {
        let min = scale_properties.min_value;
        let max = scale_properties.max_value;
        let sum_units = (max - min).abs();

        let (min_pixel, max_pixel) = self.min_max_pixel(direction);
        let unit_price = (max_pixel - min_pixel) / sum_units;

        match direction {
            Direction::Left | Direction::Right => min + (max_pixel - number) / unit_price,
            Direction::Top | Direction::Bottom => min + (number - min_pixel) / unit_price,
        }
    }
}
