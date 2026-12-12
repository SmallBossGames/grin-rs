//! End-to-end tests of the canvas context menu (JFX
//! `CartesianCanvasContextMenu` and its handlers).
mod common;

use gpui_kit::{
    AppContext, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point as GpuiPoint,
    TestAppContext, size,
};
use grin_app::{canvas::context_menu, state::CanvasState};
use grin_domain::{
    canvas::{CartesianSpace, ConcatenationAxis, ConcatenationFunction, Direction},
    models::{Color, LineType},
};

fn setup(
    cx: &mut TestAppContext,
) -> (
    gpui_kit::WindowHandle<gpui_kit::base::Root>,
    Entity<CanvasState>,
) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, view) = common::open_window(
        cx,
        size(gpui_kit::px(800.0), gpui_kit::px(600.0)),
        |window, cx| cx.new(|cx| grin_app::GrinView::new(window, cx)),
    );
    let state = cx.update_entity(&view, |v, _| v.canvas_state().clone());
    cx.update_entity(&state, |s, _| {
        s.model.cartesian_spaces.push(CartesianSpace::new(
            "space",
            vec![ConcatenationFunction::new(
                "function",
                vec![0.0, 1.0],
                vec![0.0, 1.0],
                Color::BLACK,
                4.0,
                LineType::Polynom,
                false,
            )],
            vec![],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        ));
    });
    (handle, state)
}

fn window_point(
    cx: &mut TestAppContext,
    state: &Entity<CanvasState>,
    local_x: f64,
    local_y: f64,
) -> GpuiPoint<Pixels> {
    cx.read_entity(state, |s, _| {
        GpuiPoint::new(
            gpui_kit::px(local_x as f32) + s.canvas_origin.x,
            gpui_kit::px(local_y as f32) + s.canvas_origin.y,
        )
    })
}

fn press(
    cx: &mut TestAppContext,
    handle: gpui_kit::WindowHandle<gpui_kit::base::Root>,
    state: &Entity<CanvasState>,
    local_x: f64,
    local_y: f64,
    button: MouseButton,
) {
    let position = window_point(cx, state, local_x, local_y);
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            gpui_kit::PlatformInput::MouseDown(MouseDownEvent {
                button,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        let _ = (window, cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn right_press_opens_and_left_press_hides_the_menu(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    press(cx, handle, &state, 100.0, 100.0, MouseButton::Right);
    cx.read_entity(&state, |s, _| {
        let menu = s
            .context_menu
            .as_ref()
            .expect("the right press opens the menu");
        assert!(menu.axis.is_none(), "the background press has no axis");
        assert!(!menu.submenu);
    });

    press(cx, handle, &state, 100.0, 100.0, MouseButton::Left);
    cx.read_entity(&state, |s, _| {
        assert!(s.context_menu.is_none(), "a primary press hides the menu");
    });
}

#[gpui_kit::test]
fn grid_and_hide_actions_mutate_the_space(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    press(cx, handle, &state, 100.0, 100.0, MouseButton::Right);

    cx.update_window(handle.into(), |_, _, cx| {
        context_menu::toggle_grid(&state, (0, false), cx);
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        context_menu::hide_all_functions(&state, (0, false), cx);
    })
    .unwrap();

    cx.read_entity(&state, |s, _| {
        let space = &s.model.cartesian_spaces[0];
        assert!(space.is_show_grid);
        assert!(space.functions[0].is_hide);
    });
}

#[gpui_kit::test]
fn submenu_switches_to_the_space_list(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    press(cx, handle, &state, 100.0, 100.0, MouseButton::Right);
    cx.update_window(handle.into(), |_, _, cx| {
        context_menu::open_submenu(&state, cx);
    })
    .unwrap();
    cx.read_entity(&state, |s, _| {
        assert!(s.context_menu.as_ref().unwrap().submenu);
    });
}

#[gpui_kit::test]
fn description_for_creates_a_description_at_the_press(cx: &mut TestAppContext) {
    let (handle, state) = setup(cx);
    press(cx, handle, &state, 100.0, 100.0, MouseButton::Right);

    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            context_menu::open_description_for(&state, 0, window, cx)
        })
        .unwrap()
        .expect("the press point is known");
    cx.update_window(handle.into(), |_, window, cx| {
        let text = form.update(cx, |f, _| f.text.clone());
        text.update(cx, |i, ctx| {
            i.set_value(gpui_kit::SharedString::from("note"), window, ctx)
        });
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        grin_app::dialogs::change_description::submit(&form, &state, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&state, |s, _| {
        let descriptions = &s.model.cartesian_spaces[0].descriptions;
        assert_eq!(descriptions.len(), 1);
        assert_eq!(descriptions[0].text, "note");
        assert!(
            descriptions[0].pointer_x != 100.0 || descriptions[0].pointer_y != 100.0,
            "the press pixel becomes the pointer through the axis transform"
        );
    });
}
