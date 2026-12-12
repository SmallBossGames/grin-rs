//! The Add Function modal (JFX `AddFunctionModalView`).
//!
//! The form follows the design guides: a medium-width dialog, labelled
//! fields, the action pair in the footer. The four tabs mirror the original
//! (Input, General, X Axis, Y Axis); the file options of `FileOptionsView`
//! and the points choice of `PointsView` live inline in the Input tab
//! because the guides forbid stacking the two original modals.

use gpui_kit::{
    Action as _, App, Entity, SharedString, Window,
    component::{
        WindowExt as _,
        button::Button,
        dialog::{Cancel, Confirm, DialogButtonProps, DialogFooter},
        input::{Input, InputState},
        label::Label,
        radio::{Radio, RadioGroup},
        tab::{Tab, TabBar},
        v_flex,
    },
    prelude::*,
    px,
};
use grin_domain::{
    canvas::{
        CartesianSpaceDTO, ConcatenationAxisDTO, ConcatenationFunctionDTO, Direction,
        services::FunctionCanvasService,
    },
    files::{
        CsvError, CsvReader, ExcelRange, ExcelRangeError, FileReaderMode, FileRecognizer, FileType,
        XlsxReader,
    },
    models::{Color, DrawSize, LineType, Point},
    points::AddFunctionsMode,
    points_builder::PointsBuilder,
};

/// The input way of the series (JFX `InputWay`; the FILE way is the original
/// default).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum InputWay {
    /// A data file read through the file readers.
    #[default]
    File,
    /// Analytic formula evaluated over the draw size.
    Analytic,
    /// Hand-typed comma-separated point lists.
    Manual,
}

/// The modal form state; every text field is an input entity so the controls
/// keep their own editing state between frames.
pub struct AddFunctionState {
    /// The selected input way.
    pub input_way: InputWay,
    /// The selected tab (0: input, 1: general).
    pub tab: usize,
    /// The formula field.
    pub formula: Entity<InputState>,
    /// The delta field of the analytic series.
    pub delta: Entity<InputState>,
    /// The x points field of the manual series.
    pub x_points: Entity<InputState>,
    /// The y points field of the manual series.
    pub y_points: Entity<InputState>,
    /// The space name field.
    pub space_name: Entity<InputState>,
    /// The function name field.
    pub function_name: Entity<InputState>,
    /// The line size field.
    pub line_size: Entity<InputState>,
    /// The drawing step field (decimation).
    pub drawing_step: Entity<InputState>,
    /// The chosen data file (JFX `Choose File`).
    pub file_path: Option<String>,
    /// The csv delimiter field (JFX `CsvDetails.Delimiter`).
    pub delimiter: Entity<InputState>,
    /// The excel sheet name field (JFX `ExcelDetails.SheetName`).
    pub sheet_name: Entity<InputState>,
    /// The excel range field (JFX `ExcelDetails.Range`).
    pub excel_range: Entity<InputState>,
    /// How the file columns pair into points (JFX `FileReaderMode`).
    pub reader_mode: FileReaderMode,
    /// What the file functions do (JFX `AddFunctionsMode`, the PointsView
    /// combo; kept in the form because the guides forbid stacking the two
    /// original modals).
    pub add_mode: AddFunctionsMode,
    /// The X Axis tab form (JFX `createAxisView` on the x axis).
    pub x_axis: AxisForm,
    /// The Y Axis tab form.
    pub y_axis: AxisForm,
}

/// One axis tab of the add-function modal (JFX `createAxisView`).
///
/// The field labels and the properties they edit are crossed in the original:
/// the row labelled "Font" edits the size and "Font Size" edits the family.
pub struct AxisForm {
    /// The axis name field.
    pub name: Entity<InputState>,
    /// The marks distance field ("Distance Between Marks").
    pub distance: Entity<InputState>,
    /// The row labelled "Font"; the original binds it to the size property.
    pub font_size: Entity<InputState>,
    /// The row labelled "Font Size"; the original binds it to the family.
    pub font: Entity<InputState>,
    /// The axis color field (`#rrggbb`).
    pub color: Entity<InputState>,
    /// The marks color field (JFX `DelimeterColor`).
    pub delimeter: Entity<InputState>,
    /// The selected marks direction.
    pub direction: Direction,
}

