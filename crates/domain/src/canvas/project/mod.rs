//! Project serialization (C# `Grin.Domain.Canvas.Project`).
//!
//! Saves and loads chart projects as JSON. The JSON layout matches the
//! original kotlinx.serialization format: camelCase properties, enum names
//! by their `EnumMember` value, and a `"type"` discriminator for the
//! transformer hierarchy.

use crate::canvas::{
    AxisScaleProperties, AxisStyleProperties, ConcatenationAxis, ConcatenationFunction,
    Description, FontInfo,
};
use crate::models::{Color, LineType};
use crate::transforms::{
    DerivativeAxis, DerivativeTransformer, DerivativeType, IntegrationAxis, IntegrationMethod,
    IntegratorTransformer, LogTransformer, MirrorTransformer, Transformer, TranslateTransformer,
    WaveletDirection, WaveletTransformFun, WaveletTransformer,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A double serialized the way System.Text.Json writes doubles: integral
/// values print without a fractional part (`2.0` becomes `2`), matching the
/// original project files. Reading accepts both integers and floats.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SnapshotNum(f64);

impl SnapshotNum {
    /// The wrapped value.
    pub fn get(&self) -> f64 {
        self.0
    }
}

impl From<f64> for SnapshotNum {
    fn from(value: f64) -> Self {
        SnapshotNum(value)
    }
}

impl From<SnapshotNum> for f64 {
    fn from(value: SnapshotNum) -> Self {
        value.0
    }
}

impl Serialize for SnapshotNum {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = self.0;
        if value.is_finite() && value.fract() == 0.0 && value.abs() < 9.2e18 {
            serializer.serialize_i64(value as i64)
        } else {
            serializer.serialize_f64(value)
        }
    }
}

impl<'de> Deserialize<'de> for SnapshotNum {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::{Error, Visitor};

        struct NumVisitor;

        impl<'de> Visitor<'de> for NumVisitor {
            type Value = SnapshotNum;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a number")
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: Error,
            {
                Ok(SnapshotNum(v as f64))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: Error,
            {
                Ok(SnapshotNum(v as f64))
            }

            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
            where
                E: Error,
            {
                Ok(SnapshotNum(v))
            }
        }

        deserializer.deserialize_any(NumVisitor)
    }
}

/// The JSON-serializable state of a chart project (C# `ProjectSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSnapshot {
    /// The chart spaces.
    pub spaces: Vec<CartesianSpaceSnapshot>,
}

/// Snapshot of a cartesian space (C# `CartesianSpaceSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CartesianSpaceSnapshot {
    /// The space name.
    #[serde(default)]
    pub name: String,
    /// The functions.
    #[serde(default)]
    pub functions: Vec<ConcatenationFunctionSnapshot>,
    /// The descriptions.
    #[serde(default)]
    pub descriptions: Vec<DescriptionSnapshot>,
    /// The x axis.
    #[serde(default)]
    pub x_axis: ConcatenationAxisSnapshot,
    /// The y axis.
    #[serde(default)]
    pub y_axis: ConcatenationAxisSnapshot,
    /// Whether the grid is shown.
    #[serde(default)]
    pub is_show_grid: bool,
}

/// Snapshot of a function (C# `ConcatenationFunctionSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcatenationFunctionSnapshot {
    /// The function name.
    #[serde(default)]
    pub name: String,
    /// The raw x points.
    #[serde(default)]
    pub x_points: Vec<SnapshotNum>,
    /// The raw y points.
    #[serde(default)]
    pub y_points: Vec<SnapshotNum>,
    /// Whether the function is hidden.
    #[serde(default)]
    pub is_hide: bool,
    /// The curve color.
    #[serde(default)]
    pub function_color: ColorSnapshot,
    /// The line width.
    #[serde(default)]
    pub line_size: SnapshotNum,
    /// The rendering style.
    #[serde(default)]
    pub line_type: LineType,
    /// The transformer chain.
    #[serde(default)]
    pub transformers: Vec<TransformerSnapshot>,
}

