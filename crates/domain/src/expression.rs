//! The expression engine (C# `Grin.Domain.Expression`): a parser turning an
//! infix expression string into litters, a converter to inverse Polish
//! notation, and a calculator evaluating the result at a given x.
//!
//! Note (original quirk): the parser recognizes no brackets — `(` and `)`
//! are silently ignored — and there is no unary minus support.

use std::fmt;

/// Characters recognized by the expression parser (C# `Litters`).
pub struct Litters;

impl Litters {
    /// The addition character.
    pub const PLUS: char = '+';
    /// The subtraction character.
    pub const MINUS: char = '-';
    /// The decimal point character.
    pub const DOT: char = '.';
    /// The independent variable character.
    pub const X: char = 'x';
    /// The multiplication character.
    pub const MULTIPLY: char = '*';
    /// The division character.
    pub const DEL: char = '\\';
}

/// A single token of a parsed function expression.
///
/// The C# original models each litter as its own record type (`Number`,
/// `X`, `PlusOperator`, ...); here they are the variants of one enum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Litter {
    /// A numeric literal (C# `Number`).
    Number(f64),
    /// The independent variable x (C# `X`).
    X,
    /// The addition operator (C# `PlusOperator`).
    PlusOperator,
    /// The subtraction operator (C# `MinusOperator`).
    MinusOperator,
    /// The multiplication operator (C# `MultiplyOperator`).
    MultiplyOperator,
    /// The division operator (C# `DelOperator`).
    DelOperator,
    /// A left bracket (C# `LeftBracket`). The parser never emits it.
    LeftBracket,
    /// A right bracket (C# `RightBracket`). The parser never emits it.
    RightBracket,
}

/// Errors produced while parsing an expression string.
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    /// A numeric literal could not be parsed (C# `FormatException`).
    InvalidNumber(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidNumber(text) => write!(f, "invalid number: {text}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a function expression string into a sequence of litters
/// (C# `ExpressionParser`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ExpressionParser;

impl ExpressionParser {
    /// Parses the given expression string into a litter sequence.
    ///
    /// Digits and decimal points accumulate into numeric literals; every
    /// other character is an operator or the variable x. A multiplication
    /// litter is inserted between a number and a following x (`2x` becomes
    /// `2 * x`).
    pub fn parse(&self, input: &str) -> Result<Vec<Litter>, ParseError> {
        let mut memory: Vec<char> = Vec::new();
        let mut result: Vec<Litter> = Vec::new();

        for ch in input.chars() {
            match ch {
                Litters::PLUS => {
                    add_number_if_pending(&mut memory, &mut result)?;
                    result.push(Litter::PlusOperator);
                }
                Litters::MINUS => {
                    add_number_if_pending(&mut memory, &mut result)?;
                    result.push(Litter::MinusOperator);
                }
                Litters::DEL => {
                    add_number_if_pending(&mut memory, &mut result)?;
                    result.push(Litter::DelOperator);
                }
                Litters::MULTIPLY => {
                    add_number_if_pending(&mut memory, &mut result)?;
                    result.push(Litter::MultiplyOperator);
                }
                Litters::X => {
                    add_number_if_pending(&mut memory, &mut result)?;
                    if matches!(result.last(), Some(Litter::Number(_))) {
                        result.push(Litter::MultiplyOperator);
                    }
                    result.push(Litter::X);
                }
                _ => {
                    if ch.is_numeric() || ch == Litters::DOT {
                        memory.push(ch);
                    }
                }
            }
        }

        add_number_if_pending(&mut memory, &mut result)?;
        Ok(result)
    }
}

fn add_number_if_pending(
    memory: &mut Vec<char>,
    result: &mut Vec<Litter>,
) -> Result<(), ParseError> {
    if !memory.is_empty() {
        let text: String = memory.iter().collect();
        let value: f64 = text
            .parse()
            .map_err(|_| ParseError::InvalidNumber(text.clone()))?;
        result.push(Litter::Number(value));
        memory.clear();
    }
    Ok(())
}

/// Errors produced while converting an expression to inverse Polish
/// notation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConvertError {
    /// A right bracket had no matching left bracket (C#
    /// `InvalidOperationException` from popping an empty stack).
    UnbalancedBrackets,
}

impl fmt::Display for ConvertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConvertError::UnbalancedBrackets => write!(f, "unbalanced brackets"),
        }
    }
}

