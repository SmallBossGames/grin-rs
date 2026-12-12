//! The canvas element.
//!
//! Paints the draw chain in the original order — grid, functions, axes,
//! descriptions — and the UI layer (selection rectangle, trace marker) on
//! top of it (JFX `ConcatenationChainDrawer`: functions layer, then UI
//! layer). The mouse interactions are registered on the same element.

use std::collections::HashMap;

use gpui::ContentMask;
use gpui_kit::{
    App, Bounds, Entity, Font, Hsla, IntoElement, PathBuilder, Pixels, Point, Styled as _,
    TextAlign, Window, canvas, component::ActiveTheme as _, point, px, size,
};
use grin_domain::canvas::{ConcatenationAxis, Description, Direction, FontInfo, Offsets};
use grin_domain::models::{Color, LineType};

use crate::canvas::geometry::{
    FunctionsArea, MatrixTransformer, find_functions_area, shifted_area,
};
use crate::canvas::marks::{DrawingMark, build_marks};
use crate::canvas::theme::{effective, to_hsla};
use crate::state::{AxisKey, CanvasState};

/// The grid line color (JFX `ConcatenationChainDrawer.GRID_COLOR`).
const GRID_COLOR: Color = Color::from_rgb(0xED, 0xED, 0xED);
/// The trace marker gray (JavaFX `Color.DARKGRAY`).
const TRACE_GRAY: Color = Color::from_rgb(0xA9, 0xA9, 0xA9);
/// The distance between a mark and the axis label (JFX
/// `HorizontalAxisDrawStrategy.DistanceToLabel`).
const DISTANCE_TO_LABEL: f64 = 2.0;
/// The trace cross-arm length (JFX `TraceDrawElement.ARM_LENGTH`).
const ARM_LENGTH: f64 = 10.0;
/// The trace marker radius (JFX `TraceDrawElement.MARKER_RADIUS`).
const MARKER_RADIUS: f64 = 4.0;
/// The trace label offset (JFX `TraceDrawElement.LABEL_OFFSET`).
const LABEL_OFFSET: f64 = 12.0;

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
    // The original recomputes the pixel coordinates of every visible
    // function on each draw (C# `SpacesTransformationController`). The
    // snapshot clone ends the entity read, so the paint layers below hold no
    // borrow of `cx` while they paint text.
    let state = state.update(cx, |s, _| {
        transform_spaces(s);
        s.clone()
    });
    let width = bounds.size.width.to_f64();
    let height = bounds.size.height.to_f64();
    let dark = cx.theme().is_dark();

    // The canvas surface: the original canvas sits on the window background.
    paint_rect_filled(window, bounds, cx.theme().background);

    // The paint origin is window-space, so the canvas-local area moves with it.
    let area = shifted_area(
        &find_functions_area(&state.model.cartesian_spaces, width, height),
        bounds.origin.x.to_f64(),
        bounds.origin.y.to_f64(),
    );
    let transformer = MatrixTransformer::new(area);

    // Axis marks, measured once per axis and shared by the grid and the axes
    // layer (the originals measure twice with the same result).
    let axis_marks = compute_axis_marks(&state, &transformer, window);

    let (origin_x, origin_y) = (bounds.origin.x.to_f64(), bounds.origin.y.to_f64());
    // Curves and descriptions are clipped to the plot rectangle: zoomed-out
    // data must not spill over the axis strips, toolbar or panel.
    let plot = Bounds::new(
        point(px(area.x as f32), px(area.y as f32)),
        size(px(area.width as f32), px(area.height as f32)),
    );
    paint_grid(window, &state, &area, &axis_marks);
    window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
        paint_functions(window, &state, dark);
    });
    paint_axes(
        window,
        cx,
        &state,
        &area,
        &transformer,
        width,
        height,
        origin_x,
        origin_y,
        &axis_marks,
        dark,
    );
    window.with_content_mask(Some(ContentMask { bounds: plot }), |window| {
        paint_descriptions(window, cx, &state, &transformer, dark)
    });
    paint_ui_layer(window, cx, &state, &transformer, dark);
}

