//! Application commands.
//!
//! The originals invoke their canvas operations directly from the toolbar
//! buttons (grin-javafx `*ToolBar` views), and the port keeps that split:
//! only the menu-bar items are actions, and every action below has a handler
//! registered on the main view.

use gpui_kit::actions;

actions!(
    grin,
    [
        /// Canvas → Clean all (JFX `CanvasMenuBar` "Clean all").
        CleanAllCanvas,
        /// File → Save as... (JFX `CanvasProjectLoader.save`).
        SaveChartAs,
        /// File → Open (JFX `CanvasProjectLoader.load`).
        OpenChart,
    ]
);
