mod margin;
mod merge;
mod padding;
pub use margin::*;
pub(crate) use merge::impl_option_merge;
pub use merge::*;
pub use padding::*;
use std::borrow::Cow;
use std::ops::Add;

use tux_pdf_low::types::Object;

use crate::{
    TuxPdfError,
    document::{ExtGraphicsStateId, IdType, PdfResources, ResourceNotRegistered},
    units::Pt,
    utils::IsEmpty,
};

use super::{
    OperationKeys, OperationWriter, PdfObject, PdfObjectType,
    color::{Color, ColorWriter, HasColorParams},
    primitives::PaintMode,
};
pub(crate) fn add_two_optional<U>(a: Option<U>, b: Option<U>) -> Option<U>
where
    U: Add<Output = U> + Copy,
{
    match (a, b) {
        (Some(a), Some(b)) => Some(a + b),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// A stroke dash pattern: alternating on/off lengths, starting `phase` units into the pattern.
///
/// An empty `pattern` produces a solid line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LineDash {
    /// Alternating dash and gap lengths.
    pub pattern: Vec<Pt>,
    /// How far into the pattern the line starts.
    pub phase: Pt,
}
impl LineDash {
    /// Creates a dash pattern. For example `[3pt, 2pt]` draws 3pt dashes with 2pt gaps.
    pub fn new(pattern: impl Into<Vec<Pt>>, phase: Pt) -> Self {
        Self {
            pattern: pattern.into(),
            phase,
        }
    }
    /// A solid line with no dashes.
    pub fn solid() -> Self {
        Self::default()
    }
    fn write(&self, writer: &mut OperationWriter) {
        let pattern = self.pattern.iter().copied().map(Into::into).collect();
        writer.add_operation(
            OperationKeys::SetLineDash,
            vec![Object::Array(pattern), self.phase.into()],
        );
    }
}

/// Writes `/<id> gs`, failing if the graphics state was never registered on the document.
pub(crate) fn write_graphics_state(
    state: &ExtGraphicsStateId,
    resources: &PdfResources,
    writer: &mut OperationWriter,
) -> Result<(), TuxPdfError> {
    if resources.graphics_states.get(state).is_none() {
        return Err(ResourceNotRegistered::ExtGraphicsStateId(state.clone()).into());
    }
    writer.add_operation(
        OperationKeys::SetGraphicsState,
        vec![Object::name(state.as_str())],
    );
    Ok(())
}

/// How lines and shapes are painted.
///
/// Every field is optional. Unset fields keep the value from the current graphics state, and
/// unset fields inherit when styles are layered with [`Merge`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphicStyle {
    /// Fill (non-stroking) color.
    pub fill_color: Option<Color>,
    /// Stroke color.
    pub stroke_color: Option<Color>,
    /// Stroke width (`w`).
    pub stroke_width: Option<Pt>,
    /// Stroke dash pattern (`d`).
    pub stroke_dash: Option<LineDash>,
    /// Opacity and other extended state, registered with
    /// [`PdfDocument::add_graphics_state`](crate::document::PdfDocument::add_graphics_state).
    pub graphics_state: Option<ExtGraphicsStateId>,
}
impl_option_merge!(GraphicStyle {
    fill_color,
    stroke_color,
    stroke_width,
    stroke_dash,
    graphics_state
});
impl IsEmpty for GraphicStyle {
    fn is_empty(&self) -> bool {
        self.fill_color.is_none()
            && self.stroke_color.is_none()
            && self.stroke_width.is_none()
            && self.stroke_dash.is_none()
            && self.graphics_state.is_none()
    }
}

impl GraphicStyle {
    /// A style that only fills.
    pub fn fill(color: Color) -> Self {
        Self {
            fill_color: Some(color),
            ..Default::default()
        }
    }
    /// A style that only strokes.
    pub fn stroke(color: Color, width: Pt) -> Self {
        Self {
            stroke_color: Some(color),
            stroke_width: Some(width),
            ..Default::default()
        }
    }
    /// Sets the stroke width.
    pub fn with_stroke_width(mut self, width: Pt) -> Self {
        self.stroke_width = Some(width);
        self
    }
    /// Sets the stroke dash pattern.
    pub fn with_stroke_dash(mut self, dash: LineDash) -> Self {
        self.stroke_dash = Some(dash);
        self
    }
    /// Sets the graphics state, for example one that sets opacity.
    pub fn with_graphics_state(mut self, state: ExtGraphicsStateId) -> Self {
        self.graphics_state = Some(state);
        self
    }

    /// Picks the paint mode from the colors that are set, or `None` if neither is.
    pub fn paint_mode(&self) -> Option<PaintMode> {
        match (self.fill_color.is_some(), self.stroke_color.is_some()) {
            (true, true) => Some(PaintMode::FillStroke),
            (true, false) => Some(PaintMode::Fill),
            (false, true) => Some(PaintMode::Stroke),
            (false, false) => None,
        }
    }

