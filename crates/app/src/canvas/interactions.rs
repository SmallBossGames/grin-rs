//! The canvas mouse interactions: the press, drag, release and scroll
//! handlers (JFX `PressedMouseHandler`, `DraggedHandler`,
//! `ReleaseMouseHandler` and `ScalableScrollHandler`).
//!
//! The originals hold one shared `MatrixTransformer`; the port recomputes it
//! from the current model and canvas size per event, which keeps it fresh
//! after every layout or scale change.

use gpui_kit::{
    App, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point as GpuiPoint, ScrollEvent,
};
use grin_domain::canvas::{
    ConcatenationAxis, ConcatenationFunction, DescriptionMoveSettings, Direction, DraggedSettings,
    EditMode, FunctionMoveSettings, MoveSettings, TraceSettings,
};
use grin_domain::models::Point;

use crate::{
    canvas::geometry::{MatrixTransformer, find_functions_area, find_located_axis, shifted_area},
    state::{AxisKey, CanvasState, ContextMenuSettings},
};

/// The scroll zoom coefficient (JFX `ScalableScrollHandler.AXIS_SCALING_COEFFICIENT`).
const AXIS_SCALING_COEFFICIENT: f64 = 0.003;
/// A selection rectangle smaller than this is a click, not a zoom
/// (JFX `ReleaseMouseHandler`).
const MIN_SELECTION_AREA: f64 = 10.0;

/// The window-space position of a platform input event. The whole canvas
/// pipeline (area, transformer, pixel cache) lives in window space, so
/// event positions are used as they arrive.
fn window_point(position: GpuiPoint<Pixels>) -> Point {
    Point {
        x: position.x.to_f64(),
        y: position.y.to_f64(),
    }
}

/// The transformer of the current layout.
pub(crate) fn transformer_for(state: &CanvasState) -> MatrixTransformer {
    let width = state.canvas_size.width.to_f64();
    let height = state.canvas_size.height.to_f64();
    let area = shifted_area(
        &find_functions_area(&state.model.cartesian_spaces, width, height),
        state.canvas_origin.x.to_f64(),
        state.canvas_origin.y.to_f64(),
    );
    MatrixTransformer::new(area)
}

/// The axis of a `(space, is-x)` key.
fn axis_at(state: &CanvasState, key: AxisKey) -> &ConcatenationAxis {
    let space = &state.model.cartesian_spaces[key.0];
    if key.1 { &space.x_axis } else { &space.y_axis }
}

/// The press handler (JFX `PressedMouseHandler.handlePrimaryButtonDown`).
///
/// The right button opens the context menu and the view-mode description
/// picker land with their own ports; until then only the left button acts.
pub fn on_mouse_down(state: &Entity<CanvasState>, event: &MouseDownEvent, cx: &mut App) {
    state.update(cx, |s, ctx| {
        let point = window_point(event.position);
        // The right button opens the context menu and leaves the selection
        // alone (JFX `PressedMouseHandler` secondary branch).
        if event.button == MouseButton::Right {
            s.context_menu = Some(ContextMenuSettings {
                point,
                axis: locate_axis(s, point),
                submenu: false,
            });
            return;
        }
        // Every press drops the function selection (JFX `unselectAll`); a
        // primary press also hides the menu.
        s.context_menu = None;
        s.unselect_functions();

        if matches!(s.edit_mode, EditMode::Selection | EditMode::Move) {
            select_at(s, point);
        }

        if s.edit_mode == EditMode::Scale {
            let on_axis = locate_axis(s, point);
            if on_axis.is_none() {
                s.selection.first_point = point;
                s.selection.is_first_point_selected = true;
            }
        }

        if s.edit_mode == EditMode::Edit {
            start_trace(s, point);
        }

        if s.edit_mode == EditMode::View {
            // Pan anchor: the first drag event must not jump (JFX
            // `isStillSincePress`); anchoring on the press is equivalent.
            if let Some(key) = locate_axis(s, point) {
                s.dragged.insert(
                    key,
                    DraggedSettings {
                        last_x: point.x,
                        last_y: point.y,
                    },
                );
            }
        }

        if s.edit_mode == EditMode::Move {
            start_move(s, point);
        }

        ctx.notify();
    });
}

