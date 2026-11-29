use tux_pdf_low::types::Object;

use crate::{
    graphics::{OperationWriter, PdfPosition, points_to_object_array},
    utils::copy_into,
};

use super::PathConstructionOperators;

/// One segment of a path, drawn from the current point.
///
/// See section 8.5.2.2 of the PDF 1.7 specification for how each Bézier operator places its
/// control points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathSegment {
    /// A straight segment to this point (`l`).
    LineTo(PdfPosition),
    /// A cubic Bézier curve with both control points given (`c`).
    CurveTo {
        /// The control point nearest the current point.
        control1: PdfPosition,
        /// The control point nearest the end point.
        control2: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
    },
    /// A cubic Bézier curve whose first control point is the current point (`v`).
    CurveToV {
        /// The control point nearest the end point.
        control2: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
    },
    /// A cubic Bézier curve whose second control point is the end point (`y`).
    CurveToY {
        /// The control point nearest the current point.
        control1: PdfPosition,
        /// The end of the curve.
        end: PdfPosition,
    },
}
impl Default for PathSegment {
    fn default() -> Self {
        Self::LineTo(PdfPosition::default())
    }
}
impl PathSegment {
    /// The point the segment ends at, which becomes the new current point.
    pub fn end(&self) -> PdfPosition {
        match *self {
            PathSegment::LineTo(end)
            | PathSegment::CurveTo { end, .. }
            | PathSegment::CurveToV { end, .. }
            | PathSegment::CurveToY { end, .. } => end,
        }
    }
}

copy_into!(PathSegment => (PathConstructionOperators, Vec<Object>));
impl From<PathSegment> for (PathConstructionOperators, Vec<Object>) {
    fn from(value: PathSegment) -> Self {
        match value {
            PathSegment::LineTo(point) => (PathConstructionOperators::PathLineTo, point.into()),
            PathSegment::CurveTo {
                control1,
                control2,
                end,
            } => (
                PathConstructionOperators::BezierCurveFour,
                points_to_object_array(&[control1, control2, end]),
            ),
            PathSegment::CurveToV { control2, end } => (
                PathConstructionOperators::BezierCurveTwoV1,
                points_to_object_array(&[control2, end]),
            ),
            PathSegment::CurveToY { control1, end } => (
                PathConstructionOperators::BezierCurveTwoV2,
                points_to_object_array(&[control1, end]),
            ),
        }
    }
}
impl From<PdfPosition> for PathSegment {
    fn from(point: PdfPosition) -> Self {
        Self::LineTo(point)
    }
}
/// `(control2, end)` becomes a [`PathSegment::CurveToV`].
impl From<(PdfPosition, PdfPosition)> for PathSegment {
    fn from((control2, end): (PdfPosition, PdfPosition)) -> Self {
        Self::CurveToV { control2, end }
    }
}
/// `(control1, control2, end)` becomes a [`PathSegment::CurveTo`].
impl From<(PdfPosition, PdfPosition, PdfPosition)> for PathSegment {
    fn from((control1, control2, end): (PdfPosition, PdfPosition, PdfPosition)) -> Self {
        Self::CurveTo {
            control1,
            control2,
            end,
        }
    }
}

/// A connected run of segments starting at [`start`](Self::start).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SubPath {
    /// Where the subpath begins (`m`).
    pub start: PdfPosition,
    /// The segments drawn after [`start`](Self::start), in order.
    pub segments: Vec<PathSegment>,
    /// Whether a straight segment back to [`start`](Self::start) is added (`h`).
    pub closed: bool,
}
impl SubPath {
    /// Creates an open subpath with no segments.
    pub fn new(start: PdfPosition) -> Self {
        Self {
            start,
            ..Default::default()
        }
    }
    /// Creates a closed subpath of straight segments through `points`.
    ///
    /// Returns `None` if `points` is empty.
    pub fn closed_polyline(points: impl IntoIterator<Item = PdfPosition>) -> Option<Self> {
        let mut points = points.into_iter();
        let start = points.next()?;
        Some(Self {
            start,
            segments: points.map(PathSegment::LineTo).collect(),
            closed: true,
        })
    }

    pub(crate) fn write(&self, writer: &mut OperationWriter) {
        writer.add_operation(PathConstructionOperators::PathMoveTo, self.start.into());
        for segment in &self.segments {
            let (key, operands) = segment.into();
            writer.add_operation(key, operands);
        }
        if self.closed {
            writer.push_empty_op(PathConstructionOperators::PathClose);
        }
    }
}