impl AxisForm {
    /// Builds the tab with the original axis defaults (size 10, Arial, grey
    /// axis on black marks).
    fn new(name: &str, direction: Direction, window: &mut Window, cx: &mut App) -> Self {
        Self {
            name: field(name, window, cx),
            distance: field("40", window, cx),
            font_size: field("10", window, cx),
            font: field("Arial", window, cx),
            color: field("#D3D3D3", window, cx),
            delimeter: field("#000000", window, cx),
            direction,
        }
    }
}

/// A text field entity pre-filled with `value`.
fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    let state = cx.new(|cx| InputState::new(window, cx));
    let text = SharedString::from(value);
    state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
    state
}

impl AddFunctionState {
    /// Builds the form with the original defaults (space "Space 1", function
    /// "Function 1", line size 4.0, drawing step 1).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        AddFunctionState {
            input_way: InputWay::default(),
            tab: 0,
            formula: field("x*x", window, cx),
            delta: field("1.0", window, cx),
            x_points: field("", window, cx),
            y_points: field("", window, cx),
            space_name: field("Space 1", window, cx),
            function_name: field("Функция номер 1", window, cx),
            line_size: field("4.0", window, cx),
            drawing_step: field("1", window, cx),
            file_path: None,
            delimiter: field(",", window, cx),
            sheet_name: field("", window, cx),
            excel_range: field("A0:B1", window, cx),
            reader_mode: FileReaderMode::OneToMany,
            add_mode: AddFunctionsMode::AddToOneCartesianSpace,
            x_axis: AxisForm::new("Ось 1", Direction::Bottom, window, cx),
            y_axis: AxisForm::new("Ось 2", Direction::Left, window, cx),
        }
    }
}

/// Opens the modal; the returned entity is the form state (tests drive it).
pub fn open(
    canvas: Entity<crate::state::CanvasState>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<AddFunctionState> {
    let form = cx.new(|cx| AddFunctionState::new(window, cx));
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Add Function")
            .max_w(px(560.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| content.child(form_view(&form, cx))
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("add-function-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("add-function-add").label("Add").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Confirm { secondary: false }.boxed_clone(), cx);
                        },
                    )),
            )
            .button_props(
                DialogButtonProps::default()
                    .on_ok({
                        let ok_form = dialog_form.clone();
                        let ok_canvas = canvas.clone();
                        move |_, window, cx| match submit(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title("Add Function").description(message.clone())
                                });
                                false
                            }
                            Ok(()) => true,
                        }
                    })
                    .on_cancel(|_, _, _| true),
            )
    });
    form
}

/// The form body: the tab strip plus the selected tab's fields.
fn form_view(form: &Entity<AddFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let tab = form.read(cx).tab;
    v_flex()
        .gap_2()
        .child(
            TabBar::new("add-function-tabs")
                .selected_index(tab)
                .on_click({
                    let form = form.clone();
                    move |ix: &usize, _, cx: &mut App| {
                        form.update(cx, |s, _| s.tab = *ix);
                    }
                })
                .children(
                    ["Input", "General", "X Axis", "Y Axis"]
                        .iter()
                        .map(|label| Tab::new().label(SharedString::from(*label))),
                ),
        )
        .when(tab == 0, |this| {
            this.child(input_way_group(form, cx))
                .child(match form.read(cx).input_way {
                    InputWay::Analytic => {
                        let formula = form.read(cx).formula.clone();
                        let delta = form.read(cx).delta.clone();
                        v_flex()
                            .gap_2()
                            .child(field_row("Formula", &formula))
                            .child(field_row("Delta", &delta))
                    }
                    InputWay::Manual => {
                        let x_points = form.read(cx).x_points.clone();
                        let y_points = form.read(cx).y_points.clone();
                        v_flex()
                            .gap_2()
                            .child(field_row("X Points", &x_points))
                            .child(field_row("Y Points", &y_points))
                    }
                    InputWay::File => {
                        let delimiter = form.read(cx).delimiter.clone();
                        let sheet_name = form.read(cx).sheet_name.clone();
                        let excel_range = form.read(cx).excel_range.clone();
                        let file_path = form.read(cx).file_path.clone();
                        v_flex()
                            .gap_2()
                            .child(
                                Button::new("add-function-choose-file")
                                    .label("Choose File")
                                    .on_click({
                                        let form = form.clone();
                                        move |_, _, cx| choose_file(form.clone(), cx)
                                    }),
                            )
                            .child(Label::new(SharedString::from(
                                file_path.unwrap_or_else(|| "No file chosen".to_string()),
                            )))
                            .child(field_row("Delimiter", &delimiter))
                            .child(field_row("Sheet Name", &sheet_name))
                            .child(field_row("Excel Range", &excel_range))
                            .child(Label::new(SharedString::from("Опции чтения")))
                            .child(reader_mode_group(form, cx))
                            .child(Label::new(SharedString::from("Как добавлять функции")))
                            .child(add_mode_group(form, cx))
                    }
                })
        })
        .when(tab == 1, |this| {
            let space_name = form.read(cx).space_name.clone();
            let function_name = form.read(cx).function_name.clone();
            let line_size = form.read(cx).line_size.clone();
            let drawing_step = form.read(cx).drawing_step.clone();
            this.child(field_row("Space Name", &space_name))
                .child(field_row("Function Name", &function_name))
                .child(field_row("Line Size", &line_size))
                .child(field_row("Drawing Step", &drawing_step))
        })
        .when(tab == 2, |this| this.child(axis_tab(form, false, cx)))
        .when(tab == 3, |this| this.child(axis_tab(form, true, cx)))
}

