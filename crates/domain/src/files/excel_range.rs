//! A cell range of an Excel sheet, e.g. "A1:B10". Rows in the range string
//! are 1-based; the parsed indices are 0-based.
//!
//! The parsing quirks of the C# original are preserved: the row digits are
//! parsed independently of the cell letters (so "A0" yields start row -1),
//! and multi-letter cells use the original's (buggy-looking) bijective
//! column formula.

use std::fmt;

/// Errors produced while parsing an Excel range string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExcelRangeError {
    /// The range string lacks the `start:end` separator (C#
    /// `IndexOutOfRangeException`).
    MissingSeparator,
    /// A cell letter outside `A..=Z` (C# `ArgumentException`: "Can't find
    /// such letter {letter} in excel").
    InvalidLetter(char),
    /// A range part has no parseable row digits (C# `FormatException`).
    InvalidRow,
}

impl fmt::Display for ExcelRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExcelRangeError::MissingSeparator => write!(f, "range must have the form start:end"),
            ExcelRangeError::InvalidLetter(letter) => {
                write!(f, "Can't find such letter {letter} in excel")
            }
            ExcelRangeError::InvalidRow => write!(f, "range part has no row digits"),
        }
    }
}

impl std::error::Error for ExcelRangeError {}

/// A cell range of an Excel sheet (C# `ExcelRange` record).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExcelRange {
    /// 0-based index of the first cell column.
    pub start_cell: usize,
    /// 0-based index of the last cell column.
    pub end_cell: usize,
    /// 0-based index of the first row (may be negative, as the original's
    /// default range "A0:B1" parses to -1).
    pub start_row: i64,
    /// 0-based index of the last row.
    pub end_row: i64,
}

impl ExcelRange {
    /// Creates a range from already parsed indices (C# primary constructor).
    pub const fn new(start_cell: usize, end_cell: usize, start_row: i64, end_row: i64) -> Self {
        ExcelRange {
            start_cell,
            end_cell,
            start_row,
            end_row,
        }
    }

    /// Parses a range string such as "A1:B10" (C# secondary constructor).
    pub fn parse(range: &str) -> Result<Self, ExcelRangeError> {
        let mut parts = range.split(':');
        let (Some(start), Some(end)) = (parts.next(), parts.next()) else {
            return Err(ExcelRangeError::MissingSeparator);
        };

        let start_cell = parse_cell(start)?;
        let end_cell = parse_cell(end)?;
        let start_row = parse_row(start)?;
        let end_row = parse_row(end)?;

        Ok(ExcelRange::new(start_cell, end_cell, start_row, end_row))
    }
}

impl std::str::FromStr for ExcelRange {
    type Err = ExcelRangeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ExcelRange::parse(s)
    }
}

fn parse_cell(text: &str) -> Result<usize, ExcelRangeError> {
    let letters: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();

    if letters.len() > 1 {
        // C#: start.Sum(c => (ParseLetter(c) + 1) * 26) + ParseLetter(last)
        let mut start_sum: i64 = 0;
        let last_index = letters.len() - 1;
        for (idx, c) in letters.iter().enumerate() {
            if idx == last_index {
                break;
            }
            start_sum += (parse_letter(*c)? + 1) * 26;
        }
        let cell = start_sum + parse_letter(letters[last_index])?;
        Ok(cell as usize)
    } else if let Some(last) = letters.first() {
        Ok(parse_letter(*last)? as usize)
    } else {
        // The C# original sums an empty sequence, yielding 0.
        Ok(0)
    }
}

fn parse_row(text: &str) -> Result<i64, ExcelRangeError> {
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err(ExcelRangeError::InvalidRow);
    }
    digits
        .parse::<i64>()
        .map(|value| value - 1)
        .map_err(|_| ExcelRangeError::InvalidRow)
}

fn parse_letter(letter: char) -> Result<i64, ExcelRangeError> {
    match letter {
        'A'..='Z' => Ok(letter as i64 - 'A' as i64),
        _ => Err(ExcelRangeError::InvalidLetter(letter)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Files/FileReaderTests.cs (ExcelRangeTests part).

    #[test]
    fn parse_simple_range_uses_zero_based_indices() {
        let range = ExcelRange::parse("A1:B10").unwrap();

        assert_eq!(range, ExcelRange::new(0, 1, 0, 9),);
    }

    #[test]
    fn parse_default_range_has_negative_start_row() {
        let range = ExcelRange::parse("A0:B1").unwrap();

        assert_eq!(range.start_row, -1);
        assert_eq!(range.end_row, 0);
    }

    #[test]
    fn parse_multi_letter_cells_uses_bijective_columns() {
        let range = ExcelRange::parse("AA1:AZ2").unwrap();

        assert_eq!(range.start_cell, 26);
        assert_eq!(range.end_cell, 51);
    }

    #[test]
    fn parse_high_columns() {
        let range = ExcelRange::parse("BA1:ZZ2").unwrap();

        assert_eq!(range.start_cell, 52);
        assert_eq!(range.end_cell, 701);
    }

    #[test]
    fn parse_missing_separator_errors() {
        assert_eq!(
            ExcelRange::parse("A1"),
            Err(ExcelRangeError::MissingSeparator)
        );
    }

    #[test]
    fn parse_lowercase_letter_errors() {
        assert_eq!(
            ExcelRange::parse("a1:B2"),
            Err(ExcelRangeError::InvalidLetter('a'))
        );
    }
}
