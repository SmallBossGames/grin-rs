//! The elements panel (JFX `ElementsView`: a tab pane over the functions,
//! axes, spaces and descriptions list views).

use gpui_kit::{
    App, Context, Div, Entity, Hsla, IntoElement, SharedString, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, IndexPath, Selectable,
        button::{Button, ButtonVariants as _},
        h_flex,
        list::{List, ListDelegate, ListState},
        switch::Switch,
        tab::{Tab, TabBar},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use grin_domain::canvas::{
    CartesianSpace, ConcatenationAxis, ConcatenationCanvasModel, ConcatenationFunction,
    Description, FontInfo,
    services::{CartesianCanvasService, FunctionCanvasService},
};

use crate::{
    GrinView,
    canvas::theme::to_hsla,
    dialogs::{change_axis, change_description, change_function, change_space, copy_function},
    state::CanvasState,
};

/// The panel width (the C# original's right pane).
const PANEL_WIDTH: f32 = 320.0;
/// The row height (gpui-component lists require uniform item heights).
const ROW_HEIGHT: f32 = 30.0;
/// The vertical breathing room between rows so adjacent action buttons
/// never touch. The buttons' natural height (~34px) must stay below the
/// row height or the extra space collapses into the buttons.
const ROW_GAP: f32 = 10.0;

/// The four panel list states (JFX `ElementsView` tabs).
pub struct PanelLists {
    /// The functions tab.
    pub functions: Entity<ListState<FunctionsDelegate>>,
    /// The axes tab.
    pub axes: Entity<ListState<AxesDelegate>>,
    /// The spaces tab.
    pub spaces: Entity<ListState<SpacesDelegate>>,
    /// The descriptions tab.
    pub descriptions: Entity<ListState<DescriptionsDelegate>>,
}

impl PanelLists {
    /// Creates the four list states.
    pub fn new(window: &mut Window, cx: &mut Context<GrinView>) -> Self {
        Self {
            functions: new_list(&mut *window, &mut *cx, FunctionsDelegate::new()),
            axes: new_list(&mut *window, &mut *cx, AxesDelegate::new()),
            spaces: new_list(&mut *window, &mut *cx, SpacesDelegate::new()),
            descriptions: new_list(&mut *window, &mut *cx, DescriptionsDelegate::new()),
        }
    }

    /// Collects the row snapshots for the four lists from the model.
    pub fn rows(model: &ConcatenationCanvasModel, canvas: &Entity<CanvasState>) -> PanelRows {
        PanelRows {
            functions: model
                .cartesian_spaces
                .iter()
                .flat_map(|space| &space.functions)
                .map(|function| FunctionRow {
                    name: function.name.clone().into(),
                    color: to_hsla(function.function_color),
                    line_size: function.line_size,
                    selected: false,
                    canvas: canvas.clone(),
                    function: function.clone(),
                })
                .collect(),
            axes: model
                .axes()
                .iter()
                .map(|axis| AxisRow {
                    name: axis.name.clone().into(),
                    selected: false,
                    canvas: canvas.clone(),
                    axis: axis.clone(),
                })
                .collect(),
            spaces: model
                .cartesian_spaces
                .iter()
                .map(|space| SpaceRow {
                    name: space.name.clone().into(),
                    show_grid: space.is_show_grid,
                    selected: false,
                    canvas: canvas.clone(),
                    space: space.clone(),
                })
                .collect(),
            descriptions: model
                .cartesian_spaces
                .iter()
                .flat_map(|space| {
                    space
                        .descriptions
                        .iter()
                        .map(move |description| description_row(description, space, canvas))
                })
                .collect(),
        }
    }

    /// Replaces every delegate's rows (the originals bind the list views to
    /// the observable model lists).
    pub fn refresh(&mut self, rows: PanelRows, cx: &mut App) {
        let PanelRows {
            functions,
            axes,
            spaces,
            descriptions,
        } = rows;
        self.functions.update(cx, |list, ctx| {
            list.delegate_mut().set_rows(functions);
            ctx.notify();
        });
        self.axes.update(cx, |list, ctx| {
            list.delegate_mut().set_rows(axes);
            ctx.notify();
        });
        self.spaces.update(cx, |list, ctx| {
            list.delegate_mut().set_rows(spaces);
            ctx.notify();
        });
        self.descriptions.update(cx, |list, ctx| {
            list.delegate_mut().set_rows(descriptions);
            ctx.notify();
        });
    }
}

/// The row snapshots handed from the model to [`PanelLists::refresh`].
pub struct PanelRows {
    /// The functions tab rows.
    pub functions: Vec<FunctionRow>,
    /// The axes tab rows.
    pub axes: Vec<AxisRow>,
    /// The spaces tab rows.
    pub spaces: Vec<SpaceRow>,
    /// The descriptions tab rows.
    pub descriptions: Vec<DescriptionRow>,
}

/// Creates one list state.
fn new_list<D: ListDelegate>(
    window: &mut Window,
    cx: &mut Context<GrinView>,
    delegate: D,
) -> Entity<ListState<D>> {
    cx.new(move |cx| ListState::new(delegate, window, cx))
}

/// Builds the elements panel: the tab strip plus the selected list.
pub fn panel_view(
    lists: &PanelLists,
    selected_tab: usize,
    view: Entity<GrinView>,
    cx: &App,
) -> impl IntoElement {
    let list = match selected_tab {
        1 => List::new(&lists.axes).size_full().into_any_element(),
        2 => List::new(&lists.spaces).size_full().into_any_element(),
        3 => List::new(&lists.descriptions)
            .size_full()
            .into_any_element(),
        _ => List::new(&lists.functions).size_full().into_any_element(),
    };
    v_flex()
        .w(px(PANEL_WIDTH))
        .h_full()
        .border_l_1()
        .border_color(cx.theme().border)
        .child(
            TabBar::new("panel-tabs")
                .selected_index(selected_tab)
                .on_click({
                    let view = view.clone();
                    move |ix: &usize, _: &mut Window, cx: &mut App| {
                        view.update(cx, |v, _| v.panel_tab = *ix);
                    }
                })
                .children(
                    ["Functions", "Axes", "Spaces", "Descriptions"]
                        .iter()
                        .map(|tab| Tab::new().label(*tab)),
                ),
        )
        .child(div().flex_1().child(list))
}

/// One functions-list row (JFX `FunctionListView` cell, left part: the color
/// swatch and the name; the row buttons land with the list controller port).
#[derive(Clone)]
pub struct FunctionRow {
    name: SharedString,
    color: Hsla,
    line_size: f64,
    selected: bool,
    /// The canvas the row actions drive (JFX the list controller).
    canvas: Entity<CanvasState>,
    /// The function the row actions drive (JFX the list cell `item`).
    function: ConcatenationFunction,
}

impl Selectable for FunctionRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl IntoElement for FunctionRow {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        // Fixed identity lane (swatch), flexible name, fixed trailing lane of
        // icon actions: the JFX row's Copy / Edit / Delete buttons.
        let copy_canvas = self.canvas.clone();
        let copy_function = self.function.clone();
        let edit_canvas = self.canvas.clone();
        let edit_function = self.function.clone();
        let delete_canvas = self.canvas.clone();
        let delete_function = self.function.clone();
        h_flex()
            .h(px(ROW_HEIGHT + ROW_GAP))
            .px_2()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w_4()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(15.0))
                            .h(px(self.line_size.max(1.0) as f32))
                            .bg(self.color),
                    ),
            )
            .child(div().flex_1().min_w_0().truncate().child(self.name))
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .flex_shrink_0()
                    .child(
                        Button::new("function-row-copy")
                            .ghost()
                            .icon(Icon::new(IconName::Copy))
                            .tooltip("Copy")
                            .on_click(move |_, window, cx: &mut App| {
                                copy_function::open(
                                    copy_canvas.clone(),
                                    &copy_function,
                                    window,
                                    cx,
                                );
                            }),
                    )
                    .child(
                        Button::new("function-row-edit")
                            .ghost()
                            .icon(Icon::new(IconName::Pencil))
                            .tooltip("Edit")
                            .on_click(move |_, window, cx: &mut App| {
                                change_function::open(
                                    edit_canvas.clone(),
                                    &edit_function,
                                    window,
                                    cx,
                                );
                            }),
                    )
                    .child(
                        Button::new("function-row-delete")
                            .danger()
                            .icon(Icon::new(IconName::Trash))
                            .tooltip("Delete")
                            .on_click(move |_, _, cx: &mut App| {
                                delete_canvas.update(cx, |s, _| {
                                    let mut service = FunctionCanvasService::new(&mut s.model);
                                    service.delete_function(&delete_function);
                                });
                            }),
                    ),
            )
    }
}

