mod margin;
mod padding;
pub use margin::*;
pub use padding::*;
use std::borrow::Cow;
use std::ops::Add;

use crate::{
    units::Pt,
    utils::{IsEmpty, PartailOrFull, PartialStruct},
};

use super::{
    OperationKeys, OperationWriter, PdfObject, PdfObjectType,
    color::{Color, ColorWriter},
    shapes::RectangleStyleType,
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
    fn write(self, writer: &mut OperationWriter) {
        let pattern = self.pattern.into_iter().map(Into::into).collect();
        writer.add_operation(
            OperationKeys::SetLineDash,
            vec![
                tux_pdf_low::types::Object::Array(pattern),
                self.phase.into(),
            ],
        );
    }
}

/// Graphics state settings for the lines and shapes that follow.
///
/// Only the fields that are `Some` are written; the rest keep their current value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphicStyles {
    /// Stroke width (`w`).
    pub line_width: Option<Pt>,
    /// Stroke dash pattern (`d`).
    pub dash: Option<LineDash>,
    /// Fill (non-stroking) color.
    pub fill_color: Option<Color>,
    /// Outline (stroking) color.
    pub outline_color: Option<Color>,
}
impl RectangleStyleType for GraphicStyles {
    fn has_fill_color(&self) -> bool {
        self.fill_color.is_some()
    }
    fn has_outline_color(&self) -> bool {
        self.outline_color.is_some()
    }
}
impl From<GraphicStyles> for PdfObject {
    fn from(value: GraphicStyles) -> Self {
        PdfObject::Styles(value)
    }
}

impl PdfObjectType for GraphicStyles {
    fn write(
        self,
        resources: &crate::document::PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        if let Some(width) = self.line_width {
            writer.add_operation(OperationKeys::SetLineWidth, vec![width.into()]);
        }
        if let Some(dash) = self.dash {
            dash.write(writer);
        }
        let color_writer = ColorWriter {
            outline_color: self.outline_color.map(Cow::Owned),
            fill_color: self.fill_color.map(Cow::Owned),
        };
        color_writer.write(resources, writer)?;
        Ok(())
    }
}

/// Overrides for a [`GraphicStyles`]. Fields that are `Some` replace the base style's value
/// when merged.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct PartialGraphicStyles {
    /// Overrides [`GraphicStyles::line_width`].
    pub line_width: Option<Pt>,
    /// Overrides [`GraphicStyles::dash`].
    pub dash: Option<LineDash>,
    /// Overrides [`GraphicStyles::fill_color`].
    pub fill_color: Option<Color>,
    /// Overrides [`GraphicStyles::outline_color`].
    pub outline_color: Option<Color>,
}
impl IsEmpty for PartialGraphicStyles {
    fn is_empty(&self) -> bool {
        self.line_width.is_none()
            && self.dash.is_none()
            && self.fill_color.is_none()
            && self.outline_color.is_none()
    }
}
impl PdfObjectType for PartialGraphicStyles {
    fn write(
        self,
        resources: &crate::document::PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        if let Some(width) = self.line_width {
            writer.add_operation(OperationKeys::SetLineWidth, vec![width.into()]);
        }
        if let Some(dash) = self.dash {
            dash.write(writer);
        }
        let color_writer = ColorWriter {
            outline_color: self.outline_color.map(Cow::Owned),
            fill_color: self.fill_color.map(Cow::Owned),
        };
        color_writer.write(resources, writer)?;
        Ok(())
    }
}
/// Either a full [`GraphicStyles`] or a set of overrides for one.
pub type PartialOrFullGraphicStyle = PartailOrFull<PartialGraphicStyles>;
impl PartialStruct for PartialGraphicStyles {
    type FullStruct = GraphicStyles;

    fn merge_with_full<'full>(
        &self,
        full: &'full Self::FullStruct,
    ) -> Cow<'full, Self::FullStruct> {
        if self.is_empty() {
            return Cow::Borrowed(full);
        }
        let mut new = full.clone();
        if let Some(line_width) = self.line_width {
            new.line_width = Some(line_width);
        }
        if let Some(dash) = &self.dash {
            new.dash = Some(dash.clone());
        }
        if let Some(fill_color) = self.fill_color.clone() {
            new.fill_color = Some(fill_color);
        }
        if let Some(outline_color) = self.outline_color.clone() {
            new.outline_color = Some(outline_color);
        }
        Cow::Owned(new)
    }
}
