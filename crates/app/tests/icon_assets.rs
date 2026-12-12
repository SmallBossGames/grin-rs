//! Every icon the UI references must resolve through the registered asset
//! source; the default gpui-kit subset silently omits some of them.

use gpui::AssetSource;
use gpui_kit::assets::{AllAssets, IconName};

#[test]
fn all_referenced_icons_resolve() {
    let referenced = [
        IconName::Eye,
        IconName::MousePointer2,
        IconName::Move,
        IconName::Maximize,
        IconName::Pencil,
    ];
    for icon in referenced {
        let path = icon.path();
        let loaded = AllAssets
            .load(path.as_str())
            .expect("the asset source loads");
        assert!(
            loaded.is_some(),
            "the icon bundle does not serve {path} (default subset omission)"
        );
    }
}