/// Snapshot of a description (C# `DescriptionSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSnapshot {
    /// The annotation text.
    #[serde(default)]
    pub text: String,
    /// The pointer x position.
    #[serde(default)]
    pub pointer_x: SnapshotNum,
    /// The pointer y position.
    #[serde(default)]
    pub pointer_y: SnapshotNum,
    /// The text x offset.
    #[serde(default)]
    pub text_offset_x: SnapshotNum,
    /// The text y offset.
    #[serde(default)]
    pub text_offset_y: SnapshotNum,
    /// The text color.
    #[serde(default)]
    pub color: ColorSnapshot,
    /// The text font.
    #[serde(default)]
    pub font: FontSnapshot,
}

/// Snapshot of an axis (C# `ConcatenationAxisSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcatenationAxisSnapshot {
    /// The axis name.
    #[serde(default)]
    pub name: String,
    /// The axis direction.
    #[serde(default)]
    pub direction: crate::canvas::Direction,
    /// The visual style.
    #[serde(default)]
    pub style_properties: AxisStylePropertiesSnapshot,
    /// The scaling.
    #[serde(default)]
    pub scale_properties: AxisScalePropertiesSnapshot,
}

/// Snapshot of an axis style (C# `AxisStylePropertiesSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisStylePropertiesSnapshot {
    /// The background color.
    #[serde(default)]
    pub background_color: ColorSnapshot,
    /// How the marks distance is measured.
    #[serde(default)]
    pub marks_distance_type: crate::canvas::MarksDistanceType,
    /// The distance between marks.
    #[serde(default)]
    pub marks_distance: SnapshotNum,
    /// The marks color.
    #[serde(default)]
    pub marks_color: ColorSnapshot,
    /// The marks font.
    #[serde(default)]
    pub marks_font: FontSnapshot,
    /// The (inverted) visibility flag.
    #[serde(default)]
    pub is_visible: bool,
}

/// Snapshot of an axis scaling (C# `AxisScalePropertiesSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisScalePropertiesSnapshot {
    /// The scaling mode.
    #[serde(default)]
    pub scaling_type: crate::canvas::AxisScalingType,
    /// The logarithmic base.
    #[serde(default)]
    pub scaling_log_base: SnapshotNum,
    /// The minimal visible value.
    #[serde(default)]
    pub min_value: SnapshotNum,
    /// The maximal visible value.
    #[serde(default)]
    pub max_value: SnapshotNum,
}

/// Snapshot of a color (C# `ColorSnapshot`): components as 0..1 doubles.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorSnapshot {
    /// Red, 0..1.
    #[serde(default)]
    pub red: SnapshotNum,
    /// Green, 0..1.
    #[serde(default)]
    pub green: SnapshotNum,
    /// Blue, 0..1.
    #[serde(default)]
    pub blue: SnapshotNum,
    /// Opacity, 0..1.
    #[serde(default)]
    pub opacity: SnapshotNum,
}

/// Snapshot of a font (C# `FontSnapshot`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontSnapshot {
    /// The font family.
    #[serde(default)]
    pub family: String,
    /// The font size.
    #[serde(default)]
    pub size: SnapshotNum,
}

/// The transformer hierarchy snapshot, discriminated by `"type"` with the
/// C# class names (C# `[JsonPolymorphic]` `TransformerSnapshot`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TransformerSnapshot {
    /// C# `LogTransformerSnapshot`.
    #[serde(rename = "LogTransformerSnapshot", rename_all = "camelCase")]
    Log {
        /// Whether x is logarithmic.
        is_x_logarithm: bool,
        /// The x logarithm base.
        x_log_base: SnapshotNum,
        /// Whether y is logarithmic.
        is_y_logarithm: bool,
        /// The y logarithm base.
        y_log_base: SnapshotNum,
    },
    /// C# `MirrorTransformerSnapshot`.
    #[serde(rename = "MirrorTransformerSnapshot", rename_all = "camelCase")]
    Mirror {
        /// Whether x is mirrored.
        mirror_x: bool,
        /// Whether y is mirrored.
        mirror_y: bool,
    },
    /// C# `TranslateTransformerSnapshot`.
    #[serde(rename = "TranslateTransformerSnapshot", rename_all = "camelCase")]
    Translate {
        /// The x offset.
        translate_x: SnapshotNum,
        /// The y offset.
        translate_y: SnapshotNum,
    },
    /// C# `WaveletTransformerSnapshot`.
    #[serde(rename = "WaveletTransformerSnapshot", rename_all = "camelCase")]
    Wavelet {
        /// The wavelet function.
        wavelet_transform_fun: WaveletTransformFun,
        /// The transform direction.
        wavelet_direction: WaveletDirection,
    },
    /// C# `DerivativeTransformerSnapshot`.
    #[serde(rename = "DerivativeTransformerSnapshot", rename_all = "camelCase")]
    Derivative {
        /// The derivative degree.
        degree: i64,
        /// The derivative kind.
        derivative_type: DerivativeType,
        /// The independent axis.
        derivative_axis: DerivativeAxis,
    },
    /// C# `IntegratorTransformerSnapshot`.
    #[serde(rename = "IntegratorTransformerSnapshot", rename_all = "camelCase")]
    Integrator {
        /// The integral's initial value.
        initial_value: SnapshotNum,
        /// The integration method.
        method: IntegrationMethod,
        /// The independent axis.
        axis: IntegrationAxis,
    },
}

