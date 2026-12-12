//! Point-series transformers (C# `Grin.Domain.Transforms`).
//!
//! Each concrete transformer mirrors its C# class; the [`Transformer`] enum
//! is the chain element stored on a function (C# keeps `IPointsTransformer`
//! references, Rust needs a concrete type for serialization and copying).

use crate::analysis;
use crate::wavelets::{
    self, AncientEgyptianDecomposition, CompressorPeaksAverage, FastWaveletTransform, Wavelet,
};
use std::fmt;

/// Errors produced by a transformer while mapping a series.
#[derive(Debug, Clone, PartialEq)]
pub enum TransformError {
    /// The derivative degree is out of range for the series.
    Derivative(analysis::derivatives::DerivativeError),
    /// The wavelet transform could not run on the given data.
    Wavelet(wavelets::WaveletError),
}

impl fmt::Display for TransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransformError::Derivative(e) => write!(f, "derivative failed: {e}"),
            TransformError::Wavelet(e) => write!(f, "wavelet transform failed: {e}"),
        }
    }
}

impl std::error::Error for TransformError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TransformError::Derivative(e) => Some(e),
            TransformError::Wavelet(e) => Some(e),
        }
    }
}

impl From<analysis::derivatives::DerivativeError> for TransformError {
    fn from(value: analysis::derivatives::DerivativeError) -> Self {
        TransformError::Derivative(value)
    }
}

impl From<wavelets::WaveletError> for TransformError {
    fn from(value: wavelets::WaveletError) -> Self {
        TransformError::Wavelet(value)
    }
}

/// A transformer that maps a data series (x, y) to a transformed series
/// (C# `IPointsTransformer`).
///
/// The C# original mutates the input arrays in place for the simple
/// transformers and returns new (shorter) arrays for the derivative,
/// integrator and wavelet transformers; the Rust port takes ownership and
/// returns the transformed series either way.
pub trait PointsTransformer {
    /// Transforms the given point arrays.
    fn transform(&self, x: Vec<f64>, y: Vec<f64>) -> Result<(Vec<f64>, Vec<f64>), TransformError>;
}

kotlinx_enum! {
    /// Kind of finite-difference derivative (C# `DerivativeType`).
    pub enum DerivativeType {
        Left = "LEFT" ("Left"),
        Right = "RIGHT" ("Right"),
        Both = "BOTH" ("Both"),
    }
}

kotlinx_enum! {
    /// Which axis is treated as the independent variable for a derivative
    /// (C# `DerivativeAxis`).
    pub enum DerivativeAxis {
        XByY = "X_BY_Y" ("XByY"),
        YByX = "Y_BY_X" ("YByX"),
    }
}

kotlinx_enum! {
    /// Which axis is treated as the independent variable for an integral
    /// (C# `IntegrationAxis`).
    pub enum IntegrationAxis {
        XByY = "X_BY_Y" ("XByY"),
        YByX = "Y_BY_X" ("YByX"),
    }
}

kotlinx_enum! {
    /// Numerical integration method (C# `IntegrationMethod`).
    pub enum IntegrationMethod {
        Trapeze = "TRAPEZE" ("Trapeze"),
    }
}

kotlinx_enum! {
    /// Which axis the wavelet transform is applied to
    /// (C# `WaveletDirection`).
    pub enum WaveletDirection {
        X = "X" ("X"),
        Y = "Y" ("Y"),
        Both = "BOTH" ("Both"),
    }
}

kotlinx_enum! {
    /// Wavelet function used by the wavelet transform
    /// (C# `WaveletTransformFun`).
    pub enum WaveletTransformFun {
        Haar1 = "HAAR1" ("Haar1"),
        Coiflet5 = "COIFLET5" ("Coiflet5"),
        BiOrthogonal68 = "BIORTHOGONAL68" ("BiOrthogonal68"),
        DiscreteMayer = "DISCRETE_MAYER" ("DiscreteMayer"),
        Legendre3 = "LEGENDRE3" ("Legendre3"),
    }
}

/// Transforms a data series by its finite-difference derivative
/// (C# `DerivativeTransformer`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivativeTransformer {
    /// The derivative degree.
    pub degree: usize,
    /// The kind of derivative.
    pub derivative_type: DerivativeType,
    /// Which axis is the independent variable.
    pub axis: DerivativeAxis,
}

