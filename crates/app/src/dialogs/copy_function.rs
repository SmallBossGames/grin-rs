//! The Copy Function modal (JFX `CopyFunctionFragment`): one "New Function
//! Name" field and the Copy button.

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
use grin_domain::{canvas::ConcatenationFunction, canvas::services::FunctionCanvasService};

use crate::state::CanvasState;

/// The modal form state; the name field is an input entity so the control
/// keeps its editing state between frames.
pub struct CopyFunctionState {
    /// The function being copied (value identity, JFX `function`).
    pub function: ConcatenationFunction,
    /// The new function name field.
    pub name: Entity<InputState>,
}

impl CopyFunctionState {
    /// Builds the state with an empty name (JFX `CopyFunctionViewModel`).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            function: ConcatenationFunction::new(
                "",
                Vec::new(),
                Vec::new(),
                grin_domain::models::Color::BLACK,
                1.0,
                grin_domain::models::LineType::Polynom,
                false,
            ),
            name: cx.new(|cx| InputState::new(window, cx)),
        }
    }
}

/// Opens the modal; the returned entity is the form state (tests drive it).
pub fn open(
    canvas: Entity<CanvasState>,
    function: &ConcatenationFunction,
    window: &mut Window,
    cx: &mut App,
) -> Entity<CopyFunctionState> {
    let form = cx.new(|cx| CopyFunctionState::new(window, cx));
    form.update(cx, |s, _| s.function = function.clone());
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Function parameters")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let name = form.read(cx).name.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(h_flex().gap_2().child(
                                Label::new(SharedString::from("New Function Name")).w(px(160.0)),
                            ))
                            .child(Input::new(&name)),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("copy-function-cancel")
                            .label("Cancel")
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(Cancel.boxed_clone(), cx);
                            }),
                    )
                    .child(Button::new("copy-function-copy").label("Copy").on_click(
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
                                    alert
                                        .title("Function parameters")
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

/// Applies the form to the model (JFX `CopyFunctionViewModel.commit`).
pub fn submit(
    form: &Entity<CopyFunctionState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (function, name) = {
        let state = form.read(cx);
        (
            state.function.clone(),
            state.name.read(cx).value().to_string(),
        )
    };
    canvas.update(cx, |s, _| {
        let mut service = FunctionCanvasService::new(&mut s.model);
        service.copy_function(&function, Some(&name));
    });
    Ok(())
}
