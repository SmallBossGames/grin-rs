//! Numeric helpers for wavelet transforms
//! (C# `WaveletMath`, internal in the C# original).

use super::WaveletError;

/// Checks whether the given number is of type 2^p (1, 2, 4, 8, 16, ...).
pub(crate) fn is_binary(number: usize) -> bool {
    // C#: (int)(Math.Log(number) / Math.Log(2.0)) truncates toward zero.
    let power = ((number as f64).ln() / 2.0f64.ln()) as i32;
    let result = 2.0f64.powi(power);
    result == number as f64
}

/// Returns p of 2^p <= f < 2^(p+1).
pub(crate) fn get_exponent(f: f64) -> i64 {
    (f.ln() / 2.0f64.ln()) as i64
}

/// Returns f times 2^scale_factor.
pub(crate) fn scalb(f: f64, scale_factor: i64) -> f64 {
    f * 2.0f64.powf(scale_factor as f64)
}

/// Decomposes a positive integer into a sum of the largest possible powers
/// of two (ancient Egyptian multiplication), e.g. 42 = 2^5 + 2^3 + 2^1.
pub(crate) fn decompose(number: usize) -> Result<Vec<i64>, WaveletError> {
    if number < 1 {
        return Err(WaveletError::DecomposeTooSmall);
    }

    let mut tmp_arr = vec![0i64; get_exponent(number as f64) as usize + 1];

    let mut pos = 0;
    let mut current = number as f64;
    while current >= 1.0 {
        let power = get_exponent(current);
        tmp_arr[pos] = power;
        current -= scalb(1.0, power);
        pos += 1;
    }

    Ok(tmp_arr[..pos].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decompose_splits_into_powers_of_two() {
        assert_eq!(decompose(42).unwrap(), vec![5, 3, 1]);
        assert_eq!(decompose(12).unwrap(), vec![3, 2]);
        assert_eq!(decompose(1).unwrap(), vec![0]);
    }

    #[test]
    fn decompose_below_one_errors() {
        assert_eq!(decompose(0), Err(WaveletError::DecomposeTooSmall));
    }

    #[test]
    fn is_binary_detects_powers_of_two() {
        assert!(is_binary(1));
        assert!(is_binary(8));
        assert!(!is_binary(3));
    }
}
