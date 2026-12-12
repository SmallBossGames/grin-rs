//! Finds intersection points between two polylines
//! (C# `Grin.Domain.Analysis.IntersectionSearcher`).

/// Finds all intersection points between the two given polylines.
///
/// Each pair of segments is tested with the cross-product sign heuristic of
/// the C# original; the intersection point is placed on the first segment.
pub fn find_intersections(
    first_x: &[f64],
    first_y: &[f64],
    second_x: &[f64],
    second_y: &[f64],
) -> Vec<(f64, f64)> {
    let mut result = Vec::new();

    for i in 0..first_x.len().saturating_sub(1) {
        for j in 0..second_x.len().saturating_sub(1) {
            let left_center_x = first_x[i + 1] - first_x[i];
            let left_center_y = first_y[i + 1] - first_y[i];

            let left_up_x = second_x[j] - first_x[i];
            let left_up_y = second_y[j] - first_y[i];

            let left_down_x = second_x[j + 1] - first_x[i];
            let left_down_y = second_y[j + 1] - first_y[i];

            let left_up_cross = cross(left_center_x, left_center_y, left_up_x, left_up_y);
            let left_down_cross = cross(left_center_x, left_center_y, left_down_x, left_down_y);

            if left_up_cross.signum() == left_down_cross.signum() {
                continue;
            }

            let right_center_x = second_x[j + 1] - second_x[j];
            let right_center_y = second_y[j + 1] - second_y[j];

            let right_up_x = first_x[i] - second_x[j];
            let right_up_y = first_y[i] - second_y[j];

            let right_down_x = first_x[i + 1] - second_x[j];
            let right_down_y = first_y[i + 1] - second_y[j];

            let right_up_cross = cross(right_center_x, right_center_y, right_up_x, right_up_y);
            let right_down_cross =
                cross(right_center_x, right_center_y, right_down_x, right_down_y);

            if right_up_cross.signum() == right_down_cross.signum() {
                continue;
            }

            let t = (left_up_cross / (left_down_cross - left_up_cross)).abs();
            result.push((
                first_x[i] + left_center_x * t,
                first_y[i] + left_center_y * t,
            ));
        }
    }

    result
}

fn cross(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    x1 * y2 - x2 * y1
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Analysis/IntersectionSearcherTests.cs.

    #[test]
    fn find_intersections_crossing_segments_finds_intersection() {
        let first_x = [0.0, 2.0];
        let first_y = [0.0, 0.0];
        let second_x = [1.0, 1.0];
        let second_y = [-1.0, 1.0];

        let result = find_intersections(&first_x, &first_y, &second_x, &second_y);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0], (1.0, 0.0));
    }

    #[test]
    fn find_intersections_parallel_segments_finds_none() {
        let first_x = [0.0, 2.0];
        let first_y = [0.0, 0.0];
        let second_x = [0.0, 2.0];
        let second_y = [1.0, 1.0];

        let result = find_intersections(&first_x, &first_y, &second_x, &second_y);

        assert!(result.is_empty());
    }
}
