//! End-to-end test of the CLI chart flow: the result file replaces the canvas
//! the way `GrinApplication.loadAndShowCharts` does.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{launcher, state::CanvasState};
use grin_domain::launcher::{GrinCommandLineConfig, from_hsb};

/// Writes an ISMA binary exchange file: u16 column count, per column a u16
/// name length plus UTF-8 bytes, then rows of big-endian doubles.
fn write_result_file(name: &str, columns: &[&str], rows: &[&[f64]]) -> String {
    let dir = std::env::temp_dir().join(format!("grin-rs-launcher-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(columns.len() as u16).to_be_bytes());
    for column in columns {
        bytes.extend_from_slice(&(column.len() as u16).to_be_bytes());
        bytes.extend_from_slice(column.as_bytes());
    }
    for row in rows {
        for value in *row {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
    }
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_owned()
}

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
fn launcher_replaces_canvas_with_simulation_space(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let path = write_result_file(
        "sim.bin",
        &["TIME", "DE_0-v", "DE_1-y", "f0"],
        &[&[0.0, 1.0, 2.0, 3.0], &[1.0, 3.0, 4.0, 5.0]],
    );
    let config = GrinCommandLineConfig {
        result_file: Some(path),
        x_axis: Some("TIME".into()),
        charts: vec!["DE_0-v".into(), "f0".into()],
    };

    cx.update_window(handle.into(), |_, _, cx| {
        launcher::load_and_show_charts(&config, &canvas, cx)
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        assert_eq!(
            s.model.cartesian_spaces.len(),
            1,
            "one space replaces the canvas"
        );
        let space = &s.model.cartesian_spaces[0];
        assert_eq!(space.name, "Simulation Results");
        assert_eq!(space.x_axis.name, "TIME");
        assert_eq!(space.y_axis.name, "DE_0-v, f0");
        assert_eq!(space.functions.len(), 2);
        let first = &space.functions[0];
        assert_eq!(first.name, "DE_0-v");
        assert_eq!(first.x_points(), &[0.0, 1.0]);
        assert_eq!(first.y_points(), &[1.0, 3.0]);
        // step = 360 / 2: the second chart column sits at hue 180.
        assert_eq!(first.function_color, from_hsb(0.0, 1.0, 0.8));
        assert_eq!(space.functions[1].function_color, from_hsb(180.0, 1.0, 0.8));
        assert_eq!(first.line_size, 2.0);
    });
}

#[gpui_kit::test]
fn launcher_keeps_canvas_when_columns_are_unknown(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    let path = write_result_file("sim-missing.bin", &["TIME"], &[&[0.0, 1.0]]);
    let config = GrinCommandLineConfig {
        result_file: Some(path),
        x_axis: Some("NOPE".into()),
        charts: vec!["TIME".into()],
    };

    cx.update_window(handle.into(), |_, _, cx| {
        launcher::load_and_show_charts(&config, &canvas, cx)
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        assert!(
            s.model.cartesian_spaces.is_empty(),
            "unknown x column keeps the canvas"
        );
    });
}
