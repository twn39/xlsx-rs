use std::collections::HashMap;
use std::io::{Read, Write};

use crate::error::Result;

/// A simple abstraction over reading/writing individual files in a Zip Archive.
/// In memory for modifications, can write out to an io::Write.
pub struct ZipArchiveManager {
    /// Maps internal file path (e.g. "xl/workbook.xml") to its byte contents
    pub files: HashMap<String, Vec<u8>>,
}

impl Default for ZipArchiveManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ZipArchiveManager {
    pub fn new() -> Self {
        Self {
            files: HashMap::new(),
        }
    }

    pub fn from_reader<R: Read + std::io::Seek>(reader: R) -> Result<Self> {
        let mut zip = zip::ZipArchive::new(reader)?;
        let mut files = HashMap::new();

        for i in 0..zip.len() {
            let mut file = zip.by_index(i)?;
            if file.is_file() {
                let name = file.name().to_string();
                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer)?;
                files.insert(name, buffer);
            }
        }

        Ok(Self { files })
    }

    pub fn read_file(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(|v| v.as_slice())
    }

    pub fn write_file(&mut self, path: &str, data: Vec<u8>) {
        self.files.insert(path.to_string(), data);
    }

    pub fn write_to<W: Write + std::io::Seek>(&mut self, writer: W) -> Result<()> {
        let mut zip = zip::ZipWriter::new(writer);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(1));

        for (path, data) in &self.files {
            zip.start_file(path, options)?;
            zip.write_all(data)?;
        }
        zip.finish()?;
        Ok(())
    }
}
