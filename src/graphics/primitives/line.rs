use crate::{
    document::PdfResources,
    graphics::{GraphicStyle, OperationWriter, PdfObjectType, styles::write_with_style},
    units::Pt,
};

use super::{PathPaintOperationKeys, PathSegment, PdfPosition, SubPath};

/// A stroked line made of straight segments.
///
/// Converting from a `Vec` of points uses the first point as [`start`](Self::start).
/// Nothing is drawn if [`points`](Self::points) is empty.
///
/// Lines are always stroked. Convert to a [`Path`](crate::graphics::shapes::Path) to fill one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StraightLine<U = Pt> {
    /// Where the line begins.
    pub start: PdfPosition<U>,
    /// The points a straight segment is drawn to, in order, after [`start`](Self::start).
    pub points: Vec<PdfPosition<U>>,
    /// Whether the line should automatically be closed
    pub is_closed: bool,
    /// Style applied to this line only.
    pub style: Option<GraphicStyle>,
}
impl<U> StraightLine<U> {
    /// Sets the style for this line.
    pub fn with_style(mut self, style: GraphicStyle) -> Self {
        self.style = Some(style);
        self
    }
}
impl<T> From<Vec<T>> for StraightLine
where
    T: Into<PdfPosition>,
{
    fn from(points: Vec<T>) -> Self {
        (points, false).into()
    }
}
impl<T> From<(Vec<T>, bool)> for StraightLine
where
    T: Into<PdfPosition>,
{
    fn from((points, is_closed): (Vec<T>, bool)) -> Self {
        let mut points = points.into_iter().map(Into::into);
        let start = points.next().unwrap_or_default();
        Self {
            start,
            points: points.collect(),
            is_closed,
            style: None,
        }
    }
}
impl From<StraightLine> for SubPath {
    fn from(line: StraightLine) -> Self {
        SubPath {
            start: line.start,
            segments: line.points.into_iter().map(PathSegment::LineTo).collect(),
            closed: line.is_closed,
        }
    }
}
impl PdfObjectType for StraightLine {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        Line::from(self).write(resources, writer)
    }
}

/// A stroked line made of straight segments and Bézier curves.
///
/// Nothing is drawn if [`points`](Self::points) is empty.
///
/// Lines are always stroked. Convert to a [`Path`](crate::graphics::shapes::Path) to fill one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Line {
    /// Where the line begins.
    pub start: PdfPosition,
    /// The segments drawn after [`start`](Self::start), in order.
    pub points: Vec<PathSegment>,
    /// Whether the line should automatically be closed
    pub is_closed: bool,
    /// Style applied to this line only.
    pub style: Option<GraphicStyle>,
}
impl Line {
    /// Sets the style for this line.
    pub fn with_style(mut self, style: GraphicStyle) -> Self {
        self.style = Some(style);
        self
    }
}
impl From<Line> for SubPath {
    fn from(line: Line) -> Self {
        SubPath {
            start: line.start,
            segments: line.points,
            closed: line.is_closed,
        }
    }
}

impl PdfObjectType for Line {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        if self.points.is_empty() {
            return Ok(());
        }
        let Line {
            start,
            points,
            is_closed,
            style,
        } = self;
        write_with_style(style.as_ref(), resources, writer, |writer| {
            // `s` closes and strokes in one operator, so the subpath is written without `h`.
            SubPath {
                start,
                segments: points,
                closed: false,
            }
            .write(writer);
            if is_closed {
                writer.push_empty_op(PathPaintOperationKeys::StrokeClose);
            } else {
                writer.push_empty_op(PathPaintOperationKeys::Stroke);
            }
            Ok(())
        })
    }
}
impl From<StraightLine> for Line {
    fn from(value: StraightLine) -> Self {
        Self {
            start: value.start,
            points: value.points.into_iter().map(PathSegment::from).collect(),
            is_closed: value.is_closed,
            style: value.style,
        }
    }
}
