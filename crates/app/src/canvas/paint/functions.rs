//! The functions layer (JFX `ConcatenationFunctionDrawElement`).

use gpui_kit::{Bounds, Hsla, PathBuilder, Window, point, px, size};
use grin_domain::models::{Color, LineType};

use crate::canvas::paint::Frame;
use crate::canvas::paint::helpers::{
    paint_circle_filled, paint_circle_stroked, paint_line, paint_rect_filled, paint_rect_stroked,
};
use crate::canvas::theme::{effective, to_hsla};
use crate::state::CanvasState;

pub(crate) fn paint_functions(window: &mut Window, state: &CanvasState, frame: &Frame) {
    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        for (function_ix, function) in space.functions.iter().enumerate() {
            let Some((x_pixels, y_pixels)) = function.pixels_to_draw.as_ref() else {
                continue;
            };
            let mut color = effective(function.function_color, frame.dark);
            if state.is_function_selected(space_ix, function_ix) {
                color = Color::RED;
            }
            let hsla = to_hsla(color);
            draw_function(
                window,
                hsla,
                function.line_size,
                &function.line_type,
                x_pixels,
                y_pixels,
            );
        }
    }
}

/// Draws one function under its line type (JFX line-type switch).
fn draw_function(
    window: &mut Window,
    color: Hsla,
    line_size: f64,
    line_type: &LineType,
    x_pixels: &[f64],
    y_pixels: &[f64],
) {
    let n = x_pixels.len();
    match line_type {
        LineType::Polynom => {
            if n < 2 {
                return;
            }
            // The JFX original strokes an open polyline.
            let mut builder = PathBuilder::stroke(px(line_size as f32));
            builder.move_to(point(px(x_pixels[0] as f32), px(y_pixels[0] as f32)));
            for i in 1..n {
                builder.line_to(point(px(x_pixels[i] as f32), px(y_pixels[i] as f32)));
            }
            if let Ok(path) = builder.build() {
                window.paint_path(path, color);
            }
        }
        LineType::RectFillDotes => {
            for i in 0..n {
                paint_rect_filled(
                    window,
                    Bounds::new(
                        point(px(x_pixels[i] as f32), px(y_pixels[i] as f32)),
                        size(px(2.0), px(2.0)),
                    ),
                    color,
                );
            }
        }
        LineType::Segments => {
            let mut i = 0;
            while i + 1 < n {
                paint_line(
                    window,
                    point(px(x_pixels[i] as f32), px(y_pixels[i] as f32)),
                    point(px(x_pixels[i + 1] as f32), px(y_pixels[i + 1] as f32)),
                    color,
                    px(line_size as f32),
                );
                i += 2;
            }
        }
        LineType::RectUnfilDotes => {
            for i in 0..n {
                paint_rect_stroked(
                    window,
                    Bounds::new(
                        point(px(x_pixels[i] as f32), px(y_pixels[i] as f32)),
                        size(px(1.0), px(1.0)),
                    ),
                    color,
                    px(line_size as f32),
                );
            }
        }
        LineType::CircleFillDotes => {
            for i in 0..n {
                // JavaFX `fillOval(x, y, 2, 2)`: the point is the bounding
                // box corner, so the circle center sits at (+1, +1).
                paint_circle_filled(
                    window,
                    point(
                        px((x_pixels[i] + 1.0) as f32),
                        px((y_pixels[i] + 1.0) as f32),
                    ),
                    px(1.0),
                    color,
                );
            }
        }
        LineType::CircleUnfilDotes => {
            for i in 0..n {
                // JavaFX `strokeOval(x, y, 1, 1)`: center at (+0.5, +0.5).
                paint_circle_stroked(
                    window,
                    point(
                        px((x_pixels[i] + 0.5) as f32),
                        px((y_pixels[i] + 0.5) as f32),
                    ),
                    px(0.5),
                    color,
                    px(line_size as f32),
                );
            }
        }
    }
}
