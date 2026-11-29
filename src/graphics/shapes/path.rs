use crate::graphics::{
    PdfPosition,
    primitives::{Line, PathSegment, StraightLine, SubPath},
};

use super::{Shape, ShapePaint, impl_shape};

/// A general shape made of any number of subpaths of lines and Bézier curves.
///
/// ```
/// use tux_pdf::{graphics::{PdfPosition, shapes::Path}, units::Pt};
///
/// let p = |x: f32, y: f32| PdfPosition::new(Pt(x), Pt(y));
/// let leaf = Path::new()
///     .move_to(p(0.0, 0.0))
///     .curve_to(p(0.0, 40.0), p(40.0, 40.0), p(40.0, 0.0))
///     .close();
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Path {
    /// The subpaths, painted together as one path.
    pub subpaths: Vec<SubPath>,
    /// How the path is painted.
    pub paint: ShapePaint,
}
impl_shape!(Path);
impl Shape for Path {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        self.subpaths.clone()
    }
    fn is_empty(&self) -> bool {
        self.subpaths.is_empty()
    }
    fn write_path(&self, writer: &mut crate::graphics::OperationWriter) {
        for subpath in &self.subpaths {
            subpath.write(writer);
        }
    }
}

impl Path {
    /// Creates an empty path.
    pub fn new() -> Self {
        Self::default()
    }
    /// Starts a new subpath at `point` (`m`).
    pub fn move_to(mut self, point: PdfPosition) -> Self {
        self.subpaths.push(SubPath::new(point));
        self
    }
    /// Adds a straight segment to `point` (`l`).
    ///
    /// Starts a new subpath at `point` if there is no current subpath.
    pub fn line_to(self, point: PdfPosition) -> Self {
        self.push_segment(PathSegment::LineTo(point))
    }
    /// Adds a cubic Bézier curve with both control points (`c`).
    pub fn curve_to(self, control1: PdfPosition, control2: PdfPosition, end: PdfPosition) -> Self {
        self.push_segment(PathSegment::CurveTo {
            control1,
            control2,
            end,
        })
    }
    /// Adds a cubic Bézier curve whose first control point is the current point (`v`).
    pub fn curve_to_v(self, control2: PdfPosition, end: PdfPosition) -> Self {
        self.push_segment(PathSegment::CurveToV { control2, end })
    }
    /// Adds a cubic Bézier curve whose second control point is `end` (`y`).
    pub fn curve_to_y(self, control1: PdfPosition, end: PdfPosition) -> Self {
        self.push_segment(PathSegment::CurveToY { control1, end })
    }
    /// Closes the current subpath (`h`). The next segment should begin with
    /// [`move_to`](Self::move_to).
    pub fn close(mut self) -> Self {
        if let Some(current) = self.subpaths.last_mut() {
            current.closed = true;
        }
        self
    }
    /// Appends a subpath.
    pub fn with_subpath(mut self, subpath: impl Into<SubPath>) -> Self {
        self.subpaths.push(subpath.into());
        self
    }

    fn push_segment(mut self, segment: PathSegment) -> Self {
        match self.subpaths.last_mut() {
            Some(current) if !current.closed => current.segments.push(segment),
            _ => self.subpaths.push(SubPath::new(segment.end())),
        }
        self
    }
}
impl From<SubPath> for Path {
    fn from(subpath: SubPath) -> Self {
        Self {
            subpaths: vec![subpath],
            ..Default::default()
        }
    }
}
/// Keeps the line's style. The path is filled unless a mode is set.
impl From<Line> for Path {
    fn from(line: Line) -> Self {
        let style = line.style.clone();
        Self {
            subpaths: vec![line.into()],
            paint: ShapePaint {
                style,
                ..Default::default()
            },
        }
    }
}
/// Keeps the line's style. The path is filled unless a mode is set.
impl From<StraightLine> for Path {
    fn from(line: StraightLine) -> Self {
        Line::from(line).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        graphics::{
            GraphicStyle,
            color::BLACK_RGB,
            primitives::{PaintMode, WindingOrder},
            shapes::test_helpers::{floats, names, ops},
        },
        units::Pt,
    };

