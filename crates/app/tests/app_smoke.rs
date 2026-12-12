mod common;

use gpui_kit::{AppContext, TestAppContext, px, size, test::TestWindowExt};

/// Smoke test: the production `GrinView` renders in a headless window and
/// fills it.
#[gpui_kit::test]
fn grin_view_renders(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, _view) = common::open_window(cx, size(px(800.0), px(600.0)), |window, cx| {
        cx.new(|cx| grin_app::GrinView::new(window, cx))
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let root = window.find("grin-root");
        assert!(root.bounds().size.width > px(0.0));
        assert!(root.bounds().size.height > px(0.0));
    })
    .unwrap();
}
