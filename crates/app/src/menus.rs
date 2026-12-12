//! The menu bar (JFX `CanvasMenuBar`): owned menus registered in the global
//! state before `AppMenuBar` is built.

use gpui_kit::{App, OwnedMenu, OwnedMenuItem, SharedString, base::GlobalState};

use crate::actions::{CleanAllCanvas, OpenChart, SaveChartAs};

/// Registers the application menus (JFX `CanvasMenuBar`: File and Canvas).
pub fn init_menus(cx: &mut App) {
    GlobalState::global_mut(cx).set_app_menus(vec![
        OwnedMenu {
            name: SharedString::from("File"),
            items: vec![
                OwnedMenuItem::Action {
                    name: "Save as...".into(),
                    action: Box::new(SaveChartAs),
                    os_action: None,
                    checked: false,
                    disabled: false,
                },
                OwnedMenuItem::Action {
                    name: "Open".into(),
                    action: Box::new(OpenChart),
                    os_action: None,
                    checked: false,
                    disabled: false,
                },
            ],
            disabled: false,
        },
        OwnedMenu {
            name: SharedString::from("Canvas"),
            items: vec![OwnedMenuItem::Action {
                name: "Clean all".into(),
                action: Box::new(CleanAllCanvas),
                os_action: None,
                checked: false,
                disabled: false,
            }],
            disabled: false,
        },
    ]);
}
