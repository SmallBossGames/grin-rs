//! Axis mark construction: number formatting (grin-javafx `NumberFormatter`
//! semantics — canonical over the C# port) and the pixel/value mark builders
//! (JFX `HorizontalPixelMarksArrayBuilder` & friends).

use grin_domain::canvas::{
    AxisScaleProperties, AxisScalingType, AxisStyleProperties, ConcatenationAxis, Direction,
    FontInfo, MarksDistanceType,
};

use crate::canvas::geometry::MatrixTransformer;

/// A mark to draw on an axis (JFX `DrawingMark`).
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingMark {
    /// The formatted mark text.
    pub text: String,
    /// The coordinate along the axis (pixels).
    pub coordinate: f64,
    /// The text height (pixels).
    pub height: f64,
    /// The text width (pixels).
    pub width: f64,
}

/// Text measurement callback: returns (width, height) in pixels.
pub type MeasureText<'a> = &'a mut dyn FnMut(&str, &FontInfo) -> (f64, f64);

/// The text-border offset used by the mark builders (JFX
/// `TEXT_VERTICAL_BORDERS_OFFSET`; the name is original).
const TEXT_BORDERS_OFFSET: f64 = 5.0;
/// The minimum space between two marks (JFX `MIN_SPACE_BETWEEN_MARKS`).
const MIN_SPACE_BETWEEN_MARKS: f64 = 5.0;

/// Formats an axis mark value like the original `NumberFormatter`
/// (grin-javafx is canonical): values in (-100, 100) and zero print as a
/// 3-decimal rounded plain number, everything else as `0.0E0` scientific
/// notation with 2 fraction digits and HALF_DOWN rounding.
pub fn format_number(number: f64) -> String {
    if (number > 0.01 && number < 100.0) || (number > -100.0 && number < -0.01) || number == 0.0 {
        return kotlin_double_string(round_decimals(number, 3));
    }
    format_scientific(number)
}

/// Formats a logarithmic axis mark (JFX `NumberFormatter.formatLogarithmic`):
/// zero prints as `1`, anything else as `<base>^<value rounded to 2
/// decimals>`, both through Kotlin's `Double.toString`.
pub fn format_logarithmic(number: f64, log_base: f64) -> String {
    if number == 0.0 {
        return "1".to_string();
    }
    format!(
        "{}^{}",
        kotlin_double_string(log_base),
        kotlin_double_string(round_decimals(number, 2))
    )
}

/// The mark text of a value under the axis scaling
/// (JFX `createStringValue`).
fn create_string_value(value: f64, scale_properties: &AxisScaleProperties) -> String {
    match scale_properties.scaling_type {
        AxisScalingType::Logarithmic => {
            format_logarithmic(value, scale_properties.scaling_log_base)
        }
        AxisScalingType::Linear => format_number(value),
    }
}

/// Java's `String.format("%.Nf")` rounding (HALF_UP on the exact binary
/// value), parsed back to a double. Exact ties cannot occur for binary
/// floats at these digit counts.
fn round_decimals(value: f64, decimals: usize) -> f64 {
    format!("{value:.decimals$}").parse().unwrap_or(value)
}

/// Round half toward zero (Java's `RoundingMode.HALF_DOWN`).
fn round_half_down(value: f64) -> f64 {
    let truncated = value.trunc();
    let fraction = (value - truncated).abs();
    if fraction > 0.5 {
        truncated + value.signum()
    } else {
        truncated
    }
}

/// Java's `DecimalFormat("0.0E0")` with `minimumFractionDigits = 2` and
/// HALF_DOWN rounding on the exact `BigDecimal(number)`: the mantissa is
/// normalized to [1, 10) and printed with exactly two fraction digits.
fn format_scientific(number: f64) -> String {
    let mut exponent = number.abs().log10().floor() as i32;
    let mantissa = number / 10f64.powi(exponent);
    let mut cents = round_half_down(mantissa * 100.0);
    if cents.abs() >= 1000.0 {
        // Carry: 9.999 → 10.00 → 1.00 with the exponent bumped.
        cents /= 10.0;
        exponent += 1;
    }
    let sign = if cents < 0.0 { "-" } else { "" };
    let cents = cents.abs() as i64;
    format!("{sign}{}.{:02}E{}", cents / 100, cents % 100, exponent)
}

