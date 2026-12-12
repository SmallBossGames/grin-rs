//! End-to-end test of the Change Description modal (create and update).
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{dialogs::change_description, state::CanvasState};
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
fn description_modal_creates_and_updates(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let space = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].clone());

    // Create flow: the pointer position comes from the canvas (JFX context
    // menu "Add Description").
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_description::open_create(canvas.clone(), &space, 5.0, 7.0, window, cx)
        })
        .unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        let text = form.update(cx, |f, _| f.text.clone());
        text.update(cx, |i, ctx| i.set_value("note", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_description::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let descriptions = &s.model.cartesian_spaces[0].descriptions;
        assert_eq!(descriptions.len(), 1);
        assert_eq!(descriptions[0].text, "note");
        assert_eq!(descriptions[0].pointer_x, 5.0);
        assert_eq!(descriptions[0].pointer_y, 7.0);
        assert_eq!(descriptions[0].text_offset_x, 30.0);
    });

    // Update flow: the stored description keeps its pointer and offsets.
    let description = cx.update_entity(&canvas, |s, _| {
        s.model.cartesian_spaces[0].descriptions[0].clone()
    });
    let space = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].clone());
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_description::open_update(canvas.clone(), &space, &description, window, cx)
        })
        .unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        let text = form.update(cx, |f, _| f.text.clone());
        text.update(cx, |i, ctx| i.set_value("note 2", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_description::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let descriptions = &s.model.cartesian_spaces[0].descriptions;
        assert_eq!(descriptions.len(), 1, "the update replaces in place");
        assert_eq!(descriptions[0].text, "note 2");
        assert_eq!(descriptions[0].pointer_x, 5.0);
    });
}