impl Default for DerivativeTransformer {
    /// The C# `default(DerivativeTransformer)`: degree 0, left derivative,
    /// x by y (the first enum values).
    fn default() -> Self {
        Self {
            degree: 0,
            derivative_type: DerivativeType::Left,
            axis: DerivativeAxis::XByY,
        }
    }
}

impl PointsTransformer for DerivativeTransformer {
    fn transform(&self, x: Vec<f64>, y: Vec<f64>) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        let (a, mut b) = if self.axis == DerivativeAxis::XByY {
            (y, x)
        } else {
            (x, y)
        };

        let (result_x, result_y) = match self.derivative_type {
            DerivativeType::Left => {
                analysis::derivatives::left_derivative(&a, &mut b, self.degree)?
            }
            DerivativeType::Right => {
                analysis::derivatives::right_derivative(&a, &mut b, self.degree)?
            }
            DerivativeType::Both => {
                analysis::derivatives::both_derivatives(&a, &mut b, self.degree)?
            }
        };

        // The C# original returns slices of the mutated arrays; the result
        // is swapped back when the derivative was taken across the axes.
        let result_x = result_x.to_vec();
        let result_y = result_y.to_vec();
        Ok(if self.axis == DerivativeAxis::XByY {
            (result_y, result_x)
        } else {
            (result_x, result_y)
        })
    }
}

/// Transforms a data series by its cumulative integral
/// (C# `IntegratorTransformer`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntegratorTransformer {
    /// The integral's initial value.
    pub initial_value: f64,
    /// The integration method.
    pub method: IntegrationMethod,
    /// Which axis is the independent variable.
    pub axis: IntegrationAxis,
}

impl Default for IntegratorTransformer {
    fn default() -> Self {
        Self {
            initial_value: 0.0,
            method: IntegrationMethod::Trapeze,
            axis: IntegrationAxis::XByY,
        }
    }
}

impl PointsTransformer for IntegratorTransformer {
    fn transform(&self, x: Vec<f64>, y: Vec<f64>) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        let (a, b) = if self.axis == IntegrationAxis::XByY {
            (y, x)
        } else {
            (x, y)
        };

        // The C# original throws for any method other than Trapeze; the
        // enum has only one method, so the match is exhaustive.
        let (result_x, result_y) = match self.method {
            IntegrationMethod::Trapeze => {
                analysis::integration::trapeze(&a, &b, self.initial_value)
            }
        };

        Ok(if self.axis == IntegrationAxis::XByY {
            (result_y, result_x)
        } else {
            (result_x, result_y)
        })
    }
}

/// Transforms a data series by applying a logarithm to its axes
/// (C# `LogTransformer`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogTransformer {
    /// Whether the x axis is logarithmic.
    pub is_x_logarithm: bool,
    /// The base of the x logarithm.
    pub x_log_base: f64,
    /// Whether the y axis is logarithmic.
    pub is_y_logarithm: bool,
    /// The base of the y logarithm.
    pub y_log_base: f64,
}

impl Default for LogTransformer {
    fn default() -> Self {
        Self {
            is_x_logarithm: false,
            x_log_base: 0.0,
            is_y_logarithm: false,
            y_log_base: 0.0,
        }
    }
}

impl PointsTransformer for LogTransformer {
    fn transform(
        &self,
        mut x: Vec<f64>,
        mut y: Vec<f64>,
    ) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        if self.is_x_logarithm {
            log_array(&mut x, self.x_log_base);
        }

        if self.is_y_logarithm {
            log_array(&mut y, self.y_log_base);
        }

        Ok((x, y))
    }
}

fn log_array(values: &mut [f64], log_base: f64) {
    for value in values.iter_mut() {
        *value = if log_base == 2.0 {
            value.log2()
        } else if log_base == 10.0 {
            value.log10()
        } else {
            value.log(log_base)
        };
    }
}

/// Mirrors a data series across the axes (C# `MirrorTransformer`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MirrorTransformer {
    /// Whether the x axis is mirrored.
    pub mirror_x: bool,
    /// Whether the y axis is mirrored.
    pub mirror_y: bool,
}

impl PointsTransformer for MirrorTransformer {
    fn transform(
        &self,
        mut x: Vec<f64>,
        mut y: Vec<f64>,
    ) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        if self.mirror_x {
            for value in &mut x {
                *value = -*value;
            }
        }

        if self.mirror_y {
            for value in &mut y {
                *value = -*value;
            }
        }

        Ok((x, y))
    }
}

