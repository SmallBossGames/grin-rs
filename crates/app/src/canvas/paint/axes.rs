//! The axes layer: backgrounds, marks and axis names of every visible axis
//! (C# `AxisDrawElement` / JFX `AxisDrawElement`).

use gpui_kit::{App, Bounds, Hsla, Window, point, px, size};
use grin_domain::canvas::{ConcatenationAxis, Direction, Offsets};

use crate::canvas::paint::Frame;
use crate::canvas::paint::helpers::{measure_text, paint_line, paint_rect_filled, paint_text};
use crate::canvas::theme::{effective, to_hsla};
use crate::state::{AxisKey, CanvasState};

/// The distance between a mark and the axis label (JFX
/// `HorizontalAxisDrawStrategy.DistanceToLabel`).
const DISTANCE_TO_LABEL: f64 = 2.0;

pub(crate) fn paint_axes(window: &mut Window, cx: &mut App, state: &CanvasState, frame: &Frame) {
    let mut offsets = Offsets::default();
    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        for (ix, axis) in space.axes().into_iter().enumerate() {
            let is_x = ix == 0;
            // Preserved original quirk: the `IsVisible` flag is inverted —
            // axes are drawn when `IsVisible == false`.
            if axis.style_properties.is_visible {
                continue;
            }
            let marks_color = to_hsla(effective(axis.style_properties.marks_color, frame.dark));
            draw_axis_background(window, &offsets, axis, frame, marks_color);
            draw_axis_marks(
                window,
                cx,
                &offsets,
                axis,
                (space_ix, is_x),
                frame,
                marks_color,
            );
            offsets.increase(axis.style_properties.border_height, axis.direction);
        }
    }
}

/// Draws one axis strip background and its inner edge line
/// (C# `AxisDrawElement.DrawAxisBackground`).
fn draw_axis_background(
    window: &mut Window,
    offsets: &Offsets,
    axis: &ConcatenationAxis,
    frame: &Frame,
    line_color: Hsla,
) {
    let axis_height = axis.style_properties.border_height;
    let background = to_hsla(axis.style_properties.background_color);
    match axis.direction {
        Direction::Left => {
            let x = frame.origin_x + offsets.left;
            let y = frame.area.y;
            let h = frame.area.height;
            paint_line(
                window,
                point(px((x + axis_height) as f32), px(y as f32)),
                point(px((x + axis_height) as f32), px((y + h) as f32)),
                line_color,
                px(1.0),
            );
            paint_rect_filled(
                window,
                Bounds::new(
                    point(px(x as f32), px(y as f32)),
                    size(px(axis_height as f32), px(h as f32)),
                ),
                background,
            );
        }
        Direction::Right => {
            let x = frame.origin_x + frame.width - offsets.right - axis_height;
            let y = frame.area.y;
            let h = frame.area.height;
            paint_line(
                window,
                point(px(x as f32), px(y as f32)),
                point(px(x as f32), px((y + h) as f32)),
                line_color,
                px(1.0),
            );
            paint_rect_filled(
                window,
                Bounds::new(
                    point(px(x as f32), px(y as f32)),
                    size(px(axis_height as f32), px(h as f32)),
                ),
                background,
            );
        }
        Direction::Top => {
            let x = frame.area.x;
            let y = frame.origin_y + offsets.top;
            let w = frame.area.width;
            paint_line(
                window,
                point(px(x as f32), px((y + axis_height) as f32)),
                point(px((x + w) as f32), px((y + axis_height) as f32)),
                line_color,
                px(1.0),
            );
            paint_rect_filled(
                window,
                Bounds::new(
                    point(px(x as f32), px(y as f32)),
                    size(px(w as f32), px(axis_height as f32)),
                ),
                background,
            );
        }
        Direction::Bottom => {
            let x = frame.area.x;
            let y = frame.origin_y + frame.height - offsets.bottom - axis_height;
            let w = frame.area.width;
            paint_line(
                window,
                point(px(x as f32), px(y as f32)),
                point(px((x + w) as f32), px(y as f32)),
                line_color,
                px(1.0),
            );
            paint_rect_filled(
                window,
                Bounds::new(
                    point(px(x as f32), px(y as f32)),
                    size(px(w as f32), px(axis_height as f32)),
                ),
                background,
            );
        }
    }
}