/// One axes-list row (JFX `AxisListView` cell).
#[derive(Clone)]
pub struct AxisRow {
    name: SharedString,
    selected: bool,
    /// The canvas the row action drives (JFX the list controller).
    canvas: Entity<CanvasState>,
    /// The axis the row action drives (JFX the list cell `item`).
    axis: ConcatenationAxis,
}

impl Selectable for AxisRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl IntoElement for AxisRow {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let canvas = self.canvas.clone();
        let axis = self.axis.clone();
        h_flex()
            .h(px(ROW_HEIGHT + ROW_GAP))
            .px_2()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w_4()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::Axis3d)),
            )
            .child(div().flex_1().min_w_0().truncate().child(self.name))
            .child(
                h_flex().gap_1().items_center().flex_shrink_0().child(
                    Button::new("axis-row-edit")
                        .ghost()
                        .icon(Icon::new(IconName::Pencil))
                        .tooltip("Edit")
                        .on_click(move |_, window, cx: &mut App| {
                            change_axis::open(canvas.clone(), &axis, window, cx);
                        }),
                ),
            )
    }
}

/// One spaces-list row (JFX `CartesianListView` cell).
#[derive(Clone)]
pub struct SpaceRow {
    name: SharedString,
    show_grid: bool,
    selected: bool,
    /// The canvas the row actions drive (JFX the list controller).
    canvas: Entity<CanvasState>,
    /// The space the row actions drive (JFX the list cell `item`).
    space: CartesianSpace,
}

