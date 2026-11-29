use super::{PdfPosition, operation_keys};
pub mod ctm;
mod line;
mod path;
pub use line::*;
pub use path::*;
/// What to do with a path once it is constructed.
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PaintMode {
    /// Intersect the clipping path with the shape (`W n`) without painting it.
    ///
    /// The clip lasts until the enclosing graphics state is restored, so place the clipping
    /// shape first inside a [`GraphicsGroup`](crate::graphics::GraphicsGroup) followed by the
    /// items it should mask. A clipping shape's own style is ignored.
    Clip,
    /// Fill the current path
    #[default]
    Fill,
    /// Stroke the current path
    Stroke,
    /// Fill and then stroke the current path
    FillStroke,
}
impl PaintMode {
    /// Returns the path-painting operator for this mode and winding rule.
    ///
    /// The winding rule is ignored for [`PaintMode::Stroke`].
    pub fn operation_key(&self, winding_order: WindingOrder) -> PathPaintOperationKeys {
        match (self, winding_order) {
            (PaintMode::Clip, WindingOrder::EvenOdd) => PathPaintOperationKeys::ClipEvenOdd,
            (PaintMode::Clip, WindingOrder::NonZero) => PathPaintOperationKeys::ClipNonZero,
            (PaintMode::Fill, WindingOrder::EvenOdd) => PathPaintOperationKeys::FillEvenOdd,
            (PaintMode::Fill, WindingOrder::NonZero) => PathPaintOperationKeys::FillNonZero,
            (PaintMode::Stroke, _) => PathPaintOperationKeys::Stroke,
            (PaintMode::FillStroke, WindingOrder::EvenOdd) => {
                PathPaintOperationKeys::FillStrokeEvenOdd
            }
            (PaintMode::FillStroke, WindingOrder::NonZero) => {
                PathPaintOperationKeys::FillStrokeNonZero
            }
        }
    }
}

/// The rule used to decide which areas of a self-intersecting path are inside it.
///
/// See section 8.5.3.3 of the PDF 1.7 specification.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindingOrder {
    /// A point is inside if a ray from it crosses the path an odd number of times.
    EvenOdd,
    /// A point is inside if the path winds around it a non-zero number of times.
    #[default]
    NonZero,
}

operation_keys!(PathPaintOperationKeys => {
    /// Stroke Close
    StrokeClose => "s",
    /// Path Paint Stroke
    Stroke => "S",
    /// Fills the path using the non-zero winding rule
    ///
    /// Any subpaths that are open are implicitly closed
    ///
    /// See [`WindingOrder::NonZero`]
    FillNonZero => "f",
    /// Fills the path using the even-odd rule
    ///
    /// See  [`WindingOrder::EvenOdd`]
    FillEvenOdd => "f*",
    /// Fill and then strokes the path. Using the non zero winding number rule
    ///
    /// This has the same result as constructing two identical path objects. One using F then the second one using S
    FillStrokeNonZero => "B",
    /// Fill and then strokes the path. Using the even odd winding number rule
    ///
    /// This operator shall produce the same result as [`PathPaintOperationKeys::FillStrokeNonZero`] except the path is filled with [`PathPaintOperationKeys::FillEvenOdd`] instead of [`PathPaintOperationKeys::FillNonZero`]
    FillStrokeEvenOdd => "B*",
    /// Fill, stroke, and then close the path. Using the non zero winding number rule
    FillStrokeCloseNonZero => "b",
    /// Fill, stroke, and then close the path. Using the even odd winding number rule
    FillStrokeCloseEvenOdd => "b*",
    /// Modify the current clipping path by interescting it with the current path using the non zero winding number rule
    ClipNonZero => "W",
    /// Modify the current clipping path by interescting it with the current path using the even odd winding number rule
    ClipEvenOdd => "W*",
    /// End the path oject without filling or stroking it
    PathPaintEnd => "n"
});

operation_keys!(PathConstructionOperators => {
    /// Path move to
    PathMoveTo => "m",
    /// Path Line To
    PathLineTo => "l",
    /// Cubic Bézier curve whose first control point is the current point.
    ///
    /// Operands: `x2 y2 x3 y3` (second control point, end point). See Figure 17 in the spec.
    BezierCurveTwoV1 => "v",
    /// Cubic Bézier curve whose second control point is the end point.
    ///
    /// Operands: `x1 y1 x3 y3` (first control point, end point). See Figure 17 in the spec.
    BezierCurveTwoV2 => "y",
    /// Cubic Bézier curve with both control points given.
    ///
    /// Operands: `x1 y1 x2 y2 x3 y3` (first control point, second control point, end point).
    /// See Figure 16 in the spec.
    BezierCurveFour => "c",
    /// Append a rectangle to the current path as a complete subpath
    ///
    /// ## Parameters
    /// x - The x coordinate of the lower-left corner of the rectangle
    /// y - The y coordinate of the lower-left corner of the rectangle
    /// width - The width of the rectangle
    /// height - The height of the rectangle
    PathRectangle => "re",
    /// Close the current subpath with a straight line back to its start
    PathClose => "h"
});
