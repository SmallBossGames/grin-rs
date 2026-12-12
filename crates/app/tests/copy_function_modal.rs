//! End-to-end test of the Copy Function modal: the form drives the model the
//! way `CopyFunctionViewModel.commit` does.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{dialogs::copy_function, state::CanvasState};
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

/// Puts one two-point function into the model.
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
fn copy_function_modal_copies_series(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let function = cx.update_entity(&canvas, |s, _| {
        s.model.cartesian_spaces[0].functions[0].clone()
    });
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            copy_function::open(canvas.clone(), &function, window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let name = form.update(cx, |f, _| f.name.clone());
        name.update(cx, |i, ctx| i.set_value("Copy 1", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        copy_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let functions = &s.model.cartesian_spaces[0].functions;
        assert_eq!(functions.len(), 2, "the copy lands in the space");
        assert_eq!(functions[1].name, "Copy 1");
        assert_eq!(functions[1].x_points(), &[0.0, 1.0]);
    });
}