impl Selectable for SpaceRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl IntoElement for SpaceRow {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        // The grid toggle takes effect immediately, so it is a controlled
        // Switch; the JFX Copy / Edit / Delete buttons become icon actions.
        let grid_canvas = self.canvas.clone();
        let grid_name = self.space.name.clone();
        let copy_canvas = self.canvas.clone();
        let copy_space = self.space.clone();
        let edit_canvas = self.canvas.clone();
        let edit_space = self.space.clone();
        let delete_canvas = self.canvas.clone();
        let delete_space = self.space.clone();
        h_flex()
            .h(px(ROW_HEIGHT + ROW_GAP))
            .px_2()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w_4()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::ChartScatter)),
            )
            .child(div().flex_1().min_w_0().truncate().child(self.name))
            .child(
                Switch::new("space-row-grid")
                    .checked(self.show_grid)
                    .label("Grid")
                    .on_click(move |checked, _, cx: &mut App| {
                        // The space name is the list's identity column; the
                        // model holds no other stable id.
                        grid_canvas.update(cx, |s, ctx| {
                            if let Some(space) = s
                                .model
                                .cartesian_spaces
                                .iter_mut()
                                .find(|space| space.name == grid_name)
                            {
                                space.is_show_grid = *checked;
                            }
                            ctx.notify();
                        });
                    }),
            )
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .flex_shrink_0()
                    .child(
                        Button::new("space-row-copy")
                            .ghost()
                            .icon(Icon::new(IconName::Copy))
                            .tooltip("Copy")
                            .on_click(move |_, window, cx: &mut App| {
                                change_space::open_copy(
                                    copy_canvas.clone(),
                                    &copy_space,
                                    window,
                                    cx,
                                );
                            }),
                    )
                    .child(
                        Button::new("space-row-edit")
                            .ghost()
                            .icon(Icon::new(IconName::Pencil))
                            .tooltip("Edit")
                            .on_click(move |_, window, cx: &mut App| {
                                change_space::open_change(
                                    edit_canvas.clone(),
                                    &edit_space,
                                    window,
                                    cx,
                                );
                            }),
                    )
                    .child(
                        Button::new("space-row-delete")
                            .danger()
                            .icon(Icon::new(IconName::Trash))
                            .tooltip("Delete")
                            .on_click(move |_, _, cx: &mut App| {
                                delete_canvas.update(cx, |s, _| {
                                    let mut service = CartesianCanvasService::new(&mut s.model);
                                    service.delete_cartesian_space(&delete_space);
                                });
                            }),
                    ),
            )
    }
}