impl TransformerSnapshot {
    /// Converts the snapshot into a transformer (C#
    /// `ProjectSnapshotMapper.ToModel(this TransformerSnapshot)`).
    ///
    /// A negative degree wraps to a huge `usize`, which the derivative
    /// transform then rejects — the C# original panics on such data.
    pub fn to_model(&self) -> Transformer {
        match self {
            TransformerSnapshot::Log {
                is_x_logarithm,
                x_log_base,
                is_y_logarithm,
                y_log_base,
            } => Transformer::Log(LogTransformer {
                is_x_logarithm: *is_x_logarithm,
                x_log_base: x_log_base.get(),
                is_y_logarithm: *is_y_logarithm,
                y_log_base: y_log_base.get(),
            }),
            TransformerSnapshot::Mirror { mirror_x, mirror_y } => {
                Transformer::Mirror(MirrorTransformer {
                    mirror_x: *mirror_x,
                    mirror_y: *mirror_y,
                })
            }
            TransformerSnapshot::Translate {
                translate_x,
                translate_y,
            } => Transformer::Translate(TranslateTransformer {
                translate_x: translate_x.get(),
                translate_y: translate_y.get(),
            }),
            TransformerSnapshot::Wavelet {
                wavelet_transform_fun,
                wavelet_direction,
            } => Transformer::Wavelet(WaveletTransformer::new(
                *wavelet_transform_fun,
                *wavelet_direction,
            )),
            TransformerSnapshot::Derivative {
                degree,
                derivative_type,
                derivative_axis,
            } => Transformer::Derivative(DerivativeTransformer {
                degree: *degree as usize,
                derivative_type: *derivative_type,
                axis: *derivative_axis,
            }),
            TransformerSnapshot::Integrator {
                initial_value,
                method,
                axis,
            } => Transformer::Integrator(IntegratorTransformer {
                initial_value: initial_value.get(),
                method: *method,
                axis: *axis,
            }),
        }
    }
}

/// Maps a transformer to its snapshot (C#
/// `ProjectSnapshotMapper.ToSnapshot(this IPointsTransformer)`).
pub fn transformer_to_snapshot(transformer: &Transformer) -> TransformerSnapshot {
    match transformer {
        Transformer::Log(t) => TransformerSnapshot::Log {
            is_x_logarithm: t.is_x_logarithm,
            x_log_base: t.x_log_base.into(),
            is_y_logarithm: t.is_y_logarithm,
            y_log_base: t.y_log_base.into(),
        },
        Transformer::Mirror(t) => TransformerSnapshot::Mirror {
            mirror_x: t.mirror_x,
            mirror_y: t.mirror_y,
        },
        Transformer::Translate(t) => TransformerSnapshot::Translate {
            translate_x: t.translate_x.into(),
            translate_y: t.translate_y.into(),
        },
        Transformer::Wavelet(t) => TransformerSnapshot::Wavelet {
            wavelet_transform_fun: t.wavelet_transform_fun(),
            wavelet_direction: t.wavelet_direction(),
        },
        Transformer::Derivative(t) => TransformerSnapshot::Derivative {
            degree: t.degree as i64,
            derivative_type: t.derivative_type,
            derivative_axis: t.axis,
        },
        Transformer::Integrator(t) => TransformerSnapshot::Integrator {
            initial_value: t.initial_value.into(),
            method: t.method,
            axis: t.axis,
        },
    }
}