/// The drag handler (JFX `DraggedHandler.handle`).
pub fn on_mouse_move(state: &Entity<CanvasState>, event: &MouseMoveEvent, cx: &mut App) {
    if event.pressed_button != Some(MouseButton::Left) {
        return;
    }
    state.update(cx, |s, ctx| {
        let point = window_point(event.position);

        if s.edit_mode == EditMode::Scale {
            if locate_axis(s, point).is_none() {
                if !s.selection.is_first_point_selected {
                    s.selection.first_point = point;
                    s.selection.is_first_point_selected = true;
                } else {
                    s.selection.second_point = point;
                    s.selection.is_second_point_selected = true;
                }
            } else {
                s.selection.is_first_point_selected = false;
                s.selection.is_second_point_selected = false;
            }
        }

        if s.edit_mode == EditMode::Edit {
            let transformer = transformer_for(s);
            if let Some(trace) = s.trace.as_mut() {
                trace.pressed_point.x = transformer.transform_pixel_to_units(
                    point.x,
                    &trace.x_axis.scale_properties,
                    trace.x_axis.direction,
                );
                trace.pressed_point.y = transformer.transform_pixel_to_units(
                    point.y,
                    &trace.y_axis.scale_properties,
                    trace.y_axis.direction,
                );
            }
        }

        if s.edit_mode == EditMode::View
            && let Some(key) = locate_axis(s, point)
        {
            s.dragged.entry(key).or_insert_with(|| DraggedSettings {
                last_x: point.x,
                last_y: point.y,
            });
            let (last_x, last_y) = match s.dragged.get(&key) {
                Some(settings) => (settings.last_x, settings.last_y),
                None => (point.x, point.y),
            };
            pan_axis(s, key, point.x - last_x, point.y - last_y);
            if let Some(settings) = s.dragged.get_mut(&key) {
                settings.last_x = point.x;
                settings.last_y = point.y;
            }
        }

        if s.edit_mode == EditMode::Move {
            drag_move(s, point);
        }

        ctx.notify();
    });
}

/// The release handler (JFX `ReleaseMouseHandler`).
pub fn on_mouse_up(state: &Entity<CanvasState>, event: &MouseUpEvent, cx: &mut App) {
    if event.button != MouseButton::Left {
        return;
    }
    state.update(cx, |s, ctx| {
        match s.edit_mode {
            EditMode::Edit => s.trace = None,
            EditMode::Move => s.move_settings = None,
            EditMode::Scale => {
                if s.selection.area() < MIN_SELECTION_AREA {
                    s.selection.reset();
                } else {
                    zoom_to_selection(s);
                    s.selection.reset();
                }
            }
            _ => {}
        }
        ctx.notify();
    });
}

/// The scroll handler (JFX `ScalableScrollHandler`): the axis under the
/// cursor zooms, everything else zooms when the cursor is off the axes.
pub fn on_scroll(state: &Entity<CanvasState>, event: &ScrollEvent, cx: &mut App) {
    let delta = match event.delta {
        gpui_kit::ScrollDelta::Pixels(delta) => delta.y.to_f64(),
        gpui_kit::ScrollDelta::Lines(delta) => delta.y as f64,
    };
    state.update(cx, |s, ctx| {
        let point = window_point(event.position);
        let transformer = transformer_for(s);
        match locate_axis(s, point) {
            Some(key) => scale_axis(s, &transformer, key, point, delta),
            None => {
                let keys: Vec<AxisKey> = (0..s.model.cartesian_spaces.len())
                    .flat_map(|space_ix| [(space_ix, false), (space_ix, true)])
                    .collect();
                for key in keys {
                    scale_axis(s, &transformer, key, point, delta);
                }
            }
        }
        ctx.notify();
    });
}

/// The selection hit test (JFX `PressedMouseHandler` selection branch):
/// descriptions first, then functions.
fn select_at(s: &mut CanvasState, point: Point) {
    for (space_ix, space) in s.model.cartesian_spaces.iter().enumerate() {
        for (ix, description) in space.descriptions.iter().enumerate() {
            if description.is_located(point.x, point.y)
                && !s.selected_descriptions.contains(&(space_ix, ix))
            {
                s.selected_descriptions.push((space_ix, ix));
            }
        }
        for (ix, function) in space.functions.iter().enumerate() {
            let Some((x_pixels, y_pixels)) = &function.pixels_to_draw else {
                continue;
            };
            if ConcatenationFunction::is_pixels_near_by(x_pixels, y_pixels, point.x, point.y)
                && !s.selected_functions.contains(&(space_ix, ix))
            {
                s.selected_functions.push((space_ix, ix));
            }
        }
    }
}