/// One descriptions-list row (JFX `DescriptionListView` cell): the text in
/// its own font and color.
#[derive(Clone)]
pub struct DescriptionRow {
    text: SharedString,
    color: Hsla,
    font: FontInfo,
    selected: bool,
    /// The canvas the row action drives (JFX the list controller).
    canvas: Entity<CanvasState>,
    /// The space the description belongs to (JFX the list cell space).
    space: CartesianSpace,
    /// The description the row action drives (JFX the list cell `item`).
    description: Description,
}

impl Selectable for DescriptionRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl IntoElement for DescriptionRow {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let canvas = self.canvas.clone();
        let space = self.space.clone();
        let description = self.description.clone();
        h_flex()
            .h(px(ROW_HEIGHT + ROW_GAP))
            .px_2()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w_4()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::Type)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(self.font.family.clone())
                    .text_size(px(self.font.size as f32))
                    .text_color(self.color)
                    .child(self.text),
            )
            .child(
                h_flex().gap_1().items_center().flex_shrink_0().child(
                    Button::new("description-row-edit")
                        .ghost()
                        .icon(Icon::new(IconName::Pencil))
                        .tooltip("Edit")
                        .on_click(move |_, window, cx: &mut App| {
                            change_description::open_update(
                                canvas.clone(),
                                &space,
                                &description,
                                window,
                                cx,
                            );
                        }),
                ),
            )
    }
}

fn description_row(
    description: &Description,
    space: &CartesianSpace,
    canvas: &Entity<CanvasState>,
) -> DescriptionRow {
    DescriptionRow {
        text: description.text.clone().into(),
        color: to_hsla(description.color),
        font: description.font.clone(),
        selected: false,
        canvas: canvas.clone(),
        space: space.clone(),
        description: description.clone(),
    }
}

/// Muted empty-state hint naming the next action (design guide: an empty
/// state explains what to do).
fn empty_state(cx: &App, text: &str) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .px_4()
        .text_center()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text.to_string())
}

/// The functions-list delegate.
#[derive(Default)]
pub struct FunctionsDelegate {
    rows: Vec<FunctionRow>,
    selected_index: Option<IndexPath>,
}

impl FunctionsDelegate {
    /// Creates the empty delegate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the rows.
    pub fn set_rows(&mut self, rows: Vec<FunctionRow>) {
        self.rows = rows;
    }
}

impl ListDelegate for FunctionsDelegate {
    type Item = FunctionRow;

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        empty_state(cx, "No functions yet — add one from the Chart tab")
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        self.rows.get(ix.row).cloned()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected_index = ix;
    }
}

/// The axes-list delegate.
#[derive(Default)]
pub struct AxesDelegate {
    rows: Vec<AxisRow>,
    selected_index: Option<IndexPath>,
}

impl AxesDelegate {
    /// Creates the empty delegate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the rows.
    pub fn set_rows(&mut self, rows: Vec<AxisRow>) {
        self.rows = rows;
    }
}

impl ListDelegate for AxesDelegate {
    type Item = AxisRow;

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        empty_state(cx, "No axes yet")
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        self.rows.get(ix.row).cloned()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected_index = ix;
    }
}

/// The spaces-list delegate.
#[derive(Default)]
pub struct SpacesDelegate {
    rows: Vec<SpaceRow>,
    selected_index: Option<IndexPath>,
}

impl SpacesDelegate {
    /// Creates the empty delegate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the rows.
    pub fn set_rows(&mut self, rows: Vec<SpaceRow>) {
        self.rows = rows;
    }
}

impl ListDelegate for SpacesDelegate {
    type Item = SpaceRow;

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        empty_state(cx, "No spaces yet")
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        self.rows.get(ix.row).cloned()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected_index = ix;
    }
}

/// The descriptions-list delegate.
#[derive(Default)]
pub struct DescriptionsDelegate {
    rows: Vec<DescriptionRow>,
    selected_index: Option<IndexPath>,
}

impl DescriptionsDelegate {
    /// Creates the empty delegate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the rows.
    pub fn set_rows(&mut self, rows: Vec<DescriptionRow>) {
        self.rows = rows;
    }
}

impl ListDelegate for DescriptionsDelegate {
    type Item = DescriptionRow;

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        empty_state(cx, "No descriptions yet")
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        self.rows.get(ix.row).cloned()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected_index = ix;
    }
}
