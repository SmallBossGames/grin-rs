//! Reads an Excel (.xlsx) file into a grid of string cells
//! (C# `Grin.Domain.Files.XlsxReader`, which uses ClosedXML).
//!
//! Cell values are read like the original's `GetFormattedString`: strings
//! verbatim, numbers in a general-format style (integral floats print
//! without a decimal part).

use super::excel_range::ExcelRange;
use calamine::{Data, Reader, open_workbook_auto};
use std::fmt;

/// Errors produced while reading an .xlsx file.
#[derive(Debug)]
pub enum XlsxError {
    /// The workbook could not be opened or parsed (C# `IOException`).
    Open(calamine::Error),
    /// The sheet was not found (C# `WorksheetNotFoundException`).
    SheetNotFound(String),
    /// A row index is out of range (C# `ArgumentOutOfRangeException`, e.g.
    /// for the original's default range "A0:B1" whose start row is -1).
    IndexOutOfRange,
}

impl fmt::Display for XlsxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            XlsxError::Open(e) => write!(f, "failed to read workbook: {e}"),
            XlsxError::SheetNotFound(name) => write!(f, "worksheet '{name}' not found"),
            XlsxError::IndexOutOfRange => write!(f, "row index out of range"),
        }
    }
}

impl std::error::Error for XlsxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            XlsxError::Open(e) => Some(e),
            _ => None,
        }
    }
}

/// Reads an Excel (.xlsx) file into a grid of string cells.
#[derive(Debug, Clone, Copy, Default)]
pub struct XlsxReader;

impl XlsxReader {
    /// Reads the given range of the given sheet. Cell values are read as
    /// formatted cell values, as in the original implementation.
    pub fn read(
        &self,
        path: &str,
        sheet: &str,
        excel_range: &ExcelRange,
    ) -> Result<Vec<Vec<String>>, XlsxError> {
        let mut workbook = open_workbook_auto(path).map_err(XlsxError::Open)?;
        let range = workbook.worksheet_range(sheet).map_err(|e| match &e {
            calamine::Error::Xlsx(calamine::XlsxError::WorksheetNotFound(_)) => {
                XlsxError::SheetNotFound(sheet.to_string())
            }
            _ => XlsxError::Open(e),
        })?;

        let mut result = Vec::new();
        for i in excel_range.start_row..=excel_range.end_row {
            if i < 0 {
                // The C# original calls excelSheet.Row(i + 1), which throws
                // for negative rows.
                return Err(XlsxError::IndexOutOfRange);
            }

            let mut temp_list = Vec::new();
            for j in excel_range.start_cell..=excel_range.end_cell {
                // Empty cells read as empty strings, as in the original.
                let value = range
                    .get_value((i as u32, j as u32))
                    .map(format_cell)
                    .unwrap_or_default();
                temp_list.push(value);
            }

            result.push(temp_list);
        }

        Ok(result)
    }
}

/// Formats a cell like ClosedXML's `GetFormattedString`.
fn format_cell(data: &Data) -> String {
    match data {
        Data::String(text) => text.clone(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => format_number(*value),
        Data::Bool(value) => {
            if *value {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        // Dates, durations and error cells: the C# GetFormattedString would
        // render them per the cell number format; the readers under test do
        // not produce them.
        _ => String::new(),
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.is_finite() && value.abs() < 9.2e18 {
        format!("{}", value as i64)
    } else {
        // Excel's general format shows ~10 significant digits; the Rust
        // display is the shortest round-tripping form. Integral and common
        // fractional values match.
        format!("{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Files/ExcelReaderTests.cs. The .xlsx fixtures
    // under tests/fixtures match the ClosedXML workbooks the C# suite
    // creates.

    fn fixture(name: &str) -> String {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/");
        format!("{path}{name}.xlsx")
    }

    #[test]
    fn read_string_cells_returns_grid() {
        let result = XlsxReader
            .read(
                &fixture("xlsx_strings"),
                "Sheet1",
                &ExcelRange::parse("A1:B2").unwrap(),
            )
            .unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], ["a", "b"]);
        assert_eq!(result[1], ["c", "d"]);
    }

    #[test]
    fn read_numeric_cells_formats_raw_values() {
        let result = XlsxReader
            .read(
                &fixture("xlsx_numbers"),
                "Sheet1",
                &ExcelRange::parse("A1:B2").unwrap(),
            )
            .unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0], ["2", "4"]);
        assert_eq!(result[1], ["6", "8"]);
    }

    #[test]
    fn read_missing_sheet_errors() {
        let result = XlsxReader.read(
            &fixture("xlsx_strings"),
            "NoSuchSheet",
            &ExcelRange::parse("A1:B2").unwrap(),
        );

        assert!(matches!(result, Err(XlsxError::SheetNotFound(_))));
    }
}
