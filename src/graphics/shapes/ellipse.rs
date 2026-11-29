use crate::{
    graphics::{
        PdfPosition,
        primitives::{PathSegment, SubPath},
    },
    units::Pt,
};

use super::{KAPPA, Shape, ShapePaint, impl_shape};

/// An axis-aligned ellipse, drawn as four cubic Bézier curves.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Ellipse {
    /// Center of the ellipse.
    pub center: PdfPosition,
    /// Horizontal radius.
    pub radius_x: Pt,
    /// Vertical radius.
    pub radius_y: Pt,
    /// How the ellipse is painted.
    pub paint: ShapePaint,
}
impl_shape!(Ellipse);
impl Ellipse {
    /// Creates an ellipse centered on `center`.
    pub fn new(center: PdfPosition, radius_x: Pt, radius_y: Pt) -> Self {
        Self {
            center,
            radius_x,
            radius_y,
            ..Default::default()
        }
    }
}
impl Shape for Ellipse {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        vec![ellipse_subpath(self.center, self.radius_x, self.radius_y)]
    }
}

/// A circle, drawn as four cubic Bézier curves.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Circle {
    /// Center of the circle.
    pub center: PdfPosition,
    /// Radius of the circle.
    pub radius: Pt,
    /// How the circle is painted.
    pub paint: ShapePaint,
}
impl_shape!(Circle);
impl Circle {
    /// Creates a circle centered on `center`.
    pub fn new(center: PdfPosition, radius: Pt) -> Self {
        Self {
            center,
            radius,
            ..Default::default()
        }
    }
}
impl Shape for Circle {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        vec![ellipse_subpath(self.center, self.radius, self.radius)]
    }
}
impl From<Circle> for Ellipse {
    fn from(circle: Circle) -> Self {
        Self {
            center: circle.center,
            radius_x: circle.radius,
            radius_y: circle.radius,
            paint: circle.paint,
        }
    }
}

/// Starts at the rightmost point and runs counter-clockwise through each quadrant.
fn ellipse_subpath(center: PdfPosition, rx: Pt, ry: Pt) -> SubPath {
    let PdfPosition { x: cx, y: cy } = center;
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let p = PdfPosition::new;
    let curve = |control1, control2, end| PathSegment::CurveTo {
        control1,
        control2,
        end,
    };
    SubPath {
        start: p(cx + rx, cy),
        segments: vec![
            curve(p(cx + rx, cy + ky), p(cx + kx, cy + ry), p(cx, cy + ry)),
            curve(p(cx - kx, cy + ry), p(cx - rx, cy + ky), p(cx - rx, cy)),
            curve(p(cx - rx, cy - ky), p(cx - kx, cy - ry), p(cx, cy - ry)),
            curve(p(cx + kx, cy - ry), p(cx + rx, cy - ky), p(cx + rx, cy)),
        ],
        closed: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{
        GraphicStyle,
        color::BLACK_RGB,
        primitives::PaintMode,
        shapes::test_helpers::{floats, names, ops},
    };

    fn p(x: f32, y: f32) -> PdfPosition {
        PdfPosition::new(Pt(x), Pt(y))
    }

    #[test]
    fn circle_is_four_curves() {
        let names = names(Circle::new(p(50.0, 50.0), Pt(10.0)));
        assert_eq!(names, ["m", "c", "c", "c", "c", "h", "f"]);
    }

    #[test]
    fn ellipse_passes_through_extreme_points() {
        let ellipse = Ellipse::new(p(100.0, 50.0), Pt(30.0), Pt(20.0));
        let subpath = &ellipse.subpaths()[0];
        let ends: Vec<_> = std::iter::once(subpath.start)
            .chain(subpath.segments.iter().map(PathSegment::end))
            .collect();
        assert_eq!(
            ends,
            [
                p(130.0, 50.0),
                p(100.0, 70.0),
                p(70.0, 50.0),
                p(100.0, 30.0),
                p(130.0, 50.0)
            ]
        );
    }

    #[test]
    fn first_curve_control_points_use_kappa() {
        let ops = ops(Circle::new(p(0.0, 0.0), Pt(100.0)));
        let args = floats(&ops[1].1);
        let k = 100.0 * KAPPA;
        assert_eq!(args, [100.0, k, k, 100.0, 0.0, 100.0]);
    }

    #[test]
    fn circle_matches_equal_radius_ellipse() {
        let circle = Circle::new(p(5.0, 5.0), Pt(3.0));
        let ellipse = Ellipse::from(circle.clone());
        assert_eq!(circle.subpaths(), ellipse.subpaths());
    }

    #[test]
    fn styled_circle_strokes() {
        let circle =
            Circle::new(p(0.0, 0.0), Pt(1.0)).with_style(GraphicStyle::stroke(BLACK_RGB, Pt(1.0)));
        assert_eq!(circle.effective_paint_mode(), PaintMode::Stroke);
        let names = names(circle);
        assert_eq!(names.first().map(String::as_str), Some("q"));
        assert_eq!(&names[names.len() - 2..], ["S", "Q"]);
    }
}
