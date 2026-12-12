//! Fast wavelet transform for arrays of length 2^p
//! (C# `FastWaveletTransform`, ported from JWave).

use super::{Wavelet, WaveletError, wavelet_math};

/// Fast wavelet transform for arrays of length 2^p.
#[derive(Debug, Clone, PartialEq)]
pub struct FastWaveletTransform {
    wavelet: Wavelet,
}

impl FastWaveletTransform {
    /// Creates the transform for the given wavelet.
    pub fn new(wavelet: Wavelet) -> Self {
        Self { wavelet }
    }

    /// Performs the forward transform by the maximal number of levels.
    pub fn forward(&self, arr_time: &[f64]) -> Result<Vec<f64>, WaveletError> {
        if !wavelet_math::is_binary(arr_time.len()) {
            return Err(WaveletError::NotPowerOfTwo);
        }
        self.forward_to_level(arr_time, wavelet_math::get_exponent(arr_time.len() as f64))
    }

    /// Performs the forward transform up to the given level
    /// (C# `Forward(arrTime, level)` overload).
    pub fn forward_to_level(&self, arr_time: &[f64], level: i64) -> Result<Vec<f64>, WaveletError> {
        if !wavelet_math::is_binary(arr_time.len()) {
            return Err(WaveletError::NotPowerOfTwo);
        }

        let no_of_levels = wavelet_math::get_exponent(arr_time.len() as f64);
        if level < 0 || level > no_of_levels {
            return Err(WaveletError::InvalidLevel);
        }

        let mut arr_hilb = arr_time.to_vec();

        let mut l = 0i64;
        let mut h = arr_hilb.len();
        let transform_wavelength = self.wavelet.transform_wavelength;
        while h >= transform_wavelength && l < level {
            let arr_temp_part = self.wavelet.forward(&arr_hilb, h);
            arr_hilb[..h].copy_from_slice(&arr_temp_part);
            h >>= 1;
            l += 1;
        }

        Ok(arr_hilb)
    }

    /// Performs the reverse transform from the maximal level.
    pub fn reverse(&self, arr_hilb: &[f64]) -> Result<Vec<f64>, WaveletError> {
        if !wavelet_math::is_binary(arr_hilb.len()) {
            return Err(WaveletError::NotPowerOfTwo);
        }
        self.reverse_to_level(arr_hilb, wavelet_math::get_exponent(arr_hilb.len() as f64))
    }

    /// Performs the reverse transform starting from the given level
    /// (C# `Reverse(arrHilb, level)` overload).
    pub fn reverse_to_level(&self, arr_hilb: &[f64], level: i64) -> Result<Vec<f64>, WaveletError> {
        if !wavelet_math::is_binary(arr_hilb.len()) {
            return Err(WaveletError::NotPowerOfTwo);
        }

        let length = arr_hilb.len();
        let no_of_levels = wavelet_math::get_exponent(length as f64);
        if level < 0 || level > no_of_levels {
            return Err(WaveletError::InvalidLevel);
        }

        let mut arr_time = arr_hilb.to_vec();

        let transform_wavelength = self.wavelet.transform_wavelength;
        let mut h = transform_wavelength;

        let steps = wavelet_math::get_exponent(length as f64);
        for _ in level..steps {
            h <<= 1;
        }

        while h <= arr_time.len() && h >= transform_wavelength {
            let arr_temp_part = self.wavelet.reverse(&arr_time, h);
            arr_time[..h].copy_from_slice(&arr_temp_part);
            h <<= 1;
        }

        Ok(arr_time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wavelets::{AncientEgyptianDecomposition, Wavelet};

    // Ported from Grin.Tests/Wavelets/WaveletTests.cs. Reference values were
    // produced by the original JWave 1.0.3 Java implementation on the same
    // inputs.

    const FWT_INPUT: [f64; 8] = [3.0, -1.0, 4.0, -1.0, 5.0, 9.0, 2.0, 6.0];

    fn assert_close(actual: &[f64], expected: &[f64], tolerance: f64) {
        assert_eq!(actual.len(), expected.len());
        for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (a - e).abs() <= tolerance,
                "index {i}: {a} != {e} (tolerance {tolerance})"
            );
        }
    }

