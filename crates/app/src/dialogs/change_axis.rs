//! The Change Axis modal (JFX `AxisChangeFragment`).
//!
//! One labelled form like the original: name, direction (offered only within
//! the axis pair), mark distance and type, border height, font, colors,
//! visible range, hide flag and scale mode. The save writes an
//! `UpdateAxisChangeSet` through `AxisCanvasService::update_axis`.

use gpui_kit::{
    Action as _, App, Entity, SharedString, Window,
    component::{
        WindowExt as _,
        button::Button,
        checkbox::Checkbox,
        dialog::{Cancel, Confirm, DialogButtonProps, DialogFooter},
        h_flex,
        input::{Input, InputState},
        label::Label,
        radio::{Radio, RadioGroup},
        v_flex,
    },
    prelude::*,
    px,
};
use grin_domain::{
    canvas::{
        AxisScaleProperties, AxisScalingType, AxisStyleProperties, ConcatenationAxis, Direction,
        FontInfo, MarksDistanceType, UpdateAxisChangeSet, services::AxisCanvasService,
    },
    models::Color,
};

use crate::state::CanvasState;

/// The modal form state; every text field is an input entity so the controls
/// keep their own editing state between frames.
pub struct ChangeAxisState {
    /// The axis being edited (value identity, JFX `axis`).
    pub axis: ConcatenationAxis,
    /// The name field.
    pub name: Entity<InputState>,
    /// The axis side radio group (offered within the axis pair).
    pub direction: Direction,
    /// The distance between marks field.
    pub distance: Entity<InputState>,
    /// The distance type radio group (JFX `MarksDistanceType`).
    pub marks_distance_type: MarksDistanceType,
    /// The border height field.
    pub border: Entity<InputState>,
    /// The marks font size field.
    pub font_size: Entity<InputState>,
    /// The marks font family field.
    pub font: Entity<InputState>,
    /// The marks color field (`#rrggbb`).
    pub font_color: Entity<InputState>,
    /// The minimal visible value field.
    pub min: Entity<InputState>,
    /// The maximal visible value field.
    pub max: Entity<InputState>,
    /// The axis background color field (`#rrggbb`).
    pub axis_color: Entity<InputState>,
    /// The hide checkbox (JFX `Hide Axis`; the original binds it straight to
    /// the inverted `IsVisible` flag).
    pub hide: bool,
    /// The scale mode radio group (JFX `AxisScalingType`).
    pub scaling_type: AxisScalingType,
}

impl ChangeAxisState {
    /// Builds the state with empty fields; [`load`] fills it from the axis.
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
            let state = cx.new(|cx| InputState::new(window, cx));
            let text = SharedString::from(value);
            state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
            state
        }
        Self {
            axis: ConcatenationAxis::new("", Direction::Left),
            name: field("", window, cx),
            direction: Direction::Left,
            distance: field("40", window, cx),
            marks_distance_type: MarksDistanceType::Pixel,
            border: field("0", window, cx),
            font_size: field("10", window, cx),
            font: field("Arial", window, cx),
            font_color: field("#000000", window, cx),
            min: field("0", window, cx),
            max: field("100", window, cx),
            axis_color: field("#000000", window, cx),
            hide: false,
            scaling_type: AxisScalingType::Linear,
        }
    }
}

