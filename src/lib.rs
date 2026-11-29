//! A PDF generator for reports, invoices, and other documents built from tables and text.
//!
//! Start with a [`PdfDocument`](document::PdfDocument), register fonts and images on its
//! [`resources`](document::PdfDocument::resources), add content to
//! [`PdfPage`](page::PdfPage)s, then save it.
//!
//! ```
//! use tux_pdf::{
//!     document::{BuiltinFont, PdfDocument},
//!     graphics::{LayerType, PdfPosition, TextBlock, text::TextStyle},
//!     page::{PdfPage, page_sizes::A4},
//!     units::UnitType,
//! };
//!
//! # fn main() -> tux_pdf::TuxPdfResult<()> {
//! let mut doc = PdfDocument::new("Hello World");
//! let font_ref = doc.resources.fonts.register_builtin_font(BuiltinFont::Helvetica);
//!
//! let mut page = PdfPage::new_from_page_size(A4);
//! let text = TextBlock::from("Hello World")
//!     .with_style(TextStyle {
//!         font_ref,
//!         font_size: 12.0.pt(),
//!         ..Default::default()
//!     })
//!     .with_position(PdfPosition::new(10.0.pt(), 800.0.pt()));
//! page.add_to_layer(text)?;
//! doc.add_page(page);
//!
//! let mut output = Vec::new();
//! doc.save_to(&mut output)?;
//! # Ok(())
//! # }
//! ```
//!
//! # Modules
//! - [`document`]: the document, its metadata, and shared resources (fonts, images, layers).
//! - [`page`]: pages and standard page sizes.
//! - [`forms`]: interactive form fields such as text boxes and checkboxes.
//! - [`graphics`]: text, images, shapes, lines, colors, and styling.
//! - [`layouts`]: higher-level layouts such as tables and flex/grid layouts.
//! - [`units`]: length units such as [`Pt`](units::Pt) and [`Mm`](units::Mm).
//!
//! # Features
//! - `svg` (default): rasterizes SVG emoji glyphs with `resvg`.
//! - `taffy` (default): flex and grid layouts through `layouts::taffy_layout`.
//! - `export-taffy` (default): re-exports the `taffy` crate as `layouts::taffy_crate`.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
use document::{FontRef, ResourceNotRegistered};
pub mod layouts;
use layouts::{LayoutError, table::TableError};
use thiserror::Error;

pub mod document;
pub mod forms;
pub mod graphics;
pub mod page;
pub mod time_impl;
pub mod units;
pub(crate) mod utils;
/// Every error tux-pdf can return.
#[derive(Debug, Error)]
pub enum TuxPdfError {
    /// A font, image, or other resource was used without being registered on the document.
    #[error(transparent)]
    ResourceNotRegistered(#[from] ResourceNotRegistered),
    /// A reference pointed at the wrong kind of object. Holds the expected kind.
    #[error("Invalid Reference. Expected reference to {0}")]
    InvalidReference(&'static str),
    /// The document was saved without any pages.
    #[error("No pages created")]
    NoPagesCreated,
    /// Two form fields share a name. Field names must be unique within a document.
    #[error("Duplicate form field name: {0}")]
    DuplicateFieldName(String),
    /// An object ID could not be parsed or resolved.
    #[error("Invalid object id: {0}")]
    InvalidObjectId(String),
    /// An object was inserted under an ID that is already taken.
    #[error("ObjectID already exists: {0}")]
    ObjectCollectionError(String),
    /// Writing the output failed.
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    /// A font file could not be parsed.
    #[error(transparent)]
    FontParseError(#[from] skrifa::raw::ReadError),
    /// The `image` crate failed to decode an image.
    #[error(transparent)]
    ImageCrateError(#[from] image::ImageError),
    /// The image's color type has no PDF equivalent.
    #[error("Unsupported image color type: {0:?}")]
    UnsupportedImageColorType(image::ColorType),
    /// Text was drawn as lines with a font that has no outlines to draw, such as a
    /// built-in font.
    #[error("Font has no glyph outlines; draw_as_lines needs an embedded font")]
    OutlinesUnavailable,
    /// A glyph outline could not be read from the font.
    #[error("Failed to draw glyph outline: {0}")]
    GlyphOutlineError(String),
    /// An image had no pixel data.
    #[error("Image has no data")]
    EmptyImageData,
    /// A JPEG header could not be read.
    #[error(transparent)]
    JpegHeaderError(#[from] document::jpeg::JpegHeaderError),
    /// A layout (table, taffy) could not be computed.
    #[error(transparent)]
    LayoutError(#[from] LayoutError),
    /// An error from the low-level PDF writer in `tux-pdf-low`.
    #[error(transparent)]
    InternalError(#[from] tux_pdf_low::LowTuxPdfError),
}
impl From<FontRef> for TuxPdfError {
    fn from(font_ref: FontRef) -> Self {
        ResourceNotRegistered::from(font_ref).into()
    }
}
impl From<TableError> for TuxPdfError {
    fn from(table_error: TableError) -> Self {
        LayoutError::TableError(table_error).into()
    }
}
/// A [`Result`] whose error is [`TuxPdfError`].
pub type TuxPdfResult<T> = Result<T, TuxPdfError>;
/// Common imports: the unit types and the [`UnitType`](units::UnitType) extension trait.
pub mod prelude {
    pub use super::units::*;
}
#[cfg(test)]
pub(crate) mod tests {
    use crate::document::PdfDocument;

    pub fn set_metadata_for_test(doc: &mut PdfDocument) {
        doc.metadata.info.author = Some("tux-pdf tests".to_string());
        doc.metadata.info.creator = Some("tux-pdf tests".to_string());
        doc.metadata.info.creation_date = Some(test_creation_date());
        if let Some(seed) = test_seed() {
            doc.set_deterministic_seed(seed);
        }
    }

    pub fn create_test_document(name: &str) -> PdfDocument {
        let mut doc = PdfDocument::new(name);
        set_metadata_for_test(&mut doc);
        doc
    }

    pub fn save_pdf_doc(doc: PdfDocument, test_name: &str) -> anyhow::Result<()> {
        let save_location = destination_dir().join(format!("{}.pdf", test_name));
        let mut file = std::fs::File::create(save_location)?;
        let pdf = doc.write_into_pdf_document_writer()?;

        pdf.save(&mut file)?;

        Ok(())
    }

    include!("../tests/test_utils_external.rs");
}
