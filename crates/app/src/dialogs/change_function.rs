//! The Change Function modal (JFX `ChangeFunctionFragment`).
//!
//! Two tabs like the original: General (name, color, thickness, hide, line
//! type) and Modifiers (the transformer chain with per-type properties).
//! The original binds the property grid live; here the edited properties are
//! written back to the chain on selection change, removal and save, which is
//! the same observable behaviour without nested entity updates.

use gpui_kit::{
    Action as _, AnyElement, App, Entity, SharedString, Window,
    component::{
        WindowExt as _,
        button::Button,
        checkbox::Checkbox,
        dialog::{Cancel, Confirm, DialogButtonProps, DialogFooter},
        h_flex,
        input::{Input, InputState},
        label::Label,
        menu::{DropdownMenu as _, PopupMenuItem},
        radio::{Radio, RadioGroup},
        tab::{Tab, TabBar},
        v_flex,
    },
    prelude::*,
    px,
};
use grin_domain::{
    canvas::{ConcatenationFunction, UpdateFunctionData, services::FunctionCanvasService},
    models::{Color, LineType},
    transforms::{
        DerivativeAxis, DerivativeTransformer, DerivativeType, IntegrationAxis, IntegrationMethod,
        IntegratorTransformer, LogTransformer, MirrorTransformer, Transformer,
        TranslateTransformer, WaveletDirection, WaveletTransformFun, WaveletTransformer,
    },
};

use crate::state::CanvasState;

/// The transformer kinds offered by the original "Add" menu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModifierKind {
    /// Mirror the points (JFX `MirrorPointsTransformerViewModel`).
    Mirror,
    /// Logarithmic transform (JFX `LogPointsTransformerViewModel`).
    Log,
    /// Translate the points (JFX `TranslateTransformerViewModel`).
    Translate,
    /// Wavelet transform (JFX `WaveletTransformerViewModel`).
    Wavelet,
    /// Derivative (JFX `DerivativeTransformerViewModel`).
    Derivative,
    /// Integrator (JFX `IntegratorTransformerViewModel`).
    Integrator,
}

impl ModifierKind {
    /// The menu title (the JFX view-model titles).
    fn title(self) -> &'static str {
        match self {
            Self::Mirror => "Mirror",
            Self::Log => "Logarithm",
            Self::Translate => "Translate",
            Self::Wavelet => "Wavelet",
            Self::Derivative => "Derivative",
            Self::Integrator => "Integrator",
        }
    }

    /// The default transformer of the kind (the JFX view-model defaults).
    fn default_transformer(self) -> Transformer {
        match self {
            Self::Mirror => Transformer::Mirror(MirrorTransformer {
                mirror_x: false,
                mirror_y: false,
            }),
            Self::Log => Transformer::Log(LogTransformer {
                is_x_logarithm: false,
                x_log_base: 10.0,
                is_y_logarithm: false,
                y_log_base: 10.0,
            }),
            Self::Translate => Transformer::Translate(TranslateTransformer {
                translate_x: 0.0,
                translate_y: 0.0,
            }),
            Self::Wavelet => Transformer::Wavelet(WaveletTransformer::new(
                WaveletTransformFun::Haar1,
                WaveletDirection::X,
            )),
            Self::Derivative => Transformer::Derivative(DerivativeTransformer {
                degree: 1,
                derivative_type: DerivativeType::Left,
                axis: DerivativeAxis::XByY,
            }),
            Self::Integrator => Transformer::Integrator(IntegratorTransformer {
                initial_value: 0.0,
                method: IntegrationMethod::Trapeze,
                axis: IntegrationAxis::XByY,
            }),
        }
    }
}

/// The plain (non-entity) values of the property grid, read from or written
/// to the form fields.
#[derive(Debug, Clone, Default)]
struct PropertyValues {
    mirror_x: bool,
    mirror_y: bool,
    x_log: bool,
    x_log_base: String,
    y_log: bool,
    y_log_base: String,
    translate_x: String,
    translate_y: String,
    wavelet_fun: WaveletTransformFun,
    wavelet_direction: WaveletDirection,
    degree: String,
    derivative_type: DerivativeType,
    derivative_axis: DerivativeAxis,
    initial: String,
    integration_method: IntegrationMethod,
    integration_axis: IntegrationAxis,
}

