//! Builds a point series by evaluating an analytic expression across a draw
//! size (C# `Grin.Domain.PointsBuilder`, root namespace).

use crate::expression::{
    CalcError, ConvertError, ExpressionConverter, ExpressionParser, ParseError,
};
use crate::models::{DrawSize, Point};
use std::fmt;

/// Errors produced while building points from an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum PointsBuilderError {
    /// The expression string could not be parsed.
    Parse(ParseError),
    /// The litter sequence could not be converted to inverse Polish notation.
    Conversion(ConvertError),
    /// The expression could not be evaluated.
    Calculation(CalcError),
}

impl fmt::Display for PointsBuilderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PointsBuilderError::Parse(e) => write!(f, "parse failed: {e}"),
            PointsBuilderError::Conversion(e) => write!(f, "conversion failed: {e}"),
            PointsBuilderError::Calculation(e) => write!(f, "calculation failed: {e}"),
        }
    }
}

impl std::error::Error for PointsBuilderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PointsBuilderError::Parse(e) => Some(e),
            PointsBuilderError::Conversion(e) => Some(e),
            PointsBuilderError::Calculation(e) => Some(e),
        }
    }
}

impl From<ParseError> for PointsBuilderError {
    fn from(value: ParseError) -> Self {
        PointsBuilderError::Parse(value)
    }
}

impl From<ConvertError> for PointsBuilderError {
    fn from(value: ConvertError) -> Self {
        PointsBuilderError::Conversion(value)
    }
}

impl From<CalcError> for PointsBuilderError {
    fn from(value: CalcError) -> Self {
        PointsBuilderError::Calculation(value)
    }
}

/// Builds a point series by evaluating an analytic expression across a draw
/// size.
#[derive(Debug, Clone, Copy, Default)]
pub struct PointsBuilder;

impl PointsBuilder {
    /// Evaluates the expression from `draw_size.min_x` to `draw_size.max_x`
    /// (exclusive end) with the given step, as in the C# original.
    pub fn build_points(
        &self,
        draw_size: DrawSize,
        text: &str,
        delta: f64,
    ) -> Result<Vec<Point>, PointsBuilderError> {
        let expression_parser = ExpressionParser;
        let expression_converter = ExpressionConverter;

        let parse = expression_parser.parse(text)?;
        let inverse_polish = expression_converter.infix_to_inverse_polish(&parse)?;
        let calculator = crate::expression::Calculator::new(inverse_polish);

        let mut result = Vec::new();
        let mut current = draw_size.min_x;
        while current < draw_size.max_x {
            result.push(Point::new(current, calculator.calculate(current)?));
            current += delta;
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/PointsBuilderTests.cs.

    #[test]
    fn build_points_evaluates_across_draw_size() {
        let builder = PointsBuilder;

        let points = builder
            .build_points(
                DrawSize {
                    min_x: 0.0,
                    max_x: 3.0,
                    min_y: 0.0,
                    max_y: 10.0,
                },
                "x*x",
                1.0,
            )
            .unwrap();

        assert_eq!(points.len(), 3);
        assert_eq!(points[0], Point::new(0.0, 0.0));
        assert_eq!(points[1], Point::new(1.0, 1.0));
        assert_eq!(points[2], Point::new(2.0, 4.0));
    }

    #[test]
    fn build_points_stops_before_max_x() {
        let builder = PointsBuilder;

        let points = builder
            .build_points(
                DrawSize {
                    min_x: 0.0,
                    max_x: 1.0,
                    min_y: 0.0,
                    max_y: 10.0,
                },
                "x",
                0.5,
            )
            .unwrap();

        let xs: Vec<f64> = points.iter().map(|p| p.x).collect();
        assert_eq!(xs, vec![0.0, 0.5]);
    }
}
