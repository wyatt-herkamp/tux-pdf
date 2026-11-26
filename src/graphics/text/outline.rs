use skrifa::{GlyphId, MetadataProvider, instance::Size as SkrifaSize, outline::OutlinePen};
use tux_pdf_low::types::Object;

use crate::{
    TuxPdfError,
    document::{ExternalLoadedFont, GlyphMetrics, ParsedFont},
    graphics::{
        OperationWriter,
        primitives::{PathConstructionOperators, PathPaintOperationKeys},
        size::Size,
    },
    units::Pt,
};

use super::{TextBlockState, TextOperations, content::TextCursor, content::reenter_text};

/// Emits glyph outlines as PDF path operators, offset to the glyph's position on the page.
struct PdfPathPen<'w> {
    writer: &'w mut OperationWriter,
    origin_x: f32,
    origin_y: f32,
    current: (f32, f32),
    drew_anything: bool,
}
impl PdfPathPen<'_> {
    fn point(&self, x: f32, y: f32) -> [Object; 2] {
        [
            Object::Real(self.origin_x + x),
            Object::Real(self.origin_y + y),
        ]
    }
}
impl OutlinePen for PdfPathPen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let operands = self.point(x, y).to_vec();
        self.writer
            .add_operation(PathConstructionOperators::PathMoveTo, operands);
        self.current = (x, y);
        self.drew_anything = true;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let operands = self.point(x, y).to_vec();
        self.writer
            .add_operation(PathConstructionOperators::PathLineTo, operands);
        self.current = (x, y);
    }
    // PDF has no quadratic curve operator, so the curve is raised to an equivalent cubic.
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let (x0, y0) = self.current;
        let c1 = (x0 + 2.0 / 3.0 * (cx0 - x0), y0 + 2.0 / 3.0 * (cy0 - y0));
        let c2 = (x + 2.0 / 3.0 * (cx0 - x), y + 2.0 / 3.0 * (cy0 - y));
        self.curve_to(c1.0, c1.1, c2.0, c2.1, x, y);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let mut operands = Vec::with_capacity(6);
        operands.extend(self.point(cx0, cy0));
        operands.extend(self.point(cx1, cy1));
        operands.extend(self.point(x, y));
        self.writer
            .add_operation(PathConstructionOperators::BezierCurveFour, operands);
        self.current = (x, y);
    }
    fn close(&mut self) {
        self.writer
            .push_empty_op(PathConstructionOperators::PathClose);
    }
}

/// Draws `text` as filled glyph outlines instead of a `Tj` string.
///
/// Path operators are not allowed inside a text object, so this leaves the current `BT`
/// block, fills the outlines with the current non-stroking color, and re-enters text mode
/// at the advanced cursor.
pub(super) fn write_outlined_text(
    text: &str,
    state: &TextBlockState<'_>,
    parsed_font: &ParsedFont,
    writer: &mut OperationWriter,
    cursor: &mut TextCursor,
) -> Result<Size, TuxPdfError> {
    let font_size = state.font_size;
    let units_per_em = parsed_font.font.units_per_em();
    let character_spacing = state.character_spacing.unwrap_or_default();
    let baseline = cursor.y + state.text_rise.unwrap_or_default();

    let font = parsed_font.font.skrifa_font();
    let outlines = font.outline_glyphs();
    let draw_size = SkrifaSize::new(font_size.0);

    writer.push_empty_op(TextOperations::EndText);

    let mut pen = PdfPathPen {
        writer,
        origin_x: 0.0,
        origin_y: baseline.0,
        current: (0.0, 0.0),
        drew_anything: false,
    };
    let mut total_width = Pt::default();
    let mut max_height = Pt::default();
    for c in text.chars() {
        let Some(glyph_id) = parsed_font.font.glyph_id(c) else {
            continue;
        };
        let metrics: Option<GlyphMetrics> = parsed_font.font.glyph_metrics(glyph_id);
        let (glyph_width, glyph_height) = metrics
            .map(|m| m.glyph_size_in_points(units_per_em, font_size))
            .unwrap_or((font_size, font_size));

        if let Some(outline) = outlines.get(GlyphId::new(glyph_id.into())) {
            pen.origin_x = (cursor.x + total_width).0;
            outline
                .draw(draw_size, &mut pen)
                .map_err(|err| TuxPdfError::GlyphOutlineError(err.to_string()))?;
        }
        total_width += glyph_width + character_spacing;
        max_height = max_height.max(glyph_height);
    }
    if pen.drew_anything {
        pen.writer
            .push_empty_op(PathPaintOperationKeys::FillNonZero);
    }

    cursor.x += total_width;
    reenter_text(state, writer, cursor);
    Ok(Size {
        width: total_width,
        height: max_height,
    })
}
