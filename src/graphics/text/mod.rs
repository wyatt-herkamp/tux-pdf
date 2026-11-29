mod content;
mod outline;
pub(crate) mod state;
mod style;
pub use content::*;
pub use style::*;

use crate::{
    TuxPdfError,
    document::PdfResources,
    graphics::{OperationKeys, PdfPosition},
    units::Pt,
};
use state::TextBlockState;
use tracing::debug;

use super::{
    super::layouts::LayoutItemType,
    HasPosition, LayerType, OperationWriter, PdfObject, PdfObjectType, operation_keys,
    size::{RenderSize, Size},
};

/// One or more lines of text drawn at a position.
///
/// Converting from a string splits it into one line per `\n`. Each line can hold several
/// [`TextItem`]s with their own font, size, or spacing.
///
/// ```
/// use tux_pdf::{
///     document::{BuiltinFont, PdfDocument},
///     graphics::{LayerType, PdfPosition, TextBlock, TextItem, TextLayout, TextLine, TextStyle},
///     page::{PdfPage, page_sizes::A4},
///     units::UnitType,
/// };
///
/// # fn main() -> tux_pdf::TuxPdfResult<()> {
/// let mut doc = PdfDocument::new("Text");
/// let helvetica = doc.resources.fonts.register_builtin_font(BuiltinFont::Helvetica);
/// let bold = doc.resources.fonts.register_builtin_font(BuiltinFont::HelveticaBold);
///
/// let block = TextBlock::from("First line\nSecond line")
///     .push_line(
///         TextLine::default()
///             .add_item(TextItem::new("Mixed "))
///             .add_item(TextItem::new("bold").with_font(bold)),
///     )
///     .with_style(TextStyle::default().with_font(helvetica).with_font_size(14.0.pt()))
///     .with_layout(TextLayout::default().with_line_spacing(4.0.pt()))
///     .with_position(PdfPosition::new(20.0.pt(), 780.0.pt()));
///
/// let mut page = PdfPage::new_from_page_size(A4);
/// page.add_to_layer(block)?;
/// doc.add_page(page);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextBlock {
    /// Each Entry is a line of text
    pub content: TextBlockContent,
    /// Font, size, color, and spacing for the whole block.
    pub style: TextStyle,
    /// Wrapping and line spacing.
    pub layout: TextLayout,

    /// The position of the text block
    ///
    /// ## Note
    ///
    /// If the text block contains multiple lines,
    /// This is just the starting position of the text block
    pub position: PdfPosition,
    /// If true, the text will be drawn as filled glyph outlines
    ///
    /// This will result in text that is not selectable and not searchable.
    /// Requires an embedded font; built-in fonts have no outlines to draw.
    pub draw_as_lines: bool,
}
impl LayoutItemType for TextBlock {
    fn calculate_size(
        &mut self,
        document: &crate::document::PdfDocument,
    ) -> Result<Size, TuxPdfError> {
        self.content.render_size(document, &self.style)
    }
    fn can_resize(&self) -> bool {
        true
    }
    fn max_size(&self) -> Option<Size<Option<Pt>>> {
        Some(Size {
            width: Some(Pt::default()),
            height: None,
        })
    }

    fn set_max_size(&mut self, size: Size<Option<Pt>>) -> Result<(), TuxPdfError> {
        self.layout.max_width = size.width;
        Ok(())
    }

    fn render<L: LayerType>(
        self,
        _: &crate::document::PdfDocument,
        page: &mut L,
    ) -> Result<(), TuxPdfError>
    where
        Self: Sized,
    {
        page.add_to_layer(self)
    }
}
impl HasPosition for TextBlock {
    fn position(&self) -> PdfPosition {
        self.position
    }

    fn set_position(&mut self, position: PdfPosition) {
        self.position = position;
    }
}
impl<T> From<T> for TextBlock
where
    T: Into<TextBlockContent>,
{
    fn from(content: T) -> Self {
        Self {
            content: content.into(),
            ..Default::default()
        }
    }
}