/// Maps a color to its snapshot (C# `ToSnapshot(this Color)`). The C# byte
/// components become 0..1 doubles.
pub fn color_to_snapshot(color: Color) -> ColorSnapshot {
    ColorSnapshot {
        red: (color.r as f64 / 255.0).into(),
        green: (color.g as f64 / 255.0).into(),
        blue: (color.b as f64 / 255.0).into(),
        opacity: (color.a as f64 / 255.0).into(),
    }
}

/// Maps a color snapshot to a color (C# `ToModel(this ColorSnapshot)`).
pub fn color_snapshot_to_model(snapshot: &ColorSnapshot) -> Color {
    Color {
        a: (snapshot.opacity.get() * 255.0) as u8,
        r: (snapshot.red.get() * 255.0) as u8,
        g: (snapshot.green.get() * 255.0) as u8,
        b: (snapshot.blue.get() * 255.0) as u8,
    }
}

impl ConcatenationFunctionSnapshot {
    /// Converts the snapshot into a function model (C#
    /// `ToModel(this ConcatenationFunctionSnapshot)`), applying the stored
    /// transformer chain.
    pub fn to_model(&self) -> Result<ConcatenationFunction, crate::transforms::TransformError> {
        let mut function = ConcatenationFunction::new(
            self.name.clone(),
            self.x_points.iter().map(|p| p.get()).collect(),
            self.y_points.iter().map(|p| p.get()).collect(),
            color_snapshot_to_model(&self.function_color),
            self.line_size.get(),
            self.line_type,
            self.is_hide,
        );

        let transformers: Vec<Transformer> = self
            .transformers
            .iter()
            .map(TransformerSnapshot::to_model)
            .collect();
        function.update_transformers_transaction(move |_| transformers)?;

        Ok(function)
    }
}

impl From<&ConcatenationFunction> for ConcatenationFunctionSnapshot {
    /// C# `ToSnapshot(this ConcatenationFunction)`.
    fn from(function: &ConcatenationFunction) -> Self {
        ConcatenationFunctionSnapshot {
            name: function.name.clone(),
            x_points: function
                .x_points()
                .iter()
                .copied()
                .map(SnapshotNum::from)
                .collect(),
            y_points: function
                .y_points()
                .iter()
                .copied()
                .map(SnapshotNum::from)
                .collect(),
            is_hide: function.is_hide,
            function_color: color_to_snapshot(function.function_color),
            line_size: function.line_size.into(),
            line_type: function.line_type,
            transformers: function
                .transformers()
                .iter()
                .map(transformer_to_snapshot)
                .collect(),
        }
    }
}

impl DescriptionSnapshot {
    /// Converts the snapshot into a description model (C#
    /// `ToModel(this DescriptionSnapshot)`).
    pub fn to_model(&self) -> Description {
        Description::new(
            self.text.clone(),
            self.text_offset_x.get(),
            self.text_offset_y.get(),
            color_snapshot_to_model(&self.color),
            FontInfo::new(self.font.family.clone(), self.font.size.get()),
            self.pointer_x.get(),
            self.pointer_y.get(),
        )
    }
}

impl From<&Description> for DescriptionSnapshot {
    /// C# `ToSnapshot(this Description)`.
    fn from(description: &Description) -> Self {
        DescriptionSnapshot {
            text: description.text.clone(),
            pointer_x: description.pointer_x.into(),
            pointer_y: description.pointer_y.into(),
            text_offset_x: description.text_offset_x.into(),
            text_offset_y: description.text_offset_y.into(),
            color: color_to_snapshot(description.color),
            font: FontSnapshot {
                family: description.font.family.clone(),
                size: description.font.size.into(),
            },
        }
    }
}

impl ConcatenationAxisSnapshot {
    /// Converts the snapshot into an axis model (C#
    /// `ToModel(this ConcatenationAxisSnapshot)`).
    pub fn to_model(&self) -> ConcatenationAxis {
        ConcatenationAxis::new_with_properties(
            self.name.clone(),
            self.direction,
            self.style_properties.to_model(),
            self.scale_properties.to_model(),
        )
    }
}

