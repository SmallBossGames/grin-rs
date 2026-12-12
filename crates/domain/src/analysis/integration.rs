//! Numerical integration of a data series
//! (C# `Grin.Domain.Analysis.Integration`).

/// Computes the cumulative trapezoidal integral starting from the given
/// initial value. Returns the x array unchanged and the integrated y array.
pub fn trapeze(x: &[f64], y: &[f64], initial_value: f64) -> (Vec<f64>, Vec<f64>) {
    if x.is_empty() {
        return (Vec::new(), Vec::new());
    }

    let mut result_y = vec![0.0; x.len()];
    result_y[0] = initial_value;

    for i in 1..result_y.len() {
        result_y[i] = (y[i] + y[i - 1]) / 2.0 * (x[i] - x[i - 1]) + result_y[i - 1];
    }

    (x.to_vec(), result_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Analysis/IntegrationTests.cs.

    #[test]
    fn trapeze_empty_input_returns_empty() {
        let (result_x, result_y) = trapeze(&[], &[], 0.0);
        assert!(result_x.is_empty());
        assert!(result_y.is_empty());
    }

    #[test]
    fn trapeze_linear_function_is_exact() {
        let x = [0.0, 1.0, 2.0];
        let y = [0.0, 1.0, 2.0];

        let (result_x, result_y) = trapeze(&x, &y, 0.0);

        assert_eq!(result_x, [0.0, 1.0, 2.0]);
        assert_eq!(result_y, [0.0, 0.5, 2.0]);
    }

    #[test]
    fn trapeze_uses_initial_value() {
        let x = [0.0, 1.0];
        let y = [0.0, 1.0];

        let (_, result_y) = trapeze(&x, &y, 5.0);

        assert_eq!(result_y, [5.0, 5.5]);
    }
}
