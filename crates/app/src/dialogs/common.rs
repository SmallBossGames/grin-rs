//! Form helpers shared by the modal dialogs.

use gpui_kit::{App, Entity, SharedString, Window, component::input::InputState, prelude::*};
use grin_domain::models::Color;

/// A text field entity pre-filled with `value`.
pub(crate) fn field(value: &str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    let state = cx.new(|cx| InputState::new(window, cx));
    let text = SharedString::from(value);
    state.update(cx, |s, ctx| s.set_value(text.clone(), window, ctx));
    state
}

/// Parses `#rrggbb` into a color; `None` on anything else.
pub(crate) fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim().trim_start_matches('#');
    if text.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&text[0..2], 16).ok()?;
    let g = u8::from_str_radix(&text[2..4], 16).ok()?;
    let b = u8::from_str_radix(&text[4..6], 16).ok()?;
    Some(Color::from_rgb(r, g, b))
}

/// The model color as `#rrggbb`.
pub(crate) fn to_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}