impl From<&ConcatenationAxis> for ConcatenationAxisSnapshot {
    /// C# `ToSnapshot(this ConcatenationAxis)`.
    fn from(axis: &ConcatenationAxis) -> Self {
        ConcatenationAxisSnapshot {
            name: axis.name.clone(),
            direction: axis.direction,
            style_properties: AxisStylePropertiesSnapshot::from(&axis.style_properties),
            scale_properties: AxisScalePropertiesSnapshot::from(&axis.scale_properties),
        }
    }
}

impl AxisStylePropertiesSnapshot {
    /// Converts the snapshot into style properties (C#
    /// `ToModel(this AxisStylePropertiesSnapshot)`). The border height
    /// keeps its default, as in the C# mapper.
    pub fn to_model(&self) -> AxisStyleProperties {
        AxisStyleProperties {
            background_color: color_snapshot_to_model(&self.background_color),
            marks_distance_type: self.marks_distance_type,
            marks_distance: self.marks_distance.get(),
            marks_color: color_snapshot_to_model(&self.marks_color),
            marks_font: FontInfo::new(self.marks_font.family.clone(), self.marks_font.size.get()),
            is_visible: self.is_visible,
            ..AxisStyleProperties::default()
        }
    }
}

impl From<&AxisStyleProperties> for AxisStylePropertiesSnapshot {
    /// C# `ToSnapshot(this AxisStyleProperties)`.
    fn from(properties: &AxisStyleProperties) -> Self {
        AxisStylePropertiesSnapshot {
            background_color: color_to_snapshot(properties.background_color),
            marks_distance_type: properties.marks_distance_type,
            marks_distance: properties.marks_distance.into(),
            marks_color: color_to_snapshot(properties.marks_color),
            marks_font: FontSnapshot {
                family: properties.marks_font.family.clone(),
                size: properties.marks_font.size.into(),
            },
            is_visible: properties.is_visible,
        }
    }
}

impl AxisScalePropertiesSnapshot {
    /// Converts the snapshot into scale properties (C#
    /// `ToModel(this AxisScalePropertiesSnapshot)`).
    pub fn to_model(&self) -> AxisScaleProperties {
        AxisScaleProperties {
            scaling_type: self.scaling_type,
            scaling_log_base: self.scaling_log_base.get(),
            min_value: self.min_value.get(),
            max_value: self.max_value.get(),
        }
    }
}

impl From<&AxisScaleProperties> for AxisScalePropertiesSnapshot {
    /// C# `ToSnapshot(this AxisScaleProperties)`.
    fn from(properties: &AxisScaleProperties) -> Self {
        AxisScalePropertiesSnapshot {
            scaling_type: properties.scaling_type,
            scaling_log_base: properties.scaling_log_base.into(),
            min_value: properties.min_value.into(),
            max_value: properties.max_value.into(),
        }
    }
}

impl CartesianSpaceSnapshot {
    /// Converts the snapshot into a space model (C#
    /// `ToModel(this CartesianSpaceSnapshot)`).
    pub fn to_model(
        &self,
    ) -> Result<crate::canvas::CartesianSpace, crate::transforms::TransformError> {
        Ok(crate::canvas::CartesianSpace {
            name: self.name.clone(),
            functions: self
                .functions
                .iter()
                .map(ConcatenationFunctionSnapshot::to_model)
                .collect::<Result<Vec<_>, _>>()?,
            descriptions: self
                .descriptions
                .iter()
                .map(DescriptionSnapshot::to_model)
                .collect(),
            x_axis: self.x_axis.to_model(),
            y_axis: self.y_axis.to_model(),
            is_show_grid: self.is_show_grid,
        })
    }
}

impl From<&crate::canvas::CartesianSpace> for CartesianSpaceSnapshot {
    /// C# `ToSnapshot(this CartesianSpace)`.
    fn from(space: &crate::canvas::CartesianSpace) -> Self {
        CartesianSpaceSnapshot {
            name: space.name.clone(),
            functions: space
                .functions
                .iter()
                .map(ConcatenationFunctionSnapshot::from)
                .collect(),
            descriptions: space
                .descriptions
                .iter()
                .map(DescriptionSnapshot::from)
                .collect(),
            x_axis: ConcatenationAxisSnapshot::from(&space.x_axis),
            y_axis: ConcatenationAxisSnapshot::from(&space.y_axis),
            is_show_grid: space.is_show_grid,
        }
    }
}

