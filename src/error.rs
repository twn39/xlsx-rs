use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum XlsxError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("XML parsing error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("XML deserialization error: {0}")]
    XmlDe(#[from] quick_xml::de::DeError),
    #[error("XML serialization error: {0}")]
    XmlSe(#[from] quick_xml::se::SeError),
    #[error("Invalid coordinate: {0}")]
    InvalidCoordinate(String),
    #[error("Format error: {0}")]
    Format(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, XlsxError>;
