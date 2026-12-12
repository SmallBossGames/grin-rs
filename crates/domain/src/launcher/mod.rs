//! Command line configuration and chart colors (C# `Grin.App.Launcher`:
//! `GrinCommandLineConfig` and `HsbColor`).
//!
//! The C# originals live in the UI project and return Avalonia colors; the
//! Rust port keeps them UI-free and returns [`crate::models::Color`].

use crate::models::Color;
use std::fmt;

/// The command line configuration: a result file to chart, the x axis
/// column, and the chart columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrinCommandLineConfig {
    /// The binary result file to chart.
    pub result_file: Option<String>,
    /// The column name used as the x axis.
    pub x_axis: Option<String>,
    /// The column names to chart.
    pub charts: Vec<String>,
}

/// Parsing failure (C# `ArgumentException`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    message: String,
}

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        ConfigError {
            message: message.into(),
        }
    }

    /// The error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

impl GrinCommandLineConfig {
    /// Parses the command line arguments.
    ///
    /// A trailing option without a value (`-r` as the last argument) yields
    /// no result file; the C# original would index past the end of the
    /// array and crash there.
    pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Self, ConfigError> {
        let result_file_idx =
            index_after(args, "--result-file", "-r").or_else(|| first_positional_index(args));
        let result_file = result_file_idx
            .and_then(|index| args.get(index))
            .map(|value| value.as_ref().to_owned());

        let x_axis = index_after(args, "--x-axis", "-x")
            .and_then(|index| args.get(index))
            .map(|value| value.as_ref().to_owned());

        let charts = match index_after(args, "--charts", "-c") {
            Some(index) => args
                .get(index)
                .map(|value| {
                    value
                        .as_ref()
                        .split(',')
                        .map(str::trim)
                        .filter(|chart| !chart.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        };

        if result_file.is_some() && (x_axis.is_none() || charts.is_empty()) {
            return Err(ConfigError::new(
                "When --result-file is provided, both --x-axis and --charts are required",
            ));
        }

        Ok(GrinCommandLineConfig {
            result_file,
            x_axis,
            charts,
        })
    }
}

/// The index right after the first occurrence of `long_name`, or of
/// `short_name` when the long name is absent (C# `IndexAfter`).
fn index_after<S: AsRef<str>>(args: &[S], long_name: &str, short_name: &str) -> Option<usize> {
    if let Some(long_idx) = args.iter().position(|arg| arg.as_ref() == long_name) {
        return Some(long_idx + 1);
    }

    args.iter()
        .position(|arg| arg.as_ref() == short_name)
        .map(|short_idx| short_idx + 1)
}

/// The first argument that does not start with `-`
/// (C# `FirstPositionalIndex`).
fn first_positional_index<S: AsRef<str>>(args: &[S]) -> Option<usize> {
    args.iter().position(|arg| !arg.as_ref().starts_with('-'))
}

/// Converts HSB (hue, saturation, brightness) to a color, matching the
/// original JavaFX `Color.hsb` used for chart colors
/// (C# `HsbColor`).
pub fn from_hsb(hue: f64, saturation: f64, brightness: f64) -> Color {
    let mut h = hue % 360.0;
    if h < 0.0 {
        h += 360.0;
    }

    let c = brightness * saturation;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = brightness - c;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    // C# rounds with MidpointRounding.AwayFromZero, which Rust's `round`
    // also does.
    Color::from_rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Launcher/GrinCommandLineConfigTests.cs and
    // HsbColorTests.cs.

    #[test]
    fn parse_long_options_parses_all() {
        let config = GrinCommandLineConfig::parse(&[
            "--result-file",
            "/tmp/out.bin",
            "--x-axis",
            "time",
            "--charts",
            "a, b,c",
        ])
        .unwrap();

        assert_eq!(config.result_file.as_deref(), Some("/tmp/out.bin"));
        assert_eq!(config.x_axis.as_deref(), Some("time"));
        assert_eq!(config.charts, ["a", "b", "c"]);
    }

    #[test]
    fn parse_short_options_parses_all() {
        let config =
            GrinCommandLineConfig::parse(&["-r", "file.bin", "-x", "x", "-c", "y1,y2"]).unwrap();

        assert_eq!(config.result_file.as_deref(), Some("file.bin"));
        assert_eq!(config.x_axis.as_deref(), Some("x"));
        assert_eq!(config.charts, ["y1", "y2"]);
    }

    #[test]
    fn parse_positional_argument_is_result_file() {
        let config = GrinCommandLineConfig::parse(&["pos.bin", "-x", "x", "-c", "y"]).unwrap();

        assert_eq!(config.result_file.as_deref(), Some("pos.bin"));
        assert_eq!(config.x_axis.as_deref(), Some("x"));
        assert_eq!(config.charts, ["y"]);
    }

    #[test]
    fn parse_charts_trims_and_filters_empty() {
        let config =
            GrinCommandLineConfig::parse(&["-r", "f", "-x", "x", "-c", " a , ,b "]).unwrap();

        assert_eq!(config.charts, ["a", "b"]);
    }

    #[test]
    fn parse_no_args_is_empty() {
        let config = GrinCommandLineConfig::parse(&[] as &[&str]).unwrap();

        assert_eq!(config.result_file, None);
        assert_eq!(config.x_axis, None);
        assert!(config.charts.is_empty());
    }

    #[test]
    fn parse_result_file_without_axes_throws() {
        let error = GrinCommandLineConfig::parse(&["-r", "f"]).unwrap_err();

        assert_eq!(
            error.message(),
            "When --result-file is provided, both --x-axis and --charts are required"
        );
    }

    #[test]
    fn parse_result_file_without_charts_throws() {
        assert!(GrinCommandLineConfig::parse(&["-r", "f", "-x", "x"]).is_err());
    }

    #[test]
    fn parse_x_axis_option_value_falls_back_to_positional_and_throws() {
        // The original's positional fallback treats the "-x" value as a
        // positional result file, so charts end up empty and parsing throws.
        assert!(GrinCommandLineConfig::parse(&["-x", "x"]).is_err());
    }

    #[test]
    fn from_hsb_hue_zero_is_red() {
        assert_eq!(from_hsb(0.0, 1.0, 0.8), Color::from_rgb(204, 0, 0));
    }

    #[test]
    fn from_hsb_hue_sixty_is_yellow() {
        assert_eq!(from_hsb(60.0, 1.0, 0.8), Color::from_rgb(204, 204, 0));
    }

    #[test]
    fn from_hsb_hue_one_twenty_is_green() {
        assert_eq!(from_hsb(120.0, 1.0, 0.8), Color::from_rgb(0, 204, 0));
    }

    #[test]
    fn from_hsb_hue_two_fourty_is_blue() {
        assert_eq!(from_hsb(240.0, 1.0, 0.8), Color::from_rgb(0, 0, 204));
    }

    #[test]
    fn from_hsb_hue_three_sixty_wraps_to_zero() {
        assert_eq!(from_hsb(360.0, 1.0, 0.8), Color::from_rgb(204, 0, 0));
    }

    #[test]
    fn from_hsb_zero_saturation_is_gray() {
        assert_eq!(from_hsb(90.0, 0.0, 0.5), Color::from_rgb(128, 128, 128));
    }
}
