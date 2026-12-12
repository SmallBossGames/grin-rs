//! Decomposition of arrays of arbitrary length into sub arrays of length
//! 2^p (ancient Egyptian decomposition), transforming each sub array
//! (C# `AncientEgyptianDecomposition`, ported from JWave).

use super::{FastWaveletTransform, WaveletError, wavelet_math};

/// Decomposes arrays of arbitrary length into sub arrays of length 2^p and
/// transforms each sub array.
#[derive(Debug, Clone, PartialEq)]
pub struct AncientEgyptianDecomposition {
    basic_transform: FastWaveletTransform,
}

impl AncientEgyptianDecomposition {
    /// Creates the decomposition around the given basic transform.
    pub fn new(basic_transform: FastWaveletTransform) -> Self {
        Self { basic_transform }
    }

    /// Forward transform of an array of arbitrary length.
    pub fn forward(&self, arr_time: &[f64]) -> Result<Vec<f64>, WaveletError> {
        let mut arr_hilb = vec![0.0; arr_time.len()];

        let multipliers = wavelet_math::decompose(arr_time.len())?;

        let mut off_set = 0usize;
        for multiplier in multipliers {
            let sub_length = wavelet_math::scalb(1.0, multiplier) as usize;
            let arr_time_sub = arr_time[off_set..off_set + sub_length].to_vec();

            let arr_hilb_sub = self.basic_transform.forward(&arr_time_sub)?;
            arr_hilb[off_set..off_set + arr_hilb_sub.len()].copy_from_slice(&arr_hilb_sub);

            off_set += arr_hilb_sub.len();
        }

        Ok(arr_hilb)
    }

    /// Reverse transform of an array of arbitrary length.
    pub fn reverse(&self, arr_hilb: &[f64]) -> Result<Vec<f64>, WaveletError> {
        let mut arr_time = vec![0.0; arr_hilb.len()];

        let multipliers = wavelet_math::decompose(arr_hilb.len())?;

        let mut off_set = 0usize;
        for multiplier in multipliers {
            let sub_length = wavelet_math::scalb(1.0, multiplier) as usize;
            let arr_hilb_sub = arr_hilb[off_set..off_set + sub_length].to_vec();

            let arr_time_sub = self.basic_transform.reverse(&arr_hilb_sub)?;
            arr_time[off_set..off_set + arr_time_sub.len()].copy_from_slice(&arr_time_sub);

            off_set += arr_time_sub.len();
        }

        Ok(arr_time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wavelets::{FastWaveletTransform, Wavelet};

    // Ported from Grin.Tests/Wavelets/WaveletTests.cs (ancient Egyptian
    // decomposition part). Reference values were produced by the original
    // JWave 1.0.3 Java implementation on the same inputs.

    const AED_INPUT: [f64; 12] = [
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ];

    fn assert_close(actual: &[f64], expected: &[f64], tolerance: f64) {
        assert_eq!(actual.len(), expected.len());
        for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (a - e).abs() <= tolerance,
                "index {i}: {a} != {e} (tolerance {tolerance})"
            );
        }
    }

    // The expected values are the exact JWave reference outputs; they
    // differ from Rust's f64 constants in the last digit.
    #[test]
    #[allow(clippy::approx_constant)]
    fn haar1_forward_matches_jwave_reference() {
        let forward =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::haar1()))
                .forward(&AED_INPUT)
                .unwrap();
        assert_close(
            &forward,
            &[
                12.727922061357852,
                -5.656854249492377,
                -1.9999999999999993,
                -1.9999999999999991,
                -0.7071067811865475,
                -0.7071067811865475,
                -0.7071067811865475,
                -0.7071067811865479,
                20.999999999999993,
                -1.9999999999999982,
                -0.707106781186547,
                -0.7071067811865479,
            ],
            1e-9,
        );
    }

    #[test]
    fn coiflet5_forward_matches_jwave_reference() {
        let forward =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::coiflet5()))
                .forward(&AED_INPUT)
                .unwrap();
        assert_close(
            &forward,
            &[
                12.72792206257204,
                -4.725284746784944,
                3.0620853147672165,
                -0.1032095108631024,
                0.7958583488612575,
                -0.2349847898567225,
                -0.30677811548391765,
                -3.0825225606300557,
                20.99999999985616,
                1.4794379055520526,
                0.24454011923425453,
                -1.6587536726978043,
            ],
            1e-9,
        );
    }

    #[test]
    fn bi_orthogonal68_forward_matches_jwave_reference() {
        let forward = AncientEgyptianDecomposition::new(FastWaveletTransform::new(
            Wavelet::bi_orthogonal68(),
        ))
        .forward(&AED_INPUT)
        .unwrap();
        assert_close(
            &forward,
            &[
                12.72792206135804,
                2.3780564868008405,
                4.579095211783557,
                -1.322709655112945,
                3.035630917814545,
                -0.6301057876303988,
                0.11574003917425002,
                0.3071619553875371,
                21.000000000000078,
                1.6281927783351833,
                1.5756854784943137,
                -0.1614719161215155,
            ],
            1e-9,
        );
    }

    #[test]
    fn discrete_mayer_forward_matches_jwave_reference() {
        let forward =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::discrete_mayer()))
                .forward(&AED_INPUT)
                .unwrap();
        assert_close(
            &forward,
            &[
                12.732081981088053,
                4.815181616581608,
                -0.005037896676437699,
                2.817819656573874,
                -0.3019259321280267,
                -3.123692532182692,
                0.8766485898536821,
                -0.29903293266458164,
                21.000317838663104,
                1.397162814779368,
                0.2808361014043525,
                -1.7178879598821104,
            ],
            1e-9,
        );
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn legendre3_forward_matches_jwave_reference() {
        let forward =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::legendre3()))
                .forward(&AED_INPUT)
                .unwrap();
        assert_close(
            &forward,
            &[
                -12.727922061357852,
                0.0,
                -1.5605468749999996,
                -0.5644531249999996,
                1.3258252147247767,
                1.3258252147247764,
                0.08838834764831838,
                0.08838834764831849,
                20.999999999999996,
                -1.0624999999999991,
                0.707106781186547,
                0.707106781186547,
            ],
            1e-9,
        );
    }

    #[test]
    fn haar1_forward_then_reverse_round_trips_non_binary_length() {
        let decomposition =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::haar1()));
        let restored = decomposition
            .reverse(&decomposition.forward(&AED_INPUT).unwrap())
            .unwrap();
        assert_close(&restored, &AED_INPUT, 1e-6);
    }

    #[test]
    fn coiflet5_forward_then_reverse_round_trips_non_binary_length() {
        let decomposition =
            AncientEgyptianDecomposition::new(FastWaveletTransform::new(Wavelet::coiflet5()));
        let restored = decomposition
            .reverse(&decomposition.forward(&AED_INPUT).unwrap())
            .unwrap();
        assert_close(&restored, &AED_INPUT, 1e-6);
    }
}
