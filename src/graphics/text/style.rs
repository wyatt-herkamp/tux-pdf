use std::borrow::Cow;
mod overrides;
use crate::{
    TuxPdfError,
    document::{BuiltinFont, ExtGraphicsStateId, FontRef, FontRenderSizeParams, PdfResources},
    graphics::{
        OperationWriter, PdfObjectType,
        color::{Color, ColorWriter, HasColorParams},
        styles::{impl_option_merge, write_graphics_state},
    },
    units::Pt,
    utils::IsEmpty,
};
pub(crate) use overrides::*;

use super::TextOperations;

/// Font, color, and spacing for text.
///
/// Every field is optional. A [`TextBlock`](crate::graphics::TextBlock)'s style is the base,
/// and a [`TextLine`](crate::graphics::TextLine) or [`TextItem`](crate::graphics::TextItem)
/// style is layered over it with [`Merge`](crate::graphics::Merge).
#[derive(Debug, PartialEq, Clone, Default)]
pub struct TextStyle {
    /// The size of the font
    ///
    /// Defaults to [`TextStyle::DEFAULT_FONT_SIZE`].
    pub font_size: Option<Pt>,
    /// The font reference
    ///
    /// Defaults to Helvetica. The font must be registered with the document's resources,
    /// even if it is built in.
    pub font_ref: Option<FontRef>,
    /// Fill color of the glyphs. Defaults to black; it does not carry over between blocks.
    pub fill_color: Option<Color>,
    /// Stroke color, used when glyph outlines are stroked.
    pub stroke_color: Option<Color>,
    /// Space between characters
    ///
    /// See [`TextOperations::CharacterSpace`] for more information
    pub character_spacing: Option<Pt>,
    /// Space between words
    ///
    /// See [`TextOperations::WordSpace`] for more information
    pub word_spacing: Option<Pt>,
    /// Uses to create superscript or subscript text
    ///
    /// See [`TextOperations::TextRise`] for more information
    pub text_rise: Option<Pt>,
    /// Opacity and other extended state, registered with
    /// [`PdfDocument::add_graphics_state`](crate::document::PdfDocument::add_graphics_state).
    pub graphics_state: Option<ExtGraphicsStateId>,
}
impl_option_merge!(TextStyle {
    font_size,
    font_ref,
    fill_color,
    stroke_color,
    character_spacing,
    word_spacing,
    text_rise,
    graphics_state
});
impl IsEmpty for TextStyle {
    fn is_empty(&self) -> bool {
        self.font_size.is_none()
            && self.font_ref.is_none()
            && self.fill_color.is_none()
            && self.stroke_color.is_none()
            && self.character_spacing.is_none()
            && self.word_spacing.is_none()
            && self.text_rise.is_none()
            && self.graphics_state.is_none()
    }
}

impl TextStyle {
    /// Font size used when [`font_size`](Self::font_size) is not set.
    pub const DEFAULT_FONT_SIZE: Pt = Pt(12.0);
    /// Font used when [`font_ref`](Self::font_ref) is not set.
    pub const DEFAULT_FONT: FontRef = FontRef::Builtin(BuiltinFont::Helvetica);

    /// The font size, or [`DEFAULT_FONT_SIZE`](Self::DEFAULT_FONT_SIZE) if unset.
    pub fn effective_font_size(&self) -> Pt {
        self.font_size.unwrap_or(Self::DEFAULT_FONT_SIZE)
    }
    /// The font, or [`DEFAULT_FONT`](Self::DEFAULT_FONT) if unset.
    pub fn effective_font_ref(&self) -> &FontRef {
        static DEFAULT_FONT: FontRef = TextStyle::DEFAULT_FONT;
        self.font_ref.as_ref().unwrap_or(&DEFAULT_FONT)
    }
    /// Sets the font. The font must be registered on the document.
    pub fn with_font(mut self, font: FontRef) -> Self {
        self.font_ref = Some(font);
        self
    }
    /// Sets the font size.
    pub fn with_font_size(mut self, size: Pt) -> Self {
        self.font_size = Some(size);
        self
    }
    /// Sets the extra space added after every character (`Tc`).
    pub fn with_character_spacing(mut self, spacing: Pt) -> Self {
        self.character_spacing = Some(spacing);
        self
    }
    /// Sets the extra space added after every space character (`Tw`).
    pub fn with_word_spacing(mut self, spacing: Pt) -> Self {
        self.word_spacing = Some(spacing);
        self
    }
    /// Raises (positive) or lowers (negative) the baseline (`Ts`).
    pub fn with_text_rise(mut self, rise: Pt) -> Self {
        self.text_rise = Some(rise);
        self
    }
    /// Sets the graphics state, for example one that sets opacity.
    pub fn with_graphics_state(mut self, state: ExtGraphicsStateId) -> Self {
        self.graphics_state = Some(state);
        self
    }
}

