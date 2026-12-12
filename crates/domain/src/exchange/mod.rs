//! The ISMA binary exchange format (C# `Grin.Domain.ExchangeFormat`).
//!
//! The format is written by the server with a Java `DataOutputStream`
//! (big-endian): a `short` column count, then per column a `short` name
//! length followed by the UTF-8 name bytes, then rows of `columnCount`
//! big-endian doubles until EOF.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

/// Reads ISMA binary exchange format result files.
#[derive(Debug, Clone, Copy, Default)]
pub struct BinaryExchangeReader;

impl BinaryExchangeReader {
    /// Reads the column names from the file header.
    pub fn read_column_names(path: &str) -> io::Result<Vec<String>> {
        let mut stream = File::open(path)?;

        let column_count = read_u16_be(&mut stream)?;
        let mut names = Vec::with_capacity(column_count as usize);

        for _ in 0..column_count {
            let len = read_u16_be(&mut stream)?;
            let mut bytes = vec![0u8; len as usize];
            read_fully(&mut stream, &mut bytes)?;
            names.push(String::from_utf8_lossy(&bytes).into_owned());
        }

        Ok(names)
    }

    /// Reads all point rows from the file, skipping the header. A truncated
    /// final row is discarded.
    pub fn read_all_points(path: &str) -> io::Result<Vec<Vec<f64>>> {
        let mut stream = File::open(path)?;

        let column_count = read_u16_be(&mut stream)?;
        for _ in 0..column_count {
            let len = read_u16_be(&mut stream)?;
            stream.seek(SeekFrom::Current(len as i64))?;
        }

        if column_count == 0 {
            return Ok(Vec::new());
        }

        let mut points = Vec::new();
        let mut row = vec![0f64; column_count as usize];
        loop {
            let mut complete = true;
            for value in &mut row {
                match read_double_be(&mut stream) {
                    Ok(d) => *value = d,
                    Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                        complete = false;
                        break;
                    }
                    Err(e) => return Err(e),
                }
            }

            if !complete {
                break;
            }

            points.push(row.clone());
        }

        Ok(points)
    }
}

fn read_u16_be(stream: &mut impl Read) -> io::Result<u16> {
    let mut buffer = [0u8; 2];
    read_fully(stream, &mut buffer)?;
    Ok(u16::from_be_bytes(buffer))
}

fn read_double_be(stream: &mut impl Read) -> io::Result<f64> {
    let mut buffer = [0u8; 8];
    read_fully(stream, &mut buffer)?;
    Ok(f64::from_be_bytes(buffer))
}

fn read_fully(stream: &mut impl Read, buffer: &mut [u8]) -> io::Result<()> {
    stream.read_exact(buffer)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::BinaryExchangeReader;
    use std::fs::File;
    use std::io::Write;

    // Ported from Grin.Tests/ExchangeFormat/BinaryExchangeReaderTests.cs.

    fn write_name(stream: &mut File, name: &str) {
        let bytes = name.as_bytes();
        write_u16_be(stream, bytes.len() as u16);
        stream.write_all(bytes).unwrap();
    }

    fn write_u16_be(stream: &mut File, value: u16) {
        stream.write_all(&value.to_be_bytes()).unwrap();
    }

    fn write_double_be(stream: &mut File, value: f64) {
        stream.write_all(&value.to_be_bytes()).unwrap();
    }

    fn create_file(names: &[&str], rows: &[&[f64]]) -> String {
        let path = crate::test_support::temp_file("grin-test.bin", "");
        {
            let mut stream = File::create(&path).unwrap();
            write_u16_be(&mut stream, names.len() as u16);
            for name in names {
                write_name(&mut stream, name);
            }
            for row in rows {
                for value in *row {
                    write_double_be(&mut stream, *value);
                }
            }
        }
        path
    }

    #[test]
    fn read_column_names_multi_column() {
        let path = create_file(&["time", "temperature", "pressure"], &[&[0.0, 20.0, 101.0]]);

        let names = BinaryExchangeReader::read_column_names(&path).unwrap();

        assert_eq!(names, ["time", "temperature", "pressure"]);

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn read_all_points_round_trip() {
        let path = create_file(&["x", "y"], &[&[0.0, 1.0], &[1.0, 4.0], &[2.0, 9.0]]);

        let points = BinaryExchangeReader::read_all_points(&path).unwrap();

        assert_eq!(points.len(), 3);
        assert_eq!(points[0], [0.0, 1.0]);
        assert_eq!(points[1], [1.0, 4.0]);
        assert_eq!(points[2], [2.0, 9.0]);

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn read_all_points_truncated_final_row_is_discarded() {
        let path = create_file(&["x", "y"], &[&[0.0, 1.0]]);

        // Append a partial row (one double of a two-column row).
        {
            let mut stream = std::fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap();
            write_double_be(&mut stream, 5.0);
        }

        let points = BinaryExchangeReader::read_all_points(&path).unwrap();

        assert_eq!(points.len(), 1);

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn read_all_points_real_file_layout_parses() {
        // Mirrors the server layout: big-endian short count, per-column
        // short name length + UTF-8 name, then big-endian double rows.
        let path = crate::test_support::temp_file("grin-test.bin", "");
        {
            let mut stream = File::create(&path).unwrap();
            write_u16_be(&mut stream, 2);
            write_name(&mut stream, "TIME");
            write_name(&mut stream, "f0");
            write_double_be(&mut stream, 0.0);
            write_double_be(&mut stream, -9.80665);
            write_double_be(&mut stream, 0.1);
            write_double_be(&mut stream, -9.80665);
        }

        assert_eq!(
            BinaryExchangeReader::read_column_names(&path).unwrap(),
            ["TIME", "f0"]
        );
        let points = BinaryExchangeReader::read_all_points(&path).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0], [0.0, -9.80665]);
        assert_eq!(points[1], [0.1, -9.80665]);

        std::fs::remove_file(&path).ok();
    }
}