/// One axis tab: the fields of JFX `createAxisView` plus the direction radio
/// group restricted to the axis side (x: top/bottom, y: left/right).
fn axis_tab(
    form: &Entity<AddFunctionState>,
    y_axis: bool,
    cx: &mut App,
) -> impl gpui_kit::IntoElement {
    let (name, distance, font_size, font, color, delimeter, direction) = {
        let axis = form.read(cx);
        let form_state = if y_axis { &axis.y_axis } else { &axis.x_axis };
        (
            form_state.name.clone(),
            form_state.distance.clone(),
            form_state.font_size.clone(),
            form_state.font.clone(),
            form_state.color.clone(),
            form_state.delimeter.clone(),
            form_state.direction,
        )
    };
    let first = if y_axis { "Left" } else { "Top" };
    let directions = if y_axis {
        [Direction::Left, Direction::Right]
    } else {
        [Direction::Top, Direction::Bottom]
    };
    let group_id = if y_axis {
        "add-function-y-direction"
    } else {
        "add-function-x-direction"
    };
    v_flex()
        .gap_2()
        .child(field_row("Name", &name))
        .child(
            RadioGroup::new(group_id)
                .selected_index(Some(
                    directions.iter().position(|d| *d == direction).unwrap_or(0),
                ))
                .on_click({
                    let form = form.clone();
                    move |ix: &usize, _, cx: &mut App| {
                        let direction = directions[*ix];
                        form.update(cx, |s, _| {
                            if y_axis {
                                s.y_axis.direction = direction;
                            } else {
                                s.x_axis.direction = direction;
                            }
                        });
                    }
                })
                .child(
                    Radio::new(if y_axis {
                        "add-function-y-direction-0"
                    } else {
                        "add-function-x-direction-0"
                    })
                    .label(first),
                )
                .child(
                    Radio::new(if y_axis {
                        "add-function-y-direction-1"
                    } else {
                        "add-function-x-direction-1"
                    })
                    .label(if y_axis { "Right" } else { "Bottom" }),
                ),
        )
        .child(field_row("Distance Between Marks", &distance))
        .child(field_row("Font", &font_size))
        .child(field_row("Font Size", &font))
        .child(field_row("Axis Color", &color))
        .child(field_row("Delta Axis Color", &delimeter))
}

/// Parses `#rrggbb` into a color (same shape as the change-axis dialog).
fn parse_color(text: &str, field: &str) -> Result<Color, SharedString> {
    let text = text.trim().trim_start_matches('#');
    if text.len() != 6 {
        return Err(SharedString::from(format!(
            "The {field} is not a #rrggbb value: {text}"
        )));
    }
    let r = u8::from_str_radix(&text[0..2], 16).ok();
    let g = u8::from_str_radix(&text[2..4], 16).ok();
    let b = u8::from_str_radix(&text[4..6], 16).ok();
    match (r, g, b) {
        (Some(r), Some(g), Some(b)) => Ok(Color::from_rgb(r, g, b)),
        _ => Err(SharedString::from(format!(
            "The {field} is not a #rrggbb value: {text}"
        ))),
    }
}

