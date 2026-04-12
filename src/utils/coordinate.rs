use crate::error::{Result, XlsxError};

/// Fast zero-allocation byte conversion from coordinate string like "A1" into (col, row) where col and row are 1-based.
pub fn coordinate_to_index(coord: &str) -> Result<(u32, u32)> {
    let bytes = coord.as_bytes();
    let mut col = 0;
    let mut row = 0;
    let mut parsed_col = true;

    for &b in bytes {
        if b.is_ascii_uppercase() {
            if !parsed_col {
                // Column letters after row digits is invalid (e.g., "A1B")
                return Err(XlsxError::InvalidCoordinate(coord.to_string()));
            }
            col = col * 26 + (b - b'A' + 1) as u32;
        } else if b.is_ascii_digit() {
            parsed_col = false;
            row = row * 10 + (b - b'0') as u32;
        } else {
            return Err(XlsxError::InvalidCoordinate(coord.to_string()));
        }
    }

    if col == 0 || row == 0 {
        return Err(XlsxError::InvalidCoordinate(coord.to_string()));
    }

    Ok((col, row))
}

/// High performance, allocation-free string generation for "(col, row) -> A1".
pub fn index_to_coordinate(mut col: u32, mut row: u32) -> String {
    // Max size of Excel column is XFD (3 chars), max row is 1048576 (7 chars) = 10 chars max.
    let mut buffer = [0u8; 16];
    let mut idx = 16;

    // Process row backwards
    while row > 0 {
        idx -= 1;
        buffer[idx] = b'0' + (row % 10) as u8;
        row /= 10;
    }

    // Process col backwards
    while col > 0 {
        idx -= 1;
        let rem = (col - 1) % 26;
        buffer[idx] = b'A' + rem as u8;
        col = (col - 1) / 26;
    }

    // Safety: we only populated this with ASCII characters ('0'..='9' and 'A'..='Z')
    unsafe { std::str::from_utf8_unchecked(&buffer[idx..]).to_string() }
}

/// A trait to allow API methods to accept either string coordinates like "A1" or (col, row) tuples.
pub trait Coordinate {
    /// Converts the coordinate into a 1-based (col, row) tuple.
    fn into_tuple(self) -> Result<(u32, u32)>;
}

impl Coordinate for &str {
    fn into_tuple(self) -> Result<(u32, u32)> {
        coordinate_to_index(self)
    }
}

impl Coordinate for (u32, u32) {
    fn into_tuple(self) -> Result<(u32, u32)> {
        Ok(self)
    }
}