/// The modal form state; every text field is an input entity so the controls
/// keep their own editing state between frames.
pub struct ChangeFunctionState {
    /// The function being edited (value identity, JFX `function`).
    pub function: ConcatenationFunction,
    /// The selected tab.
    pub tab: usize,
    /// The name field.
    pub name: Entity<InputState>,
    /// The color field (`#rrggbb`).
    pub color: Entity<InputState>,
    /// The thickness field.
    pub line_size: Entity<InputState>,
    /// The hide checkbox (JFX `Hide`).
    pub hide: bool,
    /// The line type radio group.
    pub line_type: LineType,
    /// The transformer chain.
    pub modifiers: Vec<Transformer>,
    /// The selected modifier index.
    pub selected: Option<usize>,
    /// Mirror X.
    pub mirror_x: bool,
    /// Mirror Y.
    pub mirror_y: bool,
    /// X logarithm.
    pub x_log: bool,
    /// X logarithm base.
    pub x_log_base: Entity<InputState>,
    /// Y logarithm.
    pub y_log: bool,
    /// Y logarithm base.
    pub y_log_base: Entity<InputState>,
    /// Translate X.
    pub translate_x: Entity<InputState>,
    /// Translate Y.
    pub translate_y: Entity<InputState>,
    /// The wavelet function.
    pub wavelet_fun: WaveletTransformFun,
    /// The wavelet direction.
    pub wavelet_direction: WaveletDirection,
    /// The derivative degree.
    pub degree: Entity<InputState>,
    /// The derivative type.
    pub derivative_type: DerivativeType,
    /// The derivative axis.
    pub derivative_axis: DerivativeAxis,
    /// The integrator initial value.
    pub initial: Entity<InputState>,
    /// The integration method.
    pub integration_method: IntegrationMethod,
    /// The integration axis.
    pub integration_axis: IntegrationAxis,
}