/// The input way radio group (JFX `InputWay` combo).
fn input_way_group(form: &Entity<AddFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    RadioGroup::new("add-function-way")
        .selected_index(Some(match form.read(cx).input_way {
            InputWay::File => 0,
            InputWay::Analytic => 1,
            InputWay::Manual => 2,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let way = match ix {
                    0 => InputWay::File,
                    1 => InputWay::Analytic,
                    _ => InputWay::Manual,
                };
                form.update(cx, |s, _| s.input_way = way);
            }
        })
        .child(Radio::new("add-function-way-file").label("Файл"))
        .child(Radio::new("add-function-way-analytic").label("Аналитически"))
        .child(Radio::new("add-function-way-manual").label("Вручную"))
}

/// The platform file picker (JFX `Choose File`); the chosen path lands in the
/// form and refreshes the dialog.
fn choose_file(form: Entity<AddFunctionState>, cx: &mut App) {
    let receiver = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: None,
    });
    drop(cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = receiver.await else {
            return;
        };
        let Some(path) = paths.first() else {
            return;
        };
        form.update(cx, |s, _| s.file_path = Some(path.display().to_string()));
        cx.refresh();
    }));
}

/// The reader mode radio group (JFX `FileReaderMode`, the PointsView combo).
fn reader_mode_group(form: &Entity<AddFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    RadioGroup::new("add-function-reader-mode")
        .selected_index(Some(match form.read(cx).reader_mode {
            FileReaderMode::OneToMany => 0,
            FileReaderMode::Sequence => 1,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let mode = match ix {
                    0 => FileReaderMode::OneToMany,
                    _ => FileReaderMode::Sequence,
                };
                form.update(cx, |s, _| s.reader_mode = mode);
            }
        })
        .child(Radio::new("add-function-reader-mode-one").label("Один ко многим"))
        .child(Radio::new("add-function-reader-mode-seq").label("Функции подряд"))
}

/// The add mode radio group (JFX `AddFunctionsMode`, the PointsView combo).
fn add_mode_group(form: &Entity<AddFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    RadioGroup::new("add-function-add-mode")
        .selected_index(Some(match form.read(cx).add_mode {
            AddFunctionsMode::AddToOneCartesianSpace => 0,
            AddFunctionsMode::AddToNewCartesianSpaces => 1,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let mode = match ix {
                    0 => AddFunctionsMode::AddToOneCartesianSpace,
                    _ => AddFunctionsMode::AddToNewCartesianSpaces,
                };
                form.update(cx, |s, _| s.add_mode = mode);
            }
        })
        .child(Radio::new("add-function-add-mode-one").label("Добавить все в одно пространство"))
        .child(
            Radio::new("add-function-add-mode-new")
                .label("Добавить все в разные новые пространства"),
        )
}

/// One labelled field.
fn field_row(label: &str, state: &Entity<InputState>) -> impl gpui_kit::IntoElement {
    v_flex()
        .gap_1()
        .child(Label::new(SharedString::from(label)))
        .child(Input::new(state))
}

/// Builds the axis DTO from an axis tab form (JFX axis tabs defaults: size
/// 10, Arial, 40 between marks, grey axis on black marks).
fn axis_dto(axis: &AxisForm, cx: &App) -> Result<ConcatenationAxisDTO, SharedString> {
    let distance: f64 = axis
        .distance
        .read(cx)
        .value()
        .to_string()
        .parse()
        .map_err(|_| SharedString::from("The distance between marks must be a number"))?;
    let text_size: f64 = axis
        .font_size
        .read(cx)
        .value()
        .to_string()
        .parse()
        .map_err(|_| SharedString::from("The font size must be a number"))?;
    Ok(ConcatenationAxisDTO {
        id: 0,
        name: axis.name.read(cx).value().to_string(),
        background_color: parse_color(axis.color.read(cx).value().as_ref(), "axis color")?,
        delimeter_color: parse_color(axis.delimeter.read(cx).value().as_ref(), "delta axis color")?,
        text_size,
        font: axis.font.read(cx).value().to_string(),
        distance_between_marks: distance,
        direction: axis.direction,
    })
}

