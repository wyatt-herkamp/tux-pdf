use crate::{
    graphics::{PdfPosition, primitives::SubPath},
    units::Pt,
};

use super::{Shape, ShapePaint, impl_shape};

/// A triangle through three points.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Triangle {
    /// The corners, in drawing order.
    pub points: [PdfPosition; 3],
    /// How the triangle is painted.
    pub paint: ShapePaint,
}
impl_shape!(Triangle);
impl Triangle {
    /// Creates a triangle through `a`, `b`, and `c`.
    pub fn new(a: PdfPosition, b: PdfPosition, c: PdfPosition) -> Self {
        Self {
            points: [a, b, c],
            ..Default::default()
        }
    }
}
impl Shape for Triangle {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        SubPath::closed_polyline(self.points).into_iter().collect()
    }
}
impl From<Triangle> for Polygon {
    fn from(triangle: Triangle) -> Self {
        Self {
            rings: vec![triangle.points.to_vec()],
            paint: triangle.paint,
        }
    }
}

/// A closed shape with straight edges, made of one or more rings of points.
///
/// Extra rings cut holes or add islands depending on the
/// [winding rule](crate::graphics::primitives::WindingOrder): with `EvenOdd` any overlapping
/// ring is a hole, with `NonZero` a ring is a hole only if it runs in the opposite direction.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Polygon {
    /// Each ring is closed automatically. Empty rings are skipped.
    pub rings: Vec<Vec<PdfPosition>>,
    /// How the polygon is painted.
    pub paint: ShapePaint,
}
impl_shape!(Polygon);
impl Polygon {
    /// Creates a polygon with a single ring.
    pub fn new(points: impl IntoIterator<Item = PdfPosition>) -> Self {
        Self {
            rings: vec![points.into_iter().collect()],
            ..Default::default()
        }
    }
    /// Adds another ring, for example a hole.
    pub fn with_ring(mut self, points: impl IntoIterator<Item = PdfPosition>) -> Self {
        self.rings.push(points.into_iter().collect());
        self
    }
    /// Creates a regular polygon with `sides` corners on a circle of `radius`.
    ///
    /// With a rotation of 0 the first corner is directly above `center`; positive rotations
    /// turn the polygon counter-clockwise. Fewer than 3 sides gives an empty polygon.
    pub fn regular(center: PdfPosition, radius: Pt, sides: usize, rotation_degrees: f32) -> Self {
        if sides < 3 {
            return Self::default();
        }
        let step = std::f32::consts::TAU / sides as f32;
        let start = std::f32::consts::FRAC_PI_2 + rotation_degrees.to_radians();
        Self::new((0..sides).map(|i| {
            let angle = start + step * i as f32;
            PdfPosition::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        }))
    }
    /// Creates a star with `points` tips on a circle of `outer_radius`, alternating with inner
    /// corners on a circle of `inner_radius`.
    ///
    /// The first tip is directly above `center` when `rotation_degrees` is 0. Fewer than 2
    /// points gives an empty polygon.
    pub fn star(
        center: PdfPosition,
        outer_radius: Pt,
        inner_radius: Pt,
        points: usize,
        rotation_degrees: f32,
    ) -> Self {
        if points < 2 {
            return Self::default();
        }
        let step = std::f32::consts::PI / points as f32;
        let start = std::f32::consts::FRAC_PI_2 + rotation_degrees.to_radians();
        Self::new((0..points * 2).map(|i| {
            let radius = if i % 2 == 0 {
                outer_radius
            } else {
                inner_radius
            };
            let angle = start + step * i as f32;
            PdfPosition::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        }))
    }
}
impl Shape for Polygon {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        self.rings
            .iter()
            .filter_map(|ring| SubPath::closed_polyline(ring.iter().copied()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{
        primitives::{PaintMode, WindingOrder},
        shapes::test_helpers::{floats, names, ops},
    };

    fn p(x: f32, y: f32) -> PdfPosition {
        PdfPosition::new(Pt(x), Pt(y))
    }
    fn close(a: PdfPosition, b: PdfPosition) -> bool {
        (a.x.0 - b.x.0).abs() < 1e-3 && (a.y.0 - b.y.0).abs() < 1e-3
    }

    #[test]
    fn triangle_is_closed_polyline() {
        let ops = ops(Triangle::new(p(0.0, 0.0), p(10.0, 0.0), p(5.0, 8.0)));
        let names: Vec<&str> = ops.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["m", "l", "l", "h", "f"]);
        assert_eq!(floats(&ops[2].1), [5.0, 8.0]);
    }

    #[test]
    fn triangle_converts_to_polygon() {
        let triangle =
            Triangle::new(p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)).with_mode(PaintMode::Stroke);
        let polygon = Polygon::from(triangle.clone());
        assert_eq!(polygon.subpaths(), triangle.subpaths());
        assert_eq!(polygon.effective_paint_mode(), PaintMode::Stroke);
    }

    #[test]
    fn regular_polygon_vertices_sit_on_the_radius() {
        let center = p(100.0, 100.0);
        for sides in 3..=8 {
            let polygon = Polygon::regular(center, Pt(50.0), sides, 0.0);
            let ring = &polygon.rings[0];
            assert_eq!(ring.len(), sides);
            assert!(close(ring[0], p(100.0, 150.0)), "{sides}: {:?}", ring[0]);
            for vertex in ring {
                let d = ((vertex.x.0 - 100.0).powi(2) + (vertex.y.0 - 100.0).powi(2)).sqrt();
                assert!((d - 50.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn regular_polygon_rotation_is_counter_clockwise() {
        let square = Polygon::regular(p(0.0, 0.0), Pt(10.0), 4, 90.0);
        assert!(
            close(square.rings[0][0], p(-10.0, 0.0)),
            "{:?}",
            square.rings[0][0]
        );
    }

    #[test]
    fn degenerate_regular_polygon_draws_nothing() {
        assert!(names(Polygon::regular(p(0.0, 0.0), Pt(1.0), 2, 0.0)).is_empty());
    }

    #[test]
    fn star_alternates_radii() {
        let star = Polygon::star(p(0.0, 0.0), Pt(10.0), Pt(4.0), 5, 0.0);
        let ring = &star.rings[0];
        assert_eq!(ring.len(), 10);
        assert!(close(ring[0], p(0.0, 10.0)));
        let inner = (ring[1].x.0.powi(2) + ring[1].y.0.powi(2)).sqrt();
        assert!((inner - 4.0).abs() < 1e-3);
    }

    #[test]
    fn polygon_with_hole_has_two_subpaths() {
        let polygon = Polygon::new([p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)])
            .with_ring([p(3.0, 3.0), p(7.0, 3.0), p(7.0, 7.0), p(3.0, 7.0)])
            .with_ring([])
            .with_winding_order(WindingOrder::EvenOdd);
        assert_eq!(
            names(polygon),
            ["m", "l", "l", "l", "h", "m", "l", "l", "l", "h", "f*"]
        );
    }
}
