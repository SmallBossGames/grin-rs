//! The Change Description modal (JFX `ChangeDescriptionView`).
//!
//! One labelled form like the original: text, font size, font color and font
//! family. The create flow carries the pointer position from the canvas (the
//! JFX context menu "Add Description"); the update flow keeps the stored
//! pointer and text offsets.

use gpui_kit::{
    Action as _, App, Entity, SharedString, Window,
    component::{
        WindowExt as _,
        button::Button,
        dialog::{Cancel, Confirm, DialogButtonProps, DialogFooter},
        h_flex,
        input::{Input, InputState},
        label::Label,
        v_flex,
    },
    prelude::*,
    px,
};
use grin_domain::{
    canvas::{
        CartesianSpace, ConcatenationAxis, Description, DescriptionDto, Direction,
        services::DescriptionCanvasService,
    },
    models::Color,
};

use crate::state::CanvasState;

/// The modal form state; every text field is an input entity so the controls
/// keep their own editing state between frames.
pub struct ChangeDescriptionState {
    /// The description being edited (`None` on the create flow).
    pub description: Option<Description>,
    /// The space the description belongs to (value identity).
    pub space: CartesianSpace,
    /// The pointer x position in units (create flow; kept on update).
    pub pointer_x: f64,
    /// The pointer y position in units (create flow; kept on update).
    pub pointer_y: f64,
    /// The text field.
    pub text: Entity<InputState>,
    /// The font size field.
    pub text_size: Entity<InputState>,
    /// The font color field (`#rrggbb`).
    pub color: Entity<InputState>,
    /// The font family field.
    pub font: Entity<InputState>,
}

impl ChangeDescriptionState {
    /// Builds the state with the original create defaults (JFX
    /// `DescriptionModalForCreate`: offsets 30/30, black, 12, Arial).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
            let state = cx.new(|cx| InputState::new(window, cx));
            let text = SharedString::from(value);
            state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
            state
        }
        Self {
            description: None,
            space: CartesianSpace::new(
                "",
                Vec::new(),
                Vec::new(),
                ConcatenationAxis::new("X", Direction::Bottom),
                ConcatenationAxis::new("Y", Direction::Left),
            ),
            pointer_x: 0.0,
            pointer_y: 0.0,
            text: field("", window, cx),
            text_size: field("12", window, cx),
            color: field("#000000", window, cx),
            font: field("Arial", window, cx),
        }
    }
}

