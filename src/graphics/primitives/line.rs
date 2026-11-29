use tux_pdf_low::types::Object;

use crate::{
    document::PdfResources,
    graphics::{
        GraphicStyle, OperationWriter, PdfObjectType, points_to_object_array,
        styles::write_with_style,
    },
    units::Pt,
    utils::copy_into,
};

use super::{PathConstructionOperators, PathPaintOperationKeys, PdfPosition};

/// A stroked line made of straight segments.
///
/// Converting from a `Vec` of points uses the first point as [`start`](Self::start).
/// Nothing is drawn if [`points`](Self::points) is empty.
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
        let mut points: Vec<_> = points.into_iter().map(Into::into).collect();
        let start = points.remove(0);
        Self {
            points,
            start,
            ..Default::default()
        }
    }
}
impl<T> From<(Vec<T>, bool)> for StraightLine
where
    T: Into<PdfPosition>,
{
    fn from((points, is_closed): (Vec<T>, bool)) -> Self {
        let mut points: Vec<PdfPosition> = points.into_iter().map(Into::into).collect();
        let start = points.remove(0);
        Self {
            start,
            points,
            is_closed,
            style: None,
        }
    }
}
impl PdfObjectType for StraightLine {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        if self.points.is_empty() {
            return Ok(());
        }
        write_with_style(self.style.as_ref(), resources, writer, |writer| {
            writer.add_operation(PathConstructionOperators::PathMoveTo, self.start.into());
            for point in self.points {
                writer.add_operation(PathConstructionOperators::PathLineTo, point.into());
            }
            write_stroke_end(self.is_closed, writer);
            Ok(())
        })
    }
}

/// One segment of a [`Line`], drawn from the previous point.
///
/// See section 8.5.2.2 of the PDF 1.7 specification for how each Bézier operator places its
/// control points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinePoint {
    /// A straight segment to this point (`l`).
    Point(PdfPosition),
    /// A cubic Bézier curve (`v`) whose first control point is the previous point.
    V1Bezier {
        /// The second control point.
        start: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
    },
    /// A cubic Bézier curve (`y`) whose second control point is the end point.
    V2Bezier {
        /// The first control point.
        start: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
    },
    /// A cubic Bézier curve (`c`) with both control points given.
    ///
    /// See 8.5.2.2
    ThreePointBezier {
        /// The first control point.
        start: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
        /// The second control point.
        new_control: PdfPosition,
    },
}
impl Default for LinePoint {
    fn default() -> Self {
        Self::Point(PdfPosition::default())
    }
}

copy_into!(LinePoint => (PathConstructionOperators, Vec<Object>));
impl From<LinePoint> for (PathConstructionOperators, Vec<Object>) {
    fn from(value: LinePoint) -> Self {
        match value {
            LinePoint::Point(point) => (PathConstructionOperators::PathLineTo, point.into()),
            LinePoint::V1Bezier { start, end } => (
                PathConstructionOperators::BezierCurveTwoV1,
                points_to_object_array(&[start, end]),
            ),
            LinePoint::V2Bezier { start, end } => (
                PathConstructionOperators::BezierCurveTwoV2,
                points_to_object_array(&[start, end]),
            ),
            LinePoint::ThreePointBezier {
                start,
                end,
                new_control,
            } => (
                PathConstructionOperators::BezierCurveFour,
                points_to_object_array(&[start, new_control, end]),
            ),
        }
    }
}
impl From<PdfPosition> for LinePoint {
    fn from(point: PdfPosition) -> Self {
        Self::Point(point)
    }
}
impl From<(PdfPosition, PdfPosition)> for LinePoint {
    fn from((start, end): (PdfPosition, PdfPosition)) -> Self {
        Self::V1Bezier { start, end }
    }
}
impl From<(PdfPosition, PdfPosition, PdfPosition)> for LinePoint {
    fn from((start, end, new_control): (PdfPosition, PdfPosition, PdfPosition)) -> Self {
        Self::ThreePointBezier {
            start,
            end,
            new_control,
        }
    }
}
/// A stroked line made of straight segments and Bézier curves.
///
/// Nothing is drawn if [`points`](Self::points) is empty.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Line {
    /// Where the line begins.
    pub start: PdfPosition,
    /// The segments drawn after [`start`](Self::start), in order.
    pub points: Vec<LinePoint>,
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

fn write_stroke_end(is_closed: bool, writer: &mut OperationWriter) {
    if is_closed {
        writer.push_empty_op(PathPaintOperationKeys::StrokeClose);
    } else {
        writer.push_empty_op(PathPaintOperationKeys::Stroke);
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
        write_with_style(self.style.as_ref(), resources, writer, |writer| {
            writer.add_operation(PathConstructionOperators::PathMoveTo, self.start.into());
            for point in self.points.iter() {
                let (key, operands) = point.into();
                writer.add_operation(key, operands);
            }
            write_stroke_end(self.is_closed, writer);
            Ok(())
        })
    }
}
impl From<StraightLine> for Line {
    fn from(value: StraightLine) -> Self {
        Self {
            start: value.start,
            points: value.points.into_iter().map(LinePoint::from).collect(),
            is_closed: value.is_closed,
            style: value.style,
        }
    }
}
