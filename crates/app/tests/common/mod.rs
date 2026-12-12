//! Synchronous test-window fixture mounting the same Base `Root` the production
//! entry point uses (mirrors the gpui-kit crate's own test fixture).
#![allow(dead_code)]
use gpui_kit::{
    App, Context, Entity, Pixels, Render, Size, TestAppContext, Window, WindowHandle, base::Root,
};

/// Opens a deterministic test window of `size` around `build`, returning the
/// window handle and the built content entity.
pub fn open_window<V: Render>(
    cx: &mut TestAppContext,
    size: Size<Pixels>,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> (WindowHandle<Root>, Entity<V>) {
    let mut content = None;
    let build = |window: &mut Window, cx: &mut Context<Root>| {
        let view = build(window, cx);
        content = Some(view.clone());
        Root::new(view, window, cx)
    };
    let window = cx.open_window(size, build);
    (window, content.expect("the window ran its builder"))
}
