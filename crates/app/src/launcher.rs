//! Command-line chart loading (JFX `GrinApplication.loadAndShowCharts`).
//!
//! With `--result-file`, `--x-axis` and `--charts` the original replaces the
//! whole canvas with one "Simulation Results" space holding one function per
//! chart column, coloured by HSB steps over the column count.

use gpui_kit::{App, Entity};
use grin_domain::{
    canvas::{CartesianSpace, ConcatenationAxis, ConcatenationFunction, Direction},
    exchange::BinaryExchangeReader,
    launcher::{GrinCommandLineConfig, from_hsb},
    models::LineType,
};

use crate::state::CanvasState;

/// Parses the process arguments into the chart configuration.
///
/// An empty argument list yields `None` (the plain GUI start). A parse error
/// prints the message and exits the process: the original lets the
/// `IllegalArgumentException` from `GrinCommandLineConfig.parse` escape
/// `init()`, which aborts the launch.
pub fn config_from_env() -> Option<GrinCommandLineConfig> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return None;
    }
    match GrinCommandLineConfig::parse(&args) {
        Ok(config) => Some(config),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

/// Loads the result file and replaces the canvas content with the chart
/// space. Problems print to stderr and leave the canvas untouched, like the
/// original's `System.err.println` guards; an unreadable file is the one
/// place the original crashes instead (documented deviation).
pub fn load_and_show_charts(
    config: &GrinCommandLineConfig,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) {
    let Some(path) = config.result_file.as_ref() else {
        return;
    };
    if !std::path::Path::new(path).exists() {
        eprintln!("Result file not found: {path}");
        return;
    }
    let Some(x_axis_name) = config.x_axis.as_ref() else {
        // `parse` guarantees both fields when a result file is present.
        return;
    };

    let column_names = match BinaryExchangeReader::read_column_names(path) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("Cannot read result file {path}: {error}");
            return;
        }
    };
    let Some(x_index) = column_names.iter().position(|name| name == x_axis_name) else {
        eprintln!("X axis column not found: {x_axis_name}");
        return;
    };
    let chart_columns: Vec<(usize, String)> = config
        .charts
        .iter()
        .filter_map(
            |name| match column_names.iter().position(|column| column == name) {
                Some(index) => Some((index, name.clone())),
                None => {
                    eprintln!("Column not found: {name}");
                    None
                }
            },
        )
        .collect();
    if chart_columns.is_empty() {
        eprintln!("No valid chart columns specified");
        return;
    }

    let rows = match BinaryExchangeReader::read_all_points(path) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("Cannot read result file {path}: {error}");
            return;
        }
    };
    let step = 360.0 / chart_columns.len() as f64;
    let mut x_points = vec![Vec::new(); chart_columns.len()];
    let mut y_points = vec![Vec::new(); chart_columns.len()];
    for row in &rows {
        let x = row[x_index];
        for (ix, (column, _)) in chart_columns.iter().enumerate() {
            x_points[ix].push(x);
            y_points[ix].push(row[*column]);
        }
    }

    let functions: Vec<ConcatenationFunction> = chart_columns
        .iter()
        .enumerate()
        .map(|(ix, (_, name))| {
            ConcatenationFunction::new(
                name.clone(),
                x_points[ix].clone(),
                y_points[ix].clone(),
                from_hsb(step * ix as f64, 1.0, 0.8),
                2.0,
                LineType::Polynom,
                false,
            )
        })
        .collect();
    let y_axis_name = chart_columns
        .iter()
        .map(|(_, name)| name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let space = CartesianSpace::new(
        "Simulation Results",
        functions,
        Vec::new(),
        ConcatenationAxis::new(x_axis_name.clone(), Direction::Bottom),
        ConcatenationAxis::new(y_axis_name, Direction::Left),
    );

    canvas.update(cx, |state, _| {
        // JFX `ConcatenationCanvasController.replaceAll(spaces, true)`.
        state.model.cartesian_spaces.clear();
        state.model.cartesian_spaces.push(space);
        state.model.normalize_spaces();
        state.model.report_functions_list_update();
        state.model.report_axes_list_update();
        state.model.report_cartesian_spaces_list_update();
        state.model.report_descriptions_list_update();
    });
}
