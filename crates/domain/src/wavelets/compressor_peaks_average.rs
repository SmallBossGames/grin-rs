//! Compression that zeroes all coefficients below the average of the minimal
//! and maximal absolute value (C# `CompressorPeaksAverage`, ported from
//! JWave).

/// Peak-average thresholding compressor.
///
/// As in the C# original the compressor is stateful: repeated calls keep
/// the peaks seen so far, and the internal minimum starts at 0.0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompressorPeaksAverage {
    peak_minimum: f64,
    peak_maximum: f64,
    magnitude: f64,
}

impl CompressorPeaksAverage {
    /// The threshold factor applied to the magnitude (C# private const).
    const THRESHOLD: f64 = 1.0;

    /// Creates a fresh compressor.
    pub fn new() -> Self {
        Self::default()
    }

    /// The magnitude calculated by the compression algorithm.
    pub fn magnitude(&self) -> f64 {
        self.magnitude
    }

    /// Compresses the given Hilbert space array by peak average thresholding.
    pub fn compress(&mut self, arr_hilb: &[f64]) -> Vec<f64> {
        for val in arr_hilb {
            let abs_val = val.abs();

            if abs_val <= self.peak_minimum {
                self.peak_minimum = abs_val;
            }

            if abs_val >= self.peak_maximum {
                self.peak_maximum = abs_val;
            }
        }

        let magnitude = 0.5 * (self.peak_maximum - self.peak_minimum);
        self.magnitude = magnitude;

        arr_hilb
            .iter()
            .map(|val| {
                if val.abs() >= magnitude * Self::THRESHOLD {
                    *val
                } else {
                    0.0
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Wavelets/WaveletTests.cs.

    #[test]
    fn compress_zeroes_coefficients_below_peak_average() {
        let mut compressor = CompressorPeaksAverage::new();

        let compressed = compressor.compress(&[0.001, 5.0, -0.002, -5.0]);

        assert_eq!(compressed, vec![0.0, 5.0, 0.0, -5.0]);
    }
}
