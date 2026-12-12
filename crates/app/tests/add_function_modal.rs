//! End-to-end test of the Add Function modal: the form drives the model the
//! way `AddFunctionController.addFunction` does.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size, test::TestWindowExt};
use grin_app::{dialogs::add_function, state::CanvasState};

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

#[gpui_kit::test]
fn add_function_modal_adds_analytic_series(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();

    // The dialog is on screen with its footer actions.
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let add = window.find("add-function-add");
        assert!(add.bounds().size.width > px(0.0), "the Add button renders");
    })
    .unwrap();

    // The analytic series: x*x over [-30, 30) with delta 2, decimated by 2.
    cx.update_window(handle.into(), |_, window, cx| {
        let (formula, delta, step) = form.update(cx, |f, _| {
            f.input_way = add_function::InputWay::Analytic;
            (f.formula.clone(), f.delta.clone(), f.drawing_step.clone())
        });
        formula.update(cx, |i, ctx| i.set_value("x*x", window, ctx));
        delta.update(cx, |i, ctx| i.set_value("2.0", window, ctx));
        step.update(cx, |i, ctx| i.set_value("2", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        add_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        assert_eq!(s.model.cartesian_spaces.len(), 1, "one space added");
        let space = &s.model.cartesian_spaces[0];
        assert_eq!(space.name, "Space 1");
        assert_eq!(space.functions.len(), 1);
        let function = &space.functions[0];
        assert_eq!(function.name, "Функция номер 1");
        // [-30, 30) with step 2 is 30 points; decimation keeps every second.
        assert_eq!(function.x_points().len(), 15);
        assert_eq!(function.x_points()[0], -30.0);
    });
}

#[gpui_kit::test]
fn add_function_modal_adds_manual_series(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let (x_points, y_points) = form.update(cx, |f, _| {
            f.input_way = add_function::InputWay::Manual;
            (f.x_points.clone(), f.y_points.clone())
        });
        x_points.update(cx, |i, ctx| i.set_value("0.0, 1.0, 2.0", window, ctx));
        y_points.update(cx, |i, ctx| i.set_value("0.0, 1.0, 4.0", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        add_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        assert_eq!(function.x_points(), &[0.0, 1.0, 2.0]);
        assert_eq!(function.y_points(), &[0.0, 1.0, 4.0]);
    });
}

#[gpui_kit::test]
fn add_function_modal_rejects_bad_numbers(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        let delta = form.update(cx, |f, _| {
            f.input_way = add_function::InputWay::Analytic;
            f.delta.clone()
        });
        delta.update(cx, |i, ctx| i.set_value("not-a-number", window, ctx));
    })
    .unwrap();
    let error = cx
        .update_window(handle.into(), |_, _, cx| {
            add_function::submit(&form, &canvas, cx).err()
        })
        .unwrap()
        .expect("a bad delta is an error");
    assert!(!error.is_empty());

    cx.read_entity(&canvas, |s, _| {
        assert!(
            s.model.cartesian_spaces.is_empty(),
            "the model stays untouched"
        );
    });
}

/// Writes a csv fixture and points the form at it.
fn file_form(
    cx: &mut TestAppContext,
    handle: gpui_kit::WindowHandle<gpui_kit::base::Root>,
    form: &gpui_kit::Entity<add_function::AddFunctionState>,
    content: &str,
) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("grin-rs-file-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("series.csv");
    std::fs::write(&path, content).unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        form.update(cx, |f, _| {
            f.input_way = add_function::InputWay::File;
            f.file_path = Some(path.display().to_string());
        });
    })
    .unwrap();
    path
}

#[gpui_kit::test]
fn add_function_modal_adds_file_series(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();
    let _path = file_form(cx, handle, &form, "1,2\n3,4\n5,6");

    cx.update_window(handle.into(), |_, _, cx| {
        add_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        assert_eq!(s.model.cartesian_spaces.len(), 1, "one space added");
        let space = &s.model.cartesian_spaces[0];
        assert_eq!(space.functions.len(), 1);
        let function = &space.functions[0];
        assert_eq!(function.name, "Функция номер 1.0");
        assert_eq!(function.x_points(), &[1.0, 3.0, 5.0]);
        assert_eq!(function.y_points(), &[2.0, 4.0, 6.0]);
    });
}

#[gpui_kit::test]
fn add_function_modal_file_sequence_to_new_spaces(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();
    let _path = file_form(cx, handle, &form, "1,2,3,4");

    cx.update_window(handle.into(), |_, _, cx| {
        form.update(cx, |f, _| {
            f.reader_mode = grin_domain::files::FileReaderMode::Sequence;
            f.add_mode = grin_domain::points::AddFunctionsMode::AddToNewCartesianSpaces;
        });
        add_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        // Sequence pairs (1,2) and (3,4): one x column [1,3], one y column [2,4].
        assert_eq!(s.model.cartesian_spaces.len(), 1);
        let function = &s.model.cartesian_spaces[0].functions[0];
        assert_eq!(function.name, "Функция номер 1.0");
        assert_eq!(function.x_points(), &[1.0, 3.0]);
        assert_eq!(function.y_points(), &[2.0, 4.0]);
    });
}

#[gpui_kit::test]
fn add_function_modal_axis_tabs_reach_the_space(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            add_function::open(canvas.clone(), window, cx)
        })
        .unwrap();

    // The X Axis tab renders its fields and the top/bottom direction radios.
    cx.update_window(handle.into(), |_, window, cx| {
        form.update(cx, |f, _| {
            f.input_way = add_function::InputWay::Analytic;
            f.tab = 2;
        });
        window.render_frame(cx);
        let radio = window.find("add-function-x-direction-0");
        assert!(
            radio.bounds().size.width > px(0.0),
            "direction radio renders"
        );
        let name = window.find("add-function-x-direction-1");
        assert!(name.bounds().size.width > px(0.0), "second radio renders");
    })
    .unwrap();

    // Edit the tab fields; the crossed "Font"/"Font Size" rows keep their
    // original bindings (size on the "Font" row, family on "Font Size").
    cx.update_window(handle.into(), |_, window, cx| {
        cx.update_entity(&form, |f, _| {
            f.x_axis.direction = grin_domain::canvas::Direction::Top;
        });
        let (name, distance, font) = cx.update_entity(&form, |f, _| {
            (
                f.x_axis.name.clone(),
                f.x_axis.distance.clone(),
                f.x_axis.font.clone(),
            )
        });
        name.update(cx, |i, ctx| i.set_value("Ось X", window, ctx));
        distance.update(cx, |i, ctx| i.set_value("25", window, ctx));
        font.update(cx, |i, ctx| i.set_value("Times", window, ctx));
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        add_function::submit(&form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let space = &s.model.cartesian_spaces[0];
        assert_eq!(space.x_axis.name, "Ось X");
        assert_eq!(space.x_axis.direction, grin_domain::canvas::Direction::Top);
        let x_style = &space.x_axis.style_properties;
        assert_eq!(x_style.marks_distance, 25.0);
        assert_eq!(x_style.marks_font.family, "Times");
        assert_eq!(x_style.marks_font.size, 10.0);
        // The y tab keeps the original defaults.
        assert_eq!(space.y_axis.name, "Ось 2");
        assert_eq!(space.y_axis.style_properties.marks_distance, 40.0);
    });
}