impl std::error::Error for ConvertError {}

/// Converts an infix litter sequence to inverse Polish notation
/// (C# `ExpressionConverter`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ExpressionConverter;

impl ExpressionConverter {
    /// Converts the given infix litter sequence to inverse Polish notation.
    ///
    /// The precedence rules are the original's: `+` pops `*`, `\` and `-`;
    /// `-` pops `*`, `\` and `+`; `\` pops `*`; `*` pops `\`.
    pub fn infix_to_inverse_polish(&self, input: &[Litter]) -> Result<Vec<Litter>, ConvertError> {
        let mut out_array: Vec<Litter> = Vec::new();
        let mut operation_stack: Vec<Litter> = Vec::new();

        for obj in input {
            match obj {
                Litter::Number(_) | Litter::X => out_array.push(*obj),
                Litter::PlusOperator => {
                    pop_if(&mut operation_stack, &mut out_array, &|top| {
                        matches!(
                            top,
                            Litter::MultiplyOperator | Litter::DelOperator | Litter::MinusOperator
                        )
                    });
                    operation_stack.push(*obj);
                }
                Litter::MinusOperator => {
                    pop_if(&mut operation_stack, &mut out_array, &|top| {
                        matches!(
                            top,
                            Litter::MultiplyOperator | Litter::DelOperator | Litter::PlusOperator
                        )
                    });
                    operation_stack.push(*obj);
                }
                Litter::DelOperator => {
                    pop_if(&mut operation_stack, &mut out_array, &|top| {
                        matches!(top, Litter::MultiplyOperator)
                    });
                    operation_stack.push(*obj);
                }
                Litter::MultiplyOperator => {
                    pop_if(&mut operation_stack, &mut out_array, &|top| {
                        matches!(top, Litter::DelOperator)
                    });
                    operation_stack.push(*obj);
                }
                Litter::LeftBracket => operation_stack.push(*obj),
                Litter::RightBracket => {
                    loop {
                        match operation_stack.pop() {
                            Some(Litter::LeftBracket) => break,
                            Some(op) => out_array.push(op),
                            None => return Err(ConvertError::UnbalancedBrackets),
                        }
                    }
                    // The original clears the whole stack here, which also
                    // discards any enclosing left brackets.
                    operation_stack.clear();
                }
            }
        }

        while let Some(op) = operation_stack.pop() {
            out_array.push(op);
        }

        Ok(out_array)
    }
}

fn pop_if(
    operation_stack: &mut Vec<Litter>,
    out_array: &mut Vec<Litter>,
    predicate: &dyn Fn(&Litter) -> bool,
) {
    if operation_stack.last().is_some_and(predicate)
        && let Some(top) = operation_stack.pop()
    {
        out_array.push(top);
    }
}

/// Errors produced while evaluating a litter sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// The operand stack underflowed, i.e. the sequence is not a valid
    /// inverse Polish notation (C# `InvalidOperationException`).
    EmptyStack,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::EmptyStack => write!(f, "operand stack underflow"),
        }
    }
}

impl std::error::Error for CalcError {}

/// Evaluates an inverse Polish litter sequence at a given x
/// (C# `Calculator`).
pub struct Calculator {
    list: Vec<Litter>,
}

impl Calculator {
    /// Creates a calculator for the given litter sequence.
    pub fn new(list: Vec<Litter>) -> Self {
        Calculator { list }
    }

