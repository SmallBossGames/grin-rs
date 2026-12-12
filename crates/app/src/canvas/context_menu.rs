//! The canvas context menu (JFX `CartesianCanvasContextMenu`): the axis menu
//! (On/Off Grid, Change Axis, Hide all functions) and the background menu
//! (Add function, Description for... submenu over the spaces).

use gpui_kit::{
    App, Entity, SharedString, Window,
    component::{
        ActiveTheme as _,
        button::{Button, ButtonVariants as _},
    },
    div,
    prelude::*,
    px,
};

use crate::{
    canvas::interactions::transformer_for,
    dialogs::{add_function, change_axis, change_description},
    state::{AxisKey, CanvasState},
};

/// Toggles the grid of the space under the axis menu (JFX `On/Off Grid`).
pub fn toggle_grid(state: &Entity<CanvasState>, axis: AxisKey, cx: &mut App) {
    state.update(cx, |s, ctx| {
        s.model.cartesian_spaces[axis.0].is_show_grid =
            !s.model.cartesian_spaces[axis.0].is_show_grid;
        ctx.notify();
    });
}

/// Hides every function of the space under the axis menu (JFX `Спрятать все
/// функции`).
pub fn hide_all_functions(state: &Entity<CanvasState>, axis: AxisKey, cx: &mut App) {
    state.update(cx, |s, ctx| {
        for function in &mut s.model.cartesian_spaces[axis.0].functions {
            function.is_hide = true;
        }
        ctx.notify();
    });
}

/// Opens the change-axis modal for the axis under the press (JFX
/// `Change Axis`).
pub fn open_change_axis(
    state: &Entity<CanvasState>,
    axis: AxisKey,
    window: &mut Window,
    cx: &mut App,
) {
    let target = state.read(cx).model.cartesian_spaces[axis.0].clone();
    let axis = if axis.1 {
        &target.y_axis
    } else {
        &target.x_axis
    };
    change_axis::open(state.clone(), axis, window, cx);
}

/// Opens the add-description modal for the chosen space at the press pixel
/// (JFX `Description for...`). The press pixel becomes the description
/// pointer through the space's own pixel-to-unit transform; the JFX original
/// stores the raw pixel as the pointer, which its drawer never reads.
pub fn open_description_for(
    state: &Entity<CanvasState>,
    space_ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> Option<Entity<crate::dialogs::change_description::ChangeDescriptionState>> {
    let (space, point) = state.update(cx, |s, ctx| {
        let point = s.context_menu.as_ref().map(|menu| menu.point);
        let space = s.model.cartesian_spaces[space_ix].clone();
        s.context_menu = None;
        ctx.notify();
        (space, point)
    });
    let point = point?;
    let (x, y) = state.update(cx, |s, _| {
        let transformer = transformer_for(s);
        (
            transformer.transform_pixel_to_units(
                point.x,
                &space.x_axis.scale_properties,
                space.x_axis.direction,
            ),
            transformer.transform_pixel_to_units(
                point.y,
                &space.y_axis.scale_properties,
                space.y_axis.direction,
            ),
        )
    });
    Some(change_description::open_create(
        state.clone(),
        &space,
        x,
        y,
        window,
        cx,
    ))
}

/// Shows the "Description for..." submenu (JFX the `Menu` item).
pub fn open_submenu(state: &Entity<CanvasState>, cx: &mut App) {
    state.update(cx, |s, ctx| {
        if let Some(menu) = s.context_menu.as_mut() {
            menu.submenu = true;
        }
        ctx.notify();
    });
}

/// Closes the menu (JFX `hide`).
pub fn hide(state: &Entity<CanvasState>, cx: &mut App) {
    state.update(cx, |s, ctx| {
        s.context_menu = None;
        ctx.notify();
    });
}

/// Builds the menu column for the open menu, or `None` while it is hidden.
pub fn menu_view(state: &Entity<CanvasState>, cx: &mut App) -> Option<gpui_kit::AnyElement> {
    let menu = state.read(cx).context_menu.clone()?;
    let rows: Vec<gpui_kit::AnyElement> = if menu.submenu {
        let rows: Vec<_> = state
            .read(cx)
            .model
            .cartesian_spaces
            .iter()
            .enumerate()
            .map(|(space_ix, space)| {
                let state = state.clone();
                let name = space.name.clone();
                menu_item(
                    ("context-menu-space", space_ix),
                    name.into(),
                    move |_, window, cx| {
                        open_description_for(&state, space_ix, window, cx);
                    },
                )
            })
            .collect();
        rows
    } else if let Some(axis) = menu.axis {
        let grid_state = state.clone();
        let axis_state = state.clone();
        let hide_state = state.clone();
        vec![
            menu_item(
                "context-menu-grid",
                SharedString::from("On/Off Grid"),
                move |_, _, cx| {
                    toggle_grid(&grid_state, axis, cx);
                    hide(&grid_state, cx);
                },
            ),
            menu_item(
                "context-menu-change-axis",
                SharedString::from("Change Axis"),
                move |_, window, cx| {
                    open_change_axis(&axis_state, axis, window, cx);
                    hide(&axis_state, cx);
                },
            ),
            menu_item(
                "context-menu-hide-all",
                SharedString::from("Спрятать все функции"),
                move |_, _, cx| {
                    hide_all_functions(&hide_state, axis, cx);
                    hide(&hide_state, cx);
                },
            ),
        ]
    } else {
        let add_state = state.clone();
        let submenu_state = state.clone();
        vec![
            menu_item(
                "context-menu-add-function",
                SharedString::from("Add function"),
                move |_, window, cx| {
                    add_function::open(add_state.clone(), window, cx);
                    hide(&add_state, cx);
                },
            ),
            menu_item(
                "context-menu-description",
                SharedString::from("Description for..."),
                move |_, _, cx| {
                    open_submenu(&submenu_state, cx);
                },
            ),
        ]
    };

    let title = if menu.submenu {
        SharedString::from("Description for...")
    } else {
        SharedString::from("Canvas")
    };
    Some(
        div()
            .absolute()
            .left(px(menu.point.x as f32))
            .top(px(menu.point.y as f32))
            .bg(cx.theme().colors.background)
            .border_1()
            .border_color(cx.theme().colors.border)
            .rounded(px(4.0))
            .py_1()
            .min_w(px(200.0))
            .child(
                div()
                    .px_2()
                    .pb_1()
                    .text_color(cx.theme().colors.muted)
                    .child(title),
            )
            .children(rows)
            .into_any_element(),
    )
}

/// One menu row: a full-width button.
fn menu_item(
    id: impl Into<gpui_kit::ElementId>,
    label: SharedString,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    Button::new(id)
        .label(label)
        .ghost()
        .w_full()
        .on_click(on_click)
        .into_any_element()
}
