//! The UI layer: the selection rectangle and the trace marker
//! (JFX `SelectionDrawElement` + `TraceDrawElement`).

use gpui_kit::{App, Bounds, Window, point, px, size};
use grin_domain::canvas::FontInfo;
use grin_domain::models::Color;

use crate::canvas::paint::Frame;
use crate::canvas::paint::helpers::{
    paint_circle_stroked, paint_line, paint_rect_stroked, paint_text,
};
use crate::canvas::theme::{effective, to_hsla};
use crate::state::CanvasState;

/// The trace marker gray (JavaFX `Color.DARKGRAY`).
const TRACE_GRAY: Color = Color::from_rgb(0xA9, 0xA9, 0xA9);
/// The trace cross-arm length (JFX `TraceDrawElement.ARM_LENGTH`).
const ARM_LENGTH: f64 = 10.0;
/// The trace marker radius (JFX `TraceDrawElement.MARKER_RADIUS`).
const MARKER_RADIUS: f64 = 4.0;
/// The trace label offset (JFX `TraceDrawElement.LABEL_OFFSET`).
const LABEL_OFFSET: f64 = 12.0;

pub(crate) fn paint_ui_layer(
    window: &mut Window,
    cx: &mut App,
    state: &CanvasState,
    frame: &Frame,
) {
    if state.selection.is_first_point_selected && state.selection.is_second_point_selected {
        let x = state.selection.min_x();
        let y = state.selection.min_y();
        let w = (state.selection.max_x() - state.selection.min_x()).abs();
        let h = (state.selection.max_y() - state.selection.min_y()).abs();
        // The selection rectangle is black in the originals; on the dark
        // theme it follows the contrast remap so it stays visible.
        paint_rect_stroked(
            window,
            Bounds::new(
                point(px(x as f32), px(y as f32)),
                size(px(w as f32), px(h as f32)),
            ),
            to_hsla(effective(Color::BLACK, frame.dark)),
            px(1.0),
        );
    }

    let Some(trace) = &state.trace else {
        return;
    };
    let point_x = frame.transformer.transform_units_to_pixel(
        trace.pressed_point.x,
        &trace.x_axis.scale_properties,
        trace.x_axis.direction,
    );
    let point_y = frame.transformer.transform_units_to_pixel(
        trace.pressed_point.y,
        &trace.y_axis.scale_properties,
        trace.y_axis.direction,
    );
    let gray = to_hsla(TRACE_GRAY);
    paint_line(
        window,
        point(px((point_x - ARM_LENGTH) as f32), px(point_y as f32)),
        point(px((point_x + ARM_LENGTH) as f32), px(point_y as f32)),
        gray,
        px(1.0),
    );
    paint_line(
        window,
        point(px(point_x as f32), px((point_y - ARM_LENGTH) as f32)),
        point(px(point_x as f32), px((point_y + ARM_LENGTH) as f32)),
        gray,
        px(1.0),
    );
    paint_circle_stroked(
        window,
        point(px(point_x as f32), px(point_y as f32)),
        px(MARKER_RADIUS as f32),
        gray,
        px(1.0),
    );

    let label = format!(
        "x={:.3}, y={:.3}",
        trace.pressed_point.x, trace.pressed_point.y
    );
    let font = FontInfo::new("Arial", 12.0);
    paint_text(
        window,
        cx,
        &label,
        point(
            px((point_x + LABEL_OFFSET) as f32),
            px((point_y - LABEL_OFFSET) as f32),
        ),
        &font,
        to_hsla(effective(Color::BLACK, frame.dark)),
    );
}
