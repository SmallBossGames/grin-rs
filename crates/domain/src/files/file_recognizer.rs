//! File type recognition and reader modes
//! (C# `Grin.Domain.Files.FileRecognizer`, `FileType`, `FileReaderMode`).

/// The kind of a data file recognized by the file readers
/// (C# `FileType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileType {
    /// An Excel (.xlsx) file.
    Xlsx,
    /// A CSV file.
    Csv,
    /// An unrecognized file.
    Unknown,
}

/// How the columns of a data file are interpreted (C# `FileReaderMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileReaderMode {
    /// The first column is the x axis, every other column is a function.
    OneToMany,
    /// Consecutive cell pairs are (x, y) points.
    Sequence,
}

/// Recognizes the file type from the file extension
/// (C# `FileRecognizer`).
#[derive(Debug, Clone, Copy, Default)]
pub struct FileRecognizer;

impl FileRecognizer {
    /// Maps the file extension to a [`FileType`]; unknown extensions yield
    /// [`FileType::Unknown`]. The comparison is case sensitive, as in the
    /// C# original ("DATA.CSV" is unknown).
    pub fn recognize(&self, file_name: &str) -> FileType {
        let extension = file_name.rsplit_once('.').map_or(file_name, |(_, ext)| ext);
        match extension {
            "csv" => FileType::Csv,
            "xlsx" => FileType::Xlsx,
            _ => FileType::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from Grin.Tests/Files/FileReaderTests.cs (FileRecognizerTests).

    #[test]
    fn recognize_maps_extension_to_file_type() {
        let recognizer = FileRecognizer;
        assert_eq!(recognizer.recognize("data.csv"), FileType::Csv);
        assert_eq!(recognizer.recognize("data.xls"), FileType::Unknown);
        assert_eq!(recognizer.recognize("data.xlsx"), FileType::Xlsx);
        assert_eq!(recognizer.recognize("data.txt"), FileType::Unknown);
        assert_eq!(recognizer.recognize("noextension"), FileType::Unknown);
        assert_eq!(recognizer.recognize("DATA.CSV"), FileType::Unknown);
    }
}