/// Kotlin's `Double.toString`: the shortest round-trip representation,
/// always with a fractional part or exponent, and `-0.0` for negative zero.
fn kotlin_double_string(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }
    let rendered = format!("{value}");
    if rendered.contains(['.', 'e', 'E']) {
        rendered
    } else {
        format!("{rendered}.0")
    }
}

/// Builds the marks of an axis (JFX `AxisMarksProvider.buildMarks`): the
/// `marks_distance <= 0` guard and the pixel/value × horizontal/vertical
/// dispatch are original.
pub fn build_marks(
    axis: &ConcatenationAxis,
    transformer: &MatrixTransformer,
    measure: MeasureText,
) -> Vec<DrawingMark> {
    if axis.style_properties.marks_distance <= 0.0 {
        return Vec::new();
    }
    let scale = &axis.scale_properties;
    let style = &axis.style_properties;
    match axis.direction {
        Direction::Top | Direction::Bottom => match style.marks_distance_type {
            MarksDistanceType::Pixel => {
                horizontal_pixel_marks(transformer, scale, style, axis.direction, measure)
            }
            MarksDistanceType::Value => {
                horizontal_value_marks(transformer, scale, style, axis.direction, measure)
            }
        },
        Direction::Left | Direction::Right => match style.marks_distance_type {
            MarksDistanceType::Pixel => {
                vertical_pixel_marks(transformer, scale, style, axis.direction, measure)
            }
            MarksDistanceType::Value => {
                vertical_value_marks(transformer, scale, style, axis.direction, measure)
            }
        },
    }
}

