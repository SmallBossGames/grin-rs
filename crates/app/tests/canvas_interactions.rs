//! End-to-end canvas interaction tests: real mouse and scroll events
//! dispatched into the rendered `GrinView`, asserting the model changed the
//! way the JFX originals change it.
mod common;

use gpui_kit::{
    AppContext, Entity, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point as GpuiPoint, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, px, size,
    test::TestWindowExt,
};
use grin_app::{
    GrinView,
    canvas::geometry::{MatrixTransformer, find_functions_area, shifted_area},
    state::CanvasState,
};
use grin_domain::{
    canvas::{
        AxisScaleProperties, CartesianSpace, ConcatenationAxis, ConcatenationFunction, Direction,
        EditMode,
    },
    models::{Color, LineType},
};

/// The seeded function: y = x^2 over [0, 2].
fn seed_function() -> ConcatenationFunction {
    ConcatenationFunction::new(
        "f",
        vec![0.0, 1.0, 2.0],
        vec![0.0, 1.0, 4.0],
        Color::RED,
        2.0,
        LineType::Polynom,
        false,
    )
}

/// Opens the view, seeds one space and renders a frame so the canvas has its
/// layout and pixel cache.
fn setup(
    cx: &mut TestAppContext,
) -> (
    gpui_kit::WindowHandle<gpui_kit::base::Root>,
    Entity<CanvasState>,
) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, view) = common::open_window(cx, size(px(800.0), px(600.0)), |window, cx| {
        cx.new(|cx| GrinView::new(window, cx))
    });
    let state = cx.update_entity(&view, |v, _| v.canvas_state().clone());
    cx.update_entity(&state, |s, _| {
        s.model.cartesian_spaces.push(CartesianSpace::new(
            "space",
            vec![seed_function()],
            vec![],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        ));
    });
    cx.update_window(handle.into(), |_, window, cx| window.render_frame(cx))
        .unwrap();
    (handle, state)
}

/// Dispatches one platform input into the window, hovering the point first
/// the way a real cursor does before a press or a scroll.
fn dispatch(
    cx: &mut TestAppContext,
    handle: gpui_kit::WindowHandle<gpui_kit::base::Root>,
    input: gpui_kit::PlatformInput,
) {
    let hover_position = match &input {
        gpui_kit::PlatformInput::MouseDown(event) => Some(event.position),
        gpui_kit::PlatformInput::Scroll(event) => Some(event.position),
        _ => None,
    };
    if let Some(position) = hover_position {
        cx.update_window(handle.into(), |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    pressed_button: None,
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
        })
        .unwrap();
    }
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(input, cx);
    })
    .unwrap();
}

/// The window position of a canvas-local point.
fn window_point(
    cx: &mut TestAppContext,
    state: &Entity<CanvasState>,
    local_x: f64,
    local_y: f64,
) -> GpuiPoint<Pixels> {
    cx.read_entity(state, |s, _| {
        GpuiPoint::new(
            px(local_x as f32) + s.canvas_origin.x,
            px(local_y as f32) + s.canvas_origin.y,
        )
    })
}

#[gpui_kit::test]
fn scale_rectangle_zooms_both_axes(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    cx.update_entity(&state, |s, _| s.edit_mode = EditMode::Scale);

    let down = window_point(cx, &state, 100.0, 100.0);
    let up = window_point(cx, &state, 300.0, 300.0);
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: down,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseMove(MouseMoveEvent {
            position: up,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::default(),
        }),
    );
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: up,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
    );

    // The expected scale follows the same transformer the handler used.
    cx.read_entity(&state, |s, _| {
        let width = s.canvas_size.width.to_f64();
        let height = s.canvas_size.height.to_f64();
        // The handler works in window space, so the rectangle corners are
        // the local ones shifted by the canvas origin.
        let origin = s.canvas_origin;
        let (ox, oy) = (origin.x.to_f64(), origin.y.to_f64());
        let transformer = MatrixTransformer::new(shifted_area(
            &find_functions_area(&s.model.cartesian_spaces, width, height),
            ox,
            oy,
        ));
        let space = &s.model.cartesian_spaces[0];
        let defaults = AxisScaleProperties::default();
        let expected_min_x =
            transformer.transform_pixel_to_units(100.0 + ox, &defaults, space.x_axis.direction);
        let expected_max_x =
            transformer.transform_pixel_to_units(300.0 + ox, &defaults, space.x_axis.direction);
        let expected_min_y =
            transformer.transform_pixel_to_units(300.0 + oy, &defaults, space.y_axis.direction);
        let expected_max_y =
            transformer.transform_pixel_to_units(100.0 + oy, &defaults, space.y_axis.direction);
        let x = &space.x_axis.scale_properties;
        let y = &space.y_axis.scale_properties;
        assert!((x.min_value - expected_min_x).abs() < 1e-9, "x min: {x:?}");
        assert!((x.max_value - expected_max_x).abs() < 1e-9, "x max: {x:?}");
        assert!((y.min_value - expected_min_y).abs() < 1e-9, "y min: {y:?}");
        assert!((y.max_value - expected_max_y).abs() < 1e-9, "y max: {y:?}");
    });
}

