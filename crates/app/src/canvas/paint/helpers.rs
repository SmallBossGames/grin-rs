//! Low-level paint primitives shared by all canvas layers.

use gpui_kit::{App, Bounds, Font, Hsla, PathBuilder, Pixels, Point, TextAlign, Window, point, px};
use grin_domain::canvas::FontInfo;

/// Shapes and measures text under the given font.
pub(crate) fn measure_text(window: &mut Window, text: &str, font: &FontInfo) -> (f64, f64) {
    let font_size = px(font.size as f32);
    let mut run = window.text_style().to_run(text.len());
    run.font = text_font(font);
    run.color = Hsla::transparent_black();
    match window
        .text_system()
        .shape_text(text.into(), font_size, &[run], None, None)
    {
        Ok(mut lines) => match lines.pop() {
            Some(line) => {
                let size = line.size(font_size);
                (size.width.to_f64(), size.height.to_f64())
            }
            None => (0.0, 0.0),
        },
        Err(_) => (0.0, 0.0),
    }
}

/// Shapes and paints one line of text with its top-left at `origin`.
pub(crate) fn paint_text(
    window: &mut Window,
    cx: &mut App,
    text: &str,
    origin: Point<Pixels>,
    font: &FontInfo,
    color: Hsla,
) {
    let font_size = px(font.size as f32);
    let mut run = window.text_style().to_run(text.len());
    run.font = text_font(font);
    run.color = color;
    if let Some(line) = window
        .text_system()
        .shape_text(text.into(), font_size, &[run], None, None)
        .ok()
        .and_then(|mut lines| lines.pop())
    {
        let _ = line.paint(origin, font_size, TextAlign::Left, None, window, cx);
    }
}

/// The GPUI font for a domain font reference.
fn text_font(font: &FontInfo) -> Font {
    Font {
        family: font.family.clone().into(),
        ..Default::default()
    }
}

/// Fills a rectangle.
pub(crate) fn paint_rect_filled(window: &mut Window, bounds: Bounds<Pixels>, color: Hsla) {
    window.paint_quad(gpui_kit::quad(
        bounds,
        px(0.0),
        color,
        px(0.0),
        Hsla::transparent_black(),
        gpui_kit::BorderStyle::default(),
    ));
}

/// Strokes a straight line.
pub(crate) fn paint_line(
    window: &mut Window,
    from: Point<Pixels>,
    to: Point<Pixels>,
    color: Hsla,
    width: Pixels,
) {
    let mut builder = PathBuilder::stroke(width);
    builder.move_to(from);
    builder.line_to(to);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a dashed straight line.
pub(crate) fn paint_line_dashed(
    window: &mut Window,
    from: Point<Pixels>,
    to: Point<Pixels>,
    color: Hsla,
    width: Pixels,
    dash: &[Pixels],
) {
    let mut builder = PathBuilder::stroke(width).dash_array(dash);
    builder.move_to(from);
    builder.line_to(to);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a rectangle.
pub(crate) fn paint_rect_stroked(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    color: Hsla,
    width: Pixels,
) {
    let mut builder = PathBuilder::stroke(width);
    builder.move_to(bounds.origin);
    builder.line_to(point(bounds.origin.x + bounds.size.width, bounds.origin.y));
    builder.line_to(point(
        bounds.origin.x + bounds.size.width,
        bounds.origin.y + bounds.size.height,
    ));
    builder.line_to(point(bounds.origin.x, bounds.origin.y + bounds.size.height));
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Fills a circle.
pub(crate) fn paint_circle_filled(
    window: &mut Window,
    center: Point<Pixels>,
    radius: Pixels,
    color: Hsla,
) {
    let mut builder = PathBuilder::fill();
    add_circle(&mut builder, center, radius);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Strokes a circle.
pub(crate) fn paint_circle_stroked(
    window: &mut Window,
    center: Point<Pixels>,
    radius: Pixels,
    color: Hsla,
    width: Pixels,
) {
    let mut builder = PathBuilder::stroke(width);
    add_circle(&mut builder, center, radius);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Appends a full circle (two half arcs) to the builder.
fn add_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    builder.move_to(point(center.x + radius, center.y));
    builder.arc_to(
        point(radius, radius),
        px(0.0),
        true,
        true,
        point(center.x - radius, center.y),
    );
    builder.arc_to(
        point(radius, radius),
        px(0.0),
        true,
        true,
        point(center.x + radius, center.y),
    );
    builder.close();
}
