//! End-to-end test of the Change Function modal: the form drives the model
//! the way `ChangeFunctionViewModel.commit` does.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size, test::TestWindowExt};
use grin_app::{dialogs::change_function, state::CanvasState};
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
fn change_function_modal_edits_series(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let function = cx.update_entity(&canvas, |s, _| {
        s.model.cartesian_spaces[0].functions[0].clone()
    });
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_function::open(canvas.clone(), &function, window, cx)
        })
        .unwrap();

    // The dialog is on screen with its footer actions.
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let save = window.find("change-function-save");
        assert!(
            save.bounds().size.width > px(0.0),
            "the Save button renders"
        );
    })
    .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        // General tab values.
        let (name, color, line_size) = form.update(cx, |f, _| {
            (f.name.clone(), f.color.clone(), f.line_size.clone())
        });
        name.update(cx, |i, ctx| i.set_value("Renamed", window, ctx));
        color.update(cx, |i, ctx| i.set_value("#ff0000", window, ctx));
        line_size.update(cx, |i, ctx| i.set_value("2.5", window, ctx));
        form.update(cx, |f, _| {
            f.hide = true;
            f.line_type = LineType::Segments;
        });
        // Modifiers tab: a translate with typed values.
        change_function::add_modifier(&form, change_function::ModifierKind::Translate, window, cx);
        let translate = form.read(cx).translate_x.clone();
        translate.update(cx, |i, ctx| i.set_value("2", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        change_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        assert_eq!(function.name, "Renamed");
        assert_eq!(function.line_type, LineType::Segments);
        assert!(function.is_hide);
        assert_eq!(function.line_size, 2.5);
        assert_eq!(function.function_color, Color::from_rgb(255, 0, 0));
        let transformers = function.transformers();
        assert_eq!(transformers.len(), 1);
        match &transformers[0] {
            grin_domain::transforms::Transformer::Translate(t) => {
                assert_eq!(t.translate_x, 2.0);
                assert_eq!(t.translate_y, 0.0);
            }
            other => panic!("expected a translate, got {other:?}"),
        }
    });
}

#[gpui_kit::test]
fn change_function_modal_rejects_bad_color(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let function = cx.update_entity(&canvas, |s, _| {
        s.model.cartesian_spaces[0].functions[0].clone()
    });
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            change_function::open(canvas.clone(), &function, window, cx)
        })
        .unwrap();

    let error = cx
        .update_window(handle.into(), |_, window, cx| {
            let color = form.update(cx, |f, _| f.color.clone());
            color.update(cx, |i, ctx| i.set_value("nope", window, ctx));
            change_function::submit(&form, &canvas, cx).err()
        })
        .unwrap()
        .expect("a bad color is an error");
    assert!(!error.is_empty());

    cx.read_entity(&canvas, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        assert_eq!(function.name, "Function 1", "the model stays untouched");
    });
}
#[gpui_kit::test]
fn domain_update_function_matches_clone(cx: &mut TestAppContext) {
    let (_handle, canvas) = setup(cx);
    seed(cx, &canvas);
    let function = cx.update_entity(&canvas, |s, _| {
        s.model.cartesian_spaces[0].functions[0].clone()
    });
    cx.update_entity(&canvas, |s, _| {
        let data = grin_domain::canvas::UpdateFunctionData {
            function: function.clone(),
            name: "X".into(),
            color: Color::BLACK,
            line_size: 1.0,
            line_type: LineType::Polynom,
            is_hide: false,
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        service.update_function(&data);
    });
    cx.read_entity(&canvas, |s, _| {
        assert_eq!(s.model.cartesian_spaces[0].functions[0].name, "X");
    });
}

#[gpui_kit::test]
fn function_row_offers_edit_copy_delete(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed(cx, &canvas);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for id in [
            "function-row-copy",
            "function-row-edit",
            "function-row-delete",
        ] {
            let button = window.find(id);
            assert!(button.bounds().size.width > px(0.0), "{id} renders");
        }
    })
    .unwrap();
}
