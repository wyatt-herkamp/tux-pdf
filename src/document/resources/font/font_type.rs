use derive_more::derive::From;
use rustc_hash::FxHashMap as HashMap;

use skrifa::{
    FontRef, GlyphId, MetadataProvider, Tag,
    bitmap::{BitmapData, BitmapStrikes},
    instance::{LocationRef, Size},
    metrics::Metrics,
    raw::{TableProvider, tables::loca::LocaGlyph},
    string::StringId,
};

use super::GlyphMetrics;

/// A trait for external font types. Being the types of loaders that this library supports.
///
/// This is used so we can support multiple font loading libraries.
pub trait ExternalLoadedFont {
    /// Font design units per em. Glyph metrics are expressed in these units.
    fn units_per_em(&self) -> u16;

    /// Distance from the baseline to the top of the tallest glyphs, in font units.
    fn ascender(&self) -> i16;

    /// Distance from the baseline to the bottom of the lowest glyphs, in font units.
    /// Usually negative.
    fn descender(&self) -> i16;

    /// Italic angle in degrees counter-clockwise from vertical. 0 for upright fonts.
    fn italic_angle(&self) -> i64;

    /// Returns the glyph ID for `c`, or `None` if the font has no glyph for it.
    fn glyph_id(&self, c: char) -> Option<u16>;
    /// Returns a map of glyph IDs to characters.
    ///
    /// Possibly change this to a non ddos resistent hash map
    /// I don't think it's necessary to have a ddos resistent hash map here
    fn glyph_ids(&self) -> HashMap<u16, char>;

    /// Number of glyphs in the font.
    fn glyph_count(&self) -> u16;

    /// Returns the glyph's advance width and height in font units.
    fn glyph_metrics(&self, glyph_id: u16) -> Option<GlyphMetrics>;

    /// The raw font file, embedded in the PDF as-is.
    fn font_bytes(&self) -> &[u8];

    /// The font's name from its name table, if it has one.
    fn font_name(&self) -> Option<String>;

    /// Returns true if the font contains color glyph data (SVG, COLR, CBDT, or sbix tables).
    fn has_color_glyphs(&self) -> bool;

    /// Returns the SVG data for a glyph, if available.
    fn glyph_svg_data(&self, glyph_id: u16) -> Option<&[u8]>;

    /// Returns PNG data for a bitmap glyph (CBDT/sbix) at the nearest available pixels-per-em.
    fn glyph_raster_data(&self, glyph_id: u16, pixels_per_em: u16) -> Option<&[u8]>;
}
pub(crate) trait SkrifaFont {
    /// Must be data that [`FontRef::from_index`] accepted with [`Self::font_index`] at construction.
    fn font_data(&self) -> &[u8];

    fn font_index(&self) -> u32;

    fn font_ref(&self) -> FontRef<'_> {
        FontRef::from_index(self.font_data(), self.font_index())
            .expect("font data is validated when the font is constructed")
    }
}
impl<T> ExternalLoadedFont for T
where
    T: SkrifaFont,
{
    fn units_per_em(&self) -> u16 {
        self.font_ref()
            .head()
            .map(|head| head.units_per_em())
            .unwrap_or(1000)
    }

    fn ascender(&self) -> i16 {
        unscaled_metrics(&self.font_ref()).ascent as i16
    }

    fn descender(&self) -> i16 {
        unscaled_metrics(&self.font_ref()).descent as i16
    }

    fn glyph_id(&self, c: char) -> Option<u16> {
        self.font_ref()
            .charmap()
            .map(c)
            .and_then(|gid| u16::try_from(gid.to_u32()).ok())
    }
    fn glyph_ids(&self) -> HashMap<u16, char> {
        let font = self.font_ref();
        let mut map =
            HashMap::with_capacity_and_hasher(self.glyph_count().into(), Default::default());
        for (codepoint, gid) in font.charmap().mappings() {
            if let (Ok(gid), Some(ch)) = (u16::try_from(gid.to_u32()), char::from_u32(codepoint))
                && gid > 0
            {
                map.entry(gid).or_insert(ch);
            }
        }
        map
    }
    fn italic_angle(&self) -> i64 {
        let italic_angle = unscaled_metrics(&self.font_ref()).italic_angle;
        // TODO: Figure out if this is the correct way
        italic_angle as i64
    }

    fn glyph_count(&self) -> u16 {
        self.font_ref()
            .maxp()
            .map(|maxp| maxp.num_glyphs())
            .unwrap_or(0)
    }

    fn glyph_metrics(&self, glyph_id: u16) -> Option<GlyphMetrics> {
        let font = self.font_ref();
        let glyph_id = GlyphId::new(glyph_id.into());
        let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
        let width = metrics.advance_width(glyph_id)? as u32;
        let height = metrics
            .bounds(glyph_id)
            .filter(|_| !is_empty_glyf_glyph(&font, glyph_id))
            .map(|bbox| bbox.y_max - bbox.y_min - self.descender() as f32)
            .unwrap_or(1000.0) as u32;
        Some(GlyphMetrics { width, height })
    }
    fn font_bytes(&self) -> &[u8] {
        self.font_data()
    }
    fn font_name(&self) -> Option<String> {
        let font = self.font_ref();
        let name = |id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|name| name.to_string())
        };
        match (name(StringId::FAMILY_NAME), name(StringId::SUBFAMILY_NAME)) {
            (Some(family_name), Some(sub_family_name)) => {
                Some(format!("{}-{}", family_name, sub_family_name))
            }
            (Some(family_name), None) => Some(family_name),
            _ => None,
        }
    }

    fn has_color_glyphs(&self) -> bool {
        let font = self.font_ref();
        [b"SVG ", b"COLR", b"CBDT", b"sbix"]
            .into_iter()
            .any(|tag| font.table_data(Tag::new(tag)).is_some())
    }

    fn glyph_svg_data(&self, glyph_id: u16) -> Option<&[u8]> {
        self.font_ref()
            .svg()
            .ok()?
            .glyph_data(GlyphId::new(glyph_id.into()))
    }

    fn glyph_raster_data(&self, glyph_id: u16, pixels_per_em: u16) -> Option<&[u8]> {
        let glyph = BitmapStrikes::new(&self.font_ref()).glyph_for_size(
            Size::new(pixels_per_em.into()),
            GlyphId::new(glyph_id.into()),
        )?;
        match glyph.data {
            BitmapData::Png(data) => Some(data),
            _ => None,
        }
    }
}

