//! End-to-end test of the Change Axis modal: the form drives the model the
//! way `AxisChangeFragmentViewModel.commit` does.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{dialogs::change_axis, state::CanvasState};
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

/// Puts one two-point function (and with it one space with axes) into the
/// model.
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
fn change_axis_modal_edits_axis(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let axis = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].x_axis.clone());
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_axis::open(canvas.clone(), &axis, window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let (name, distance, min, max, axis_color) = form.update(cx, |f, _| {
            (
                f.name.clone(),
                f.distance.clone(),
                f.min.clone(),
                f.max.clone(),
                f.axis_color.clone(),
            )
        });
        name.update(cx, |i, ctx| i.set_value("X2", window, ctx));
        distance.update(cx, |i, ctx| i.set_value("50", window, ctx));
        min.update(cx, |i, ctx| i.set_value("-10", window, ctx));
        max.update(cx, |i, ctx| i.set_value("10", window, ctx));
        axis_color.update(cx, |i, ctx| i.set_value("#ff0000", window, ctx));
        form.update(cx, |f, _| {
            f.hide = true;
            f.direction = Direction::Top;
        });
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_axis::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let axis = &s.model.cartesian_spaces[0].x_axis;
        assert_eq!(axis.name, "X2");
        assert_eq!(axis.direction, Direction::Top);
        assert_eq!(axis.style_properties.marks_distance, 50.0);
        assert_eq!(axis.scale_properties.min_value, -10.0);
        assert_eq!(axis.scale_properties.max_value, 10.0);
        assert_eq!(
            axis.style_properties.background_color,
            Color::from_rgb(255, 0, 0)
        );
        assert!(axis.style_properties.is_visible);
    });
}

#[gpui_kit::test]
fn change_axis_modal_rejects_bad_number(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let axis = cx.update_entity(&canvas, |s, _| s.model.cartesian_spaces[0].x_axis.clone());
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_axis::open(canvas.clone(), &axis, window, cx)
        })
        .unwrap();

    let error = cx
        .update_window(handle.into(), |_, window, cx| {
            let min = form.update(cx, |f, _| f.min.clone());
            min.update(cx, |i, ctx| i.set_value("wide", window, ctx));
            change_axis::submit(&form, &canvas, cx).err()
        })
        .unwrap()
        .expect("a bad min is an error");
    assert!(!error.is_empty());

    cx.read_entity(&canvas, |s, _| {
        assert_eq!(
            s.model.cartesian_spaces[0].x_axis.name, "X",
            "the model stays untouched"
        );
    });
}