#[gpui_kit::test]
fn edit_press_on_function_starts_trace(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    cx.update_entity(&state, |s, _| s.edit_mode = EditMode::Edit);

    let point = cx.read_entity(&state, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        let (x_pixels, y_pixels) = function
            .pixels_to_draw
            .as_ref()
            .expect("the frame painted the pixel cache");
        (x_pixels[0], y_pixels[0])
    });
    // `pixels_to_draw` is cached in window space, so it dispatches directly.
    let down = GpuiPoint::new(px(point.0 as f32), px(point.1 as f32));
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: down,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );

    cx.read_entity(&state, |s, _| {
        assert!(s.trace.is_some(), "press on the curve starts the trace");
    });
}

#[gpui_kit::test]
fn view_drag_on_axis_pans_it(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    cx.update_entity(&state, |s, _| s.edit_mode = EditMode::View);

    // Find a canvas point the axis hit test claims, as a real cursor would.
    let found = cx.read_entity(&state, |s, _| {
        let width = s.canvas_size.width.to_f64();
        let height = s.canvas_size.height.to_f64();
        eprintln!("canvas {width}x{height}");
        (0..width as i32)
            .step_by(8)
            .flat_map(|x| {
                (height as i32 / 4..height as i32 / 2)
                    .step_by(8)
                    .map(move |y| (x as f64, y as f64))
            })
            .find_map(|(x, y)| {
                grin_app::canvas::geometry::find_located_axis(
                    &s.model.cartesian_spaces,
                    x,
                    y,
                    width,
                    height,
                )
                .filter(|key| !key.1)
                .map(move |key| (key, (x, y)))
            })
    });
    let found: Option<(grin_app::state::AxisKey, (f64, f64))> = found;
    let (local_x, local_y) = found.expect("an axis point exists on the canvas").1;
    let down = window_point(cx, &state, local_x, local_y);
    let moved = window_point(cx, &state, local_x, local_y - 40.0);
    let before = cx.read_entity(&state, |s, _| {
        s.model.cartesian_spaces[0].y_axis.scale_properties
    });
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: down,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseMove(MouseMoveEvent {
            position: moved,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::default(),
        }),
    );

    cx.read_entity(&state, |s, _| {
        let after = s.model.cartesian_spaces[0].y_axis.scale_properties;
        assert!(
            (after.min_value - before.min_value).abs() > 1e-9,
            "vertical drag on the y axis pans it: {before:?} -> {after:?}"
        );
    });
}

#[gpui_kit::test]
fn scroll_off_axes_zooms_every_axis(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    let center = window_point(cx, &state, 200.0, 200.0);
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::Scroll(ScrollEvent {
            position: center,
            delta: ScrollDelta::Lines(gpui_kit::point(0.0, 3.0)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: gpui_kit::ScrollSource::Pointer,
        }),
    );

    cx.read_entity(&state, |s, _| {
        let space = &s.model.cartesian_spaces[0];
        let defaults = AxisScaleProperties::default();
        assert!(
            (space.x_axis.scale_properties.min_value - defaults.min_value).abs() > 1e-9,
            "scroll zooms the x axis"
        );
        assert!(
            (space.y_axis.scale_properties.min_value - defaults.min_value).abs() > 1e-9,
            "scroll zooms the y axis"
        );
    });
}

#[gpui_kit::test]
fn move_drag_translates_the_function(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);

    // Select the function with a press in selection mode...
    cx.update_entity(&state, |s, _| s.edit_mode = EditMode::Selection);
    let point = cx.read_entity(&state, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        let (x_pixels, y_pixels) = function
            .pixels_to_draw
            .as_ref()
            .expect("the frame painted the pixel cache");
        (x_pixels[0], y_pixels[0])
    });
    // `pixels_to_draw` is cached in window space, so it dispatches directly.
    let down = GpuiPoint::new(px(point.0 as f32), px(point.1 as f32));
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: down,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    let selected = cx.read_entity(&state, |s, _| !s.selected_functions.is_empty());
    assert!(selected, "press on the curve selects the function");

    // ...press again in move mode and drag.
    cx.update_entity(&state, |s, _| s.edit_mode = EditMode::Move);
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: down,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    let has_settings = cx.read_entity(&state, |s, _| s.move_settings.is_some());
    assert!(has_settings, "press in move mode arms the move settings");
    // `point` is already window-space, so the drag target is shifted directly.
    let moved = GpuiPoint::new(px((point.0 + 40.0) as f32), px((point.1 + 40.0) as f32));
    dispatch(
        cx,
        handle,
        gpui_kit::PlatformInput::MouseMove(MouseMoveEvent {
            position: moved,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::default(),
        }),
    );

    cx.read_entity(&state, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        let last = function
            .transformers()
            .last()
            .expect("the drag added a transformer");
        match last {
            grin_domain::transforms::Transformer::Translate(translate) => {
                assert!(
                    translate.translate_x > 0.0,
                    "drag right moves right: {translate:?}"
                );
                // The y axis grows upward, so dragging down moves the curve down.
                assert!(
                    translate.translate_y < 0.0,
                    "drag down moves down: {translate:?}"
                );
            }
            other => panic!("expected a translate, got {other:?}"),
        }
    });
}