/// The axis under the cursor, if any.
fn locate_axis(s: &CanvasState, point: Point) -> Option<AxisKey> {
    let width = s.canvas_size.width.to_f64();
    let height = s.canvas_size.height.to_f64();
    // Axis strips are laid out in canvas-local coordinates.
    let x = point.x - s.canvas_origin.x.to_f64();
    let y = point.y - s.canvas_origin.y.to_f64();
    find_located_axis(&s.model.cartesian_spaces, x, y, width, height)
}

/// Starts the trace on the function under the cursor (JFX
/// `PressedMouseHandler.handleEditMode`).
fn start_trace(s: &mut CanvasState, point: Point) {
    for space in &s.model.cartesian_spaces {
        for function in space.functions.iter().filter(|f| !f.is_hide) {
            let Some((x_pixels, y_pixels)) = &function.pixels_to_draw else {
                continue;
            };
            if !ConcatenationFunction::is_pixels_near_by(x_pixels, y_pixels, point.x, point.y) {
                continue;
            }
            let index = ConcatenationFunction::index_of_pixels_near_by(
                x_pixels, y_pixels, point.x, point.y,
            );
            if index < 0 {
                continue;
            }
            let (transformed_x, transformed_y) = function.transformed_points();
            let Some((&x, &y)) = transformed_x
                .get(index as usize)
                .zip(transformed_y.get(index as usize))
            else {
                continue;
            };
            s.trace = Some(TraceSettings::new(
                Point { x, y },
                space.x_axis.clone(),
                space.y_axis.clone(),
            ));
            return;
        }
    }
}

/// Starts a function or description move from the current selection (JFX
/// `PressedMouseHandler.handleMoveMode`).
fn start_move(s: &mut CanvasState, point: Point) {
    if let Some(&(space_ix, description_ix)) = s.selected_descriptions.first() {
        let Some(description) = s.model.cartesian_spaces[space_ix]
            .descriptions
            .get(description_ix)
        else {
            return;
        };
        s.move_settings = Some(MoveSettings::Description(DescriptionMoveSettings {
            current_x: point.x,
            current_y: point.y,
            description: description.clone(),
            space_ix,
            description_ix,
        }));
        return;
    }
    if let Some(&(space_ix, function_ix)) = s.selected_functions.first() {
        let Some(space) = s.model.cartesian_spaces.get(space_ix) else {
            return;
        };
        let Some(function) = space.functions.get(function_ix) else {
            return;
        };
        s.move_settings = Some(MoveSettings::Function(FunctionMoveSettings {
            current_x: point.x,
            current_y: point.y,
            function: function.clone(),
            space_ix,
            function_ix,
            x_axis: space.x_axis.clone(),
            y_axis: space.y_axis.clone(),
        }));
    }
}

/// The drag of a move setting (JFX `DraggedHandler.handleMoveMode`).
fn drag_move(s: &mut CanvasState, point: Point) {
    let transformer = transformer_for(s);
    let Some(move_settings) = s.move_settings.as_mut() else {
        return;
    };
    match move_settings {
        MoveSettings::Function(settings) => {
            let start_x = transformer.transform_pixel_to_units(
                settings.current_x,
                &settings.x_axis.scale_properties,
                settings.x_axis.direction,
            );
            let start_y = transformer.transform_pixel_to_units(
                settings.current_y,
                &settings.y_axis.scale_properties,
                settings.y_axis.direction,
            );
            let end_x = transformer.transform_pixel_to_units(
                point.x,
                &settings.x_axis.scale_properties,
                settings.x_axis.direction,
            );
            let end_y = transformer.transform_pixel_to_units(
                point.y,
                &settings.y_axis.scale_properties,
                settings.y_axis.direction,
            );
            let delta_x = end_x - start_x;
            let delta_y = end_y - start_y;
            settings.current_x = point.x;
            settings.current_y = point.y;
            let Some(function) = s.model.cartesian_spaces[settings.space_ix]
                .functions
                .get_mut(settings.function_ix)
            else {
                return;
            };
            // Add or update the trailing translate (JFX
            // `addOrUpdateLastTransformer<TranslateTransformer>`).
            let _ = function.update_transformers_transaction(move |mut transformers| {
                match transformers.last_mut() {
                    Some(grin_domain::transforms::Transformer::Translate(translate)) => {
                        translate.translate_x += delta_x;
                        translate.translate_y += delta_y;
                    }
                    _ => transformers.push(grin_domain::transforms::Transformer::Translate(
                        grin_domain::transforms::TranslateTransformer {
                            translate_x: delta_x,
                            translate_y: delta_y,
                        },
                    )),
                }
                transformers
            });
        }
        MoveSettings::Description(settings) => {
            // Preserved original quirk: the offsets hold raw pixels.
            let Some(description) = s.model.cartesian_spaces[settings.space_ix]
                .descriptions
                .get_mut(settings.description_ix)
            else {
                return;
            };
            description.text_offset_x = point.x;
            description.text_offset_y = point.y;
        }
    }
}