/// Errors produced while loading or saving a project.
#[derive(Debug)]
pub enum ProjectLoaderError {
    /// The file could not be read or written (C# `IOException`).
    Io(std::io::Error),
    /// The JSON could not be parsed (C# `JsonException`).
    Json(serde_json::Error),
    /// A stored transformer could not be applied.
    Transform(crate::transforms::TransformError),
}

impl fmt::Display for ProjectLoaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectLoaderError::Io(e) => write!(f, "I/O error: {e}"),
            ProjectLoaderError::Json(e) => write!(f, "invalid project JSON: {e}"),
            ProjectLoaderError::Transform(e) => write!(f, "transform failed: {e}"),
        }
    }
}

impl std::error::Error for ProjectLoaderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ProjectLoaderError::Io(e) => Some(e),
            ProjectLoaderError::Json(e) => Some(e),
            ProjectLoaderError::Transform(e) => Some(e),
        }
    }
}

/// Saves and loads chart projects as JSON (C# `ProjectLoader`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectLoader;

impl ProjectLoader {
    /// Loads a project snapshot from the given file.
    pub fn load(&self, path: &str) -> Result<ProjectSnapshot, ProjectLoaderError> {
        let json = std::fs::read_to_string(path).map_err(ProjectLoaderError::Io)?;
        serde_json::from_str(&json).map_err(ProjectLoaderError::Json)
    }

    /// Saves the given spaces as a project snapshot to the given file.
    pub fn save(
        &self,
        path: &str,
        spaces: &[crate::canvas::CartesianSpace],
    ) -> Result<(), ProjectLoaderError> {
        let project = ProjectSnapshot {
            spaces: spaces.iter().map(CartesianSpaceSnapshot::from).collect(),
        };
        let json = serde_json::to_string(&project).map_err(ProjectLoaderError::Json)?;
        std::fs::write(path, json).map_err(ProjectLoaderError::Io)
    }