/// Recomputes `pixels_to_draw` for every function
/// (C# `SpacesTransformationController.TransformSpaces`).
fn transform_spaces(state: &mut CanvasState) {
    let width = state.canvas_size.width.to_f64();
    let height = state.canvas_size.height.to_f64();
    // The paint origin is window-space, so the canvas-local area moves with it.
    let area = shifted_area(
        &find_functions_area(&state.model.cartesian_spaces, width, height),
        state.canvas_origin.x.to_f64(),
        state.canvas_origin.y.to_f64(),
    );
    let transformer = MatrixTransformer::new(area);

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
                    transformer.transform_units_to_pixel(
                        *x,
                        &space.x_axis.scale_properties,
                        space.x_axis.direction,
                    )
                })
                .collect();
            let y_results: Vec<f64> = y_points
                .iter()
                .map(|y| {
                    transformer.transform_units_to_pixel(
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
    let mut measure =
        |text: &str, font: &FontInfo| -> (f64, f64) { measure_text(window, text, font) };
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

/// The grid layer: lines through the axis marks of every grid-showing space
/// (JFX `GridDrawElement`).
#[allow(clippy::too_many_arguments)]
fn paint_grid(
    window: &mut Window,
    state: &CanvasState,
    area: &FunctionsArea,
    axis_marks: &HashMap<AxisKey, Vec<DrawingMark>>,
) {
    let grid_color = to_hsla(GRID_COLOR);
    // The area is window-space, so its edges are the pixel range directly.
    let min_y_pixel = area.y;
    let max_y_pixel = area.y + area.height;
    let min_x_pixel = area.x;
    let max_x_pixel = area.x + area.width;

    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        if !space.is_show_grid {
            continue;
        }
        if let Some(marks) = axis_marks.get(&(space_ix, true)) {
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
        if let Some(marks) = axis_marks.get(&(space_ix, false)) {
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

/// The functions layer (JFX `ConcatenationFunctionDrawElement`).
fn paint_functions(window: &mut Window, state: &CanvasState, dark: bool) {
    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        for (function_ix, function) in space.functions.iter().enumerate() {
            let Some((x_pixels, y_pixels)) = function.pixels_to_draw.as_ref() else {
                continue;
            };
            let mut color = effective(function.function_color, dark);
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

/// The axes layer: backgrounds and marks of every visible axis
/// (C# `AxisDrawElement` / JFX `AxisDrawElement`).
#[allow(clippy::too_many_arguments)]
fn paint_axes(
    window: &mut Window,
    cx: &mut App,
    state: &CanvasState,
    area: &FunctionsArea,
    transformer: &MatrixTransformer,
    width: f64,
    height: f64,
    origin_x: f64,
    origin_y: f64,
    axis_marks: &HashMap<AxisKey, Vec<DrawingMark>>,
    dark: bool,
) {
    let mut offsets = Offsets::default();
    for (space_ix, space) in state.model.cartesian_spaces.iter().enumerate() {
        for (ix, axis) in space.axes().into_iter().enumerate() {
            let is_x = ix == 0;
            // Preserved original quirk: the `IsVisible` flag is inverted —
            // axes are drawn when `IsVisible == false`.
            if axis.style_properties.is_visible {
                continue;
            }
            let marks_color = to_hsla(effective(axis.style_properties.marks_color, dark));
            draw_axis_background(
                window,
                &offsets,
                axis,
                area,
                width,
                height,
                origin_x,
                origin_y,
                marks_color,
            );
            draw_axis_marks(
                window,
                cx,
                &offsets,
                axis,
                (space_ix, is_x),
                width,
                height,
                origin_x,
                origin_y,
                axis_marks,
                transformer,
                marks_color,
            );
            offsets.increase(axis.style_properties.border_height, axis.direction);
        }
    }
}

/// Draws one axis strip background and its inner edge line
/// (C# `AxisDrawElement.DrawAxisBackground`).
#[allow(clippy::too_many_arguments)]
fn draw_axis_background(
    window: &mut Window,
    offsets: &Offsets,
    axis: &ConcatenationAxis,
    area: &FunctionsArea,
    canvas_width: f64,
    canvas_height: f64,
    origin_x: f64,
    origin_y: f64,
    line_color: Hsla,
) {
    let axis_height = axis.style_properties.border_height;
    let background = to_hsla(axis.style_properties.background_color);
    match axis.direction {
        Direction::Left => {
            let x = origin_x + offsets.left;
            let y = area.y;
            let h = area.height;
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
            let x = origin_x + canvas_width - offsets.right - axis_height;
            let y = area.y;
            let h = area.height;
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
            let x = area.x;
            let y = origin_y + offsets.top;
            let w = area.width;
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
            let x = area.x;
            let y = origin_y + canvas_height - offsets.bottom - axis_height;
            let w = area.width;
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
#[allow(clippy::too_many_arguments)]
fn draw_axis_marks(
    window: &mut Window,
    cx: &mut App,
    offsets: &Offsets,
    axis: &ConcatenationAxis,
    marks_key: AxisKey,
    width: f64,
    height: f64,
    origin_x: f64,
    origin_y: f64,
    axis_marks: &HashMap<AxisKey, Vec<DrawingMark>>,
    transformer: &MatrixTransformer,
    marks_color: Hsla,
) {
    let direction = axis.direction;
    let axis_height = axis.style_properties.border_height;
    let base_coordinate = offsets.get_by_direction(direction) + axis_height / 2.0;
    let marks_coordinate = match direction {
        Direction::Left => origin_x + base_coordinate,
        Direction::Top => origin_y + base_coordinate,
        Direction::Right => origin_x + width - base_coordinate,
        Direction::Bottom => origin_y + height - base_coordinate,
    };
    let marks: &[DrawingMark] = axis_marks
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
            let (min_pixel, max_pixel) = transformer.min_max_pixel(direction);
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
            // inside the strip; gpui-pre has no rotated-text primitive, so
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

/// The descriptions layer (JFX `DescriptionDrawElement`).
fn paint_descriptions(
    window: &mut Window,
    cx: &mut App,
    state: &CanvasState,
    transformer: &MatrixTransformer,
    dark: bool,
) {
    let canvas_background = cx.theme().background;
    for space in &state.model.cartesian_spaces {
        for description in &space.descriptions {
            draw_description(
                window,
                cx,
                description,
                &space.x_axis,
                &space.y_axis,
                transformer,
                canvas_background,
                dark,
            );
        }
    }
}

/// Draws one description: leader line, text plate, pointer marker and text
/// (JFX `DescriptionDrawElement.draw`).
#[allow(clippy::too_many_arguments)]
fn draw_description(
    window: &mut Window,
    cx: &mut App,
    description: &Description,
    x_axis: &ConcatenationAxis,
    y_axis: &ConcatenationAxis,
    transformer: &MatrixTransformer,
    canvas_background: Hsla,
    dark: bool,
) {
    let pointer_x = transformer.transform_units_to_pixel(
        description.pointer_x,
        &x_axis.scale_properties,
        x_axis.direction,
    );
    let pointer_y = transformer.transform_units_to_pixel(
        description.pointer_y,
        &y_axis.scale_properties,
        y_axis.direction,
    );
    let text_x = description.text_offset_x + pointer_x;
    let text_y = description.text_offset_y + pointer_y;
    // The default black annotation follows the theme like the other default
    // canvas content (checklist A3).
    let color = to_hsla(effective(description.color, dark));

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

/// The UI layer: the selection rectangle and the trace marker
/// (JFX `SelectionDrawElement` + `TraceDrawElement`).
fn paint_ui_layer(
    window: &mut Window,
    cx: &mut App,
    state: &CanvasState,
    transformer: &MatrixTransformer,
    dark: bool,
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
            to_hsla(effective(Color::BLACK, dark)),
            px(1.0),
        );
    }

    let Some(trace) = &state.trace else {
        return;
    };
    let point_x = transformer.transform_units_to_pixel(
        trace.pressed_point.x,
        &trace.x_axis.scale_properties,
        trace.x_axis.direction,
    );
    let point_y = transformer.transform_units_to_pixel(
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
        to_hsla(effective(Color::BLACK, dark)),
    );
}

/// Shapes and measures text under the given font.
fn measure_text(window: &mut Window, text: &str, font: &FontInfo) -> (f64, f64) {
    let font_size = px(font.size as f32);
    let mut run = window.text_style().to_run(text.len());
    run.font = text_font(font);
    run.color = Hsla::transparent_black();
    match window
        .text_system()
        .shape_text(text.into(), font_size, &[run], None, None)
    {
        Ok(mut lines) => match lines.pop() {
            Some(line) => {
                let size = line.size(font_size);
                (size.width.to_f64(), size.height.to_f64())
            }
            None => (0.0, 0.0),
        },
        Err(_) => (0.0, 0.0),
    }
}

/// Shapes and paints one line of text with its top-left at `origin`.
fn paint_text(
    window: &mut Window,
    cx: &mut App,
    text: &str,
    origin: Point<Pixels>,
    font: &FontInfo,
    color: Hsla,
) {
    let font_size = px(font.size as f32);
    let mut run = window.text_style().to_run(text.len());
    run.font = text_font(font);
    run.color = color;
    if let Some(line) = window
        .text_system()
        .shape_text(text.into(), font_size, &[run], None, None)
        .ok()
        .and_then(|mut lines| lines.pop())
    {
        let _ = line.paint(origin, font_size, TextAlign::Left, None, window, cx);
    }
}

/// The GPUI font for a domain font reference.
fn text_font(font: &FontInfo) -> Font {
    Font {
        family: font.family.clone().into(),
        ..Default::default()
    }
}

/// Fills a rectangle.
fn paint_rect_filled(window: &mut Window, bounds: Bounds<Pixels>, color: Hsla) {
    window.paint_quad(gpui_kit::quad(
        bounds,
        px(0.0),
        color,
        px(0.0),
        Hsla::transparent_black(),
        gpui_kit::BorderStyle::default(),
    ));
}

/// Strokes a straight line.
fn paint_line(
    window: &mut Window,
    from: Point<Pixels>,
    to: Point<Pixels>,
    color: Hsla,
    width: Pixels,
) {
    let mut builder = PathBuilder::stroke(width);
    builder.move_to(from);
    builder.line_to(to);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a dashed straight line.
fn paint_line_dashed(
    window: &mut Window,
    from: Point<Pixels>,
    to: Point<Pixels>,
    color: Hsla,
    width: Pixels,
    dash: &[Pixels],
) {
    let mut builder = PathBuilder::stroke(width).dash_array(dash);
    builder.move_to(from);
    builder.line_to(to);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a rectangle.
fn paint_rect_stroked(window: &mut Window, bounds: Bounds<Pixels>, color: Hsla, width: Pixels) {
    let mut builder = PathBuilder::stroke(width);
    builder.move_to(bounds.origin);
    builder.line_to(point(bounds.origin.x + bounds.size.width, bounds.origin.y));
    builder.line_to(point(
        bounds.origin.x + bounds.size.width,
        bounds.origin.y + bounds.size.height,
    ));
    builder.line_to(point(bounds.origin.x, bounds.origin.y + bounds.size.height));
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Fills a circle.
fn paint_circle_filled(window: &mut Window, center: Point<Pixels>, radius: Pixels, color: Hsla) {
    let mut builder = PathBuilder::fill();
    add_circle(&mut builder, center, radius);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a circle.
fn paint_circle_stroked(
    window: &mut Window,
    center: Point<Pixels>,
    radius: Pixels,
    color: Hsla,
    width: Pixels,
) {
    let mut builder = PathBuilder::stroke(width);
    add_circle(&mut builder, center, radius);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Appends a full circle (two half arcs) to the builder.
fn add_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    builder.move_to(point(center.x + radius, center.y));
    builder.arc_to(
        point(radius, radius),
        px(0.0),
        true,
        true,
        point(center.x - radius, center.y),
    );
    builder.arc_to(
        point(radius, radius),
        px(0.0),
        true,
        true,
        point(center.x + radius, center.y),
    );
    builder.close();
}
