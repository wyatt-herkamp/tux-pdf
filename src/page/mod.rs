//! Pages and standard page sizes.
use crate::{
    document::LayerId,
    forms::FormField,
    graphics::{LayerType, PdfObject, shapes::OutlineRect, size::Size},
};

/// Standard paper sizes such as [`A4`](page_sizes::A4) and [`LETTER`](page_sizes::LETTER).
pub mod page_sizes;

/// A single page of a [`PdfDocument`](crate::document::PdfDocument).
///
/// Add content with [`LayerType::add_to_layer`], then pass the page to
/// [`PdfDocument::add_page`](crate::document::PdfDocument::add_page).
///
/// The optional boxes follow PDF 32000-1:2008 §14.11.2. When a box is `None`, viewers fall
/// back to the crop box, which in turn defaults to the media box.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PdfPage {
    /// The full physical extent of the page.
    pub media_box: OutlineRect,
    /// The meaningful content of the page, as intended by its creator.
    pub art_box: Option<OutlineRect>,
    /// The region to clip to in a production environment, including bleed.
    pub bleed_box: Option<OutlineRect>,
    /// The intended dimensions of the finished page after trimming.
    pub trim_box: Option<OutlineRect>,
    /// The visible region shown when the page is displayed or printed.
    pub crop_box: Option<OutlineRect>,
    /// Clockwise rotation in degrees when displayed. Must be a multiple of 90.
    pub rotate: Option<i64>,
    /// You can think of this as the "content" of the page
    pub contents: Vec<PdfObject>,
    /// Layers that are present on this page
    pub layers: Vec<LayerId>,
    /// Interactive form fields placed on this page
    pub fields: Vec<FormField>,
}
impl LayerType for PdfPage {
    fn add_to_layer(&mut self, object: impl Into<PdfObject>) -> Result<(), crate::TuxPdfError> {
        self.contents.push(object.into());
        Ok(())
    }
}
impl PdfPage {
    /// Create a new page with the given size
    pub fn new_from_page_size(size: Size) -> Self {
        let media_box = size.into();

        Self {
            media_box,
            ..Default::default()
        }
    }
    /// Sets the [crop box](Self::crop_box).
    pub fn with_crop_box(mut self, crop_box: OutlineRect) -> Self {
        self.crop_box = Some(crop_box);
        self
    }
    /// Sets the [art box](Self::art_box).
    pub fn with_art_box(mut self, art_box: OutlineRect) -> Self {
        self.art_box = Some(art_box);
        self
    }
    /// Sets the [bleed box](Self::bleed_box).
    pub fn with_bleed_box(mut self, bleed_box: OutlineRect) -> Self {
        self.bleed_box = Some(bleed_box);
        self
    }
    /// Sets the [trim box](Self::trim_box).
    pub fn with_trim_box(mut self, trim_box: OutlineRect) -> Self {
        self.trim_box = Some(trim_box);
        self
    }
    /// Add a layer to the page
    pub fn add_layer(&mut self, layer: LayerId) {
        self.layers.push(layer);
    }
    /// Places an interactive form field on the page. See [`forms`](crate::forms).
    pub fn add_field(&mut self, field: impl Into<FormField>) {
        self.fields.push(field.into());
    }
}
