//! The descriptions layer (JFX `DescriptionDrawElement`).

use gpui_kit::{App, Bounds, Hsla, Window, component::ActiveTheme as _, point, px, size};
use grin_domain::canvas::{CartesianSpace, Description};

use crate::canvas::paint::Frame;
use crate::canvas::paint::helpers::{
    measure_text, paint_line_dashed, paint_rect_filled, paint_text,
};
use crate::canvas::theme::{effective, to_hsla};
use crate::state::CanvasState;

pub(crate) fn paint_descriptions(
    window: &mut Window,
    cx: &mut App,
    state: &CanvasState,
    frame: &Frame,
) {
    let canvas_background = cx.theme().background;
    for space in &state.model.cartesian_spaces {
        for description in &space.descriptions {
            draw_description(window, cx, description, space, frame, canvas_background);
        }
    }
}

/// Draws one description: leader line, text plate, pointer marker and text
/// (JFX `DescriptionDrawElement.draw`).
fn draw_description(
    window: &mut Window,
    cx: &mut App,
    description: &Description,
    space: &CartesianSpace,
    frame: &Frame,
    canvas_background: Hsla,
) {
    let pointer_x = frame.transformer.transform_units_to_pixel(
        description.pointer_x,
        &space.x_axis.scale_properties,
        space.x_axis.direction,
    );
    let pointer_y = frame.transformer.transform_units_to_pixel(
        description.pointer_y,
        &space.y_axis.scale_properties,
        space.y_axis.direction,
    );
    let text_x = description.text_offset_x + pointer_x;
    let text_y = description.text_offset_y + pointer_y;
    // The default black annotation follows the theme like the other default
    // canvas content (checklist A3).
    let color = to_hsla(effective(description.color, frame.dark));

    // Dashed leader line (the original sets a 2px dash).
    paint_line_dashed(
        window,
        point(px(text_x as f32), px(text_y as f32)),
        point(px(pointer_x as f32), px(pointer_y as f32)),
        color,
        px(1.0),
        &[px(2.0)],
    );

    let (width, height) = measure_text(window, &description.text, &description.font);
    // The originals clear a transparent plate behind the text, exposing the
    // canvas background; fill it with the canvas background instead.
    paint_rect_filled(
        window,
        Bounds::new(
            point(
                px((text_x - width / 2.0) as f32),
                px((text_y - height / 2.0) as f32),
            ),
            size(px(width as f32), px(height as f32)),
        ),
        canvas_background,
    );
    paint_rect_filled(
        window,
        Bounds::new(
            point(px((pointer_x - 2.0) as f32), px((pointer_y - 2.0) as f32)),
            size(px(4.0), px(4.0)),
        ),
        color,
    );
    paint_text(
        window,
        cx,
        &description.text,
        point(
            px((text_x - width / 2.0) as f32),
            px((text_y - height / 2.0) as f32),
        ),
        &description.font,
        color,
    );
}