impl HasColorParams for TextStyle {
    fn set_fill_color(&mut self, color: Color) {
        self.fill_color = Some(color);
    }

    fn set_stroke_color(&mut self, color: Color) {
        self.stroke_color = Some(color);
    }

    fn take_fill_color(&mut self) -> Option<Color> {
        self.fill_color.take()
    }

    fn take_stroke_color(&mut self) -> Option<Color> {
        self.stroke_color.take()
    }
}
impl PdfObjectType for TextStyle {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        writer.add_operation(
            TextOperations::TextFont,
            vec![
                self.effective_font_ref().clone().into(),
                self.effective_font_size().into(),
            ],
        );
        if let Some(text_rise) = self.text_rise {
            writer.add_operation(TextOperations::TextRise, vec![text_rise.into()]);
        }
        if let Some(character_spacing) = self.character_spacing {
            writer.add_operation(
                TextOperations::CharacterSpace,
                vec![character_spacing.into()],
            );
        }
        if let Some(word_spacing) = self.word_spacing {
            writer.add_operation(TextOperations::WordSpace, vec![word_spacing.into()]);
        }
        write_paint(&self, resources, writer)
    }
}

/// Writes the graphics state and colors of `style`.
pub(super) fn write_paint(
    style: &TextStyle,
    resources: &PdfResources,
    writer: &mut OperationWriter,
) -> Result<(), TuxPdfError> {
    if let Some(state) = &style.graphics_state {
        write_graphics_state(state, resources, writer)?;
    }
    ColorWriter {
        stroke_color: style.stroke_color.as_ref().map(Cow::Borrowed),
        fill_color: style.fill_color.as_ref().map(Cow::Borrowed),
    }
    .write(resources, writer)
}

impl FontRenderSizeParams for TextStyle {
    fn font_size(&self) -> Pt {
        self.effective_font_size()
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

/// How the lines of a [`TextBlock`](crate::graphics::TextBlock) are laid out.
///
/// None of these are PDF features. The library wraps and spaces lines itself.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct TextLayout {
    /// Maximum width of a line. Longer lines are wrapped.
    ///
    /// Wrapping is a work in progress and may not work as expected.
    pub max_width: Option<Pt>,
    /// Minimum width of the block.
    pub min_width: Option<Pt>,
    /// Extra space between lines.
    pub line_spacing: Option<Pt>,
}
impl_option_merge!(TextLayout {
    max_width,
    min_width,
    line_spacing
});
impl TextLayout {
    /// Sets the maximum line width.
    pub fn with_max_width(mut self, max_width: Pt) -> Self {
        self.max_width = Some(max_width);
        self
    }
    /// Sets the extra space between lines.
    pub fn with_line_spacing(mut self, line_spacing: Pt) -> Self {
        self.line_spacing = Some(line_spacing);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{graphics::Merge, units::UnitType};

    #[test]
    fn unset_fields_use_defaults() {
        let style = TextStyle::default();
        assert_eq!(style.effective_font_size(), TextStyle::DEFAULT_FONT_SIZE);
        assert_eq!(style.effective_font_ref(), &TextStyle::DEFAULT_FONT);
    }

    #[test]
    fn merge_other_wins_and_none_keeps_base() {
        let mut base = TextStyle::default()
            .with_font_size(10f32.pt())
            .with_word_spacing(1f32.pt());
        base.merge(TextStyle::default().with_font_size(14f32.pt()));
        assert_eq!(base.font_size, Some(14f32.pt()));
        assert_eq!(base.word_spacing, Some(1f32.pt()));

        let mut layout = TextLayout::default().with_max_width(100f32.pt());
        layout.merge(TextLayout::default().with_line_spacing(2f32.pt()));
        assert_eq!(layout.max_width, Some(100f32.pt()));
        assert_eq!(layout.line_spacing, Some(2f32.pt()));
    }
}
