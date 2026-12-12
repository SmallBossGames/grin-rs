//! The Change and Copy Space modals (JFX `ChangeCartesianFragment` and
//! `CopyCartesianFragment`).
//!
//! The change form carries the space name and the grid flag; the copy form
//! carries the new space name (the original view-model also holds the two
//! axis names but its view shows only the space name; the copy keeps the
//! origin axis names).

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
        v_flex,
    },
    prelude::*,
    px,
};
use grin_domain::canvas::{
    CartesianCopyDataModel, CartesianSpace, UpdateCartesianDataModel,
    services::CartesianCanvasService,
};

use crate::state::CanvasState;

/// The change form state.
pub struct ChangeSpaceState {
    /// The space being edited (value identity, JFX `space`).
    pub space: CartesianSpace,
    /// The name field.
    pub name: Entity<InputState>,
    /// The grid flag (JFX `Show Grid`).
    pub show_grid: bool,
}

impl ChangeSpaceState {
    /// Builds the change state from the space (JFX the view-model `init`).
    pub fn new_change(window: &mut Window, cx: &mut App) -> Self {
        Self {
            space: CartesianSpace::new(
                "",
                Vec::new(),
                Vec::new(),
                grin_domain::canvas::ConcatenationAxis::new(
                    "X",
                    grin_domain::canvas::Direction::Bottom,
                ),
                grin_domain::canvas::ConcatenationAxis::new(
                    "Y",
                    grin_domain::canvas::Direction::Left,
                ),
            ),
            name: field("", window, cx),
            show_grid: false,
        }
    }
}

/// The copy form state.
pub struct CopySpaceState {
    /// The space being copied (value identity, JFX `space`).
    pub space: CartesianSpace,
    /// The new space name field.
    pub name: Entity<InputState>,
}

impl CopySpaceState {
    /// Builds the copy state (JFX `CopyCartesianViewModel`).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            space: CartesianSpace::new(
                "",
                Vec::new(),
                Vec::new(),
                grin_domain::canvas::ConcatenationAxis::new(
                    "X",
                    grin_domain::canvas::Direction::Bottom,
                ),
                grin_domain::canvas::ConcatenationAxis::new(
                    "Y",
                    grin_domain::canvas::Direction::Left,
                ),
            ),
            name: field("", window, cx),
        }
    }
}

/// Creates an input entity with the given value.
fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    let state = cx.new(|cx| InputState::new(window, cx));
    let text = SharedString::from(value);
    state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
    state
}

/// Opens the change modal; the returned entity is the form state (tests
/// drive it).
pub fn open_change(
    canvas: Entity<CanvasState>,
    space: &CartesianSpace,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeSpaceState> {
    let form = cx.new(|cx| ChangeSpaceState::new_change(window, cx));
    form.update(cx, |s, _| {
        s.space = space.clone();
        s.show_grid = space.is_show_grid;
    });
    set(&form, |s| s.name.clone(), &space.name, window, cx);
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Change Space")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let name = form.read(cx).name.clone();
                    let show_grid = form.read(cx).show_grid;
                    let grid_form = form.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(Label::new(SharedString::from("Name")).w(px(120.0)))
                                    .child(Input::new(&name)),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        Checkbox::new("change-space-grid")
                                            .checked(show_grid)
                                            .on_change(move |checked: &bool, _, cx: &mut App| {
                                                let checked = *checked;
                                                grid_form.update(cx, |s, _| s.show_grid = checked);
                                            }),
                                    )
                                    .child(Label::new(SharedString::from("Show Grid"))),
                            ),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("change-space-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("change-space-save").label("Save").on_click(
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
                        move |_, window, cx| match submit_change(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title("Change Space").description(message.clone())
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

/// Opens the copy modal; the returned entity is the form state (tests drive
/// it).
pub fn open_copy(
    canvas: Entity<CanvasState>,
    space: &CartesianSpace,
    window: &mut Window,
    cx: &mut App,
) -> Entity<CopySpaceState> {
    let form = cx.new(|cx| CopySpaceState::new(window, cx));
    form.update(cx, |s, _| s.space = space.clone());
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Space parameters")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let name = form.read(cx).name.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(h_flex().gap_2().child(
                                Label::new(SharedString::from("New Space Name")).w(px(160.0)),
                            ))
                            .child(Input::new(&name)),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("copy-space-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("copy-space-copy").label("Copy").on_click(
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
                        move |_, window, cx| match submit_copy(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title("Space parameters").description(message.clone())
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

/// Writes one text field (top-level update so the input keeps its context).
fn set(
    form: &Entity<ChangeSpaceState>,
    pick: impl FnOnce(&ChangeSpaceState) -> Entity<InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let field = pick(form.read(cx));
    let text = SharedString::from(value);
    field.update(cx, |i, ctx| i.set_value(text, window, ctx));
}

/// Applies the change form to the model (JFX `ChangeCartesianSpaceViewModel.commit`).
pub fn submit_change(
    form: &Entity<ChangeSpaceState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (space, name, show_grid) = {
        let state = form.read(cx);
        (
            state.space.clone(),
            state.name.read(cx).value().to_string(),
            state.show_grid,
        )
    };
    if name.trim().is_empty() {
        return Err(SharedString::from("The space name is empty"));
    }
    canvas.update(cx, |s, _| {
        let mut service = CartesianCanvasService::new(&mut s.model);
        service.update_cartesian(&UpdateCartesianDataModel {
            space,
            name,
            is_show_grid: show_grid,
        });
    });
    Ok(())
}

/// Applies the copy form to the model (JFX `CopyCartesianViewModel.copy`).
pub fn submit_copy(
    form: &Entity<CopySpaceState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (space, name) = {
        let state = form.read(cx);
        (state.space.clone(), state.name.read(cx).value().to_string())
    };
    if name.trim().is_empty() {
        return Err(SharedString::from("The new space name is empty"));
    }
    let (x_axis_name, y_axis_name) = (space.x_axis.name.clone(), space.y_axis.name.clone());
    canvas.update(cx, |s, _| {
        let mut service = CartesianCanvasService::new(&mut s.model);
        service.copy_cartesian(&CartesianCopyDataModel {
            origin: space,
            name,
            x_axis_name,
            y_axis_name,
        });
    });
    Ok(())
}