/// Pans one axis by a pixel delta (JFX `DraggedHandler.panAxis`).
fn pan_axis(s: &mut CanvasState, key: AxisKey, delta_x: f64, delta_y: f64) {
    let transformer = transformer_for(s);
    let direction = axis_at(s, key).direction;
    let scale = axis_at(s, key).scale_properties;
    let (min_pixel, max_pixel) = transformer.min_max_pixel(direction);
    let pixel_span = max_pixel - min_pixel;
    let unit_span = (scale.max_value - scale.min_value).abs();
    if pixel_span <= 0.0 || unit_span <= 0.0 {
        return;
    }
    let (pixel_delta, sign) = match direction {
        Direction::Left | Direction::Right => (delta_y, 1.0),
        Direction::Top | Direction::Bottom => (delta_x, -1.0),
    };
    let delta_units = pixel_delta * sign * unit_span / pixel_span;
    let space = &mut s.model.cartesian_spaces[key.0];
    let axis = if key.1 {
        &mut space.x_axis
    } else {
        &mut space.y_axis
    };
    axis.scale_properties.min_value += delta_units;
    axis.scale_properties.max_value += delta_units;
}

/// Applies the selection rectangle to every space's axes (JFX
/// `ReleaseMouseHandler`; the pixel-y inversion matches the top-left canvas
/// origin).
fn zoom_to_selection(s: &mut CanvasState) {
    let transformer = transformer_for(s);
    let selection = s.selection;
    for space in &mut s.model.cartesian_spaces {
        let min_x = transformer.transform_pixel_to_units(
            selection.min_x(),
            &space.x_axis.scale_properties,
            space.x_axis.direction,
        );
        let max_x = transformer.transform_pixel_to_units(
            selection.max_x(),
            &space.x_axis.scale_properties,
            space.x_axis.direction,
        );
        space.x_axis.scale_properties.min_value = min_x;
        space.x_axis.scale_properties.max_value = max_x;
        let min_y = transformer.transform_pixel_to_units(
            selection.max_y(),
            &space.y_axis.scale_properties,
            space.y_axis.direction,
        );
        let max_y = transformer.transform_pixel_to_units(
            selection.min_y(),
            &space.y_axis.scale_properties,
            space.y_axis.direction,
        );
        space.y_axis.scale_properties.min_value = min_y;
        space.y_axis.scale_properties.max_value = max_y;
    }
}

/// Scales one axis around the cursor (JFX `ScalableScrollHandler.handleScaleByAxis`).
fn scale_axis(
    s: &mut CanvasState,
    transformer: &MatrixTransformer,
    key: AxisKey,
    point: Point,
    delta: f64,
) {
    let direction = axis_at(s, key).direction;
    let scale = axis_at(s, key).scale_properties;
    let units = match direction {
        Direction::Left | Direction::Right => {
            transformer.transform_pixel_to_units(point.y, &scale, direction)
        }
        Direction::Top | Direction::Bottom => {
            transformer.transform_pixel_to_units(point.x, &scale, direction)
        }
    };
    let mut next = scale;
    if delta > 0.0 {
        next.min_value = scale.min_value * (1.0 - delta * AXIS_SCALING_COEFFICIENT)
            + units * delta * AXIS_SCALING_COEFFICIENT;
        next.max_value = scale.max_value * (1.0 - delta * AXIS_SCALING_COEFFICIENT)
            + units * delta * AXIS_SCALING_COEFFICIENT;
    } else {
        next.min_value = (scale.min_value + units * delta * AXIS_SCALING_COEFFICIENT)
            / (1.0 + delta * AXIS_SCALING_COEFFICIENT);
        next.max_value = (scale.max_value + units * delta * AXIS_SCALING_COEFFICIENT)
            / (1.0 + delta * AXIS_SCALING_COEFFICIENT);
    }
    let space = &mut s.model.cartesian_spaces[key.0];
    let axis = if key.1 {
        &mut space.x_axis
    } else {
        &mut space.y_axis
    };
    axis.scale_properties = next;
}
