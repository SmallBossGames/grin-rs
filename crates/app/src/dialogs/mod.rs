//! The modal dialogs (JFX modal views).
//!
//! Every modal is a `Dialog` opened on the current window; the design guides
//! keep dialogs to focused forms and one layer at a time.
pub mod add_function;
pub mod change_axis;
pub mod change_description;
pub mod change_function;
pub mod change_space;
pub(crate) mod common;
pub mod copy_function;
pub mod localize;
pub mod math;
