//! Wavelet transforms (C# `Grin.Domain.Wavelets`, ported from JWave, MIT
//! license, Christian Scheiblich).

pub mod ancient_egyptian_decomposition;
pub mod compressor_peaks_average;
pub mod fast_wavelet_transform;
mod wavelet;
pub(crate) mod wavelet_math;

pub use ancient_egyptian_decomposition::AncientEgyptianDecomposition;
pub use compressor_peaks_average::CompressorPeaksAverage;
pub use fast_wavelet_transform::FastWaveletTransform;
pub use wavelet::{Wavelet, WaveletError};
