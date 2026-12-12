//! Reader options for data files (C# `Grin.Domain.Files.FileDetails`
//! hierarchy).

/// Reader options for an Excel file (.xlsx) (C# `ExcelDetails`).
#[derive(Debug, Clone, PartialEq)]
pub struct ExcelDetails {
    /// The cell range, 1-based rows (original default "A0:B1").
    pub range: String,
    /// The sheet name.
    pub sheet_name: String,
}

impl Default for ExcelDetails {
    fn default() -> Self {
        Self {
            range: "A0:B1".to_string(),
            sheet_name: String::new(),
        }
    }
}

impl ExcelDetails {
    /// Creates the options with the original defaults.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Reader options for a CSV file (C# `CsvDetails`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CsvDetails {
    /// The cell delimiter.
    pub delimiter: String,
}

impl CsvDetails {
    /// Creates the options with the original defaults.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Reader options for a data file (C# abstract `FileDetails`).
#[derive(Debug, Clone, PartialEq)]
pub enum FileDetails {
    /// Options for an .xlsx file.
    Excel(ExcelDetails),
    /// Options for a .csv file.
    Csv(CsvDetails),
}