/// Draws the marks and the axis name of one axis
/// (C# `AxisDrawElement.DrawAxisMarks` + the draw strategies).
fn draw_axis_marks(
    window: &mut Window,
    cx: &mut App,
    offsets: &Offsets,
    axis: &ConcatenationAxis,
    marks_key: AxisKey,
    frame: &Frame,
    marks_color: Hsla,
) {
    let direction = axis.direction;
    let axis_height = axis.style_properties.border_height;
    let base_coordinate = offsets.get_by_direction(direction) + axis_height / 2.0;
    let marks_coordinate = match direction {
        Direction::Left => frame.origin_x + base_coordinate,
        Direction::Top => frame.origin_y + base_coordinate,
        Direction::Right => frame.origin_x + frame.width - base_coordinate,
        Direction::Bottom => frame.origin_y + frame.height - base_coordinate,
    };
    let marks = frame
        .axis_marks
        .get(&marks_key)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let font = &axis.style_properties.marks_font;

    match direction {
        Direction::Top | Direction::Bottom => {
            let (name_width, label_height) = measure_text(window, &axis.name, font);
            let marks_height = marks.iter().map(|m| m.height).fold(0.0, f64::max);
            let offset = marks_height - (label_height + marks_height) / 2.0;
            let (marks_y, label_y) = match direction {
                Direction::Top => (
                    marks_coordinate + DISTANCE_TO_LABEL / 2.0 + marks_height / 2.0 - offset,
                    marks_coordinate - DISTANCE_TO_LABEL / 2.0 - label_height / 2.0 - offset,
                ),
                Direction::Bottom => (
                    marks_coordinate - DISTANCE_TO_LABEL / 2.0 - marks_height / 2.0 + offset,
                    marks_coordinate + DISTANCE_TO_LABEL / 2.0 + label_height / 2.0 + offset,
                ),
                Direction::Left | Direction::Right => unreachable!("horizontal axis"),
            };
            for mark in marks {
                paint_text(
                    window,
                    cx,
                    &mark.text,
                    point(
                        px((mark.coordinate - mark.width / 2.0) as f32),
                        px((marks_y - mark.height / 2.0) as f32),
                    ),
                    font,
                    marks_color,
                );
            }
            // The axis name, centered along the axis.
            let (min_pixel, max_pixel) = frame.transformer.min_max_pixel(direction);
            let label_x = min_pixel + (max_pixel - min_pixel) / 2.0;
            paint_text(
                window,
                cx,
                &axis.name,
                point(
                    px((label_x - name_width / 2.0) as f32),
                    px((label_y - label_height / 2.0) as f32),
                ),
                font,
                marks_color,
            );
        }
        Direction::Left | Direction::Right => {
            // Documented deviation: the originals rotate the axis name -90°
            // inside the strip; gpui has no rotated-text primitive, so
            // the name is not painted on the canvas at all (the Axes panel
            // lists it) and the tick labels fill the strip instead.
            for mark in marks {
                let label_x = match direction {
                    Direction::Left => {
                        marks_coordinate + axis_height / 2.0 - DISTANCE_TO_LABEL - mark.width
                    }
                    Direction::Right => marks_coordinate - axis_height / 2.0 + DISTANCE_TO_LABEL,
                    Direction::Top | Direction::Bottom => unreachable!("vertical axis"),
                };
                paint_text(
                    window,
                    cx,
                    &mark.text,
                    point(
                        px(label_x as f32),
                        px((mark.coordinate - mark.height / 2.0) as f32),
                    ),
                    font,
                    marks_color,
                );
            }
        }
    }
}