    #[test]
    fn haar1_forward_matches_jwave_reference() {
        let forward = FastWaveletTransform::new(Wavelet::haar1())
            .forward(&FWT_INPUT)
            .unwrap();
        assert_close(
            &forward,
            &[
                9.545941546018389,
                -6.010407640085653,
                -0.5,
                3.0,
                2.82842712474619,
                3.5355339059327373,
                -2.8284271247461903,
                -2.82842712474619,
            ],
            1e-9,
        );
    }

    #[test]
    fn coiflet5_forward_matches_jwave_reference() {
        let forward = FastWaveletTransform::new(Wavelet::coiflet5())
            .forward(&FWT_INPUT)
            .unwrap();
        assert_close(
            &forward,
            &[
                9.545941547860359,
                -4.947882326651033,
                0.5716481018852024,
                -2.7574034586166283,
                4.635957213097865,
                0.6136233000460226,
                -5.21043229687197,
                0.6679585706421933,
            ],
            1e-9,
        );
    }

    #[test]
    fn bi_orthogonal68_forward_matches_jwave_reference() {
        let forward = FastWaveletTransform::new(Wavelet::bi_orthogonal68())
            .forward(&FWT_INPUT)
            .unwrap();
        assert_close(
            &forward,
            &[
                9.545941546018408,
                2.5848224269373468,
                1.9503613228492322,
                -4.392650490352461,
                -0.6043105658514863,
                -4.570691101814672,
                -0.6178215220497975,
                5.085716408529217,
            ],
            1e-9,
        );
    }

    #[test]
    fn discrete_mayer_forward_matches_jwave_reference() {
        let forward = FastWaveletTransform::new(Wavelet::discrete_mayer())
            .forward(&FWT_INPUT)
            .unwrap();
        assert_close(
            &forward,
            &[
                9.548898114006231,
                4.982814092084107,
                -2.5350047514858214,
                0.40465587630106464,
                -5.286175914443454,
                0.7172287680745498,
                4.633026393502711,
                0.6283457722711719,
            ],
            1e-9,
        );
    }

    #[test]
    fn legendre3_forward_matches_jwave_reference() {
        let forward = FastWaveletTransform::new(Wavelet::legendre3())
            .forward(&FWT_INPUT)
            .unwrap();
        assert_close(
            &forward,
            &[
                -9.545941546018389,
                -1.006625888940126,
                0.10583496093750044,
                1.2222900390625,
                0.0994368911043586,
                0.7789223136508061,
                -0.2651650429449554,
                -1.3203009429967567,
            ],
            1e-9,
        );
    }

    #[test]
    fn haar1_forward_then_reverse_round_trips() {
        let transform = FastWaveletTransform::new(Wavelet::haar1());
        let restored = transform
            .reverse(&transform.forward(&FWT_INPUT).unwrap())
            .unwrap();
        assert_close(&restored, &FWT_INPUT, 1e-6);
    }

    #[test]
    fn coiflet5_forward_then_reverse_round_trips() {
        let transform = FastWaveletTransform::new(Wavelet::coiflet5());
        let restored = transform
            .reverse(&transform.forward(&FWT_INPUT).unwrap())
            .unwrap();
        assert_close(&restored, &FWT_INPUT, 1e-6);
    }

    #[test]
    fn forward_non_binary_length_errors() {
        let transform = FastWaveletTransform::new(Wavelet::haar1());
        assert_eq!(
            transform.forward(&[1.0, 2.0, 3.0]),
            Err(WaveletError::NotPowerOfTwo)
        );
    }

    #[test]
    fn haar1_round_trips_through_ancient_egyptian_decomposition() {
        // The C# suite round-trips a 12-sample array through the AED.
        let input = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let decomposition =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::haar1()));
        let restored = decomposition
            .reverse(&decomposition.forward(&input).unwrap())
            .unwrap();
        assert_close(&restored, &input, 1e-6);
    }
}
