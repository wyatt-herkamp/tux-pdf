//! A font that owns its data.
use std::{fmt::Debug, sync::Arc};

use skrifa::FontRef;

use crate::TuxPdfError;

use super::SkrifaFont;
/// A TrueType/OpenType font whose bytes are owned (and cheaply cloned through an `Arc`).
#[derive(Clone, PartialEq)]
pub struct OwnedPdfTtfFont {
    data: Arc<[u8]>,
    index: u32,
}
impl Debug for OwnedPdfTtfFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedPdfTtfFont")
            .field("len", &self.data.len())
            .field("index", &self.index)
            .finish()
    }
}

impl SkrifaFont for OwnedPdfTtfFont {
    fn font_data(&self) -> &[u8] {
        &self.data
    }

    fn font_index(&self) -> u32 {
        self.index
    }
}

impl OwnedPdfTtfFont {
    /// Create a new instance of [`OwnedPdfTtfFont`] from a reader
    ///
    /// If index is not known use 0
    ///
    /// # Errors
    /// Returns an error if reading fails or if the data is not a valid font at `index`.
    pub fn new_from_reader<R: std::io::Read>(mut font: R, index: u32) -> Result<Self, TuxPdfError> {
        let mut buf = Vec::<u8>::new();
        font.read_to_end(&mut buf)?;
        Self::new_vec(buf, index)
    }
    /// Create a new instance of [`OwnedPdfTtfFont`] from a vector of bytes
    ///
    /// `index` selects the face in a font collection. Use 0 for a single-font file.
    ///
    /// # Errors
    /// Returns [`TuxPdfError::FontParseError`] if the data is not a valid font at `index`.
    pub fn new_vec(data: Vec<u8>, index: u32) -> Result<Self, TuxPdfError> {
        FontRef::from_index(&data, index)?;
        Ok(Self {
            data: data.into(),
            index,
        })
    }
    /// Returns the raw font bytes.
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }
}

#[cfg(test)]
mod tests {

    use crate::document::{ExternalLoadedFont, font_tests::DebugFontType};

    use super::OwnedPdfTtfFont;
    #[test]
    fn parse_roboto() -> anyhow::Result<()> {
        let roboto_path = crate::tests::fonts_dir().join("Roboto");

        for entry in std::fs::read_dir(roboto_path)? {
            let entry = entry?;
            let path = entry.path();
            if !crate::tests::does_end_with_ttf(&path) {
                continue;
            }
            let data = std::fs::read(&path)?;
            let pdf_ttf_font = OwnedPdfTtfFont::new_vec(data, 0)?;
            assert!(
                pdf_ttf_font
                    .font_name()
                    .is_some_and(|name| name.starts_with("Roboto"))
            );

            let debug = DebugFontType(&pdf_ttf_font);
            println!("--- Font ({}) ---", path.display());
            println!("{:#?}", debug);
        }
        Ok(())
    }
}
