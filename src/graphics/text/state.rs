use crate::{
    TuxPdfError,
    document::{FontRef, FontRenderSizeParams, InternalFontTypes, PdfResources},
    graphics::{OperationWriter, color::Color},
    units::Pt,
    utils::IsEmpty,
};

use super::{TextOperations, TextStyle};
/// Used to store the current state of the text block
///
/// This is only used for managing text size
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TextBlockState<'resources> {
    pub(crate) resources: &'resources PdfResources,
    pub(crate) font: FontRef,
    pub(crate) font_size: Pt,
    pub(crate) font_type: InternalFontTypes<'resources>,
    pub(crate) word_spacing: Option<Pt>,
    pub(crate) character_spacing: Option<Pt>,
    pub(crate) text_rise: Option<Pt>,
    pub(crate) fill_color: Option<Color>,
    pub(crate) stroke_color: Option<Color>,
    /// Draw glyphs as filled paths instead of text.
    pub(crate) as_outlines: bool,
}
impl<'resources> TextBlockState<'resources> {
    pub fn new(
        resources: &'resources PdfResources,
        styles: &TextStyle,
    ) -> Result<Self, TuxPdfError> {
        let font_ref = styles.effective_font_ref();
        let font_type = resources
            .fonts
            .internal_font_type(font_ref)
            .ok_or_else(|| TuxPdfError::from(font_ref.clone()))?;
        Ok(Self {
            resources,
            font: font_ref.clone(),
            font_size: styles.effective_font_size(),
            font_type,
            word_spacing: styles.word_spacing,
            character_spacing: styles.character_spacing,
            text_rise: styles.text_rise,
            fill_color: styles.fill_color.clone(),
            stroke_color: styles.stroke_color.clone(),
            as_outlines: false,
        })
    }
    pub fn create_updating<'state>(&'state self) -> UpdatingTextBlockState<'state, 'resources> {
        UpdatingTextBlockState {
            original: self,
            font: None,
            font_size: None,
            word_spacing: None,
            character_spacing: None,
            text_rise: None,
            fill_color: None,
            stroke_color: None,
        }
    }
}

impl FontRenderSizeParams for TextBlockState<'_> {
    fn font_size(&self) -> Pt {
        self.font_size
    }
    fn character_spacing(&self) -> Option<Pt> {
        self.character_spacing
    }
    fn word_spacing(&self) -> Option<Pt> {
        self.word_spacing
    }
    fn text_rise(&self) -> Option<Pt> {
        self.text_rise
    }
}
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UpdatingTextBlockState<'state, 'resources> {
    pub(crate) original: &'state TextBlockState<'resources>,
    pub(crate) font: Option<FontRef>,
    pub(crate) font_size: Option<Pt>,
    pub(crate) word_spacing: Option<Pt>,
    pub(crate) character_spacing: Option<Pt>,
    pub(crate) text_rise: Option<Pt>,
    pub(crate) fill_color: Option<Color>,
    pub(crate) stroke_color: Option<Color>,
}
impl IsEmpty for UpdatingTextBlockState<'_, '_> {
    fn is_empty(&self) -> bool {
        self.font.is_none()
            && self.font_size.is_none()
            && self.word_spacing.is_none()
            && self.character_spacing.is_none()
            && self.text_rise.is_none()
            && self.fill_color.is_none()
            && self.stroke_color.is_none()
    }
}
impl<'resources> UpdatingTextBlockState<'_, 'resources> {
    pub fn build(
        self,
        writer: Option<&mut OperationWriter>,
    ) -> Result<Option<TextBlockState<'resources>>, TuxPdfError> {
        // If no changes were made, return the original state
        if self.is_empty() {
            return Ok(None);
        }
        let font_type = if let Some(font) = self.font.as_ref() {
            self.original
                .resources
                .fonts
                .internal_font_type(font)
                .ok_or_else(|| TuxPdfError::from(font.clone()))?
        } else {
            self.original.font_type
        };
        if let Some(writer) = writer
            && (self.font.is_some() || self.font_size.is_some())
        {
            let font = self.font.as_ref().unwrap_or(&self.original.font);
            let font_size = self.font_size.unwrap_or(self.original.font_size);
            writer.add_operation(
                TextOperations::TextFont,
                vec![font.clone().into(), font_size.into()],
            );
        }
        let result = TextBlockState {
            resources: self.original.resources,
            font: self.font.unwrap_or_else(|| self.original.font.clone()),
            font_size: self.font_size.unwrap_or(self.original.font_size),
            font_type,
            word_spacing: self.word_spacing.or(self.original.word_spacing),
            character_spacing: self.character_spacing.or(self.original.character_spacing),
            text_rise: self.text_rise.or(self.original.text_rise),
            fill_color: self.fill_color.or_else(|| self.original.fill_color.clone()),
            stroke_color: self
                .stroke_color
                .or_else(|| self.original.stroke_color.clone()),
            as_outlines: self.original.as_outlines,
        };
        Ok(Some(result))
    }
}
