//! The low-level PDF object model and file writer that `tux-pdf` is built on.
//!
//! This crate knows nothing about pages, fonts, or layout. It provides the PDF primitives
//! described in the PDF 1.7 / ISO 32000 specification and the code to serialize them:
//!
//! - [`types`]: objects ([`Object`](types::Object)), dictionaries, names, strings, streams,
//!   and object IDs.
//! - [`content`]: content stream operations (`BT`, `Tf`, `re`, ...).
//! - [`document`]: [`PdfDocumentWriter`](document::PdfDocumentWriter), which collects
//!   indirect objects and writes the header, body, cross-reference section, and trailer.
//! - [`utils`]: helpers for writing indirect objects.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
use thiserror::Error;
pub mod content;
pub mod document;
pub mod types;
pub mod utils;
/// Errors returned while building or writing PDF objects.
#[derive(Debug, Error)]
pub enum LowTuxPdfError {
    /// Writing to the output failed.
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    /// A dictionary's `/Type` entry did not match the type being read.
    #[error("Invalid dictionary type for dictionary: {actual}, expected: {expected}")]
    InvalidDictionaryType {
        /// The `/Type` found in the dictionary.
        actual: &'static str,
        /// The `/Type` that was required.
        expected: &'static str,
    },
    /// A required dictionary key was absent. Holds the key name.
    #[error("Missing dictionary key: {0}")]
    MissingDictionaryKey(String),
    /// A dictionary value had the wrong object type.
    #[error("Invalid Type for Dictionary Value")]
    InvalidDictionaryValue {
        /// The object type found.
        actual: &'static str,
        /// The object type that was required.
        expected: &'static str,
    },
}
#[test]
fn test() {}
