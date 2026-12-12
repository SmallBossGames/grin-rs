//! Data file readers (C# `Grin.Domain.Files`).

pub mod csv_reader;
pub mod excel_range;
pub mod file_details;
pub mod file_recognizer;
pub mod xlsx_reader;

pub use csv_reader::{CsvError, CsvReader};
pub use excel_range::{ExcelRange, ExcelRangeError};
pub use file_details::{CsvDetails, ExcelDetails, FileDetails};
pub use file_recognizer::{FileReaderMode, FileRecognizer, FileType};
pub use xlsx_reader::{XlsxError, XlsxReader};