    /// Loads the cartesian spaces from the given file.
    pub fn load_spaces(
        &self,
        path: &str,
    ) -> Result<Vec<crate::canvas::CartesianSpace>, ProjectLoaderError> {
        let project = self.load(path)?;
        project
            .spaces
            .iter()
            .map(|space| space.to_model().map_err(ProjectLoaderError::Transform))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{CartesianSpace, ConcatenationAxis, Description, Direction};
    use crate::transforms::MirrorTransformer;

    // Ported from Grin.Tests/Canvas/ProjectLoaderTests.cs.

    fn create_function(transformers: Vec<Transformer>) -> ConcatenationFunction {
        let mut function = ConcatenationFunction::new(
            "f(x)",
            vec![0.0, 1.0, 2.0],
            vec![0.0, 1.0, 4.0],
            Color::RED,
            2.0,
            LineType::Polynom,
            false,
        );
        function
            .update_transformers_transaction(move |_| transformers)
            .unwrap();
        function
    }

    fn create_space(function: ConcatenationFunction) -> CartesianSpace {
        let mut space = CartesianSpace::new(
            "Space 1",
            vec![function],
            vec![Description::new(
                "note",
                10.0,
                20.0,
                Color::BLUE,
                FontInfo::new("Arial", 12.0),
                5.0,
                6.0,
            )],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        );
        space.is_show_grid = true;
        space
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = crate::test_support::temp_file("chart.json", "");

        ProjectLoader
            .save(
                &path,
                &[create_space(create_function(vec![Transformer::Mirror(
                    MirrorTransformer {
                        mirror_x: true,
                        mirror_y: false,
                    },
                )]))],
            )
            .unwrap();

        let spaces = ProjectLoader.load_spaces(&path).unwrap();

        assert_eq!(spaces.len(), 1);
        let space = &spaces[0];
        assert_eq!(space.name, "Space 1");
        assert!(space.is_show_grid);
        assert_eq!(space.x_axis.name, "x");
        assert_eq!(space.x_axis.direction, Direction::Bottom);
        assert_eq!(space.y_axis.direction, Direction::Left);

        assert_eq!(space.functions.len(), 1);
        let function = &space.functions[0];
        assert_eq!(function.name, "f(x)");
        assert_eq!(function.x_points(), [0.0, 1.0, 2.0]);
        assert_eq!(function.line_type, LineType::Polynom);
        assert_eq!(function.function_color, Color::RED);
        assert_eq!(function.transformers().len(), 1);
        assert!(matches!(function.transformers()[0], Transformer::Mirror(_)));

        let (x, y) = function.transformed_points();
        assert_eq!(x, vec![0.0, -1.0, -2.0]);
        assert_eq!(y, vec![0.0, 1.0, 4.0]);

        assert_eq!(space.descriptions.len(), 1);
        assert_eq!(space.descriptions[0].text, "note");

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_uses_original_json_layout() {
        let path = crate::test_support::temp_file("chart.json", "");

        ProjectLoader
            .save(
                &path,
                &[create_space(create_function(vec![
                    Transformer::Mirror(MirrorTransformer {
                        mirror_x: true,
                        mirror_y: false,
                    }),
                    Transformer::Log(LogTransformer {
                        is_x_logarithm: true,
                        x_log_base: 2.0,
                        is_y_logarithm: false,
                        y_log_base: 2.0,
                    }),
                ]))],
            )
            .unwrap();

        let json = std::fs::read_to_string(&path).unwrap();
        assert!(json.contains("\"direction\":\"BOTTOM\""), "{json}");
        assert!(json.contains("\"lineType\":\"POLYNOM\""), "{json}");
        assert!(
            json.contains("\"type\":\"MirrorTransformerSnapshot\""),
            "{json}"
        );
        assert!(
            json.contains("\"type\":\"LogTransformerSnapshot\""),
            "{json}"
        );
        assert!(json.contains("\"isShowGrid\":true"), "{json}");
        assert!(json.contains("\"xPoints\":[0,1,2]"), "{json}");

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_reads_original_kotlin_json() {
        // JSON in the exact kotlinx.serialization layout produced by the
        // original application.
        let json = r#"{
          "spaces": [
            {
              "name": "Simulation Results",
              "functions": [
                {
                  "name": "temp",
                  "xPoints": [0.0, 1.0],
                  "yPoints": [20.0, 21.0],
                  "isHide": false,
                  "functionColor": { "red": 0.0, "green": 0.0, "blue": 1.0, "opacity": 1.0 },
                  "lineSize": 2.0,
                  "lineType": "POLYNOM",
                  "transformers": []
                }
              ],
              "descriptions": [],
              "xAxis": {
                "name": "time",
                "direction": "BOTTOM",
                "styleProperties": {
                  "backgroundColor": { "red": 0.0, "green": 0.0, "blue": 0.0, "opacity": 0.0 },
                  "marksDistanceType": "PIXEL",
                  "marksDistance": 20.0,
                  "marksColor": { "red": 0.0, "green": 0.0, "blue": 0.0, "opacity": 1.0 },
                  "marksFont": { "family": "Arial", "size": 12.0 },
                  "isVisible": false
                },
                "scaleProperties": {
                  "scalingType": "LINEAR",
                  "scalingLogBase": 10.0,
                  "minValue": 0.0,
                  "maxValue": 10.0
                }
              },
              "yAxis": {
                "name": "temp",
                "direction": "LEFT",
                "styleProperties": {
                  "backgroundColor": { "red": 0.0, "green": 0.0, "blue": 0.0, "opacity": 0.0 },
                  "marksDistanceType": "PIXEL",
                  "marksDistance": 20.0,
                  "marksColor": { "red": 0.0, "green": 0.0, "blue": 0.0, "opacity": 1.0 },
                  "marksFont": { "family": "Arial", "size": 12.0 },
                  "isVisible": false
                },
                "scaleProperties": {
                  "scalingType": "LINEAR",
                  "scalingLogBase": 10.0,
                  "minValue": 0.0,
                  "maxValue": 10.0
                }
              },
              "isShowGrid": false
            }
          ]
        }"#;

        let path = crate::test_support::temp_file("chart.json", json);

        let spaces = ProjectLoader.load_spaces(&path).unwrap();

        assert_eq!(spaces.len(), 1);
        let space = &spaces[0];
        assert_eq!(space.name, "Simulation Results");
        assert_eq!(space.functions.len(), 1);
        let function = &space.functions[0];
        assert_eq!(function.name, "temp");
        assert_eq!(function.function_color, Color::BLUE);
        assert_eq!(space.x_axis.style_properties.marks_distance, 20.0);
        assert_eq!(space.y_axis.direction, Direction::Left);

        std::fs::remove_file(&path).ok();
    }
}
