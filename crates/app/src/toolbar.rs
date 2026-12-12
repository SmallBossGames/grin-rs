//! The canvas toolbar (JFX `CanvasToolBar`: a tab pane over the chart, modes,
//! math and transform tool bars).

use gpui_kit::{
    App, Entity, IntoElement, Window,
    assets::IconName,
    component::{
        Icon,
        button::{Button, ButtonVariants as _},
        h_flex,
        tab::{Tab, TabBar},
        v_flex,
    },
    div,
    prelude::*,
};
use grin_domain::canvas::EditMode;

use crate::{GrinView, state::CanvasState};

/// The toolbar tabs (JFX `CanvasToolBar`), in order.
const TABS: [&str; 4] = ["Chart", "Modes", "Math", "Transform"];

/// Builds the toolbar: the tab strip plus the selected tab's buttons.
pub fn toolbar_view(
    state: Entity<CanvasState>,
    selected_tab: usize,
    view: Entity<GrinView>,
) -> impl IntoElement {
    let content = match selected_tab {
        1 => modes_content(state),
        2 => math_content(state),
        3 => transform_content(state),
        _ => chart_content(state),
    };
    v_flex()
        .w_full()
        .child(
            TabBar::new("toolbar-tabs")
                .selected_index(selected_tab)
                .on_click({
                    let view = view.clone();
                    move |ix: &usize, _: &mut gpui_kit::Window, cx: &mut App| {
                        view.update(cx, |v, _| v.toolbar_tab = *ix);
                    }
                })
                .children(TABS.iter().map(|tab| Tab::new().label(*tab))),
        )
        .child(div().px_2().py_1().child(content))
}

/// The chart tab (JFX `ChartToolBar`): Normalize plus the Add Function entry.
fn chart_content(state: Entity<CanvasState>) -> gpui_kit::AnyElement {
    let add_state = state.clone();
    div()
        .flex_row()
        .gap_2()
        .child(Button::new("normalize").label("Normalize").on_click(
            move |_, _: &mut gpui_kit::Window, cx: &mut App| {
                state.update(cx, |s, ctx| {
                    s.model.normalize_spaces();
                    ctx.notify();
                });
            },
        ))
        .child(Button::new("add-function").label("Add function").on_click(
            move |_, window, cx: &mut App| {
                crate::dialogs::add_function::open(add_state.clone(), window, cx);
            },
        ))
        .into_any_element()
}

/// The math tab (JFX `MathToolBar`): intersections modal, direct derivative,
/// wavelet and integral modals.
fn math_content(state: Entity<CanvasState>) -> gpui_kit::AnyElement {
    let intersections_state = state.clone();
    let derivative_state = state.clone();
    let wavelet_state = state.clone();
    let integral_state = state.clone();
    h_flex()
        .gap_2()
        .child(
            Button::new("math-intersections")
                .label("Find intersections")
                .on_click(move |_, window, cx: &mut App| {
                    crate::dialogs::math::open_intersections(
                        intersections_state.clone(),
                        window,
                        cx,
                    );
                }),
        )
        .child(
            Button::new("math-derivative")
                .label("Apply derivative")
                .on_click(move |_, _: &mut gpui_kit::Window, cx: &mut App| {
                    let keys: Vec<_> = derivative_state.read(cx).selected_functions.clone();
                    for key in keys {
                        crate::dialogs::math::apply_derivative(&derivative_state, key, cx);
                    }
                }),
        )
        .child(Button::new("math-wavelet").label("Apply wavelet").on_click(
            move |_, window, cx: &mut App| {
                // The original acts on the first selected function and does
                // nothing without a selection.
                let Some(&(space_ix, function_ix)) =
                    wavelet_state.read(cx).selected_functions.first()
                else {
                    return;
                };
                crate::dialogs::math::open_wavelet(
                    wavelet_state.clone(),
                    (space_ix, function_ix),
                    window,
                    cx,
                );
            },
        ))
        .child(
            Button::new("math-integral")
                .label("Find integral")
                .on_click(move |_, window, cx: &mut App| {
                    let Some(&(space_ix, function_ix)) =
                        integral_state.read(cx).selected_functions.first()
                    else {
                        return;
                    };
                    crate::dialogs::math::open_integral(
                        integral_state.clone(),
                        (space_ix, function_ix),
                        window,
                        cx,
                    );
                }),
        )
        .into_any_element()
}

