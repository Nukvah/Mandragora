//! Opening, saving and exporting documents.
//!
//! Placeholder: every function returns [`IoError::NotImplemented`].
//! Planned: a native file format, SVG import/export, and PNG/PDF export.

use std::fmt;
use std::path::Path;

use crate::Document;

#[derive(Debug)]
pub enum IoError {
    NotImplemented(&'static str),
}

impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for IoError {}

pub fn open(_path: &Path) -> Result<Document, IoError> {
    Err(IoError::NotImplemented("Open"))
}

pub fn save(_doc: &Document, _path: &Path) -> Result<(), IoError> {
    Err(IoError::NotImplemented("Save"))
}

pub fn export_svg(_doc: &Document, _path: &Path) -> Result<(), IoError> {
    Err(IoError::NotImplemented("SVG export"))
}
