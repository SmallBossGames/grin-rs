//! The Localize action and its picker modal (JFX `TransformToolBar` localize
//! button and `LocalizeFunctionFragment`).
//!
//! `localizeFunction` fits the space's axes to the drawn pixels of the
//! function; the JFX original maps the Y pixels with the **x axis** scale
//! properties, a quirk the Avalonia port preserves and this port keeps.

use gpui_kit::{
    Action as _, App, Entity, SharedString, Window,
    component::{
        WindowExt as _,
        button::Button,
        dialog::{Cancel, Confirm, DialogButtonProps, DialogFooter},
        label::Label,
        radio::{Radio, RadioGroup},
        v_flex,
    },
    prelude::*,
    px,
};

use crate::{canvas::interactions::transformer_for, state::CanvasState};

/// One row of the picker list (JFX the function list cell).
#[derive(Clone)]
pub struct LocalizeEntry {
    /// The `(space, function)` key of the row.
    pub key: (usize, usize),
    /// The row label (the function name).
    pub name: String,
}

/// The picker form state (JFX `LocalizeFunctionFragment`).
pub struct LocalizeState {
    /// Every function in model order (JFX the list).
    pub entries: Vec<LocalizeEntry>,
    /// The chosen row, if any (JFX the list selection).
    pub selected: Option<usize>,
}

/// Localizes the space of the given function to its drawn bounds (JFX
/// `FunctionOperationsService.localizeFunction`).
pub fn localize_function(canvas: &Entity<CanvasState>, key: (usize, usize), cx: &mut App) {
    canvas.update(cx, |s, _| {
        let Some((pixels, space_ix)) = s
            .model
            .cartesian_spaces
            .get(key.0)
            .and_then(|space| space.functions.get(key.1))
            .and_then(|function| function.pixels_to_draw.clone())
            .map(|pixels| (pixels, key.0))
        else {
            return;
        };
        let transformer = transformer_for(s);
        let x_units: Vec<f64> = {
            let space = &s.model.cartesian_spaces[space_ix];
            pixels
                .0
                .iter()
                .map(|pixel| {
                    transformer.transform_pixel_to_units(
                        *pixel,
                        &space.x_axis.scale_properties,
                        space.x_axis.direction,
                    )
                })
                .collect()
        };
        if x_units.is_empty() || pixels.1.is_empty() {
            return;
        }
        let min_x = x_units.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_x = x_units.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        // The x scale lands first; the JFX original then reads the **updated**
        // x scale for the Y pixels (the quirk the Avalonia port preserves).
        {
            let space = &mut s.model.cartesian_spaces[space_ix];
            space.x_axis.scale_properties.min_value = min_x;
            space.x_axis.scale_properties.max_value = max_x;
        }
        let y_units: Vec<f64> = {
            let space = &s.model.cartesian_spaces[space_ix];
            pixels
                .1
                .iter()
                .map(|pixel| {
                    transformer.transform_pixel_to_units(
                        *pixel,
                        &space.x_axis.scale_properties,
                        space.x_axis.direction,
                    )
                })
                .collect()
        };
        let min_y = y_units.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_y = y_units.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let space = &mut s.model.cartesian_spaces[space_ix];
        space.y_axis.scale_properties.min_value = min_y;
        space.y_axis.scale_properties.max_value = max_y;
    });
}

/// Opens the picker modal (JFX the localize button without a selection); the
/// returned entity is the form state (tests drive it).
pub fn open_picker(
    canvas: Entity<CanvasState>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<LocalizeState> {
    let entries: Vec<LocalizeEntry> = canvas
        .read(cx)
        .model
        .cartesian_spaces
        .iter()
        .enumerate()
        .flat_map(|(space_ix, space)| {
            space
                .functions
                .iter()
                .enumerate()
                .map(move |(ix, function)| LocalizeEntry {
                    key: (space_ix, ix),
                    name: function.name.clone(),
                })
        })
        .collect();
    let form = cx.new(|_cx| LocalizeState {
        entries,
        selected: None,
    });
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Локализация функции")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let selected = form.read(cx).selected;
                    let rows: Vec<(usize, SharedString)> = form
                        .read(cx)
                        .entries
                        .iter()
                        .map(|entry| entry.name.clone().into())
                        .enumerate()
                        .collect();
                    let form_for_change = form.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(Label::new(SharedString::from(
                                "Выберите функцию для локализации",
                            )))
                            .child(
                                RadioGroup::vertical("localize-function")
                                    .selected_index(selected)
                                    .on_change(move |ix: &usize, _, cx: &mut App| {
                                        let ix = *ix;
                                        form_for_change.update(cx, |s, _| s.selected = Some(ix));
                                    })
                                    .children(rows.into_iter().map(|(ix, name)| {
                                        Radio::new(("localize-row", ix)).label(name)
                                    })),
                            ),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("localize-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("localize-ok").label("Ок").on_click(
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
                        move |_, window, cx| match submit_picker(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert
                                        .title("Локализация функции")
                                        .description(message.clone())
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

/// Applies the picker selection (JFX `LocalizeFunctionFragment` Ok): without
/// a selection the original errors out.
pub fn submit_picker(
    form: &Entity<LocalizeState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let key = {
        let state = form.read(cx);
        match state.selected {
            Some(ix) => state.entries[ix].key,
            None => return Err(SharedString::from("Необходимо выбрать функцию")),
        }
    };
    localize_function(canvas, key, cx);
    Ok(())
}
