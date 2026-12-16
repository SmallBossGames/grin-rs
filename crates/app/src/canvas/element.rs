//! The canvas element: entry point, per-frame geometry and the pixel
//! recomputation. The paint layers live in [`crate::canvas::paint`].
//!
//! Paints the draw chain in the original order — grid, functions, axes,
//! descriptions — and the UI layer (selection rectangle, trace marker) on
//! top of it (JFX `ConcatenationChainDrawer`: functions layer, then UI
//! layer). The mouse interactions are registered on the same element.

use std::collections::HashMap;

use gpui::ContentMask;
use gpui_kit::{
    App, Bounds, Entity, IntoElement, Pixels, Styled as _, Window, canvas,
    component::ActiveTheme as _,
};
use grin_domain::canvas::FontInfo;

use crate::canvas::geometry::{MatrixTransformer, find_functions_area, shifted_area};
use crate::canvas::marks::{DrawingMark, build_marks};
use crate::canvas::paint::helpers::paint_rect_filled;
use crate::canvas::paint::{
    Frame, paint_axes, paint_descriptions, paint_functions, paint_grid, paint_ui_layer,
};
use crate::state::{AxisKey, CanvasState};

/// Builds the canvas element for the given state.
pub fn canvas_element(state: Entity<CanvasState>) -> impl IntoElement {
    let prepaint_state = state.clone();
    let paint_state = state;
    canvas(
        move |bounds, window, cx| {
            prepaint_state.update(cx, |s, _| {
                s.canvas_size = bounds.size;
                s.canvas_origin = bounds.origin;
            });
            window.insert_hitbox(bounds, gpui_kit::HitboxBehavior::Normal)
        },
        move |bounds, _hitbox, window, cx| {
            paint_canvas(&paint_state, bounds, window, cx);
        },
    )
    // The canvas has no intrinsic size; the style makes it fill the host.
    .size_full()
}

/// Paints one full frame of the canvas.
fn paint_canvas(
    state: &Entity<CanvasState>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let width = bounds.size.width.to_f64();
    let height = bounds.size.height.to_f64();
    let dark = cx.theme().is_dark();
    let origin_x = bounds.origin.x.to_f64();
    let origin_y = bounds.origin.y.to_f64();

    // Geometry first: the pixel recomputation and the paint layers share it.
    // The paint origin is window-space, so the canvas-local area moves with
    // it.
    let area = shifted_area(
        &find_functions_area(&state.read(cx).model.cartesian_spaces, width, height),
        origin_x,
        origin_y,
    );
    let transformer = MatrixTransformer::new(area);
    let axis_marks = compute_axis_marks(state.read(cx), &transformer, window);
    let frame = Frame {
        origin_x,
        origin_y,
        width,
        height,
        area,
        transformer,
        axis_marks,
        dark,
    };

    // The original recomputes the pixel coordinates of every visible
    // function on each draw (C# `SpacesTransformationController`). The
    // snapshot clone ends the entity read, so the paint layers below hold no
    // borrow of `cx` while they paint text.
    let state = state.update(cx, |s, _| {
        transform_spaces(s, &frame);
        s.clone()
    });

    // The canvas surface: the original canvas sits on the window background.
    paint_rect_filled(window, bounds, cx.theme().background);

    // Curves and descriptions are clipped to the plot rectangle: zoomed-out
    // data must not spill over the axis strips, toolbar or panel.
    let plot = frame.plot_bounds();
    paint_grid(window, &state, &frame);
    window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
        paint_functions(window, &state, &frame);
    });
    paint_axes(window, cx, &state, &frame);
    window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
        paint_descriptions(window, cx, &state, &frame);
    });
    paint_ui_layer(window, cx, &state, &frame);
}

/// Recomputes `pixels_to_draw` for every function
/// (C# `SpacesTransformationController.TransformSpaces`).
fn transform_spaces(state: &mut CanvasState, frame: &Frame) {
    for space in &mut state.model.cartesian_spaces {
        for function in &mut space.functions {
            if function.is_hide {
                function.pixels_to_draw = None;
                continue;
            }
            let (x_points, y_points) = function.transformed_points();
            let x_results: Vec<f64> = x_points
                .iter()
                .map(|x| {
                    frame.transformer.transform_units_to_pixel(
                        *x,
                        &space.x_axis.scale_properties,
                        space.x_axis.direction,
                    )
                })
                .collect();
            let y_results: Vec<f64> = y_points
                .iter()
                .map(|y| {
                    frame.transformer.transform_units_to_pixel(
                        *y,
                        &space.y_axis.scale_properties,
                        space.y_axis.direction,
                    )
                })
                .collect();
            function.pixels_to_draw = Some((x_results, y_results));
        }
    }
}

/// Measures the marks of every axis once per frame.
fn compute_axis_marks(
    state: &CanvasState,
    transformer: &MatrixTransformer,
    window: &mut Window,
) -> HashMap<AxisKey, Vec<DrawingMark>> {
    let mut map = HashMap::new();
    let mut measure = |text: &str, font: &FontInfo| -> (f64, f64) {
        crate::canvas::paint::helpers::measure_text(window, text, font)
    };
    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        for (ix, axis) in space.axes().into_iter().enumerate() {
            map.insert(
                (space_ix, ix == 0),
                build_marks(axis, transformer, &mut measure),
            );
        }
    }
    map
}
