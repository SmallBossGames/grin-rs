//! GrIn chart viewer UI, built with GPUI and gpui-kit.
//!
//! The window hosts the menu bar and toolbar on top, the cartesian canvas in
//! the center and the elements panel (functions / axes / spaces / descriptions)
//! on the right — mirroring the original JavaFX layout.

pub mod actions;
pub mod canvas;
pub mod dialogs;
pub mod launcher;
pub mod menus;
pub mod panel;
pub mod state;
pub mod toolbar;

use gpui_kit::{
    App, Bounds, Entity, MouseButton, Pixels, Render, Role, SharedString, Size, Subscription,
    TestSupportExt, TitlebarOptions, Window, WindowBounds, WindowOptions,
    component::menu::AppMenuBar, div, prelude::*, px, size,
};

use crate::{
    actions::{CleanAllCanvas, OpenChart, SaveChartAs},
    panel::PanelLists,
    state::CanvasState,
};

/// Original window geometry: 800×600 with a 600×500 minimum
/// (`grin-javafx` `GrinApplication`).
const WINDOW_SIZE: Size<Pixels> = size(px(800.0), px(600.0));
const WINDOW_MIN_SIZE: Size<Pixels> = size(px(600.0), px(500.0));

/// Starts the GrIn application: initializes gpui-kit, registers the menus,
/// opens the main window and runs the event loop until it closes.
pub fn run() {
    gpui_kit::application()
        // The full icon bundle: the default subset omits icons the modes
        // toolbar needs (mouse-pointer-2, move, pencil).
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            menus::init_menus(cx);
            // JFX `GrinApplication.init`: the config parse happens before the
            // window; an invalid argument list exits here.
            let config = launcher::config_from_env();
            gpui_kit::open_window(window_options(cx), cx, move |window, cx| {
                let view = cx.new(|cx| GrinView::new(window, cx));
                register_actions(cx, &view);
                // JFX `GrinApplication.start`: charts load right after show.
                if let Some(config) = &config {
                    let canvas = view.read(cx).canvas_state().clone();
                    launcher::load_and_show_charts(config, &canvas, cx);
                }
                view
            })
            .detach_and_log_err(cx);
        });
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            WINDOW_SIZE,
            cx,
        ))),
        window_min_size: Some(WINDOW_MIN_SIZE),
        titlebar: Some(TitlebarOptions {
            title: Some(SharedString::from("GrIn")),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Registers the handlers for the menu-bar actions (JFX `CanvasMenuBar` items
/// invoke the controller; the port routes them through actions so the same
/// handler can later back a keybinding).
pub fn register_actions(cx: &mut App, view: &Entity<GrinView>) {
    cx.on_action({
        let view = view.clone();
        move |_: &CleanAllCanvas, cx: &mut App| {
            view.update(cx, |v, ctx| {
                v.canvas_state.update(ctx, |s, ctx| {
                    s.model.cartesian_spaces.clear();
                    ctx.notify();
                });
            });
        }
    });
    cx.on_action({
        let view = view.clone();
        move |_: &SaveChartAs, cx: &mut App| {
            let canvas = view.read(cx).canvas_state().clone();
            let receiver = cx.prompt_for_new_path(std::path::Path::new("."), None);
            drop(cx.spawn(async move |cx| {
                let Ok(Ok(Some(path))) = receiver.await else {
                    return;
                };
                let spaces = canvas.update(cx, |s, _| s.model.cartesian_spaces.clone());
                // The JFX loader lets IO and serialization errors escape to
                // the console; the port logs them the same way.
                if let Err(error) = grin_domain::canvas::project::ProjectLoader
                    .save(path.display().to_string().as_str(), &spaces)
                {
                    eprintln!("chart save failed: {error}");
                }
                cx.refresh();
            }));
        }
    });
    cx.on_action({
        let view = view.clone();
        move |_: &OpenChart, cx: &mut App| {
            let canvas = view.read(cx).canvas_state().clone();
            let receiver = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: None,
            });
            drop(cx.spawn(async move |cx| {
                let Ok(Ok(Some(paths))) = receiver.await else {
                    return;
                };
                let Some(path) = paths.first() else {
                    return;
                };
                // replaceAll: the loaded spaces replace the model's (JFX
                // `ConcatenationCanvasController.replaceAll`).
                match grin_domain::canvas::project::ProjectLoader
                    .load_spaces(path.display().to_string().as_str())
                {
                    Ok(spaces) => {
                        canvas.update(cx, |s, ctx| {
                            s.model.cartesian_spaces = spaces;
                            ctx.notify();
                        });
                        cx.refresh();
                    }
                    Err(error) => eprintln!("chart load failed: {error}"),
                }
            }));
        }
    });
}

/// The main application view (JFX `ConcatenationView`: menu bar and toolbar on
/// top, canvas in the center, elements panel on the right).
pub struct GrinView {
    canvas_state: Entity<CanvasState>,
    menu_bar: Entity<AppMenuBar>,
    lists: PanelLists,
    /// The selected toolbar tab (JFX `CanvasToolBar` selection).
    pub toolbar_tab: usize,
    /// The selected panel tab (JFX `ElementsView` selection).
    pub(crate) panel_tab: usize,
    _subscriptions: Vec<Subscription>,
}

impl GrinView {
    /// The canvas state entity (tests seed the model through it).
    pub fn canvas_state(&self) -> &Entity<CanvasState> {
        &self.canvas_state
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let canvas_state = cx.new(|_| CanvasState::new());
        let menu_bar = AppMenuBar::new(cx);
        let lists = PanelLists::new(window, cx);
        // Canvas-state changes (normalize, interactions) re-render the view so
        // the canvas repaints and the panel rows refresh.
        let subscriptions = vec![cx.observe(&canvas_state, |_, _, cx| cx.notify())];
        Self {
            canvas_state,
            menu_bar,
            lists,
            toolbar_tab: 0,
            panel_tab: 0,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for GrinView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let state = self.canvas_state.clone();
        // Rebuild the panel rows from the model before rendering (the originals
        // bind the list views to the observable model lists).
        let rows = PanelLists::rows(&self.canvas_state.read(cx).model, &self.canvas_state);
        self.lists.refresh(rows, cx);
        div()
            .id("grin-root")
            .size_full()
            .flex()
            .flex_col()
            .role(Role::Application)
            .test_support()
            // The menu bar fills its slot by design (gpui-component
            // `AppMenuBar` is `size_full`), so it gets a fixed-height row.
            .child(div().flex_none().h(px(32.0)).child(self.menu_bar.clone()))
            .child(toolbar::toolbar_view(
                state.clone(),
                self.toolbar_tab,
                view.clone(),
                cx,
            ))
            .child({
                // The context menu overlay floats above the canvas element.
                let menu = canvas::context_menu::menu_view(&state, cx);
                let host = canvas_host(state.clone()).child(canvas::element::canvas_element(state));
                let host = match menu {
                    Some(menu) => host.child(menu),
                    None => host,
                };
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .child(host)
                    .child(panel::panel_view(&self.lists, self.panel_tab, view, cx))
            })
    }
}

/// The canvas host div with the mouse interactions (JFX `ConcatenationCanvas`
/// wires its press, drag, release and scroll handlers).
fn canvas_host(state: Entity<CanvasState>) -> gpui_kit::Div {
    div()
        .flex_1()
        .relative()
        // The canvas paints in window space; clip it to the host so
        // zoomed-out curves cannot spill over the toolbar or panel.
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, {
            let state = state.clone();
            move |event, _: &mut Window, cx: &mut App| {
                canvas::interactions::on_mouse_down(&state, event, cx);
            }
        })
        .on_mouse_down(MouseButton::Right, {
            let state = state.clone();
            move |event, _: &mut Window, cx: &mut App| {
                canvas::interactions::on_mouse_down(&state, event, cx);
            }
        })
        .on_mouse_move({
            let state = state.clone();
            move |event, _: &mut Window, cx: &mut App| {
                canvas::interactions::on_mouse_move(&state, event, cx);
            }
        })
        .on_mouse_up(MouseButton::Left, {
            let state = state.clone();
            move |event, _: &mut Window, cx: &mut App| {
                canvas::interactions::on_mouse_up(&state, event, cx);
            }
        })
        .on_scroll({
            let state = state.clone();
            move |event, _: &mut Window, cx: &mut App| {
                canvas::interactions::on_scroll(&state, event, cx);
            }
        })
}