/// Opens the modal; the returned entity is the form state (tests drive it).
pub fn open(
    canvas: Entity<CanvasState>,
    axis: &ConcatenationAxis,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeAxisState> {
    let form = cx.new(|cx| ChangeAxisState::new(window, cx));
    load(&form, axis, window, cx);
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Change Axis")
            .max_w(px(560.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| content.child(form_view(&form, cx))
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("change-axis-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("change-axis-save").label("Save").on_click(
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
                                    alert.title("Change Axis").description(message.clone())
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

/// Fills the form fields from the axis (JFX `AxisChangeFragmentViewModel.init`).
fn load(
    form: &Entity<ChangeAxisState>,
    axis: &ConcatenationAxis,
    window: &mut Window,
    cx: &mut App,
) {
    form.update(cx, |s, _| {
        s.axis = axis.clone();
        s.direction = axis.direction;
        s.marks_distance_type = axis.style_properties.marks_distance_type;
        s.hide = axis.style_properties.is_visible;
        s.scaling_type = axis.scale_properties.scaling_type;
    });
    let (name, distance, border, font_size, font, min, max) = (
        axis.name.clone(),
        axis.style_properties.marks_distance.to_string(),
        axis.style_properties.border_height.to_string(),
        axis.style_properties.marks_font.size.to_string(),
        axis.style_properties.marks_font.family.clone(),
        axis.scale_properties.min_value.to_string(),
        axis.scale_properties.max_value.to_string(),
    );
    set(form, |s| s.name.clone(), &name, window, cx);
    set(form, |s| s.distance.clone(), &distance, window, cx);
    set(form, |s| s.border.clone(), &border, window, cx);
    set(form, |s| s.font_size.clone(), &font_size, window, cx);
    set(form, |s| s.font.clone(), &font, window, cx);
    set(form, |s| s.min.clone(), &min, window, cx);
    set(form, |s| s.max.clone(), &max, window, cx);
    set(
        form,
        |s| s.font_color.clone(),
        &to_hex(axis.style_properties.marks_color),
        window,
        cx,
    );
    set(
        form,
        |s| s.axis_color.clone(),
        &to_hex(axis.style_properties.background_color),
        window,
        cx,
    );
}

/// Writes one text field (top-level update so the input keeps its context).
fn set(
    form: &Entity<ChangeAxisState>,
    pick: impl FnOnce(&ChangeAxisState) -> Entity<InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let field = pick(form.read(cx));
    let text = SharedString::from(value);
    field.update(cx, |i, ctx| i.set_value(text, window, ctx));
}

/// The form body: one labelled column (JFX the properties grid).
fn form_view(form: &Entity<ChangeAxisState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let name = form.read(cx).name.clone();
    let distance = form.read(cx).distance.clone();
    let border = form.read(cx).border.clone();
    let font_size = form.read(cx).font_size.clone();
    let font = form.read(cx).font.clone();
    let font_color = form.read(cx).font_color.clone();
    let min = form.read(cx).min.clone();
    let max = form.read(cx).max.clone();
    let axis_color = form.read(cx).axis_color.clone();
    v_flex()
        .gap_2()
        .child(field_row("Name", &name))
        .child(direction_group(form, cx))
        .child(field_row("Distance between marks", &distance))
        .child(distance_type_group(form, cx))
        .child(field_row("Border height", &border))
        .child(field_row("Font size", &font_size))
        .child(field_row("Font", &font))
        .child(field_row("Font color", &font_color))
        .child(field_row("Min", &min))
        .child(field_row("Max", &max))
        .child(field_row("Axis Color", &axis_color))
        .child(hide_checkbox(form, cx))
        .child(scaling_group(form, cx))
}

/// The direction radio group: only the axis pair is offered (JFX
/// `availableDirections`).
fn direction_group(form: &Entity<ChangeAxisState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let vertical = matches!(form.read(cx).direction, Direction::Left | Direction::Right);
    let selected = form.read(cx).direction;
    if vertical {
        RadioGroup::new("change-axis-direction")
            .selected_index(Some(match selected {
                Direction::Left => 0,
                _ => 1,
            }))
            .on_click({
                let form = form.clone();
                move |ix: &usize, _, cx: &mut App| {
                    let direction = if *ix == 0 {
                        Direction::Left
                    } else {
                        Direction::Right
                    };
                    form.update(cx, |s, _| s.direction = direction);
                }
            })
            .child(Radio::new("change-axis-direction-left").label("Left"))
            .child(Radio::new("change-axis-direction-right").label("Right"))
    } else {
        RadioGroup::new("change-axis-direction")
            .selected_index(Some(match selected {
                Direction::Top => 0,
                _ => 1,
            }))
            .on_click({
                let form = form.clone();
                move |ix: &usize, _, cx: &mut App| {
                    let direction = if *ix == 0 {
                        Direction::Top
                    } else {
                        Direction::Bottom
                    };
                    form.update(cx, |s, _| s.direction = direction);
                }
            })
            .child(Radio::new("change-axis-direction-top").label("Top"))
            .child(Radio::new("change-axis-direction-bottom").label("Bottom"))
    }
}

/// The distance type radio group (JFX `MarksDistanceType`).
fn distance_type_group(form: &Entity<ChangeAxisState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let selected = form.read(cx).marks_distance_type;
    RadioGroup::new("change-axis-distance-type")
        .selected_index(Some(match selected {
            MarksDistanceType::Pixel => 0,
            MarksDistanceType::Value => 1,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let kind = if *ix == 0 {
                    MarksDistanceType::Pixel
                } else {
                    MarksDistanceType::Value
                };
                form.update(cx, |s, _| s.marks_distance_type = kind);
            }
        })
        .child(Radio::new("change-axis-distance-pixel").label("Pixel"))
        .child(Radio::new("change-axis-distance-value").label("Value"))
}

/// The scale mode radio group (JFX `AxisScalingType`).
fn scaling_group(form: &Entity<ChangeAxisState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let selected = form.read(cx).scaling_type;
    RadioGroup::new("change-axis-scaling")
        .selected_index(Some(match selected {
            AxisScalingType::Linear => 0,
            AxisScalingType::Logarithmic => 1,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let kind = if *ix == 0 {
                    AxisScalingType::Linear
                } else {
                    AxisScalingType::Logarithmic
                };
                form.update(cx, |s, _| s.scaling_type = kind);
            }
        })
        .child(Radio::new("change-axis-scaling-linear").label("Linear"))
        .child(Radio::new("change-axis-scaling-log").label("Logarithmic"))
}

/// The hide checkbox (JFX `Hide Axis`).
fn hide_checkbox(form: &Entity<ChangeAxisState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let hide = form.read(cx).hide;
    let form = form.clone();
    h_flex()
        .gap_2()
        .child(Checkbox::new("change-axis-hide").checked(hide).on_change(
            move |checked: &bool, _, cx: &mut App| {
                let hide = *checked;
                form.update(cx, |s, _| s.hide = hide);
            },
        ))
        .child(Label::new(SharedString::from("Hide Axis")))
}

/// One labelled field.
fn field_row(label: &str, state: &Entity<InputState>) -> impl gpui_kit::IntoElement {
    h_flex()
        .gap_2()
        .child(Label::new(SharedString::from(label.to_string())).w(px(180.0)))
        .child(Input::new(state))
}

/// Parses a number field (empty or malformed is an error).
fn parse_number(text: &str, field: &str) -> Result<f64, SharedString> {
    text.trim()
        .parse()
        .map_err(|_| SharedString::from(format!("The {field} is not a number: {text}")))
}

/// Parses `#rrggbb` into a color.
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

/// The model color as `#rrggbb`.
fn to_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

/// Applies the form to the model (JFX `AxisChangeFragmentViewModel.commit`).
pub fn submit(
    form: &Entity<ChangeAxisState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let state = form.read(cx);
    let name = state.name.read(cx).value().to_string();
    if name.trim().is_empty() {
        return Err(SharedString::from("The axis name is empty"));
    }
    let distance = parse_number(&state.distance.read(cx).value(), "distance")?;
    let border = parse_number(&state.border.read(cx).value(), "border height")?;
    let font_size = parse_number(&state.font_size.read(cx).value(), "font size")?;
    let font_color = parse_color(&state.font_color.read(cx).value(), "font color")?;
    let min = parse_number(&state.min.read(cx).value(), "min")?;
    let max = parse_number(&state.max.read(cx).value(), "max")?;
    let axis_color = parse_color(&state.axis_color.read(cx).value(), "axis color")?;
    let font_family = state.font.read(cx).value().to_string();
    let (direction, marks_distance_type, hide, scaling_type, axis) = (
        state.direction,
        state.marks_distance_type,
        state.hide,
        state.scaling_type,
        state.axis.clone(),
    );
    let change_set = UpdateAxisChangeSet {
        name,
        direction,
        style_properties: AxisStyleProperties {
            background_color: axis_color,
            border_height: border,
            marks_distance_type,
            marks_distance: distance,
            marks_color: font_color,
            marks_font: FontInfo::new(font_family, font_size),
            // The original quirk: the flag is inverted and the checkbox
            // binds straight to it.
            is_visible: hide,
        },
        scale_properties: AxisScaleProperties {
            scaling_type,
            scaling_log_base: axis.scale_properties.scaling_log_base,
            min_value: min,
            max_value: max,
        },
    };
    canvas.update(cx, |s, _| {
        let mut service = AxisCanvasService::new(&mut s.model);
        service.update_axis(&axis, &change_set);
    });
    Ok(())
}