/// The transform tab (JFX `TransformToolBar`): Edit, Mirror X, Mirror Y and
/// Localize.
fn transform_content(state: Entity<CanvasState>) -> gpui_kit::AnyElement {
    let edit_state = state.clone();
    let mirror_x_state = state.clone();
    let mirror_y_state = state.clone();
    let localize_state = state.clone();
    h_flex()
        .gap_2()
        .child(Button::new("transform-edit").label("Edit").on_click(
            move |_, window, cx: &mut App| {
                open_edit(&edit_state, window, cx);
            },
        ))
        .child(
            Button::new("transform-mirror-x")
                .label("Mirror X")
                .on_click(move |_, _: &mut gpui_kit::Window, cx: &mut App| {
                    for key in mirror_x_state.read(cx).selected_functions.clone() {
                        toggle_mirror(&mirror_x_state, key, true, false, cx);
                    }
                }),
        )
        .child(
            Button::new("transform-mirror-y")
                .label("Mirror Y")
                .on_click(move |_, _: &mut gpui_kit::Window, cx: &mut App| {
                    for key in mirror_y_state.read(cx).selected_functions.clone() {
                        toggle_mirror(&mirror_y_state, key, false, true, cx);
                    }
                }),
        )
        .child(
            Button::new("transform-localize")
                .label("Localize")
                .on_click(move |_, window, cx: &mut App| {
                    // With a selection the action localizes directly; without one
                    // the original opens the picker modal.
                    match localize_state.read(cx).selected_functions.first().copied() {
                        Some(key) => {
                            crate::dialogs::localize::localize_function(&localize_state, key, cx)
                        }
                        None => {
                            crate::dialogs::localize::open_picker(
                                localize_state.clone(),
                                window,
                                cx,
                            );
                        }
                    }
                }),
        )
        .into_any_element()
}

/// The Edit button (JFX `TransformToolBar` edit): the first selected
/// function opens Change Function, otherwise the first selected description
/// opens Change Description.
fn open_edit(state: &Entity<CanvasState>, window: &mut Window, cx: &mut App) {
    if let Some(key) = state.read(cx).selected_functions.first().copied() {
        let function = state.read(cx).model.cartesian_spaces[key.0].functions[key.1].clone();
        crate::dialogs::change_function::open(state.clone(), &function, window, cx);
        return;
    }
    if let Some(key) = state.read(cx).selected_descriptions.first().copied() {
        let (space_ix, description_ix) = key;
        let space = state.read(cx).model.cartesian_spaces[space_ix].clone();
        let description = space.descriptions[description_ix].clone();
        crate::dialogs::change_description::open_update(
            state.clone(),
            &space,
            &description,
            window,
            cx,
        );
    }
}

/// Toggles one mirror flag of the last mirror transformer, creating the
/// transformer when absent (JFX `MirrorFunctionController.toggleMirrorFunction`).
fn toggle_mirror(
    state: &Entity<CanvasState>,
    key: (usize, usize),
    by_x: bool,
    by_y: bool,
    cx: &mut App,
) {
    state.update(cx, |s, _| {
        let Some(function) = s
            .model
            .cartesian_spaces
            .get(key.0)
            .and_then(|space| space.functions.get(key.1))
            .cloned()
        else {
            return;
        };
        let mut service = grin_domain::canvas::services::FunctionCanvasService::new(&mut s.model);
        let _ = service
            .add_or_update_last_transformer::<grin_domain::transforms::MirrorTransformer>(
                &function,
                |transformer| grin_domain::transforms::MirrorTransformer {
                    mirror_x: if by_x {
                        !transformer.mirror_x
                    } else {
                        transformer.mirror_x
                    },
                    mirror_y: if by_y {
                        !transformer.mirror_y
                    } else {
                        transformer.mirror_y
                    },
                },
            );
    });
}

/// The modes tab (JFX `ModesToolBar`): the five edit-mode buttons. The
/// original shows no active-mode indicator, and neither does the port.
fn modes_content(state: Entity<CanvasState>) -> gpui_kit::AnyElement {
    let modes = [
        ("mode-view", IconName::Eye, "View", EditMode::View),
        (
            "mode-select",
            IconName::MousePointer2,
            "Select",
            EditMode::Selection,
        ),
        ("mode-move", IconName::Move, "Move", EditMode::Move),
        ("mode-scale", IconName::Maximize, "Scale", EditMode::Scale),
        ("mode-edit", IconName::Pencil, "Edit", EditMode::Edit),
    ];
    h_flex()
        .gap_1()
        .children(modes.into_iter().map(|(id, icon, tooltip, mode)| {
            let state = state.clone();
            Button::new(id)
                .icon(Icon::new(icon))
                .tooltip(tooltip)
                .ghost()
                .on_click(move |_, _: &mut gpui_kit::Window, cx: &mut App| {
                    state.update(cx, |s, _| s.edit_mode = mode);
                })
        }))
        .into_any_element()
}