/// skrifa reports a glyph with no outline (e.g. a space) as an all-zero bounding box,
/// which is indistinguishable from a real zero-sized box. Check `loca` directly so
/// empty glyphs fall back to the default height.
fn is_empty_glyf_glyph(font: &FontRef<'_>, glyph_id: GlyphId) -> bool {
    let (Ok(loca), Ok(glyf)) = (font.loca(None), font.glyf()) else {
        return false;
    };
    matches!(loca.get(glyph_id, &glyf), Some(LocaGlyph::Empty))
}

fn unscaled_metrics(font: &FontRef<'_>) -> Metrics {
    font.metrics(Size::unscaled(), LocationRef::default())
}
/// A font file loaded for embedding, from either owned or `'static` data.
#[derive(Debug, Clone, PartialEq, From)]
pub enum ExternalFont {
    /// A font that owns its data.
    Owned(super::owned_font::OwnedPdfTtfFont),
    /// A font backed by `'static` data.
    Static(super::static_font::StaticTtfFace),
}
impl ExternalFont {
    pub(crate) fn skrifa_font(&self) -> FontRef<'_> {
        match self {
            ExternalFont::Owned(face) => face.font_ref(),
            ExternalFont::Static(face) => face.font_ref(),
        }
    }
}
impl ExternalLoadedFont for ExternalFont {
    fn units_per_em(&self) -> u16 {
        match self {
            ExternalFont::Owned(face) => face.units_per_em(),
            ExternalFont::Static(face) => face.units_per_em(),
        }
    }
    fn italic_angle(&self) -> i64 {
        match self {
            ExternalFont::Owned(face) => face.italic_angle(),
            ExternalFont::Static(face) => face.italic_angle(),
        }
    }

    fn ascender(&self) -> i16 {
        match self {
            ExternalFont::Owned(face) => face.ascender(),
            ExternalFont::Static(face) => face.ascender(),
        }
    }
    fn glyph_ids(&self) -> HashMap<u16, char> {
        match self {
            ExternalFont::Owned(face) => face.glyph_ids(),
            ExternalFont::Static(face) => face.glyph_ids(),
        }
    }

    fn descender(&self) -> i16 {
        match self {
            ExternalFont::Owned(face) => face.descender(),
            ExternalFont::Static(face) => face.descender(),
        }
    }

    fn glyph_id(&self, c: char) -> Option<u16> {
        match self {
            ExternalFont::Owned(face) => face.glyph_id(c),
            ExternalFont::Static(face) => face.glyph_id(c),
        }
    }

    fn glyph_count(&self) -> u16 {
        match self {
            ExternalFont::Owned(face) => face.glyph_count(),
            ExternalFont::Static(face) => face.glyph_count(),
        }
    }

    fn glyph_metrics(&self, glyph_id: u16) -> Option<GlyphMetrics> {
        match self {
            ExternalFont::Owned(face) => face.glyph_metrics(glyph_id),
            ExternalFont::Static(face) => face.glyph_metrics(glyph_id),
        }
    }

    fn font_bytes(&self) -> &[u8] {
        match self {
            ExternalFont::Owned(face) => face.font_bytes(),
            ExternalFont::Static(face) => face.font_bytes(),
        }
    }
    fn font_name(&self) -> Option<String> {
        match self {
            ExternalFont::Owned(face) => face.font_name(),
            ExternalFont::Static(face) => face.font_name(),
        }
    }

    fn has_color_glyphs(&self) -> bool {
        match self {
            ExternalFont::Owned(face) => face.has_color_glyphs(),
            ExternalFont::Static(face) => face.has_color_glyphs(),
        }
    }

    fn glyph_svg_data(&self, glyph_id: u16) -> Option<&[u8]> {
        match self {
            ExternalFont::Owned(face) => face.glyph_svg_data(glyph_id),
            ExternalFont::Static(face) => face.glyph_svg_data(glyph_id),
        }
    }

    fn glyph_raster_data(&self, glyph_id: u16, pixels_per_em: u16) -> Option<&[u8]> {
        match self {
            ExternalFont::Owned(face) => face.glyph_raster_data(glyph_id, pixels_per_em),
            ExternalFont::Static(face) => face.glyph_raster_data(glyph_id, pixels_per_em),
        }
    }
}
