//! The math tool bar modals (JFX `IntersectionFunctionView`,
//! `FunctionWaveletView`, `FunctionIntegrationView`) plus the direct
//! derivative action (JFX `DerivativeFunctionController.applyDerivative`).
//!
//! The JFX pickers are combo boxes; the port renders the same option sets as
//! radio groups, which keeps the decision space identical with less state.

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
    analysis::find_intersections,
    canvas::{
        CartesianSpace, ConcatenationFunction, DescriptionDto,
        services::{DescriptionCanvasService, FunctionCanvasService},
    },
    models::Color,
    transforms::{
        DerivativeAxis, DerivativeTransformer, DerivativeType, IntegrationAxis, IntegrationMethod,
        IntegratorTransformer, Transformer, WaveletDirection, WaveletTransformFun,
        WaveletTransformer,
    },
};

use crate::{canvas::interactions::transformer_for, state::CanvasState};

/// Applies the derivative to one function (JFX
/// `DerivativeFunctionController.applyDerivative`): a last derivative
/// transformer gains a degree, otherwise a fresh first-degree left derivative
/// on y-by-x is appended.
pub fn apply_derivative(canvas: &Entity<CanvasState>, key: (usize, usize), cx: &mut App) {
    canvas.update(cx, |s, _| {
        let Some(function) = live_function(s, key) else {
            return;
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        let last_is_derivative = function
            .transformers()
            .last()
            .is_some_and(|last| matches!(last, Transformer::Derivative(_)));
        if last_is_derivative {
            let _ = service.add_or_update_last_transformer::<DerivativeTransformer>(
                &function,
                |transformer| DerivativeTransformer {
                    degree: transformer.degree + 1,
                    derivative_type: transformer.derivative_type,
                    axis: transformer.axis,
                },
            );
        } else {
            let _ = service.add_last_transformer(
                &function,
                Transformer::Derivative(DerivativeTransformer {
                    degree: 1,
                    derivative_type: DerivativeType::Left,
                    axis: DerivativeAxis::YByX,
                }),
            );
        }
    });
}

/// The live function behind a `(space, function)` key (the model stores
/// values; the JFX original holds references).
fn live_function(state: &CanvasState, key: (usize, usize)) -> Option<ConcatenationFunction> {
    state
        .model
        .cartesian_spaces
        .get(key.0)
        .and_then(|space| space.functions.get(key.1))
        .cloned()
}

/// The wavelet form state (JFX `FunctionWaveletViewModel`).
pub struct WaveletState {
    /// The `(space, function)` key the transform lands on (JFX the modal
    /// parameter).
    pub key: (usize, usize),
    /// The chosen wavelet function.
    pub fun: WaveletTransformFun,
    /// The chosen direction.
    pub direction: WaveletDirection,
}

/// The integral form state (JFX `FunctionIntegrationViewModel`).
pub struct IntegralState {
    /// The `(space, function)` key the integral lands on.
    pub key: (usize, usize),
    /// The initial value field.
    pub initial: Entity<InputState>,
    /// The chosen method.
    pub method: IntegrationMethod,
    /// The chosen axis.
    pub axis: IntegrationAxis,
}

/// The intersection form state (JFX `IntersectionFunctionViewModel`).
pub struct IntersectionState {
    /// Every function with its key and space, in model order (JFX the list).
    pub entries: Vec<IntersectionEntry>,
    /// Per entry checked flag (JFX the list multi-selection).
    pub checked: Vec<bool>,
    /// The merge distance field.
    pub merge_distance: Entity<InputState>,
}

/// One row of the intersection list (JFX the list cell).
#[derive(Clone)]
pub struct IntersectionEntry {
    /// The `(space, function)` key of the row.
    pub key: (usize, usize),
    /// The space the row belongs to (JFX the cell space).
    pub space: CartesianSpace,
    /// The row label (the function name).
    pub name: String,
}

/// Opens the wavelet modal for the given function (JFX the math tool bar
/// wavelet button).
pub fn open_wavelet(
    canvas: Entity<CanvasState>,
    key: (usize, usize),
    window: &mut Window,
    cx: &mut App,
) -> Entity<WaveletState> {
    let form = cx.new(|_cx| WaveletState {
        key,
        fun: WaveletTransformFun::Haar1,
        direction: WaveletDirection::X,
    });
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Wavelet Function")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let (fun, direction) = {
                        let state = form.read(cx);
                        (state.fun, state.direction)
                    };
                    let fun_form = form.clone();
                    let direction_form = form.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(Label::new(SharedString::from("Wavelet Function")))
                            .child(
                                RadioGroup::horizontal("wavelet-fun")
                                    .selected_index(Some(fun_index(fun)))
                                    .on_change(move |ix: &usize, _, cx: &mut App| {
                                        let ix = *ix;
                                        fun_form.update(cx, |s, _| {
                                            s.fun = wavelet_funs()[ix];
                                        });
                                    })
                                    .children(wavelet_funs().iter().enumerate().map(|(ix, _)| {
                                        Radio::new(("wavelet-fun", ix))
                                            .label(wavelet_fun_labels()[ix])
                                    })),
                            )
                            .child(Label::new(SharedString::from("Wavelet Direction")))
                            .child(
                                RadioGroup::horizontal("wavelet-direction")
                                    .selected_index(Some(direction_index(direction)))
                                    .on_change(move |ix: &usize, _, cx: &mut App| {
                                        let ix = *ix;
                                        direction_form.update(cx, |s, _| {
                                            s.direction = wavelet_directions()[ix];
                                        });
                                    })
                                    .children(wavelet_directions().iter().enumerate().map(
                                        |(ix, _)| {
                                            Radio::new(("wavelet-direction", ix))
                                                .label(wavelet_direction_labels()[ix])
                                        },
                                    )),
                            ),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("wavelet-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(
                        Button::new("wavelet-ok")
                            .label("Ok")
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
                        move |_, window, cx| match submit_wavelet(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title("Wavelet Function").description(message.clone())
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

/// Opens the integral modal for the given function (JFX the math tool bar
/// integral button).
pub fn open_integral(
    canvas: Entity<CanvasState>,
    key: (usize, usize),
    window: &mut Window,
    cx: &mut App,
) -> Entity<IntegralState> {
    let form = cx.new(|cx| {
        let initial = cx.new(|cx| InputState::new(window, cx));
        IntegralState {
            key,
            initial,
            method: IntegrationMethod::Trapeze,
            axis: IntegrationAxis::XByY,
        }
    });
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Find Integral")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let initial = form.read(cx).initial.clone();
                    let (method, axis) = {
                        let state = form.read(cx);
                        (state.method, state.axis)
                    };
                    let method_form = form.clone();
                    let axis_form = form.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(Label::new(SharedString::from("Initial")).w(px(120.0)))
                                    .child(Input::new(&initial)),
                            )
                            .child(Label::new(SharedString::from("Method")))
                            .child(
                                RadioGroup::horizontal("integral-method")
                                    .selected_index(Some(
                                        integration_methods()
                                            .iter()
                                            .position(|m| *m == method)
                                            .unwrap_or(0),
                                    ))
                                    .on_change(move |ix: &usize, _, cx: &mut App| {
                                        let ix = *ix;
                                        method_form.update(cx, |s, _| {
                                            s.method = integration_methods()[ix];
                                        });
                                    })
                                    .children(integration_methods().iter().enumerate().map(
                                        |(ix, _)| {
                                            Radio::new(("integral-method", ix))
                                                .label(integration_method_labels()[ix])
                                        },
                                    )),
                            )
                            .child(Label::new(SharedString::from("Axis")))
                            .child(
                                RadioGroup::horizontal("integral-axis")
                                    .selected_index(Some(
                                        integration_axes()
                                            .iter()
                                            .position(|a| *a == axis)
                                            .unwrap_or(0),
                                    ))
                                    .on_change(move |ix: &usize, _, cx: &mut App| {
                                        let ix = *ix;
                                        axis_form.update(cx, |s, _| {
                                            s.axis = integration_axes()[ix];
                                        });
                                    })
                                    .children(integration_axes().iter().enumerate().map(
                                        |(ix, _)| {
                                            Radio::new(("integral-axis", ix))
                                                .label(integration_axis_labels()[ix])
                                        },
                                    )),
                            ),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(Button::new("integral-cancel").label("Cancel").on_click(
                        move |_, window, cx| {
                            window.dispatch_action(Cancel.boxed_clone(), cx);
                        },
                    ))
                    .child(Button::new("integral-find").label("Find").on_click(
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
                        move |_, window, cx| match submit_integral(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert.title("Find Integral").description(message.clone())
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

/// Opens the intersection modal (JFX the math tool bar intersections button).
pub fn open_intersections(
    canvas: Entity<CanvasState>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<IntersectionState> {
    let entries: Vec<IntersectionEntry> = canvas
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
                .map(move |(ix, function)| IntersectionEntry {
                    key: (space_ix, ix),
                    space: space.clone(),
                    name: function.name.clone(),
                })
        })
        .collect();
    let checked = vec![false; entries.len()];
    let form = cx.new(|cx| {
        let merge_distance = cx.new(|cx| InputState::new(window, cx));
        merge_distance.update(cx, |i, ctx| {
            i.set_value(SharedString::from("0.0"), window, ctx)
        });
        IntersectionState {
            entries,
            checked,
            merge_distance,
        }
    });
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Search Intersections")
            .max_w(px(420.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| {
                    let merge_distance = form.read(cx).merge_distance.clone();
                    let rows: Vec<(usize, SharedString, bool)> = form
                        .read(cx)
                        .entries
                        .iter()
                        .map(|entry| entry.name.clone().into())
                        .zip(form.read(cx).checked.iter().copied())
                        .enumerate()
                        .map(|(ix, (name, checked))| (ix, name, checked))
                        .collect();
                    let rows_form = form.clone();
                    content.child(
                        v_flex()
                            .gap_2()
                            .children(rows.into_iter().map(|(ix, name, checked)| {
                                let rows_form = rows_form.clone();
                                Checkbox::new(("intersection-row", ix))
                                    .checked(checked)
                                    .label(name)
                                    .on_change(move |checked: &bool, _, cx: &mut App| {
                                        let checked = *checked;
                                        rows_form.update(cx, |s, _| s.checked[ix] = checked);
                                    })
                            }))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        Label::new(SharedString::from("Merge Distance"))
                                            .w(px(120.0)),
                                    )
                                    .child(Input::new(&merge_distance)),
                            ),
                    )
                }
            })
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("intersections-cancel")
                            .label("Cancel")
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(Cancel.boxed_clone(), cx);
                            }),
                    )
                    .child(Button::new("intersections-ok").label("Ok").on_click(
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
                        move |_, window, cx| match submit_intersections(&ok_form, &ok_canvas, cx) {
                            Err(message) => {
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    alert
                                        .title("Search Intersections")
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

/// Applies the wavelet form (JFX `FunctionWaveletViewModel.commit`).
pub fn submit_wavelet(
    form: &Entity<WaveletState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (key, fun, direction) = {
        let state = form.read(cx);
        (state.key, state.fun, state.direction)
    };
    canvas.update(cx, |s, _| {
        let Some(function) = live_function(s, key) else {
            return;
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        let _ = service.add_or_update_last_transformer::<WaveletTransformer>(&function, |_| {
            WaveletTransformer::new(fun, direction)
        });
    });
    Ok(())
}

/// Applies the integral form (JFX `FunctionIntegrationViewModel.commit`).
pub fn submit_integral(
    form: &Entity<IntegralState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (key, initial_text) = {
        let state = form.read(cx);
        (state.key, state.initial.read(cx).value().to_string())
    };
    let initial: f64 = initial_text
        .trim()
        .parse()
        .map_err(|_| SharedString::from("The initial value is not a number"))?;
    let (method, axis) = {
        let state = form.read(cx);
        (state.method, state.axis)
    };
    canvas.update(cx, |s, _| {
        let Some(function) = live_function(s, key) else {
            return;
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        let _ = service.add_or_update_last_transformer::<IntegratorTransformer>(&function, |_| {
            IntegratorTransformer {
                initial_value: initial,
                method,
                axis,
            }
        });
    });
    Ok(())
}

/// Applies the intersection form (JFX
/// `FunctionOperationsService.showInterSections`): the two checked functions
/// meet where their drawn pixels cross; every crossing becomes a point
/// description in the first function's space.
pub fn submit_intersections(
    form: &Entity<IntersectionState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let (entries, checked) = {
        let state = form.read(cx);
        (state.entries.clone(), state.checked.clone())
    };
    let picked: Vec<&IntersectionEntry> = entries
        .iter()
        .zip(checked.iter().copied())
        .filter(|(_, checked)| *checked)
        .map(|(entry, _)| entry)
        .collect();
    if picked.len() != 2 {
        return Err(SharedString::from("Select exactly two functions"));
    }
    let merge_distance_text = form.read(cx).merge_distance.read(cx).value().to_string();
    let merge_distance: f64 = merge_distance_text
        .trim()
        .parse()
        .map_err(|_| SharedString::from("The merge distance is not a number"))?;

    let first_entry = picked[0];
    let second = &picked[1];
    let Some(first) = live_function(canvas.read(cx), first_entry.key) else {
        return Err(SharedString::from("The first function is gone"));
    };
    let Some(second) = live_function(canvas.read(cx), second.key) else {
        return Err(SharedString::from("The second function is gone"));
    };
    let Some((first_x, first_y)) = first.pixels_to_draw.as_ref() else {
        return Err(SharedString::from("The first function has no drawn points"));
    };
    let Some((second_x, second_y)) = second.pixels_to_draw.as_ref() else {
        return Err(SharedString::from(
            "The second function has no drawn points",
        ));
    };

    let crossings = find_intersections(first_x, first_y, second_x, second_y);
    let space_ix = first_entry.key.0;
    canvas.update(cx, |s, _| {
        let transformer = transformer_for(s);
        let space = s.model.cartesian_spaces[space_ix].clone();
        let points: Vec<(f64, f64)> = crossings
            .iter()
            .map(|(x, y)| {
                (
                    transformer.transform_pixel_to_units(
                        *x,
                        &space.x_axis.scale_properties,
                        space.x_axis.direction,
                    ),
                    transformer.transform_pixel_to_units(
                        *y,
                        &space.y_axis.scale_properties,
                        space.y_axis.direction,
                    ),
                )
            })
            .collect();
        let points = merge_intervals(points, merge_distance);
        for (x, y) in points {
            // The service matches the space by value; rebuild it per round so
            // a description already added does not stale the key.
            let target = s.model.cartesian_spaces[space_ix].clone();
            let mut service = DescriptionCanvasService::new(&mut s.model);
            service.add(
                &target,
                &DescriptionDto {
                    text: format!("Point ({:.3}; {:.3})", x, y),
                    text_offset_x: 30.0,
                    text_offset_y: 30.0,
                    color: Color::BLACK,
                    font: "Arial".to_string(),
                    text_size: 12.0,
                    pointer_x: x,
                    pointer_y: y,
                },
            );
        }
    });
    Ok(())
}

/// Merges crossings closer than `merge_distance` (JFX
/// `FunctionOperationsService.mergeIntervals`: a cluster keeps its first
/// point, later close points replace the last one).
fn merge_intervals(points: Vec<(f64, f64)>, merge_distance: f64) -> Vec<(f64, f64)> {
    if points.is_empty() {
        return points;
    }
    let pow_merge_distance = merge_distance * merge_distance;
    let mut result = vec![points[0]];
    let mut begin_interval = points[0];
    for next in points.iter().skip(1) {
        let current = result[result.len() - 1];
        let d_x = next.0 - current.0;
        let d_y = next.1 - current.1;
        let distance = d_x * d_x + d_y * d_y;
        if distance < pow_merge_distance {
            if current == begin_interval {
                result.push(*next);
            } else {
                let last = result.len() - 1;
                result[last] = *next;
            }
        } else {
            result.push(*next);
            begin_interval = *next;
        }
    }
    result
}

/// The wavelet function options (JFX `WaveletTransformFun.values()`).
pub fn wavelet_funs() -> [WaveletTransformFun; 5] {
    [
        WaveletTransformFun::Haar1,
        WaveletTransformFun::Coiflet5,
        WaveletTransformFun::BiOrthogonal68,
        WaveletTransformFun::DiscreteMayer,
        WaveletTransformFun::Legendre3,
    ]
}

/// The wavelet function option labels (the Kotlin enum names).
pub fn wavelet_fun_labels() -> [&'static str; 5] {
    [
        "Haar1",
        "Coiflet5",
        "BiOrthogonal68",
        "DiscreteMayer",
        "Legendre3",
    ]
}

/// The wavelet direction options (JFX `WaveletDirection.values()`).
pub fn wavelet_directions() -> [WaveletDirection; 3] {
    [
        WaveletDirection::X,
        WaveletDirection::Y,
        WaveletDirection::Both,
    ]
}

/// The wavelet direction option labels (the Kotlin enum names).
pub fn wavelet_direction_labels() -> [&'static str; 3] {
    ["X", "Y", "Both"]
}

/// The integration method options (JFX `IntegrationMethod.values()`).
pub fn integration_methods() -> [IntegrationMethod; 1] {
    [IntegrationMethod::Trapeze]
}

/// The integration method option labels (the Kotlin enum names).
pub fn integration_method_labels() -> [&'static str; 1] {
    ["Trapeze"]
}

/// The integration axis options (JFX `IntegrationAxis.values()`).
pub fn integration_axes() -> [IntegrationAxis; 2] {
    [IntegrationAxis::XByY, IntegrationAxis::YByX]
}

/// The integration axis option labels (the Kotlin enum names).
pub fn integration_axis_labels() -> [&'static str; 2] {
    ["XByY", "YByX"]
}

/// The index of the wavelet function in the option list.
fn fun_index(fun: WaveletTransformFun) -> usize {
    wavelet_funs().iter().position(|f| *f == fun).unwrap_or(0)
}

/// The index of the wavelet direction in the option list.
fn direction_index(direction: WaveletDirection) -> usize {
    wavelet_directions()
        .iter()
        .position(|d| *d == direction)
        .unwrap_or(0)
}