/// Marks of a horizontal axis spaced by pixels
/// (JFX `HorizontalPixelMarksArrayBuilder`).
fn horizontal_pixel_marks(
    transformer: &MatrixTransformer,
    scale: &AxisScaleProperties,
    style: &AxisStyleProperties,
    direction: Direction,
    measure: MeasureText,
) -> Vec<DrawingMark> {
    let mut result = Vec::new();
    let (min_pixel, max_pixel) = transformer.min_max_pixel_horizontal();
    let max_drawing_pixel = max_pixel - TEXT_BORDERS_OFFSET;
    let min_drawing_pixel = min_pixel + TEXT_BORDERS_OFFSET;
    let zero_pixel = transformer.transform_units_to_pixel(0.0, scale, direction);

    let mut zero_pixel_offset = 0.0;
    if zero_pixel < max_drawing_pixel && zero_pixel > min_drawing_pixel {
        let text = create_string_value(0.0, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if zero_pixel + width / 2.0 < max_drawing_pixel
            && zero_pixel - width / 2.0 > min_drawing_pixel
        {
            result.push(DrawingMark {
                text,
                coordinate: zero_pixel,
                height,
                width,
            });
            zero_pixel_offset = width / 2.0;
        }
    }

    let step = style.marks_distance;
    let overflow_left = min_drawing_pixel - zero_pixel;
    let skip_left = if overflow_left > 0.0 {
        (overflow_left / step).floor() * step
    } else {
        0.0
    };
    let overflow_right = zero_pixel - max_drawing_pixel;
    // Preserved original quirk: `skipRight` is gated on `overflowLeft`.
    let skip_right = if overflow_left > 0.0 {
        (overflow_right / step).floor() * step
    } else {
        0.0
    };

    let mut next_mark_pixel = zero_pixel + step + skip_left;
    let mut filled_position = zero_pixel + zero_pixel_offset;
    while next_mark_pixel < max_drawing_pixel {
        let current_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
        let text = create_string_value(current_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel - width / 2.0 - MIN_SPACE_BETWEEN_MARKS > filled_position
            && next_mark_pixel + width / 2.0 < max_drawing_pixel
            && next_mark_pixel - width / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel + width / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_pixel += step;
    }

    next_mark_pixel = zero_pixel - step - skip_right;
    filled_position = zero_pixel - zero_pixel_offset;
    while next_mark_pixel > min_drawing_pixel {
        let current_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
        let text = create_string_value(current_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel + width / 2.0 + MIN_SPACE_BETWEEN_MARKS < filled_position
            && next_mark_pixel + width / 2.0 < max_drawing_pixel
            && next_mark_pixel - width / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel - width / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_pixel -= step;
    }

    result
}

/// Marks of a horizontal axis spaced by values
/// (JFX `HorizontalValueMarksArrayBuilder`).
fn horizontal_value_marks(
    transformer: &MatrixTransformer,
    scale: &AxisScaleProperties,
    style: &AxisStyleProperties,
    direction: Direction,
    measure: MeasureText,
) -> Vec<DrawingMark> {
    let mut result = Vec::new();
    let (min_pixel, max_pixel) = transformer.min_max_pixel_horizontal();
    let max_drawing_pixel = max_pixel - TEXT_BORDERS_OFFSET;
    let min_drawing_pixel = min_pixel + TEXT_BORDERS_OFFSET;
    let zero_pixel = transformer.transform_units_to_pixel(0.0, scale, direction);

    let mut zero_pixel_offset = 0.0;
    if zero_pixel < max_drawing_pixel && zero_pixel > min_drawing_pixel {
        let text = create_string_value(0.0, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if zero_pixel + width / 2.0 < max_drawing_pixel
            && zero_pixel - width / 2.0 > min_drawing_pixel
        {
            result.push(DrawingMark {
                text,
                coordinate: zero_pixel,
                height,
                width,
            });
            zero_pixel_offset = width / 2.0;
        }
    }

    let step = style.marks_distance;
    let overflow_left = transformer.transform_pixel_to_units(min_drawing_pixel, scale, direction);
    let skip_left = if overflow_left > 0.0 {
        (overflow_left / step).floor() * step
    } else {
        0.0
    };
    let overflow_right = -transformer.transform_pixel_to_units(max_drawing_pixel, scale, direction);
    // Preserved original quirk: `skipRight` is gated on `overflowLeft`.
    let skip_right = if overflow_left > 0.0 {
        (overflow_right / step).floor() * step
    } else {
        0.0
    };

    let mut next_mark_pixel =
        transformer.transform_units_to_pixel(step + skip_left, scale, direction);
    let mut next_mark_value =
        transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
    let mut filled_position = zero_pixel + zero_pixel_offset;
    while next_mark_pixel < max_drawing_pixel {
        let text = create_string_value(next_mark_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel - width / 2.0 - MIN_SPACE_BETWEEN_MARKS > filled_position
            && next_mark_pixel + width / 2.0 < max_drawing_pixel
            && next_mark_pixel - width / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel + width / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_value += step;
        next_mark_pixel = transformer.transform_units_to_pixel(next_mark_value, scale, direction);
    }

    next_mark_pixel = transformer.transform_units_to_pixel(-step - skip_right, scale, direction);
    next_mark_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
    filled_position = zero_pixel - zero_pixel_offset;
    while next_mark_pixel > min_drawing_pixel {
        let text = create_string_value(next_mark_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel + width / 2.0 + MIN_SPACE_BETWEEN_MARKS < filled_position
            && next_mark_pixel + width / 2.0 < max_drawing_pixel
            && next_mark_pixel - width / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel - width / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_value -= step;
        next_mark_pixel = transformer.transform_units_to_pixel(next_mark_value, scale, direction);
    }

    result
}

/// Marks of a vertical axis spaced by pixels
/// (JFX `VerticalPixelMarksArrayBuilder`): the horizontal algorithm with the
/// text height driving the spacing instead of the width.
fn vertical_pixel_marks(
    transformer: &MatrixTransformer,
    scale: &AxisScaleProperties,
    style: &AxisStyleProperties,
    direction: Direction,
    measure: MeasureText,
) -> Vec<DrawingMark> {
    let mut result = Vec::new();
    let (min_pixel, max_pixel) = transformer.min_max_pixel_vertical();
    let max_drawing_pixel = max_pixel - TEXT_BORDERS_OFFSET;
    let min_drawing_pixel = min_pixel + TEXT_BORDERS_OFFSET;
    let zero_pixel = transformer.transform_units_to_pixel(0.0, scale, direction);

    let mut zero_pixel_offset = 0.0;
    if zero_pixel < max_drawing_pixel && zero_pixel > min_drawing_pixel {
        let text = create_string_value(0.0, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if zero_pixel + height / 2.0 < max_drawing_pixel
            && zero_pixel - height / 2.0 > min_drawing_pixel
        {
            result.push(DrawingMark {
                text,
                coordinate: zero_pixel,
                height,
                width,
            });
            zero_pixel_offset = height / 2.0;
        }
    }

    let step = style.marks_distance;
    let overflow_left = min_drawing_pixel - zero_pixel;
    let skip_left = if overflow_left > 0.0 {
        (overflow_left / step).floor() * step
    } else {
        0.0
    };
    let overflow_right = zero_pixel - max_drawing_pixel;
    // Preserved original quirk: `skipRight` is gated on `overflowLeft`.
    let skip_right = if overflow_left > 0.0 {
        (overflow_right / step).floor() * step
    } else {
        0.0
    };

    let mut next_mark_pixel = zero_pixel + step + skip_left;
    let mut filled_position = zero_pixel + zero_pixel_offset;
    while next_mark_pixel < max_drawing_pixel {
        let current_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
        let text = create_string_value(current_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel - height / 2.0 - MIN_SPACE_BETWEEN_MARKS > filled_position
            && next_mark_pixel + height / 2.0 < max_drawing_pixel
            && next_mark_pixel - height / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel + height / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_pixel += step;
    }

    next_mark_pixel = zero_pixel - step - skip_right;
    filled_position = zero_pixel - zero_pixel_offset;
    while next_mark_pixel > min_drawing_pixel {
        let current_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
        let text = create_string_value(current_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel + height / 2.0 + MIN_SPACE_BETWEEN_MARKS < filled_position
            && next_mark_pixel + height / 2.0 < max_drawing_pixel
            && next_mark_pixel - height / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel - height / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_pixel -= step;
    }

    result
}

/// Marks of a vertical axis spaced by values
/// (JFX `VerticalValueMarksArrayBuilder`).
fn vertical_value_marks(
    transformer: &MatrixTransformer,
    scale: &AxisScaleProperties,
    style: &AxisStyleProperties,
    direction: Direction,
    measure: MeasureText,
) -> Vec<DrawingMark> {
    let mut result = Vec::new();
    let (min_pixel, max_pixel) = transformer.min_max_pixel_vertical();
    let max_drawing_pixel = max_pixel - TEXT_BORDERS_OFFSET;
    let min_drawing_pixel = min_pixel + TEXT_BORDERS_OFFSET;
    let zero_pixel = transformer.transform_units_to_pixel(0.0, scale, direction);

    let mut zero_pixel_offset = 0.0;
    if zero_pixel < max_drawing_pixel && zero_pixel > min_drawing_pixel {
        let text = create_string_value(0.0, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if zero_pixel + height / 2.0 < max_drawing_pixel
            && zero_pixel - height / 2.0 > min_drawing_pixel
        {
            result.push(DrawingMark {
                text,
                coordinate: zero_pixel,
                height,
                width,
            });
            zero_pixel_offset = height / 2.0;
        }
    }

    let step = style.marks_distance;
    let overflow_left = transformer.transform_pixel_to_units(min_drawing_pixel, scale, direction);
    let skip_left = if overflow_left > 0.0 {
        (overflow_left / step).floor() * step
    } else {
        0.0
    };
    let overflow_right = -transformer.transform_pixel_to_units(max_drawing_pixel, scale, direction);
    // Preserved original quirk: `skipRight` is gated on `overflowLeft`.
    let skip_right = if overflow_left > 0.0 {
        (overflow_right / step).floor() * step
    } else {
        0.0
    };

    let mut next_mark_pixel =
        transformer.transform_units_to_pixel(step + skip_left, scale, direction);
    let mut next_mark_value =
        transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
    let mut filled_position = zero_pixel + zero_pixel_offset;
    while next_mark_pixel < max_drawing_pixel {
        let text = create_string_value(next_mark_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel - height / 2.0 - MIN_SPACE_BETWEEN_MARKS > filled_position
            && next_mark_pixel + height / 2.0 < max_drawing_pixel
            && next_mark_pixel - height / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel + height / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_value += step;
        next_mark_pixel = transformer.transform_units_to_pixel(next_mark_value, scale, direction);
    }

    next_mark_pixel = transformer.transform_units_to_pixel(-step - skip_right, scale, direction);
    next_mark_value = transformer.transform_pixel_to_units(next_mark_pixel, scale, direction);
    filled_position = zero_pixel - zero_pixel_offset;
    while next_mark_pixel > min_drawing_pixel {
        let text = create_string_value(next_mark_value, scale);
        let (width, height) = measure(&text, &style.marks_font);
        if next_mark_pixel + height / 2.0 + MIN_SPACE_BETWEEN_MARKS < filled_position
            && next_mark_pixel + height / 2.0 < max_drawing_pixel
            && next_mark_pixel - height / 2.0 > min_drawing_pixel
        {
            filled_position = next_mark_pixel - height / 2.0;
            result.push(DrawingMark {
                text,
                coordinate: next_mark_pixel,
                height,
                width,
            });
        }
        next_mark_value -= step;
        next_mark_pixel = transformer.transform_units_to_pixel(next_mark_value, scale, direction);
    }

    result
}