impl TextBlock {
    /// Replaces the block's style.
    pub fn with_style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }
    /// Appends a line after the existing lines.
    pub fn push_line(mut self, line: TextLine) -> Self {
        self.content = self.content.add_line(line);
        self
    }
    /// Replaces the block's layout.
    pub fn with_layout(mut self, layout: TextLayout) -> Self {
        self.layout = layout;
        self
    }
    /// Sets the starting position of the block.
    pub fn with_position(mut self, position: PdfPosition) -> Self {
        self.position = position;
        self
    }
    /// Sets the font. The font must be registered on the document.
    pub fn with_font(mut self, font: crate::document::FontRef) -> Self {
        self.style.font_ref = Some(font);
        self
    }
    /// Sets the font size.
    pub fn with_font_size(mut self, font_size: Pt) -> Self {
        self.style.font_size = Some(font_size);
        self
    }
    fn writer_many(
        lines: Vec<TextLine>,
        current_state: TextBlockState,
        line_spacing: Pt,
        writer: &mut OperationWriter,
        cursor: &mut TextCursor,
    ) -> Result<(), TuxPdfError> {
        writer.push_empty_op(OperationKeys::SaveGraphicsState);
        let start_x = cursor.x;
        // We reverse the array because the starting position is at the bottom left so we need to start from the bottom
        let mut line_iterator = lines.into_iter().rev().peekable();
        while let Some(line) = line_iterator.next() {
            let restore = if line.style.is_some() {
                writer.push_empty_op(OperationKeys::SaveGraphicsState);
                true
            } else {
                false
            };
            let line_size = line.write(&current_state, writer, cursor)?;
            if restore {
                writer.push_empty_op(OperationKeys::RestoreGraphicsState);
            }
            if line_iterator.peek().is_some() {
                let line_height = line_size.height + line_spacing;

                debug!(?line_height, "Line Height");
                writer.add_operation(
                    TextOperations::TextPosition,
                    PdfPosition {
                        x: Pt::default(),
                        y: line_height,
                    }
                    .into(),
                );
                // Move cursor to next line start
                cursor.x = start_x;
                cursor.y += line_height;
            }
        }

        writer.push_empty_op(OperationKeys::RestoreGraphicsState);
        Ok(())
    }
    fn write_one(
        current_state: TextBlockState,
        content: TextLine,
        writer: &mut OperationWriter,
        cursor: &mut TextCursor,
    ) -> Result<(), TuxPdfError> {
        content.write(&current_state, writer, cursor)?;
        Ok(())
    }
    fn write_text(
        style: TextStyle,
        layout: TextLayout,
        mut lines: TextBlockContent,
        position: PdfPosition,
        as_outlines: bool,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        writer.push_empty_op(TextOperations::BeginText);
        writer.add_operation(TextOperations::TextPosition, position.into());

        let mut writer_state = TextBlockState::new(resources, &style)?;
        writer_state.as_outlines = as_outlines;
        if let Some(max_width) = layout.max_width {
            lines.apply_max_width_inner(max_width, &writer_state)?;
            debug!(?lines, "Lines after applying max width");
        }
        let line_spacing = layout.line_spacing.unwrap_or_default();
        style.write(resources, writer)?;

        let mut cursor = TextCursor {
            x: position.x,
            y: position.y,
            origin_x: position.x,
            origin_y: position.y,
        };

        if lines.len() > 1 {
            Self::writer_many(lines.0, writer_state, line_spacing, writer, &mut cursor)?;
        } else {
            let line = lines.0.remove(0);
            Self::write_one(writer_state, line, writer, &mut cursor)?;
        }

        writer.push_empty_op(TextOperations::EndText);
        Ok(())
    }
}
impl PdfObjectType for TextBlock {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        let Self {
            content,
            style,
            layout,
            position,
            draw_as_lines,
        } = self;
        if content.is_empty() {
            return Ok(());
        }
        Self::write_text(
            style,
            layout,
            content,
            position,
            draw_as_lines,
            resources,
            writer,
        )
    }
}
impl From<TextBlock> for PdfObject {
    fn from(text: TextBlock) -> Self {
        PdfObject::TextBlock(text)
    }
}

operation_keys!(TextOperations => {
        /// Begin Text
        BeginText => "BT",
        /// Text Font
        TextFont => "Tf",
        /// Text Position
        TextPosition => "Td",
        /// Set Text Matrix
        SetTextMatrix => "Tm",
        /// Character Space
        CharacterSpace => "Tc",
        /// Word Space
        WordSpace => "Tw",
        /// Text Rise
        TextRise => "Ts",
        /// Text New Line
        TextNewLine => "T*",
        /// End Text
        EndText => "ET",
        /// Show Text
        ShowText => "Tj"
});
#[cfg(test)]
mod tests {
    use crate::{
        document::{PdfDocument, owned_font::OwnedPdfTtfFont},
        graphics::{LayerType, PdfPosition},
        page::{PdfPage, page_sizes::A4},
        tests::{fonts_dir, init_logger},
        units::UnitType,
    };

    use super::{TextBlock, TextItem, TextLayout, TextLine, TextStyle};
    use crate::{
        document::BuiltinFont,
        graphics::{
            OperationWriter, PdfObjectType,
            color::{BLACK_RGB, HasColorParams},
        },
    };
    use tux_pdf_low::types::Object;

    #[test]
    fn item_style_overrides_font_size_and_color() -> anyhow::Result<()> {
        let mut doc = PdfDocument::new("Item Style");
        doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
        let block = TextBlock::default().push_line(
            TextLine::default()
                .add_item(TextItem::new("plain "))
                .add_item(
                    TextItem::new("big").with_style(
                        TextStyle::default()
                            .with_font_size(20f32.pt())
                            .with_fill_color(BLACK_RGB),
                    ),
                ),
        );
        let mut writer = OperationWriter::default();
        block.write(&doc.resources, &mut writer)?;
        let ops = writer.operations();

        let big_font = ops
            .iter()
            .any(|op| op.operation == "Tf" && op.arguments.get(1) == Some(&Object::Real(20.0)));
        assert!(big_font, "{ops:?}");
        assert!(ops.iter().any(|op| op.operation == "rg"), "{ops:?}");
        Ok(())
    }
    #[test]
    fn max_width_test() -> anyhow::Result<()> {
        init_logger();
        let mut doc = PdfDocument::new("Table Test");
        let roboto_font_reader =
            std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?;
        let roboto_font = OwnedPdfTtfFont::new_from_reader(roboto_font_reader, 0)?;

        let roboto = doc.font_map().register_external_font(roboto_font)?;
        let text_block = TextBlock {
            content: "This is a test of the emergency broadcast system. This is only a test."
                .into(),
            style: TextStyle::default()
                .with_font(roboto)
                .with_font_size(12f32.pt()),
            layout: TextLayout::default().with_max_width(100f32.pt()),
            position: A4.top_left_point()
                + PdfPosition {
                    x: 10f32.pt(),
                    y: -15f32.pt(),
                },
            draw_as_lines: false,
        };
        let mut page = PdfPage::new_from_page_size(A4);
        page.add_to_layer(text_block)?;
        doc.add_page(page);
        let pdf = doc.write_into_pdf_document_writer()?;

        let mut file = std::fs::File::create("target/test_max_width.pdf")?;

        pdf.save(&mut file)?;
        Ok(())
    }
}
