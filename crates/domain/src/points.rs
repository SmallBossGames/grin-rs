//! Point-adding modes and the file-check event bus
//! (C# `Grin.Domain.Points`).

use crate::models::Point;
use std::sync::Mutex;

/// How the read points are added to the canvas
/// (C# `AddFunctionsMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddFunctionsMode {
    /// Merge the functions into one cartesian space.
    AddToOneCartesianSpace,
    /// Create one cartesian space per function.
    AddToNewCartesianSpaces,
}

/// Fired when a file's points are read and ready to be added
/// (C# `FileCheckedEvent` record).
#[derive(Debug, Clone, PartialEq)]
pub struct FileCheckedEvent {
    /// The read points, one list per function.
    pub points: Vec<Vec<Point>>,
    /// How the points should be added.
    pub add_functions_mode: AddFunctionsMode,
}

type Handler = Box<dyn Fn(&FileCheckedEvent) + Send + Sync>;

static HANDLERS: Mutex<Vec<Handler>> = Mutex::new(Vec::new());

/// A simple global event bus for file-check events (C# static `EventBus`).
///
/// Handlers run while the bus lock is held; they must not subscribe or fire
/// re-entrantly.
#[derive(Debug, Clone, Copy, Default)]
pub struct EventBus;

impl EventBus {
    /// Subscribes a handler to file-check events.
    pub fn subscribe(handler: impl Fn(&FileCheckedEvent) + Send + Sync + 'static) {
        let mut handlers = HANDLERS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        handlers.push(Box::new(handler));
    }

    /// Fires the event at every subscribed handler (C# `EventBus.Fire`).
    pub fn fire(ev: &FileCheckedEvent) {
        let handlers = HANDLERS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for handler in handlers.iter() {
            handler(ev);
        }
    }
}