/// Applies the form to the model (JFX `AddFunctionController.addFunction`).
///
/// The analytic series spans `[-30, 30)` with the delta step, the manual
/// series zips the typed lists; both are decimated by the drawing step
/// (keep the indices divisible by it).
pub fn submit(
    form: &Entity<AddFunctionState>,
    canvas: &Entity<crate::state::CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let way = form.read(cx).input_way;
    let space_name = form.read(cx).space_name.read(cx).value().to_string();
    let function_name = form.read(cx).function_name.read(cx).value().to_string();
    let line_size: f64 = form
        .read(cx)
        .line_size
        .read(cx)
        .value()
        .to_string()
        .parse()
        .map_err(|_| SharedString::from("The line size must be a number"))?;
    let step: usize = form
        .read(cx)
        .drawing_step
        .read(cx)
        .value()
        .to_string()
        .parse::<usize>()
        .map_err(|_| SharedString::from("The drawing step must be a number"))?
        .max(1);
    let axis_form = form.read(cx);
    let x_axis = axis_dto(&axis_form.x_axis, cx)?;
    let y_axis = axis_dto(&axis_form.y_axis, cx)?;

    let points = match way {
        InputWay::Analytic => {
            let formula = form.read(cx).formula.read(cx).value().to_string();
            let delta: f64 = form
                .read(cx)
                .delta
                .read(cx)
                .value()
                .to_string()
                .parse()
                .map_err(|_| SharedString::from("The delta must be a number"))?;
            let built = PointsBuilder
                .build_points(
                    DrawSize {
                        min_x: -30.0,
                        max_x: 30.0,
                        min_y: 0.0,
                        max_y: 0.0,
                    },
                    &formula,
                    delta,
                )
                .map_err(|error| SharedString::from(format!("{error:?}")))?;
            decimate(built, step)
        }
        InputWay::Manual => {
            let xs = form.read(cx).x_points.read(cx).value().to_string();
            let ys = form.read(cx).y_points.read(cx).value().to_string();
            let xs = split_list(&xs)?;
            let ys = split_list(&ys)?;
            let points = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| Point::new(*x, *y))
                .collect();
            decimate(points, step)
        }
        InputWay::File => {
            let path = form
                .read(cx)
                .file_path
                .clone()
                .ok_or_else(|| SharedString::from("Choose a file first"))?;
            let columns = read_file_columns(form, &path, cx)?;
            let add_mode = form.read(cx).add_mode;
            let series: Vec<Vec<f64>> = columns;
            if series.len() < 2 {
                return Err(SharedString::from("Точки не выбраны"));
            }
            let xs = series[0].clone();
            let ys = series[1..].to_vec();
            let points_of = |column: &[f64]| -> Vec<Point> {
                xs.iter()
                    .zip(column.iter())
                    .map(|(x, y)| Point::new(*x, *y))
                    .collect()
            };
            match add_mode {
                AddFunctionsMode::AddToOneCartesianSpace => {
                    let functions = ys
                        .iter()
                        .enumerate()
                        .map(|(ix, column)| {
                            function_dto(
                                &format!("{function_name}.{ix}"),
                                points_of(column),
                                line_size,
                            )
                        })
                        .collect();
                    let dto = space_dto(&space_name, functions, x_axis.clone(), y_axis.clone());
                    canvas.update(cx, |s, _| {
                        FunctionCanvasService::new(&mut s.model).add_function(&dto);
                    });
                }
                AddFunctionsMode::AddToNewCartesianSpaces => {
                    for (ix, column) in ys.iter().enumerate() {
                        let dto = space_dto(
                            &space_name,
                            vec![function_dto(
                                &format!("{function_name}.{ix}"),
                                points_of(column),
                                line_size,
                            )],
                            x_axis.clone(),
                            y_axis.clone(),
                        );
                        canvas.update(cx, |s, _| {
                            FunctionCanvasService::new(&mut s.model).add_function(&dto);
                        });
                    }
                }
            }
            return Ok(());
        }
    };
    if points.is_empty() {
        return Err(SharedString::from("The series has no points"));
    }

    let dto = space_dto(
        &space_name,
        vec![function_dto(&function_name, points, line_size)],
        x_axis,
        y_axis,
    );
    canvas.update(cx, |s, _| {
        FunctionCanvasService::new(&mut s.model).add_function(&dto);
    });
    Ok(())
}

