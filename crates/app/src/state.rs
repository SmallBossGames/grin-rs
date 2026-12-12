//! Canvas UI state: the domain model plus the transient interaction state
//! the originals keep in `EditModeViewModel`, `ConcatenationCanvasViewModel`
//! and the mouse handlers.

use std::collections::HashMap;

use gpui_kit::{Pixels, Point, Size};
use grin_domain::{
    canvas::{
        ConcatenationCanvasModel, DraggedSettings, EditMode, MoveSettings, SelectionSettings,
        TraceSettings,
    },
    models::Point as DomainPoint,
};

/// Axis identity across frames: (space index, x-axis flag), the `is_x` flag
/// of `find_located_axis` (`true` for the x axis).
///
/// The C# original keys the pan settings by the axis object reference;
/// indices are the Rust equivalent and are only read between frames in which
/// no structural mutation happens.
pub type AxisKey = (usize, bool);

/// The state of the canvas view.
#[derive(Clone)]
pub struct CanvasState {
    /// The domain model (spaces, functions, axes, descriptions).
    pub model: ConcatenationCanvasModel,
    /// The current edit mode (C# `EditModeViewModel.CurrentEditMode`).
    pub edit_mode: EditMode,
    /// The open canvas context menu (JFX `CartesianCanvasContextMenu`);
    /// `None` while the menu is hidden.
    pub context_menu: Option<ContextMenuSettings>,
    /// Selected functions as (space index, function index) pairs
    /// (C# `ConcatenationCanvasViewModel.SelectedFunctions`).
    ///
    /// The C# original holds function references; the selection is cleared on
    /// every canvas press, so an index can never outlive the selection that
    /// uses it.
    pub selected_functions: Vec<(usize, usize)>,
    /// Selected descriptions as (space index, description index) pairs.
    pub selected_descriptions: Vec<(usize, usize)>,
    /// Rectangle selection state (Scale mode).
    pub selection: SelectionSettings,
    /// Trace state (Edit mode).
    pub trace: Option<TraceSettings>,
    /// Move state (Move mode).
    pub move_settings: Option<MoveSettings>,
    /// Pan state per axis (View mode; C# `DraggedHandler.currentCanvasSettings`).
    pub dragged: HashMap<AxisKey, DraggedSettings>,
    /// The canvas size in pixels, updated on layout.
    pub canvas_size: Size<Pixels>,
    /// The canvas origin in window coordinates, updated on layout; mouse
    /// events arrive window-relative and are converted with it.
    pub canvas_origin: Point<Pixels>,
}

impl CanvasState {
    /// Creates the empty state with view mode active, like the original
    /// startup (the C# `EditModeViewModel` starts on `View`).
    pub fn new() -> Self {
        CanvasState {
            model: ConcatenationCanvasModel::default(),
            edit_mode: EditMode::View,
            context_menu: None,
            selected_functions: Vec::new(),
            selected_descriptions: Vec::new(),
            selection: SelectionSettings::default(),
            trace: None,
            move_settings: None,
            dragged: HashMap::new(),
            canvas_size: gpui_kit::size(gpui_kit::px(0.0), gpui_kit::px(0.0)),
            canvas_origin: gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)),
        }
    }

    /// Whether the function at the given indices is selected.
    pub fn is_function_selected(&self, space_ix: usize, function_ix: usize) -> bool {
        self.selected_functions.contains(&(space_ix, function_ix))
    }

    /// Whether the description at the given indices is selected.
    pub fn is_description_selected(&self, space_ix: usize, description_ix: usize) -> bool {
        self.selected_descriptions
            .contains(&(space_ix, description_ix))
    }

    /// Unselects all functions (canvas press; the description selection
    /// survives, matching grin-javafx).
    pub fn unselect_functions(&mut self) {
        self.selected_functions.clear();
    }
}

impl Default for CanvasState {
    fn default() -> Self {
        Self::new()
    }
}

/// The open context menu (JFX `CartesianCanvasContextMenu.showForMain` /
/// `showForAxis`).
#[derive(Debug, Clone)]
pub struct ContextMenuSettings {
    /// The press position in canvas-local pixels (the JFX menu anchor).
    pub point: DomainPoint,
    /// The axis under the press, when the press landed on an axis strip
    /// (the axis menu variant).
    pub axis: Option<AxisKey>,
    /// Whether the "Description for..." submenu is showing (the JFX `Menu`).
    pub submenu: bool,
}