    pub(crate) fn write_ref(
        &self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        if let Some(state) = &self.graphics_state {
            write_graphics_state(state, resources, writer)?;
        }
        if let Some(width) = self.stroke_width {
            writer.add_operation(OperationKeys::SetLineWidth, vec![width.into()]);
        }
        if let Some(dash) = &self.stroke_dash {
            dash.write(writer);
        }
        ColorWriter {
            stroke_color: self.stroke_color.as_ref().map(Cow::Borrowed),
            fill_color: self.fill_color.as_ref().map(Cow::Borrowed),
        }
        .write(resources, writer)
    }
}
impl HasColorParams for GraphicStyle {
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
impl From<GraphicStyle> for PdfObject {
    fn from(value: GraphicStyle) -> Self {
        PdfObject::Style(value)
    }
}

impl PdfObjectType for GraphicStyle {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        self.write_ref(resources, writer)
    }
}

/// Wraps `draw` in `q`/`Q` with `style` applied when a style is set.
pub(crate) fn write_with_style(
    style: Option<&GraphicStyle>,
    resources: &PdfResources,
    writer: &mut OperationWriter,
    draw: impl FnOnce(&mut OperationWriter) -> Result<(), TuxPdfError>,
) -> Result<(), TuxPdfError> {
    let Some(style) = style else {
        return draw(writer);
    };
    writer.save_graphics_state();
    style.write_ref(resources, writer)?;
    draw(writer)?;
    writer.restore_graphics_state();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document::{ExtGraphicsState, PdfDocument},
        graphics::{color::BLACK_RGB, primitives::StraightLine, shapes::PaintedRect},
        units::UnitType,
    };

    fn operators(object: impl PdfObjectType, resources: &PdfResources) -> Vec<String> {
        let mut writer = OperationWriter::default();
        object.write(resources, &mut writer).unwrap();
        writer
            .operations()
            .into_iter()
            .map(|op| op.operation)
            .collect()
    }

    #[test]
    fn styled_rect_is_wrapped_and_takes_mode_from_style() {
        let resources = PdfResources::default();
        let both = GraphicStyle {
            fill_color: Some(BLACK_RGB),
            stroke_color: Some(BLACK_RGB),
            ..Default::default()
        };
        let rect = PaintedRect::new(0f32.pt(), 0f32.pt(), 10f32.pt(), 10f32.pt()).with_style(both);
        let ops = operators(rect, &resources);
        assert_eq!(ops.first().map(String::as_str), Some("q"));
        assert_eq!(ops.last().map(String::as_str), Some("Q"));
        assert!(ops.iter().any(|op| op == "B"), "{ops:?}");

        let unstyled = PaintedRect::new(0f32.pt(), 0f32.pt(), 10f32.pt(), 10f32.pt());
        let ops = operators(unstyled, &resources);
        assert!(!ops.iter().any(|op| op == "q"), "{ops:?}");
        assert!(ops.iter().any(|op| op == "f"), "{ops:?}");
    }

    #[test]
    fn styled_line_is_wrapped() {
        let resources = PdfResources::default();
        let line = StraightLine::from(vec![(0f32.pt(), 0f32.pt()), (5f32.pt(), 5f32.pt())])
            .with_style(GraphicStyle::stroke(BLACK_RGB, 2f32.pt()));
        let ops = operators(line, &resources);
        assert_eq!(ops, ["q", "w", "RG", "m", "l", "S", "Q"]);
    }

    #[test]
    fn graphics_state_is_written_and_checked() {
        let mut doc = PdfDocument::new("graphics state");
        let state = doc.add_graphics_state(ExtGraphicsState::opacity(0.5));
        let style = GraphicStyle::default().with_graphics_state(state.clone());
        let ops = operators(style.clone(), &doc.resources);
        assert_eq!(ops, ["gs"]);

        let other = PdfDocument::new("other");
        let mut writer = OperationWriter::default();
        assert!(style.write(&other.resources, &mut writer).is_err());
    }

    #[test]
    fn merge_other_wins_and_none_keeps_base() {
        let mut base = GraphicStyle {
            fill_color: Some(BLACK_RGB),
            stroke_width: Some(1f32.pt()),
            ..Default::default()
        };
        base.merge(GraphicStyle {
            stroke_width: Some(2f32.pt()),
            ..Default::default()
        });
        assert_eq!(base.fill_color, Some(BLACK_RGB));
        assert_eq!(base.stroke_width, Some(2f32.pt()));
    }

    #[test]
    fn paint_mode_from_colors() {
        assert_eq!(GraphicStyle::default().paint_mode(), None);
        assert_eq!(
            GraphicStyle::fill(BLACK_RGB).paint_mode(),
            Some(PaintMode::Fill)
        );
        assert_eq!(
            GraphicStyle::stroke(BLACK_RGB, 1f32.pt()).paint_mode(),
            Some(PaintMode::Stroke)
        );
        let both = GraphicStyle {
            fill_color: Some(BLACK_RGB),
            stroke_color: Some(BLACK_RGB),
            ..Default::default()
        };
        assert_eq!(both.paint_mode(), Some(PaintMode::FillStroke));
    }
}
