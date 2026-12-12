//! End-to-end test of the Change and Copy Space modals.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{dialogs::change_space, state::CanvasState};
use grin_domain::{
    canvas::{
        CartesianSpaceDTO, ConcatenationAxisDTO, ConcatenationFunctionDTO, Direction,
        services::FunctionCanvasService,
    },
    models::{Color, LineType, Point},
};

fn setup(
    cx: &mut TestAppContext,
) -> (
    gpui_kit::WindowHandle<gpui_kit::base::Root>,
    gpui_kit::Entity<CanvasState>,
) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, view) = common::open_window(cx, size(px(800.0), px(600.0)), |window, cx| {
        cx.new(|cx| grin_app::GrinView::new(window, cx))
    });
    let canvas = cx.update_entity(&view, |v, _| v.canvas_state().clone());
    (handle, canvas)
}

/// Puts one two-point function (and with it one space) into the model.
fn seed(cx: &mut TestAppContext, canvas: &gpui_kit::Entity<CanvasState>) {
    cx.update_entity(canvas, |s, _| {
        let dto = CartesianSpaceDTO {
            name: "Space 1".into(),
            functions: vec![ConcatenationFunctionDTO {
                id: 0,
                name: "Function 1".into(),
                points: vec![Point::new(0.0, 0.0), Point::new(1.0, 1.0)],
                function_color: Color::BLACK,
                line_size: 4.0,
                line_type: LineType::Polynom,
            }],
            x_axis: ConcatenationAxisDTO {
                id: 0,
                name: "X".into(),
                background_color: Color::from_rgb(211, 211, 211),
                delimeter_color: Color::BLACK,
                text_size: 10.0,
                font: "Arial".into(),
                distance_between_marks: 40.0,
                direction: Direction::Bottom,
            },
            y_axis: ConcatenationAxisDTO {
                id: 0,
                name: "Y".into(),
                background_color: Color::from_rgb(211, 211, 211),
                delimeter_color: Color::BLACK,
                text_size: 10.0,
                font: "Arial".into(),
                distance_between_marks: 40.0,
                direction: Direction::Left,
            },
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        service.add_function(&dto);
    });
}

#[gpui_kit::test]
fn change_space_modal_edits_space(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let space = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].clone());
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_space::open_change(canvas.clone(), &space, window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let name = form.update(cx, |f, _| f.name.clone());
        name.update(cx, |i, ctx| i.set_value("Space 2", window, ctx));
        form.update(cx, |f, _| f.show_grid = true);
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_space::submit_change(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let space = &s.model.cartesian_spaces[0];
        assert_eq!(space.name, "Space 2");
        assert!(space.is_show_grid);
    });
}

#[gpui_kit::test]
fn copy_space_modal_copies_space(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let space = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].clone());
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_space::open_copy(canvas.clone(), &space, window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let name = form.update(cx, |f, _| f.name.clone());
        name.update(cx, |i, ctx| i.set_value("Space 3", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_space::submit_copy(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        assert_eq!(s.model.cartesian_spaces.len(), 2);
        let copy = &s.model.cartesian_spaces[1];
        assert_eq!(copy.name, "Space 3");
        assert_eq!(copy.functions.len(), 1);
        assert_eq!(copy.functions[0].name, "Function 1");
    });
}