    fn p(x: f32, y: f32) -> PdfPosition {
        PdfPosition::new(Pt(x), Pt(y))
    }

    #[test]
    fn every_segment_maps_to_its_operator_and_operand_order() {
        let path = Path::new()
            .move_to(p(0.0, 0.0))
            .line_to(p(10.0, 0.0))
            .curve_to(p(1.0, 2.0), p(3.0, 4.0), p(5.0, 6.0))
            .curve_to_v(p(7.0, 8.0), p(9.0, 10.0))
            .curve_to_y(p(11.0, 12.0), p(13.0, 14.0))
            .close();
        let ops = ops(path);
        let names: Vec<&str> = ops.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["m", "l", "c", "v", "y", "h", "f"]);
        assert_eq!(floats(&ops[2].1), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(floats(&ops[3].1), [7.0, 8.0, 9.0, 10.0]);
        assert_eq!(floats(&ops[4].1), [11.0, 12.0, 13.0, 14.0]);
    }

    #[test]
    fn segments_after_close_start_a_new_subpath() {
        let path = Path::new()
            .move_to(p(0.0, 0.0))
            .line_to(p(1.0, 0.0))
            .close()
            .line_to(p(5.0, 5.0))
            .line_to(p(6.0, 5.0));
        assert_eq!(path.subpaths.len(), 2);
        assert_eq!(path.subpaths[1].start, p(5.0, 5.0));
        assert_eq!(names(path), ["m", "l", "h", "m", "l", "f"]);
    }

    #[test]
    fn paint_modes_and_winding_rules() {
        let base = || {
            Path::new()
                .move_to(p(0.0, 0.0))
                .line_to(p(1.0, 1.0))
                .close()
        };
        let cases = [
            (PaintMode::Fill, WindingOrder::NonZero, vec!["f"]),
            (PaintMode::Fill, WindingOrder::EvenOdd, vec!["f*"]),
            (PaintMode::Stroke, WindingOrder::NonZero, vec!["S"]),
            (PaintMode::Stroke, WindingOrder::EvenOdd, vec!["S"]),
            (PaintMode::FillStroke, WindingOrder::NonZero, vec!["B"]),
            (PaintMode::FillStroke, WindingOrder::EvenOdd, vec!["B*"]),
            (PaintMode::Clip, WindingOrder::NonZero, vec!["W", "n"]),
            (PaintMode::Clip, WindingOrder::EvenOdd, vec!["W*", "n"]),
        ];
        for (mode, winding, tail) in cases {
            let names = names(base().with_mode(mode).with_winding_order(winding));
            assert_eq!(&names[3..], tail.as_slice(), "{mode:?} {winding:?}");
        }
    }

    #[test]
    fn clip_ignores_style_so_the_clip_survives() {
        let clip = Path::new()
            .move_to(p(0.0, 0.0))
            .line_to(p(1.0, 1.0))
            .with_style(GraphicStyle::fill(BLACK_RGB))
            .with_mode(PaintMode::Clip);
        assert_eq!(names(clip), ["m", "l", "W", "n"]);
    }

    #[test]
    fn line_converts_to_fillable_path() {
        let line = StraightLine::from((vec![p(0.0, 0.0), p(10.0, 0.0), p(5.0, 8.0)], true))
            .with_style(GraphicStyle::fill(BLACK_RGB));
        let path = Path::from(line);
        assert_eq!(path.effective_paint_mode(), PaintMode::Fill);
        assert_eq!(names(path), ["q", "rg", "m", "l", "l", "h", "f", "Q"]);
    }

    #[test]
    fn empty_path_writes_nothing() {
        assert!(names(Path::new()).is_empty());
    }
}