/// Opens the create modal at the given pointer position (JFX
/// `openDescriptionModal`).
pub fn open_create(
    canvas: Entity<CanvasState>,
    space: &CartesianSpace,
    x: f64,
    y: f64,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeDescriptionState> {
    let form = cx.new(|cx| ChangeDescriptionState::new(window, cx));
    form.update(cx, |s, _| {
        s.space = space.clone();
        s.pointer_x = x;
        s.pointer_y = y;
    });
    open_dialog(form, canvas, "Add Description", window, cx)
}

/// Opens the update modal for a stored description (JFX
/// `DescriptionModalForUpdate`).
pub fn open_update(
    canvas: Entity<CanvasState>,
    space: &CartesianSpace,
    description: &Description,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeDescriptionState> {
    let form = cx.new(|cx| ChangeDescriptionState::new(window, cx));
    form.update(cx, |s, _| {
        s.description = Some(description.clone());
        s.space = space.clone();
        s.pointer_x = description.pointer_x;
        s.pointer_y = description.pointer_y;
    });
    let (text, text_size, font, color) = (
        description.text.clone(),
        description.font.size.to_string(),
        description.font.family.clone(),
        to_hex(description.color),
    );
    set(&form, |s| s.text.clone(), &text, window, cx);
    set(&form, |s| s.text_size.clone(), &text_size, window, cx);
    set(&form, |s| s.font.clone(), &font, window, cx);
    set(&form, |s| s.color.clone(), &color, window, cx);
    open_dialog(form, canvas, "Change Description", window, cx)
}

/// Writes one text field (top-level update so the input keeps its context).
fn set(
    form: &Entity<ChangeDescriptionState>,
    pick: impl FnOnce(&ChangeDescriptionState) -> Entity<InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let field = pick(form.read(cx));
    let text = SharedString::from(value);
    field.update(cx, |i, ctx| i.set_value(text, window, ctx));
}

/// The shared dialog wiring.
fn open_dialog(
    form: Entity<ChangeDescriptionState>,
    canvas: Entity<CanvasState>,
    title: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeDescriptionState> {
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title(title)
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| content.child(form_view(&form, cx))
            })
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("change-description-cancel")
                            .label("Cancel")
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(Cancel.boxed_clone(), cx);
                            }),
                    )
                    .child(
                        Button::new("change-description-save")
                            .label("Save")
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(
                                    Confirm { secondary: false }.boxed_clone(),
                                    cx,
                                );
                            }),
                    ),
            )
            .button_props(
                DialogButtonProps::default()
                    .on_ok({
                        let ok_form = dialog_form.clone();
                        let ok_canvas = canvas.clone();
                        move |_, window, cx| match submit(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title(title).description(message.clone())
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

/// The form body: one labelled column (JFX the properties grid).
fn form_view(form: &Entity<ChangeDescriptionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let text = form.read(cx).text.clone();
    let text_size = form.read(cx).text_size.clone();
    let color = form.read(cx).color.clone();
    let font = form.read(cx).font.clone();
    v_flex()
        .gap_2()
        .child(field_row("Text", &text))
        .child(field_row("Font Size", &text_size))
        .child(field_row("Font Color", &color))
        .child(field_row("Font Family", &font))
}

/// One labelled field.
fn field_row(label: &str, state: &Entity<InputState>) -> impl gpui_kit::IntoElement {
    h_flex()
        .gap_2()
        .child(Label::new(SharedString::from(label.to_string())).w(px(120.0)))
        .child(Input::new(state))
}

/// Parses `#rrggbb` into a color.
fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim().trim_start_matches('#');
    if text.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&text[0..2], 16).ok()?;
    let g = u8::from_str_radix(&text[2..4], 16).ok()?;
    let b = u8::from_str_radix(&text[4..6], 16).ok()?;
    Some(Color::from_rgb(r, g, b))
}

/// The model color as `#rrggbb`.
fn to_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

/// Applies the form to the model (JFX `ChangeDescriptionViewModel.commit`).
pub fn submit(
    form: &Entity<ChangeDescriptionState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let state = form.read(cx);
    let text = state.text.read(cx).value().to_string();
    if text.trim().is_empty() {
        return Err(SharedString::from("The description text is empty"));
    }
    let text_size = state
        .text_size
        .read(cx)
        .value()
        .trim()
        .parse::<f64>()
        .map_err(|_| SharedString::from("The font size is not a number"))?;
    let Some(color) = parse_color(state.color.read(cx).value().as_ref()) else {
        return Err(SharedString::from("The font color is not a #rrggbb value"));
    };
    let font = state.font.read(cx).value().to_string();
    let (description, space, pointer_x, pointer_y) = (
        state.description.clone(),
        state.space.clone(),
        state.pointer_x,
        state.pointer_y,
    );
    let dto = DescriptionDto {
        text_offset_x: description.as_ref().map_or(30.0, |d| d.text_offset_x),
        text_offset_y: description.as_ref().map_or(30.0, |d| d.text_offset_y),
        pointer_x,
        pointer_y,
        text,
        text_size,
        color,
        font,
    };
    canvas.update(cx, |s, _| {
        let mut service = DescriptionCanvasService::new(&mut s.model);
        match &description {
            Some(description) => service.update(description, &space, &dto),
            None => service.add(&space, &dto),
        }
    });
    Ok(())
}