/// The function DTO with the original defaults (JFX line color black).
fn function_dto(name: &str, points: Vec<Point>, line_size: f64) -> ConcatenationFunctionDTO {
    ConcatenationFunctionDTO {
        id: 0,
        name: name.into(),
        points,
        function_color: Color::BLACK,
        line_size,
        line_type: LineType::Polynom,
    }
}

/// The space DTO with the original axis defaults.
fn space_dto(
    name: &str,
    functions: Vec<ConcatenationFunctionDTO>,
    x_axis: ConcatenationAxisDTO,
    y_axis: ConcatenationAxisDTO,
) -> CartesianSpaceDTO {
    CartesianSpaceDTO {
        name: name.into(),
        functions,
        x_axis,
        y_axis,
    }
}

/// Reads the data file into columns (JFX `FileReader` + `PointsViewController`
/// pairing): the first column is the x series, the rest are the function
/// columns.
fn read_file_columns(
    form: &Entity<AddFunctionState>,
    path: &str,
    cx: &App,
) -> Result<Vec<Vec<f64>>, SharedString> {
    let rows: Vec<Vec<String>> = match FileRecognizer.recognize(path) {
        FileType::Csv => {
            let state = form.read(cx);
            let delimiter = state.delimiter.read(cx).value().to_string();
            CsvReader
                .read(path, &delimiter, state.reader_mode)
                .map_err(|e| match e {
                    CsvError::OddCellCount => SharedString::from("Неверное количество колонок"),
                    other => SharedString::from(other.to_string()),
                })?
        }
        FileType::Xlsx => {
            let state = form.read(cx);
            let sheet = state.sheet_name.read(cx).value().to_string();
            let range =
                ExcelRange::parse(&state.excel_range.read(cx).value()).map_err(|e| match e {
                    ExcelRangeError::MissingSeparator => {
                        SharedString::from("Формат должен быть записан в следующем виде A0:B2")
                    }
                    other => SharedString::from(other.to_string()),
                })?;
            XlsxReader
                .read(path, &sheet, &range)
                .map_err(|e| SharedString::from(e.to_string()))?
        }
        FileType::Unknown => return Err(SharedString::from("Неправильный формат файла")),
    };
    // The original fixes decimal commas and parses every cell (C#
    // `PointsViewController`).
    let nums: Vec<Vec<f64>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| parse_fixed(cell))
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<_, SharedString>>()?;
    Ok(match form.read(cx).reader_mode {
        FileReaderMode::OneToMany => transpose(&nums),
        FileReaderMode::Sequence => {
            let pairs: Vec<Vec<f64>> = nums
                .iter()
                .flat_map(|row| row.chunks(2))
                .map(|chunk| chunk.to_vec())
                .collect();
            transpose(&pairs)
        }
    })
}

/// Parses a cell with the decimal-comma fix (JFX `Replace(',', '.')`).
fn parse_fixed(cell: &str) -> Result<f64, SharedString> {
    cell.replace(',', ".")
        .parse()
        .map_err(|_| SharedString::from(format!("The file contains a non-numeric cell: {cell}")))
}

/// Transposes rows into columns, skipping short rows (JFX `List.transpose`).
fn transpose(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if rows.is_empty() {
        return Vec::new();
    }
    (0..rows[0].len())
        .map(|i| {
            rows.iter()
                .filter(|row| row.len() > i)
                .map(|row| row[i])
                .collect()
        })
        .collect()
}

/// Splits a typed list on commas (JFX `split(DELIMITER)`); empty fields and
/// malformed numbers are errors, as in the original.
fn split_list(text: &str) -> Result<Vec<f64>, SharedString> {
    text.split(',')
        .map(|part| {
            part.trim()
                .parse::<f64>()
                .map_err(|_| SharedString::from("The points must be comma-separated numbers"))
        })
        .collect()
}

/// Keeps the indices divisible by the drawing step (JFX decimation).
fn decimate(points: Vec<Point>, step: usize) -> Vec<Point> {
    points
        .into_iter()
        .enumerate()
        .filter(|(ix, _)| ix % step == 0)
        .map(|(_, point)| point)
        .collect()
}