/// Translates a data series by a fixed offset
/// (C# `TranslateTransformer`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TranslateTransformer {
    /// The x offset.
    pub translate_x: f64,
    /// The y offset.
    pub translate_y: f64,
}

impl Default for TranslateTransformer {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }
}

impl PointsTransformer for TranslateTransformer {
    fn transform(
        &self,
        mut x: Vec<f64>,
        mut y: Vec<f64>,
    ) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        for value in &mut x {
            *value += self.translate_x;
        }

        for value in &mut y {
            *value += self.translate_y;
        }

        Ok((x, y))
    }
}

/// Transforms a data series with a wavelet transform: forward transform,
/// peak-average compression, reverse transform, then sorting of the result
/// (C# `WaveletTransformer`).
#[derive(Debug, Clone, PartialEq)]
pub struct WaveletTransformer {
    wavelet_transform_fun: WaveletTransformFun,
    wavelet_direction: WaveletDirection,
    wavelet: Wavelet,
}

impl WaveletTransformer {
    /// Creates the transformer for the given wavelet function and direction.
    pub fn new(
        wavelet_transform_fun: WaveletTransformFun,
        wavelet_direction: WaveletDirection,
    ) -> Self {
        let wavelet = match wavelet_transform_fun {
            WaveletTransformFun::Haar1 => Wavelet::haar1(),
            WaveletTransformFun::Coiflet5 => Wavelet::coiflet5(),
            WaveletTransformFun::BiOrthogonal68 => Wavelet::bi_orthogonal68(),
            WaveletTransformFun::DiscreteMayer => Wavelet::discrete_mayer(),
            WaveletTransformFun::Legendre3 => Wavelet::legendre3(),
        };
        Self {
            wavelet_transform_fun,
            wavelet_direction,
            wavelet,
        }
    }

    /// The wavelet function (C# `WaveletTransformFun` property).
    pub fn wavelet_transform_fun(&self) -> WaveletTransformFun {
        self.wavelet_transform_fun
    }

    /// The transform direction (C# `WaveletDirection` property).
    pub fn wavelet_direction(&self) -> WaveletDirection {
        self.wavelet_direction
    }
}

impl Default for WaveletTransformer {
    fn default() -> Self {
        Self::new(WaveletTransformFun::Haar1, WaveletDirection::X)
    }
}

impl PointsTransformer for WaveletTransformer {
    fn transform(&self, x: Vec<f64>, y: Vec<f64>) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        // One compressor and decomposition serve the whole call; in the
        // Both direction the two axes therefore share the compressor's peak
        // state, as in the C# original.
        let mut compressor = CompressorPeaksAverage::new();
        let decomposition =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(self.wavelet.clone()));

        let mut transform_axis = |arr: Vec<f64>| -> Result<Vec<f64>, TransformError> {
            let compressed = compressor.compress(&decomposition.forward(&arr)?);
            let mut transformed = decomposition.reverse(&compressed)?;
            // The C# Array.Sort is a plain ascending sort.
            transformed.sort_by(f64::total_cmp);
            Ok(transformed)
        };

        Ok(match self.wavelet_direction {
            WaveletDirection::X => (transform_axis(x)?, y),
            WaveletDirection::Y => (x, transform_axis(y)?),
            WaveletDirection::Both => (transform_axis(x)?, transform_axis(y)?),
        })
    }
}

/// One element of a function's transformer chain: one of the six concrete
/// transformers.
#[derive(Debug, Clone, PartialEq)]
pub enum Transformer {
    /// Logarithmic transform (C# `LogTransformerSnapshot` in project files).
    Log(LogTransformer),
    /// Mirror transform (C# `MirrorTransformerSnapshot`).
    Mirror(MirrorTransformer),
    /// Translate transform (C# `TranslateTransformerSnapshot`).
    Translate(TranslateTransformer),
    /// Wavelet transform (C# `WaveletTransformerSnapshot`).
    Wavelet(WaveletTransformer),
    /// Derivative transform (C# `DerivativeTransformerSnapshot`).
    Derivative(DerivativeTransformer),
    /// Integrator transform (C# `IntegratorTransformerSnapshot`).
    Integrator(IntegratorTransformer),
}

