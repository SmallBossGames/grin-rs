//! Theme resolution for the canvas content
//! (C# `CanvasTheme`).
//!
//! The original app was light-themed with black content; the ported app
//! follows the system theme, so the default black content is remapped to
//! white in the dark theme. User-chosen colors are kept as-is.

use grin_domain::models::Color;

/// The color that contrasts with the active theme: black on light, white on
/// dark (C# `CanvasTheme.Contrast`).
pub fn contrast(dark: bool) -> Color {
    if dark {
        Color::from_rgb(255, 255, 255)
    } else {
        Color::BLACK
    }
}

/// Replaces the default black content color with the theme contrast color;
/// any other color is returned unchanged (C# `CanvasTheme.Effective`).
pub fn effective(content_color: Color, dark: bool) -> Color {
    if content_color == Color::BLACK {
        contrast(dark)
    } else {
        content_color
    }
}

/// Converts a domain color to an `Hsla` for painting.
pub fn to_hsla(color: Color) -> gpui_kit::Hsla {
    gpui_kit::Hsla::from(gpui_kit::Rgba {
        r: color.r as f32 / 255.0,
        g: color.g as f32 / 255.0,
        b: color.b as f32 / 255.0,
        a: color.a as f32 / 255.0,
    })
}