impl ChangeFunctionState {
    /// Builds the state with empty fields (JFX the view-model `init` fills
    /// them from the function through [`load`]).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
            let state = cx.new(|cx| InputState::new(window, cx));
            let text = SharedString::from(value);
            state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
            state
        }
        Self {
            function: ConcatenationFunction::new(
                "",
                Vec::new(),
                Vec::new(),
                Color::BLACK,
                1.0,
                LineType::Polynom,
                false,
            ),
            tab: 0,
            name: field("", window, cx),
            color: field("#000000", window, cx),
            line_size: field("1.0", window, cx),
            hide: false,
            line_type: LineType::Polynom,
            modifiers: Vec::new(),
            selected: None,
            mirror_x: false,
            mirror_y: false,
            x_log: false,
            x_log_base: field("10", window, cx),
            y_log: false,
            y_log_base: field("10", window, cx),
            translate_x: field("0", window, cx),
            translate_y: field("0", window, cx),
            wavelet_fun: WaveletTransformFun::Haar1,
            wavelet_direction: WaveletDirection::X,
            degree: field("1", window, cx),
            derivative_type: DerivativeType::Left,
            derivative_axis: DerivativeAxis::XByY,
            initial: field("0", window, cx),
            integration_method: IntegrationMethod::Trapeze,
            integration_axis: IntegrationAxis::XByY,
        }
    }

    /// The plain property values of the form (read without borrowing issues).
    fn property_values(&self, cx: &App) -> PropertyValues {
        PropertyValues {
            mirror_x: self.mirror_x,
            mirror_y: self.mirror_y,
            x_log: self.x_log,
            x_log_base: self.x_log_base.read(cx).value().to_string(),
            y_log: self.y_log,
            y_log_base: self.y_log_base.read(cx).value().to_string(),
            translate_x: self.translate_x.read(cx).value().to_string(),
            translate_y: self.translate_y.read(cx).value().to_string(),
            wavelet_fun: self.wavelet_fun,
            wavelet_direction: self.wavelet_direction,
            degree: self.degree.read(cx).value().to_string(),
            derivative_type: self.derivative_type,
            derivative_axis: self.derivative_axis,
            initial: self.initial.read(cx).value().to_string(),
            integration_method: self.integration_method,
            integration_axis: self.integration_axis,
        }
    }

    /// Writes the plain values into the selected modifier (JFX the live grid
    /// binding; here on selection change, removal and save).
    fn store_selected(&mut self, values: &PropertyValues) {
        let Some(ix) = self.selected else {
            return;
        };
        let Some(transformer) = self.modifiers.get_mut(ix) else {
            return;
        };
        match transformer {
            Transformer::Mirror(t) => {
                t.mirror_x = values.mirror_x;
                t.mirror_y = values.mirror_y;
            }
            Transformer::Log(t) => {
                t.is_x_logarithm = values.x_log;
                t.x_log_base = parse_number(&values.x_log_base);
                t.is_y_logarithm = values.y_log;
                t.y_log_base = parse_number(&values.y_log_base);
            }
            Transformer::Translate(t) => {
                t.translate_x = parse_number(&values.translate_x);
                t.translate_y = parse_number(&values.translate_y);
            }
            Transformer::Wavelet(t) => {
                *t = WaveletTransformer::new(values.wavelet_fun, values.wavelet_direction);
            }
            Transformer::Derivative(t) => {
                t.degree = parse_number(&values.degree) as usize;
                t.derivative_type = values.derivative_type;
                t.axis = values.derivative_axis;
            }
            Transformer::Integrator(t) => {
                t.initial_value = parse_number(&values.initial);
                t.method = values.integration_method;
                t.axis = values.integration_axis;
            }
        }
    }

    /// Removes the modifier at `ix` and drops or shifts the selection
    /// (JFX the Remove button).
    fn remove(&mut self, ix: usize) {
        if ix < self.modifiers.len() {
            self.modifiers.remove(ix);
        }
        self.selected = match self.selected {
            Some(selected) if selected == ix => None,
            Some(selected) if selected > ix => Some(selected - 1),
            selected => selected,
        };
    }
}