impl PointsTransformer for Transformer {
    fn transform(&self, x: Vec<f64>, y: Vec<f64>) -> Result<(Vec<f64>, Vec<f64>), TransformError> {
        match self {
            Transformer::Log(t) => t.transform(x, y),
            Transformer::Mirror(t) => t.transform(x, y),
            Transformer::Translate(t) => t.transform(x, y),
            Transformer::Wavelet(t) => t.transform(x, y),
            Transformer::Derivative(t) => t.transform(x, y),
            Transformer::Integrator(t) => t.transform(x, y),
        }
    }
}

/// Concrete transformers storable in a chain. This backs the C# generic
/// `AddOrUpdateLastTransformer<T>` service method.
pub trait TransformerKind: PointsTransformer + Clone + Default + 'static {
    /// Wraps the concrete transformer into a chain element.
    fn into_transformer(self) -> Transformer;

    /// Borrows the concrete transformer if the chain element holds this
    /// kind (the C# `last is T` check).
    fn from_transformer(t: &Transformer) -> Option<&Self>;
}

macro_rules! impl_transformer_kind {
    ($ty:ty, $variant:ident) => {
        impl TransformerKind for $ty {
            fn into_transformer(self) -> Transformer {
                Transformer::$variant(self)
            }

            fn from_transformer(t: &Transformer) -> Option<&Self> {
                match t {
                    Transformer::$variant(inner) => Some(inner),
                    _ => None,
                }
            }
        }
    };
}