    /// Evaluates the expression at the given x.
    ///
    /// The pop order of the binary operators follows the C# port exactly:
    /// the first popped operand is the left one (`a - b` computes
    /// `top - second`), which is what the Kotlin original gets wrong for
    /// `-` and `\`.
    pub fn calculate(&self, x: f64) -> Result<f64, CalcError> {
        let mut stack: Vec<f64> = Vec::new();
        for it in &self.list {
            match it {
                Litter::Number(value) => stack.push(*value),
                Litter::X => stack.push(x),
                Litter::PlusOperator => {
                    let top = stack.pop().ok_or(CalcError::EmptyStack)?;
                    let second = stack.pop().ok_or(CalcError::EmptyStack)?;
                    stack.push(top + second);
                }
                Litter::MinusOperator => {
                    let top = stack.pop().ok_or(CalcError::EmptyStack)?;
                    let second = stack.pop().ok_or(CalcError::EmptyStack)?;
                    stack.push(top - second);
                }
                Litter::DelOperator => {
                    let top = stack.pop().ok_or(CalcError::EmptyStack)?;
                    let second = stack.pop().ok_or(CalcError::EmptyStack)?;
                    stack.push(top / second);
                }
                Litter::MultiplyOperator => {
                    let top = stack.pop().ok_or(CalcError::EmptyStack)?;
                    let second = stack.pop().ok_or(CalcError::EmptyStack)?;
                    stack.push(top * second);
                }
                // The C# calculator ignores brackets.
                Litter::LeftBracket | Litter::RightBracket => {}
            }
        }

        stack.pop().ok_or(CalcError::EmptyStack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Expression/ExpressionParserTests.cs.

    #[test]
    fn parse_simple_expression() {
        let parser = ExpressionParser;
        let result = parser.parse("2+2").unwrap();
        assert_eq!(
            result,
            vec![
                Litter::Number(2.0),
                Litter::PlusOperator,
                Litter::Number(2.0)
            ]
        );
    }

    #[test]
    fn parse_simple_double_plus() {
        let parser = ExpressionParser;
        let result = parser.parse("2+2+2").unwrap();
        assert_eq!(
            result,
            vec![
                Litter::Number(2.0),
                Litter::PlusOperator,
                Litter::Number(2.0),
                Litter::PlusOperator,
                Litter::Number(2.0),
            ]
        );
    }

    #[test]
    fn parse_with_double_and_x() {
        let parser = ExpressionParser;
        let result = parser.parse("2x+2.5x").unwrap();
        assert_eq!(
            result,
            vec![
                Litter::Number(2.0),
                Litter::MultiplyOperator,
                Litter::X,
                Litter::PlusOperator,
                Litter::Number(2.5),
                Litter::MultiplyOperator,
                Litter::X,
            ]
        );
    }

    // Ported from Grin.Tests/Expression/ExpressionConverterTests.cs.

    #[test]
    fn convert_simple_expression() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let list = parser.parse("2+2").unwrap();
        let inverse_polish = converter.infix_to_inverse_polish(&list).unwrap();
        assert_eq!(
            inverse_polish,
            vec![
                Litter::Number(2.0),
                Litter::Number(2.0),
                Litter::PlusOperator
            ]
        );
    }

    #[test]
    fn convert_with_double_and_x() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let list = parser.parse("2x+2.5x").unwrap();
        let inverse_polish = converter.infix_to_inverse_polish(&list).unwrap();
        assert_eq!(
            inverse_polish,
            vec![
                Litter::Number(2.0),
                Litter::X,
                Litter::MultiplyOperator,
                Litter::Number(2.5),
                Litter::X,
                Litter::MultiplyOperator,
                Litter::PlusOperator,
            ]
        );
    }

    // Ported from Grin.Tests/Expression/CalculatorTests.cs.

    #[test]
    fn calculate_simple() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let res = converter
            .infix_to_inverse_polish(&parser.parse("2+2").unwrap())
            .unwrap();
        let calculator = Calculator::new(res);
        assert_eq!(calculator.calculate(0.0).unwrap(), 4.0);
    }

    #[test]
    fn calculate_with_x() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let res = converter
            .infix_to_inverse_polish(&parser.parse("2x+2.5x").unwrap())
            .unwrap();
        let calculator = Calculator::new(res);
        assert_eq!(calculator.calculate(1.0).unwrap(), 4.5);
    }

    // The C# pop order for `-` and `\`: top minus second. "5-3" must be -2.
    #[test]
    fn calculate_minus_uses_csharp_pop_order() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let res = converter
            .infix_to_inverse_polish(&parser.parse("5-3").unwrap())
            .unwrap();
        let calculator = Calculator::new(res);
        assert_eq!(calculator.calculate(0.0).unwrap(), -2.0);
    }

    #[test]
    fn calculate_division_uses_csharp_pop_order() {
        let parser = ExpressionParser;
        let converter = ExpressionConverter;
        let res = converter
            .infix_to_inverse_polish(&parser.parse("6\\3").unwrap())
            .unwrap();
        let calculator = Calculator::new(res);
        assert_eq!(calculator.calculate(0.0).unwrap(), 0.5);
    }

    #[test]
    fn calculate_empty_sequence_errors() {
        let calculator = Calculator::new(Vec::new());
        assert_eq!(calculator.calculate(0.0), Err(CalcError::EmptyStack));
    }
}
