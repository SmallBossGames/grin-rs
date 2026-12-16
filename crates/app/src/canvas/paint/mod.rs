//! The canvas paint layers in draw order.
//!
//! [`Frame`] carries the geometry and shared measurements every layer needs,
//! so layer signatures stay small and the window-space coordinate convention
//! is explicit at every call site.

mod axes;
mod descriptions;
mod functions;
mod grid;
pub(crate) mod helpers;
mod ui_layer;

use std::collections::HashMap;

use gpui_kit::{Bounds, Pixels, point, px, size};

use crate::canvas::geometry::{FunctionsArea, MatrixTransformer};
use crate::canvas::marks::DrawingMark;
use crate::state::AxisKey;

pub(crate) use axes::paint_axes;
pub(crate) use descriptions::paint_descriptions;
pub(crate) use functions::paint_functions;
pub(crate) use grid::paint_grid;
pub(crate) use ui_layer::paint_ui_layer;

/// Everything one painted frame needs: the window-space geometry, the axis
/// marks measured once per frame and the theme flag.
pub(crate) struct Frame {
    /// Window-space x of the canvas origin.
    pub origin_x: f64,
    /// Window-space y of the canvas origin.
    pub origin_y: f64,
    /// Canvas-local width; the axis strips are laid out against it.
    pub width: f64,
    /// Canvas-local height; the axis strips are laid out against it.
    pub height: f64,
    /// The plot area in window space.
    pub area: FunctionsArea,
    /// Units-to-pixels mapping over [`Self::area`].
    pub transformer: MatrixTransformer,
    /// Axis marks, measured once per frame and shared by the grid and axes
    /// layers (the originals measure twice with the same result).
    pub axis_marks: HashMap<AxisKey, Vec<DrawingMark>>,
    /// Whether the dark theme is active.
    pub dark: bool,
}

impl Frame {
    /// The plot rectangle in pixels, used to clip the function and
    /// description layers so zoomed-out data cannot spill over the strips.
    pub fn plot_bounds(&self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.area.x as f32), px(self.area.y as f32)),
            size(px(self.area.width as f32), px(self.area.height as f32)),
        )
    }
}
