//! Reads a CSV file into a grid of string cells
//! (C# `Grin.Domain.Files.CsvReader`).

use super::FileReaderMode;
use std::fmt;

/// Errors produced while reading a CSV file.
#[derive(Debug)]
pub enum CsvError {
    /// The file could not be read (C# `IOException`).
    Io(std::io::Error),
    /// The delimiter is empty (C# `ArgumentException` from `String.Split`).
    InvalidDelimiter,
    /// A line has an odd number of cells in sequence mode (C#
    /// `InvalidDataException`).
    OddCellCount,
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::Io(e) => write!(f, "I/O error: {e}"),
            CsvError::InvalidDelimiter => write!(f, "delimiter must not be empty"),
            CsvError::OddCellCount => write!(f, "Неверное количество колонок"),
        }
    }
}

impl std::error::Error for CsvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CsvError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for CsvError {
    fn from(value: std::io::Error) -> Self {
        CsvError::Io(value)
    }
}

/// Reads a CSV file into a grid of string cells.
#[derive(Debug, Clone, Copy, Default)]
pub struct CsvReader;

impl CsvReader {
    /// Reads the file splitting lines on `'\n'` and cells on the delimiter.
    ///
    /// In [`FileReaderMode::Sequence`] a line with an odd number of cells
    /// aborts the read, as in the C# original.
    pub fn read(
        &self,
        path: &str,
        delimiter: &str,
        reader_mode: FileReaderMode,
    ) -> Result<Vec<Vec<String>>, CsvError> {
        let lines = std::fs::read_to_string(path)?;
        if delimiter.is_empty() {
            return Err(CsvError::InvalidDelimiter);
        }

        let mut result = Vec::new();
        for line in lines.split('\n') {
            let coordinates: Vec<&str> = line.split(delimiter).collect();
            if reader_mode == FileReaderMode::Sequence && !coordinates.len().is_multiple_of(2) {
                return Err(CsvError::OddCellCount);
            }
            result.push(coordinates.into_iter().map(String::from).collect());
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;

    // Ported from Grin.Tests/Files/FileReaderTests.cs (CsvReader part).

    #[test]
    fn read_splits_lines_and_cells() {
        let path = test_support::temp_file("csv", "1,2,3\n4,5,6");

        let result = CsvReader
            .read(&path, ",", FileReaderMode::OneToMany)
            .unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], ["1", "2", "3"]);
        assert_eq!(result[1], ["4", "5", "6"]);
    }

    #[test]
    fn read_sequence_odd_column_count_errors() {
        let path = test_support::temp_file("csv", "1,2,3\n4,5");

        let result = CsvReader.read(&path, ",", FileReaderMode::Sequence);

        let error = result.unwrap_err();
        assert!(matches!(error, CsvError::OddCellCount));
        assert_eq!(error.to_string(), "Неверное количество колонок");
    }

    #[test]
    fn read_one_to_many_odd_column_count_is_allowed() {
        let path = test_support::temp_file("csv", "1,2,3\n4,5");

        let result = CsvReader
            .read(&path, ",", FileReaderMode::OneToMany)
            .unwrap();

        assert_eq!(result.len(), 2);
    }
}
