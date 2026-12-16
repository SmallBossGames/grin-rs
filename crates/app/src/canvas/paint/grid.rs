//! The grid layer: lines through the axis marks of every grid-showing space
//! (JFX `GridDrawElement`).

use gpui_kit::{Window, point, px};
use grin_domain::models::Color;

use crate::canvas::paint::Frame;
use crate::canvas::paint::helpers::paint_line;
use crate::canvas::theme::to_hsla;
use crate::state::CanvasState;

/// The grid line color (JFX `ConcatenationChainDrawer.GRID_COLOR`).
const GRID_COLOR: Color = Color::from_rgb(0xED, 0xED, 0xED);

pub(crate) fn paint_grid(window: &mut Window, state: &CanvasState, frame: &Frame) {
    let grid_color = to_hsla(GRID_COLOR);
    // The area is window-space, so its edges are the pixel range directly.
    let min_y_pixel = frame.area.y;
    let max_y_pixel = frame.area.y + frame.area.height;
    let min_x_pixel = frame.area.x;
    let max_x_pixel = frame.area.x + frame.area.width;

    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        if !space.is_show_grid {
            continue;
        }
        if let Some(marks) = frame.axis_marks.get(&(space_ix, true)) {
            for mark in marks {
                paint_line(
                    window,
                    point(px(mark.coordinate as f32), px(min_y_pixel as f32)),
                    point(px(mark.coordinate as f32), px(max_y_pixel as f32)),
                    grid_color,
                    px(1.0),
                );
            }
        }
        if let Some(marks) = frame.axis_marks.get(&(space_ix, false)) {
            for mark in marks {
                paint_line(
                    window,
                    point(px(min_x_pixel as f32), px(mark.coordinate as f32)),
                    point(px(max_x_pixel as f32), px(mark.coordinate as f32)),
                    grid_color,
                    px(1.0),
                );
            }
        }
    }
}