/// Opens the modal; the returned entity is the form state (tests drive it).
pub fn open(
    canvas: Entity<CanvasState>,
    function: &ConcatenationFunction,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChangeFunctionState> {
    let form = cx.new(|cx| ChangeFunctionState::new(window, cx));
    load(&form, function, window, cx);
    let dialog_form = form.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Change Function")
            .max_w(px(560.0))
            .content({
                let form = dialog_form.clone();
                move |content, _, cx| content.child(form_view(&form, cx))
            })
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("change-function-cancel")
                            .label("Cancel")
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(Cancel.boxed_clone(), cx);
                            }),
                    )
                    .child(Button::new("change-function-save").label("Save").on_click(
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
                                    alert.title("Change Function").description(message.clone())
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

/// Fills the form fields from the function (JFX `ChangeFunctionViewModel.init`).
fn load(
    form: &Entity<ChangeFunctionState>,
    function: &ConcatenationFunction,
    window: &mut Window,
    cx: &mut App,
) {
    form.update(cx, |s, _| {
        s.function = function.clone();
        s.modifiers = function.transformers().to_vec();
        s.selected = None;
    });
    let name = function.name.clone();
    set(form, |s| s.name.clone(), &name, window, cx);
    set(
        form,
        |s| s.color.clone(),
        &to_hex(function.function_color),
        window,
        cx,
    );
    set(
        form,
        |s| s.line_size.clone(),
        &function.line_size.to_string(),
        window,
        cx,
    );
    let hide = function.is_hide;
    let line_type = function.line_type;
    form.update(cx, |s, _| {
        s.hide = hide;
        s.line_type = line_type;
    });
}

/// Writes one text field (top-level update so the input keeps its context).
fn set(
    form: &Entity<ChangeFunctionState>,
    pick: impl FnOnce(&ChangeFunctionState) -> Entity<InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let field = pick(form.read(cx));
    let text = SharedString::from(value);
    field.update(cx, |i, ctx| i.set_value(text, window, ctx));
}

/// Writes the fields from a transformer (JFX the property grid content).
fn write_transformer(
    form: &Entity<ChangeFunctionState>,
    transformer: &Transformer,
    window: &mut Window,
    cx: &mut App,
) {
    match transformer {
        Transformer::Mirror(t) => {
            let (x, y) = (t.mirror_x, t.mirror_y);
            form.update(cx, |s, _| {
                s.mirror_x = x;
                s.mirror_y = y;
            });
        }
        Transformer::Log(t) => {
            let (x, xb, y, yb) = (
                t.is_x_logarithm,
                t.x_log_base.to_string(),
                t.is_y_logarithm,
                t.y_log_base.to_string(),
            );
            form.update(cx, |s, _| {
                s.x_log = x;
                s.y_log = y;
            });
            set(form, |s| s.x_log_base.clone(), &xb, window, cx);
            set(form, |s| s.y_log_base.clone(), &yb, window, cx);
        }
        Transformer::Translate(t) => {
            let (x, y) = (t.translate_x.to_string(), t.translate_y.to_string());
            set(form, |s| s.translate_x.clone(), &x, window, cx);
            set(form, |s| s.translate_y.clone(), &y, window, cx);
        }
        Transformer::Wavelet(t) => {
            let (fun, dir) = (t.wavelet_transform_fun(), t.wavelet_direction());
            form.update(cx, |s, _| {
                s.wavelet_fun = fun;
                s.wavelet_direction = dir;
            });
        }
        Transformer::Derivative(t) => {
            let (degree, kind, axis) = (t.degree.to_string(), t.derivative_type, t.axis);
            set(form, |s| s.degree.clone(), &degree, window, cx);
            form.update(cx, |s, _| {
                s.derivative_type = kind;
                s.derivative_axis = axis;
            });
        }
        Transformer::Integrator(t) => {
            let (initial, method, axis) = (t.initial_value.to_string(), t.method, t.axis);
            set(form, |s| s.initial.clone(), &initial, window, cx);
            form.update(cx, |s, _| {
                s.integration_method = method;
                s.integration_axis = axis;
            });
        }
    }
}

/// The form body: the tab strip plus the selected tab's fields.
fn form_view(form: &Entity<ChangeFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let tab = form.read(cx).tab;
    v_flex()
        .gap_2()
        .child(
            TabBar::new("change-function-tabs")
                .selected_index(tab)
                .on_click({
                    let form = form.clone();
                    move |ix: &usize, _, cx: &mut App| {
                        form.update(cx, |s, _| s.tab = *ix);
                    }
                })
                .children(
                    ["General", "Modifiers"]
                        .iter()
                        .map(|label| Tab::new().label(SharedString::from(*label))),
                ),
        )
        .when(tab == 0, |this| {
            let name = form.read(cx).name.clone();
            let color = form.read(cx).color.clone();
            let line_size = form.read(cx).line_size.clone();
            this.child(field_row("Name", &name))
                .child(field_row("Color", &color))
                .child(field_row("Thickness", &line_size))
                .child(hide_checkbox(form, cx))
                .child(line_type_group(form, cx))
        })
        .when(tab == 1, |this| this.child(modifiers_tab(form, cx)))
}

/// The hide checkbox (JFX `Hide`).
fn hide_checkbox(form: &Entity<ChangeFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let hide = form.read(cx).hide;
    let form = form.clone();
    h_flex()
        .gap_2()
        .child(
            Checkbox::new("change-function-hide")
                .checked(hide)
                .on_change(move |checked: &bool, _, cx: &mut App| {
                    let hide = *checked;
                    form.update(cx, |s, _| s.hide = hide);
                }),
        )
        .child(Label::new(SharedString::from("Hide")))
}

/// The line type radio group (JFX the Line Type combo).
fn line_type_group(form: &Entity<ChangeFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let line_type = form.read(cx).line_type;
    RadioGroup::new("change-function-line-type")
        .selected_index(Some(match line_type {
            LineType::Polynom => 0,
            LineType::RectFillDotes => 1,
            LineType::RectUnfilDotes => 2,
            LineType::CircleFillDotes => 3,
            LineType::CircleUnfilDotes => 4,
            LineType::Segments => 5,
        }))
        .on_click({
            let form = form.clone();
            move |ix: &usize, _, cx: &mut App| {
                let line_type = match ix {
                    0 => LineType::Polynom,
                    1 => LineType::RectFillDotes,
                    2 => LineType::RectUnfilDotes,
                    3 => LineType::CircleFillDotes,
                    4 => LineType::CircleUnfilDotes,
                    _ => LineType::Segments,
                };
                let form = form.clone();
                form.update(cx, |s, _| s.line_type = line_type);
            }
        })
        .child(Radio::new("change-function-line-polynom").label("Полином"))
        .child(
            Radio::new("change-function-line-rect-fill").label("Прямоугольник заполненные точки"),
        )
        .child(
            Radio::new("change-function-line-rect-unfill")
                .label("Прямоуголник незаполненные точки"),
        )
        .child(Radio::new("change-function-line-circle-fill").label("Круг заполненные точки"))
        .child(Radio::new("change-function-line-circle-unfill").label("Круг незаполненные точки"))
        .child(Radio::new("change-function-line-segments").label("Сегменты"))
}

/// The modifiers tab: the Add menu, the chain rows and the property grid of
/// the selected modifier (JFX the Modifiers tab).
fn modifiers_tab(form: &Entity<ChangeFunctionState>, cx: &mut App) -> impl gpui_kit::IntoElement {
    let modifiers = form.read(cx).modifiers.clone();
    let selected = form.read(cx).selected;
    v_flex()
        .gap_2()
        .child(
            Button::new("change-function-add")
                .label("Add")
                .dropdown_menu({
                    let form = form.clone();
                    move |menu, _, _| {
                        let mut menu = menu;
                        for kind in [
                            ModifierKind::Mirror,
                            ModifierKind::Log,
                            ModifierKind::Translate,
                            ModifierKind::Wavelet,
                            ModifierKind::Derivative,
                            ModifierKind::Integrator,
                        ] {
                            let form = form.clone();
                            menu = menu.item(PopupMenuItem::new(kind.title()).on_click(
                                move |_, window, cx| {
                                    add_modifier(&form, kind, window, cx);
                                },
                            ));
                        }
                        menu
                    }
                }),
        )
        .children(
            modifiers
                .iter()
                .enumerate()
                .map(|(ix, transformer)| modifier_row(form, ix, transformer, selected == Some(ix))),
        )
        .when(selected.is_some(), |this| {
            this.child(property_grid(form, cx))
        })
}

/// One chain row: a select button and a Remove button (JFX the ListView plus
/// the Remove toolbar button).
fn modifier_row(
    form: &Entity<ChangeFunctionState>,
    ix: usize,
    transformer: &Transformer,
    selected: bool,
) -> AnyElement {
    let title = transformer_title(transformer);
    let marker = if selected { " (selected)" } else { "" };
    h_flex()
        .gap_2()
        .child(
            Button::new(format!("change-function-modifier-{ix}"))
                .label(SharedString::from(format!("{title}{marker}")))
                .on_click({
                    let form = form.clone();
                    move |_, window, cx: &mut App| {
                        select_modifier(&form, ix, window, cx);
                    }
                }),
        )
        .child(
            Button::new(format!("change-function-modifier-remove-{ix}"))
                .label("Remove")
                .on_click({
                    let form = form.clone();
                    move |_, window, cx: &mut App| {
                        remove_modifier(&form, ix, window, cx);
                    }
                }),
        )
        .into_any_element()
}

/// The chain row title (JFX the list cell factory).
fn transformer_title(transformer: &Transformer) -> &'static str {
    match transformer {
        Transformer::Mirror(_) => "Mirror",
        Transformer::Log(_) => "Logarithm",
        Transformer::Translate(_) => "Translate",
        Transformer::Wavelet(_) => "Wavelet",
        Transformer::Derivative(_) => "Derivative",
        Transformer::Integrator(_) => "Integrator",
    }
}

/// Adds a default transformer and selects it (JFX the Add context menu).
pub fn add_modifier(
    form: &Entity<ChangeFunctionState>,
    kind: ModifierKind,
    window: &mut Window,
    cx: &mut App,
) {
    let values = form.read(cx).property_values(cx);
    form.update(cx, |s, _| {
        s.store_selected(&values);
        s.modifiers.push(kind.default_transformer());
        s.selected = Some(s.modifiers.len() - 1);
    });
    let Some(transformer) = form.read(cx).modifiers.last().cloned() else {
        return;
    };
    write_transformer(form, &transformer, window, cx);
}

/// Selects a modifier after writing the edited properties back (JFX the list
/// selection listener).
fn select_modifier(
    form: &Entity<ChangeFunctionState>,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let values = form.read(cx).property_values(cx);
    form.update(cx, |s, _| {
        s.store_selected(&values);
        s.selected = Some(ix);
    });
    let Some(transformer) = form.read(cx).modifiers.get(ix).cloned() else {
        return;
    };
    write_transformer(form, &transformer, window, cx);
}

/// Removes a modifier after writing the edited properties back (JFX the
/// Remove toolbar button).
fn remove_modifier(
    form: &Entity<ChangeFunctionState>,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let values = form.read(cx).property_values(cx);
    form.update(cx, |s, _| {
        s.store_selected(&values);
        s.remove(ix);
    });
    let Some(ix) = form.read(cx).selected else {
        return;
    };
    let Some(transformer) = form.read(cx).modifiers.get(ix).cloned() else {
        return;
    };
    write_transformer(form, &transformer, window, cx);
}

/// The selected modifier's property grid (JFX `propertyGridContainerContent`).
fn property_grid(form: &Entity<ChangeFunctionState>, cx: &mut App) -> AnyElement {
    let selected = form.read(cx).selected;
    let transformer = selected.and_then(|ix| form.read(cx).modifiers.get(ix).cloned());
    let Some(transformer) = transformer else {
        return v_flex().into_any_element();
    };
    let body = match transformer {
        Transformer::Mirror(_) => {
            let (x, y) = (form.read(cx).mirror_x, form.read(cx).mirror_y);
            v_flex()
                .gap_1()
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Checkbox::new("change-function-mirror-x")
                                .checked(x)
                                .on_change({
                                    let form = form.clone();
                                    move |checked: &bool, _, cx: &mut App| {
                                        let checked = *checked;
                                        form.update(cx, |s, _| s.mirror_x = checked);
                                    }
                                }),
                        )
                        .child(Label::new(SharedString::from("Mirror X"))),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Checkbox::new("change-function-mirror-y")
                                .checked(y)
                                .on_change({
                                    let form = form.clone();
                                    move |checked: &bool, _, cx: &mut App| {
                                        let checked = *checked;
                                        form.update(cx, |s, _| s.mirror_y = checked);
                                    }
                                }),
                        )
                        .child(Label::new(SharedString::from("Mirror Y"))),
                )
                .into_any_element()
        }
        Transformer::Log(_) => {
            let (x, y) = (form.read(cx).x_log, form.read(cx).y_log);
            let x_base = form.read(cx).x_log_base.clone();
            let y_base = form.read(cx).y_log_base.clone();
            v_flex()
                .gap_1()
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Checkbox::new("change-function-x-log")
                                .checked(x)
                                .on_change({
                                    let form = form.clone();
                                    move |checked: &bool, _, cx: &mut App| {
                                        let checked = *checked;
                                        form.update(cx, |s, _| s.x_log = checked);
                                    }
                                }),
                        )
                        .child(Label::new(SharedString::from("X Logarithm"))),
                )
                .child(field_row("X Logarithm Base", &x_base))
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Checkbox::new("change-function-y-log")
                                .checked(y)
                                .on_change({
                                    let form = form.clone();
                                    move |checked: &bool, _, cx: &mut App| {
                                        let checked = *checked;
                                        form.update(cx, |s, _| s.y_log = checked);
                                    }
                                }),
                        )
                        .child(Label::new(SharedString::from("Y Logarithm"))),
                )
                .child(field_row("Y Logarithm Base", &y_base))
                .into_any_element()
        }
        Transformer::Translate(_) => {
            let x = form.read(cx).translate_x.clone();
            let y = form.read(cx).translate_y.clone();
            v_flex()
                .gap_1()
                .child(field_row("Translate X", &x))
                .child(field_row("Translate Y", &y))
                .into_any_element()
        }
        Transformer::Wavelet(_) => {
            let fun = form.read(cx).wavelet_fun;
            let dir = form.read(cx).wavelet_direction;
            v_flex()
                .gap_1()
                .child(
                    RadioGroup::new("change-function-wavelet-fun")
                        .selected_index(Some(match fun {
                            WaveletTransformFun::Haar1 => 0,
                            WaveletTransformFun::Coiflet5 => 1,
                            WaveletTransformFun::BiOrthogonal68 => 2,
                            WaveletTransformFun::DiscreteMayer => 3,
                            WaveletTransformFun::Legendre3 => 4,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |ix: &usize, _, cx: &mut App| {
                                let fun = match ix {
                                    0 => WaveletTransformFun::Haar1,
                                    1 => WaveletTransformFun::Coiflet5,
                                    2 => WaveletTransformFun::BiOrthogonal68,
                                    3 => WaveletTransformFun::DiscreteMayer,
                                    _ => WaveletTransformFun::Legendre3,
                                };
                                form.update(cx, |s, _| s.wavelet_fun = fun);
                            }
                        })
                        .child(Radio::new("change-function-wavelet-haar").label("Haar1"))
                        .child(Radio::new("change-function-wavelet-coiflet").label("Coiflet5"))
                        .child(Radio::new("change-function-wavelet-biorth").label("BiOrthogonal68"))
                        .child(Radio::new("change-function-wavelet-mayer").label("DiscreteMayer"))
                        .child(Radio::new("change-function-wavelet-legendre").label("Legendre3")),
                )
                .child(
                    RadioGroup::new("change-function-wavelet-dir")
                        .selected_index(Some(match dir {
                            WaveletDirection::X => 0,
                            WaveletDirection::Y => 1,
                            WaveletDirection::Both => 2,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |ix: &usize, _, cx: &mut App| {
                                let dir = match ix {
                                    0 => WaveletDirection::X,
                                    1 => WaveletDirection::Y,
                                    _ => WaveletDirection::Both,
                                };
                                form.update(cx, |s, _| s.wavelet_direction = dir);
                            }
                        })
                        .child(Radio::new("change-function-wavelet-x").label("X"))
                        .child(Radio::new("change-function-wavelet-y").label("Y"))
                        .child(Radio::new("change-function-wavelet-both").label("Both")),
                )
                .into_any_element()
        }
        Transformer::Derivative(_) => {
            let degree = form.read(cx).degree.clone();
            let kind = form.read(cx).derivative_type;
            let axis = form.read(cx).derivative_axis;
            v_flex()
                .gap_1()
                .child(field_row("Degree", &degree))
                .child(
                    RadioGroup::new("change-function-derivative-type")
                        .selected_index(Some(match kind {
                            DerivativeType::Left => 0,
                            DerivativeType::Right => 1,
                            DerivativeType::Both => 2,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |ix: &usize, _, cx: &mut App| {
                                let kind = match ix {
                                    0 => DerivativeType::Left,
                                    1 => DerivativeType::Right,
                                    _ => DerivativeType::Both,
                                };
                                form.update(cx, |s, _| s.derivative_type = kind);
                            }
                        })
                        .child(Radio::new("change-function-derivative-left").label("Left"))
                        .child(Radio::new("change-function-derivative-right").label("Right"))
                        .child(Radio::new("change-function-derivative-both").label("Both")),
                )
                .child(
                    RadioGroup::new("change-function-derivative-axis")
                        .selected_index(Some(match axis {
                            DerivativeAxis::XByY => 0,
                            DerivativeAxis::YByX => 1,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |ix: &usize, _, cx: &mut App| {
                                let axis = match ix {
                                    0 => DerivativeAxis::XByY,
                                    _ => DerivativeAxis::YByX,
                                };
                                form.update(cx, |s, _| s.derivative_axis = axis);
                            }
                        })
                        .child(Radio::new("change-function-derivative-xbyy").label("XByY"))
                        .child(Radio::new("change-function-derivative-ybyx").label("YByX")),
                )
                .into_any_element()
        }
        Transformer::Integrator(_) => {
            let initial = form.read(cx).initial.clone();
            let method = form.read(cx).integration_method;
            let axis = form.read(cx).integration_axis;
            v_flex()
                .gap_1()
                .child(field_row("Initial", &initial))
                .child(
                    RadioGroup::new("change-function-integration-method")
                        .selected_index(Some(match method {
                            IntegrationMethod::Trapeze => 0,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |_, _, cx: &mut App| {
                                form.update(cx, |s, _| {
                                    s.integration_method = IntegrationMethod::Trapeze
                                });
                            }
                        })
                        .child(Radio::new("change-function-integration-trapeze").label("Trapeze")),
                )
                .child(
                    RadioGroup::new("change-function-integration-axis")
                        .selected_index(Some(match axis {
                            IntegrationAxis::XByY => 0,
                            IntegrationAxis::YByX => 1,
                        }))
                        .on_click({
                            let form = form.clone();
                            move |ix: &usize, _, cx: &mut App| {
                                let axis = match ix {
                                    0 => IntegrationAxis::XByY,
                                    _ => IntegrationAxis::YByX,
                                };
                                form.update(cx, |s, _| s.integration_axis = axis);
                            }
                        })
                        .child(Radio::new("change-function-integration-xbyy").label("XByY"))
                        .child(Radio::new("change-function-integration-ybyx").label("YByX")),
                )
                .into_any_element()
        }
    };
    v_flex().gap_1().child(body).into_any_element()
}

/// One labelled field.
fn field_row(label: &str, state: &Entity<InputState>) -> impl gpui_kit::IntoElement {
    h_flex()
        .gap_2()
        .child(Label::new(SharedString::from(label.to_string())).w(px(140.0)))
        .child(Input::new(state))
}

/// Parses a number field (empty or malformed reads as zero, as the original
/// binding does for unparsable text).
fn parse_number(text: &str) -> f64 {
    text.trim().parse().unwrap_or(0.0)
}

/// Applies the form to the model (JFX `ChangeFunctionViewModel.commit`).
pub fn submit(
    form: &Entity<ChangeFunctionState>,
    canvas: &Entity<CanvasState>,
    cx: &mut App,
) -> Result<(), SharedString> {
    let values = form.read(cx).property_values(cx);
    form.update(cx, |s, _| s.store_selected(&values));
    let name = form.read(cx).name.read(cx).value().to_string();
    if name.trim().is_empty() {
        return Err(SharedString::from("The function name is empty"));
    }
    let color_text = form.read(cx).color.read(cx).value().to_string();
    let Some(color) = parse_color(&color_text) else {
        return Err(SharedString::from(format!(
            "The color is not a #rrggbb value: {color_text}"
        )));
    };
    let line_size_text = form.read(cx).line_size.read(cx).value().to_string();
    let line_size = line_size_text.trim().parse::<f64>().map_err(|_| {
        SharedString::from(format!("The thickness is not a number: {line_size_text}"))
    })?;
    let (function, line_type, hide, modifiers) = {
        let state = form.read(cx);
        (
            state.function.clone(),
            state.line_type,
            state.hide,
            state.modifiers.clone(),
        )
    };
    let data = UpdateFunctionData {
        function: function.clone(),
        name,
        color,
        line_size,
        line_type,
        is_hide: hide,
    };
    let mut error = None;
    canvas.update(cx, |s, _| {
        let mut service = FunctionCanvasService::new(&mut s.model);
        if let Err(err) = service.update_function_with_transformers(&data, modifiers) {
            error = Some(err.to_string());
        }
    });
    if let Some(message) = error {
        return Err(SharedString::from(message));
    }
    Ok(())
}

/// Parses `#rrggbb` into a color (the JFX color picker writes the same form
/// of value into the model).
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