impl_transformer_kind!(LogTransformer, Log);
impl_transformer_kind!(MirrorTransformer, Mirror);
impl_transformer_kind!(TranslateTransformer, Translate);
impl_transformer_kind!(WaveletTransformer, Wavelet);
impl_transformer_kind!(DerivativeTransformer, Derivative);
impl_transformer_kind!(IntegratorTransformer, Integrator);

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Transforms/TransformTests.cs.

    mod derivative_transformer {
        use super::*;

        #[test]
        fn transform_ybyx_left_differentiates_ybyx() {
            let transformer = DerivativeTransformer {
                degree: 1,
                derivative_type: DerivativeType::Left,
                axis: DerivativeAxis::YByX,
            };
            let x = vec![0.0, 1.0, 2.0, 3.0];
            let y = vec![0.0, 1.0, 4.0, 9.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![0.0, 1.0, 2.0]);
            assert_eq!(result_y, vec![1.0, 3.0, 5.0]);
        }

        #[test]
        fn transform_xbyy_left_swaps_result() {
            let transformer = DerivativeTransformer {
                degree: 1,
                derivative_type: DerivativeType::Left,
                axis: DerivativeAxis::XByY,
            };
            let x = vec![0.0, 1.0, 2.0, 3.0];
            let y = vec![0.0, 1.0, 4.0, 9.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![1.0, 1.0 / 3.0, 1.0 / 5.0]);
            assert_eq!(result_y, vec![0.0, 1.0, 4.0]);
        }

        #[test]
        fn transform_ybyx_both_uses_both_derivatives() {
            let transformer = DerivativeTransformer {
                degree: 1,
                derivative_type: DerivativeType::Both,
                axis: DerivativeAxis::YByX,
            };
            let x = vec![0.0, 1.0, 2.0, 3.0];
            let y = vec![0.0, 1.0, 4.0, 9.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![1.0, 2.0]);
            assert_eq!(result_y, vec![2.0, 4.0]);
        }
    }

    mod integrator_transformer {
        use super::*;

        #[test]
        fn transform_ybyx_accumulates_trapeze_integral() {
            let transformer = IntegratorTransformer {
                initial_value: 0.0,
                method: IntegrationMethod::Trapeze,
                axis: IntegrationAxis::YByX,
            };
            let x = vec![0.0, 1.0, 2.0];
            let y = vec![1.0, 3.0, 5.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![0.0, 1.0, 2.0]);
            assert_eq!(result_y, vec![0.0, 2.0, 6.0]);
        }

        #[test]
        fn transform_xbyy_swaps_result() {
            let transformer = IntegratorTransformer {
                initial_value: 0.0,
                method: IntegrationMethod::Trapeze,
                axis: IntegrationAxis::XByY,
            };
            let x = vec![0.0, 1.0, 2.0];
            let y = vec![0.0, 3.0, 5.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![0.0, 1.5, 4.5]);
            assert_eq!(result_y, vec![0.0, 3.0, 5.0]);
        }

        #[test]
        fn transform_uses_initial_value() {
            let transformer = IntegratorTransformer {
                initial_value: 10.0,
                method: IntegrationMethod::Trapeze,
                axis: IntegrationAxis::YByX,
            };
            let x = vec![0.0, 1.0];
            let y = vec![1.0, 3.0];

            let (_, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_y, vec![10.0, 12.0]);
        }
    }

    mod log_transformer {
        use super::*;

        #[test]
        fn transform_base2_applies_log2() {
            let transformer = LogTransformer {
                is_x_logarithm: true,
                x_log_base: 2.0,
                is_y_logarithm: false,
                y_log_base: 2.0,
            };
            let x = vec![1.0, 2.0, 4.0];

            let (result_x, _) = transformer.transform(x, Vec::new()).unwrap();

            assert_eq!(result_x, vec![0.0, 1.0, 2.0]);
        }

        #[test]
        fn transform_base10_applies_log10() {
            let transformer = LogTransformer {
                is_x_logarithm: false,
                x_log_base: 2.0,
                is_y_logarithm: true,
                y_log_base: 10.0,
            };
            let y = vec![1.0, 10.0, 100.0];

            let (_, result_y) = transformer.transform(Vec::new(), y).unwrap();

            assert_eq!(result_y, vec![0.0, 1.0, 2.0]);
        }

        #[test]
        fn transform_other_base_applies_log_with_base() {
            let transformer = LogTransformer {
                is_x_logarithm: true,
                x_log_base: 8.0,
                is_y_logarithm: false,
                y_log_base: 2.0,
            };
            let x = vec![1.0, 8.0, 64.0];

            let (result_x, _) = transformer.transform(x, Vec::new()).unwrap();

            assert_eq!(result_x, vec![0.0, 1.0, 2.0]);
        }

        #[test]
        fn transform_disabled_leaves_arrays_untouched() {
            let transformer = LogTransformer {
                is_x_logarithm: false,
                x_log_base: 2.0,
                is_y_logarithm: false,
                y_log_base: 2.0,
            };
            let x = vec![1.0, 2.0, 4.0];
            let y = vec![1.0, 10.0, 100.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![1.0, 2.0, 4.0]);
            assert_eq!(result_y, vec![1.0, 10.0, 100.0]);
        }
    }

    mod mirror_transformer {
        use super::*;

        #[test]
        fn transform_mirrorx_negates_x_only() {
            let transformer = MirrorTransformer {
                mirror_x: true,
                mirror_y: false,
            };
            let x = vec![1.0, -2.0, 3.0];
            let y = vec![4.0, 5.0, 6.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![-1.0, 2.0, -3.0]);
            assert_eq!(result_y, vec![4.0, 5.0, 6.0]);
        }

        #[test]
        fn transform_mirror_y_negates_y_only() {
            let transformer = MirrorTransformer {
                mirror_x: false,
                mirror_y: true,
            };
            let x = vec![1.0, -2.0, 3.0];
            let y = vec![4.0, 5.0, 6.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![1.0, -2.0, 3.0]);
            assert_eq!(result_y, vec![-4.0, -5.0, -6.0]);
        }
    }

    mod translate_transformer {
        use super::*;

        #[test]
        fn transform_shifts_both_axes() {
            let transformer = TranslateTransformer {
                translate_x: 2.0,
                translate_y: -1.0,
            };
            let x = vec![0.0, 1.0];
            let y = vec![0.0, 1.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_x, vec![2.0, 3.0]);
            assert_eq!(result_y, vec![-1.0, 0.0]);
        }
    }

    mod wavelet_transformer {
        use super::*;

        #[test]
        fn transform_xdirection_sorts_x_and_leaves_y_untouched() {
            let transformer =
                WaveletTransformer::new(WaveletTransformFun::Haar1, WaveletDirection::X);
            let x = vec![4.0, 1.0, 3.0, 2.0];
            let y = vec![10.0, 20.0, 30.0, 40.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert_eq!(result_y, vec![10.0, 20.0, 30.0, 40.0]);
            assert!(result_x.windows(2).all(|w| w[0] <= w[1]));
        }

        #[test]
        fn transform_bothdirection_sorts_both_axes() {
            let transformer =
                WaveletTransformer::new(WaveletTransformFun::Haar1, WaveletDirection::Both);
            let x = vec![4.0, 1.0, 3.0, 2.0];
            let y = vec![30.0, 10.0, 40.0, 20.0];

            let (result_x, result_y) = transformer.transform(x, y).unwrap();

            assert!(result_x.windows(2).all(|w| w[0] <= w[1]));
            assert!(result_y.windows(2).all(|w| w[0] <= w[1]));
        }
    }
}
