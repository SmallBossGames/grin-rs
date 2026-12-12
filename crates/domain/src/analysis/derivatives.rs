//! Finite-difference derivatives of a data series
//! (C# `Grin.Domain.Analysis.Derivatives`).
//!
//! As in the C# original, the derivative of degree `d` shortens the series
//! by `d` samples on the affected side; the y array is mutated in place.

use std::fmt;

/// Errors produced by the finite-difference derivatives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivativeError {
    /// The requested degree is too large for the series length (the C#
    /// original panics with `ArgumentOutOfRangeException` when slicing).
    DegreeOutOfRange,
}

impl fmt::Display for DerivativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DerivativeError::DegreeOutOfRange => {
                write!(f, "derivative degree out of range for the series")
            }
        }
    }
}

impl std::error::Error for DerivativeError {}

/// Computes the left (forward) finite-difference derivative of the given
/// degree. Mutates the input y array; returns truncated views.
///
/// Degree 0 returns the input arrays unchanged (the C# original returns the
/// very same arrays).
pub fn left_derivative<'a>(
    x: &'a [f64],
    y: &'a mut [f64],
    degree: usize,
) -> Result<(&'a [f64], &'a [f64]), DerivativeError> {
    if degree == 0 {
        return Ok((x, y));
    }

    for i in 1..=degree {
        for j in 0..y.len().saturating_sub(i) {
            y[j] = (y[j + 1] - y[j]) / (x[j + 1] - x[j]);
        }
    }

    if degree > x.len() || degree > y.len() {
        return Err(DerivativeError::DegreeOutOfRange);
    }

    // C#: x[..^degree], y[..^degree] — the leading part of each array.
    Ok((&x[..x.len() - degree], &y[..y.len() - degree]))
}

/// Computes the right (backward) finite-difference derivative of the given
/// degree. Mutates the input y array; returns truncated views.
pub fn right_derivative<'a>(
    x: &'a [f64],
    y: &'a mut [f64],
    degree: usize,
) -> Result<(&'a [f64], &'a [f64]), DerivativeError> {
    if degree == 0 {
        return Ok((x, y));
    }

    for i in 1..=degree {
        // C#: for (var j = y.Length - 1; j >= i; j--)
        let mut j = y.len();
        while j > i {
            j -= 1;
            y[j] = (y[j] - y[j - 1]) / (x[j] - x[j - 1]);
        }
    }

    if degree > x.len() || degree > y.len() {
        return Err(DerivativeError::DegreeOutOfRange);
    }

    Ok((&x[degree..], &y[degree..]))
}

/// Computes the central finite-difference derivative of the given degree.
/// Mutates the input y array; returns truncated views.
pub fn both_derivatives<'a>(
    x: &'a [f64],
    y: &'a mut [f64],
    degree: usize,
) -> Result<(&'a [f64], &'a [f64]), DerivativeError> {
    if degree == 0 {
        return Ok((x, y));
    }

    let mut temp_y = vec![0.0; y.len()];

    for i in 1..=degree {
        for j in i..y.len().saturating_sub(i) {
            temp_y[j] = (y[j + 1] - y[j - 1]) / (x[j + 1] - x[j - 1]);
        }

        // The C# original copies the whole temp array back, so the outer
        // samples stay zero.
        y.copy_from_slice(&temp_y);
    }

    if degree * 2 > x.len() || degree * 2 > y.len() {
        return Err(DerivativeError::DegreeOutOfRange);
    }

    Ok((&x[degree..x.len() - degree], &y[degree..y.len() - degree]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Analysis/DerivativesTests.cs.

    #[test]
    fn left_derivative_degree0_returns_same_arrays() {
        let x = [0.0, 1.0, 2.0];
        let mut y = [0.0, 1.0, 4.0];

        let (result_x, result_y) = left_derivative(&x, &mut y, 0).unwrap();

        assert!(std::ptr::eq(result_x.as_ptr(), x.as_ptr()));
        assert!(std::ptr::eq(result_y.as_ptr(), y.as_ptr()));
    }

    #[test]
    fn left_derivative_degree1_of_quadratic() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let mut y = [0.0, 1.0, 4.0, 9.0];

        let (result_x, result_y) = left_derivative(&x, &mut y, 1).unwrap();

        assert_eq!(result_x, [0.0, 1.0, 2.0]);
        assert_eq!(result_y, [1.0, 3.0, 5.0]);
    }

    #[test]
    fn right_derivative_degree1_of_quadratic() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let mut y = [0.0, 1.0, 4.0, 9.0];

        let (result_x, result_y) = right_derivative(&x, &mut y, 1).unwrap();

        assert_eq!(result_x, [1.0, 2.0, 3.0]);
        assert_eq!(result_y, [1.0, 3.0, 5.0]);
    }

    #[test]
    fn both_derivatives_degree1_of_quadratic() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let mut y = [0.0, 1.0, 4.0, 9.0];

        let (result_x, result_y) = both_derivatives(&x, &mut y, 1).unwrap();

        assert_eq!(result_x, [1.0, 2.0]);
        assert_eq!(result_y, [2.0, 4.0]);
    }
}
