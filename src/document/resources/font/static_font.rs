/*!
 * A font backed by `'static` data instead of an owned buffer.
 *
 * Good when you are using embedded fonts in the binary.
 */

use skrifa::FontRef;

use crate::TuxPdfError;

use super::SkrifaFont;
/// A TrueType/OpenType font backed by `'static` bytes, such as from `include_bytes!`.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticTtfFace {
    data: &'static [u8],
    index: u32,
}

impl StaticTtfFace {
    /// Loads a font from `data`. `index` selects the face in a font collection. Use 0 for a
    /// single-font file.
    ///
    /// # Errors
    /// Returns [`TuxPdfError::FontParseError`] if the data is not a valid font at `index`.
    pub fn from_slice(data: &'static [u8], index: u32) -> Result<Self, TuxPdfError> {
        FontRef::from_index(data, index)?;
        Ok(Self { data, index })
    }
}
impl SkrifaFont for StaticTtfFace {
    fn font_data(&self) -> &[u8] {
        self.data
    }

    fn font_index(&self) -> u32 {
        self.index
    }
}
#[cfg(test)]
mod tests {

    use crate::document::{
        ExternalLoadedFont, font_tests::DebugFontType, static_font::StaticTtfFace,
    };

    #[test]
    fn parse_roboto_regular() -> anyhow::Result<()> {
        static TTF_DATA: &[u8] =
            include_bytes!("../../../../tests/fonts/Roboto/Roboto-Regular.ttf");

        let face = StaticTtfFace::from_slice(TTF_DATA, 0)?;
        assert_eq!(face.font_name().as_deref(), Some("Roboto-Regular"));

        let debug = DebugFontType(&face);
        println!("--- Font (tests/fonts/Roboto/Roboto-Regular.ttf) ---");
        println!("{:#?}", debug);

        Ok(())
    }

    #[test]
    fn parse_noto_emoji() -> anyhow::Result<()> {
        static TTF_DATA: &[u8] =
            include_bytes!("../../../../tests/fonts/Noto_Color_Emoji/NotoColorEmoji-Regular.ttf");

        let face = StaticTtfFace::from_slice(TTF_DATA, 0)?;
        assert!(face.has_color_glyphs());
        let id = face.glyph_id('😊').expect("emoji font maps 😊");
        let has_image =
            face.glyph_svg_data(id).is_some() || face.glyph_raster_data(id, 128).is_some();
        assert!(has_image, "no SVG or bitmap image for 😊 (glyph {id})");

        let debug = DebugFontType(&face);
        println!("--- Font (tests/fonts/Noto_Color_Emoji/NotoColorEmoji-Regular.ttf) ---");
        println!("{:#?}", debug);

        Ok(())
    }
}
