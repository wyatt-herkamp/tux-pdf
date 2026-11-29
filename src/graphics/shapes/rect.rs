use std::ops::{Add, Div, Sub};

use tux_pdf_low::types::Object;

use crate::{
    graphics::{
        OperationWriter, PdfPosition,
        primitives::{PathConstructionOperators, PathSegment, SubPath},
        size::Size,
    },
    units::Pt,
};

use super::{KAPPA, Shape, ShapePaint, impl_shape};

/// A rectangular area: a lower-left corner and a size.
///
/// This is geometry only, used for page boxes, form widget areas, and `XObject` bounding
/// boxes. To draw one, convert it into a [`Rectangle`].
#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Rect<U = Pt> {
    /// Lower-left corner of the rectangle.
    pub position: PdfPosition<U>,
    /// Width and height of the rectangle.
    pub size: Size<U>,
}
impl Rect {
    /// Creates a rectangle anchored at `position` as its lower-left corner.
    pub fn new_from_bottom_left(position: impl Into<PdfPosition>, size: impl Into<Size>) -> Self {
        Self {
            position: position.into(),
            size: size.into(),
        }
    }
    /// Returns `[llx, lly, urx, ury]`, each rounded to the nearest integer.
    pub fn to_array(&self) -> Vec<Object> {
        let PdfPosition { x, y } = self.position;
        let Size { width, height } = self.size;
        vec![
            (x.0.round() as i64).into(),
            (y.0.round() as i64).into(),
            ((x + width).0.round() as i64).into(),
            ((y + height).0.round() as i64).into(),
        ]
    }
}
impl<U> Rect<U> {
    /// Creates a rectangle of `size` whose center is `center`.
    pub fn centered(center: PdfPosition<U>, size: Size<U>) -> Self
    where
        U: Copy + Sub<Output = U> + Div<f32, Output = U>,
    {
        Self {
            position: PdfPosition {
                x: center.x - size.width / 2.0,
                y: center.y - size.height / 2.0,
            },
            size,
        }
    }
    /// Creates a rectangle of the given size anchored at the origin.
    pub fn from_wh(width: U, height: U) -> Self
    where
        U: Default,
    {
        Self {
            position: PdfPosition::default(),
            size: Size { width, height },
        }
    }
    /// Returns [`position`](Self::position).
    pub fn lower_left(&self) -> PdfPosition<U>
    where
        U: Copy,
    {
        self.position
    }
    /// Returns `position + size`.
    pub fn upper_right(&self) -> PdfPosition<U>
    where
        U: Copy + Add<Output = U>,
    {
        let PdfPosition { x, y } = self.position;
        let Size { width, height } = self.size;
        PdfPosition {
            x: x + width,
            y: y + height,
        }
    }
    /// Returns the center point.
    pub fn center(&self) -> PdfPosition<U>
    where
        U: Copy + Add<Output = U> + Div<f32, Output = U>,
    {
        let PdfPosition { x, y } = self.position;
        let Size { width, height } = self.size;
        PdfPosition {
            x: x + width / 2.0,
            y: y + height / 2.0,
        }
    }
}

impl<U> From<Rect<U>> for Object
where
    U: Into<Object> + Add<Output = U> + Copy,
{
    fn from(rect: Rect<U>) -> Self {
        Object::Array(rect.into())
    }
}

impl<U, T> From<Rect<U>> for Vec<T>
where
    U: Into<T> + Add<Output = U> + Copy,
{
    fn from(value: Rect<U>) -> Self {
        let PdfPosition { x, y } = value.position;
        let Size { width, height } = value.size;
        vec![x.into(), y.into(), (x + width).into(), (y + height).into()]
    }
}

/// A rectangle, optionally with rounded corners.
///
/// Sharp rectangles are written with the `re` operator.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Rectangle {
    /// The area the rectangle covers.
    pub rect: Rect,
    /// Radius of each corner. Clamped to half the shorter side when drawn.
    pub corner_radius: Pt,
    /// How the rectangle is painted.
    pub paint: ShapePaint,
}
impl_shape!(Rectangle);

impl From<Rect> for Rectangle {
    fn from(rect: Rect) -> Self {
        Self {
            rect,
            ..Default::default()
        }
    }
}
impl From<(PdfPosition, Size)> for Rectangle {
    fn from((position, size): (PdfPosition, Size)) -> Self {
        Rect { position, size }.into()
    }
}

impl Rectangle {
    /// Creates a rectangle whose lower-left corner is at `(x, y)`.
    pub fn new(x: Pt, y: Pt, width: Pt, height: Pt) -> Self {
        Rect {
            position: PdfPosition { x, y },
            size: Size { width, height },
        }
        .into()
    }
    /// Creates a rectangle of `width` by `height` centered on `center`.
    pub fn centered(center: PdfPosition, width: Pt, height: Pt) -> Self {
        Rect::centered(center, Size { width, height }).into()
    }
    /// Creates a square of side `size` centered on `center`.
    pub fn square(center: PdfPosition, size: Pt) -> Self {
        Self::centered(center, size, size)
    }
    /// Rounds the corners with `radius`.
    pub fn with_corner_radius(mut self, radius: Pt) -> Self {
        self.corner_radius = radius;
        self
    }
    /// The corner radius actually drawn: never negative, and at most half the shorter side.
    pub fn effective_corner_radius(&self) -> Pt {
        let Size { width, height } = self.rect.size;
        let max = Pt(width.0.abs().min(height.0.abs()) / 2.0);
        self.corner_radius.max(Pt(0.0)).min(max)
    }
}

impl Shape for Rectangle {
    fn paint(&self) -> &ShapePaint {
        &self.paint
    }
    fn paint_mut(&mut self) -> &mut ShapePaint {
        &mut self.paint
    }
    fn subpaths(&self) -> Vec<SubPath> {
        let PdfPosition { x: x0, y: y0 } = self.rect.position;
        let PdfPosition { x: x1, y: y1 } = self.rect.upper_right();
        let r = self.effective_corner_radius();
        let p = PdfPosition::new;
        if r == Pt(0.0) {
            let subpath = SubPath::closed_polyline([p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]);
            return subpath.into_iter().collect();
        }
        let k = r * (1.0 - KAPPA);
        let corner = |control1, control2, end| PathSegment::CurveTo {
            control1,
            control2,
            end,
        };
        vec![SubPath {
            start: p(x0 + r, y0),
            segments: vec![
                PathSegment::LineTo(p(x1 - r, y0)),
                corner(p(x1 - k, y0), p(x1, y0 + k), p(x1, y0 + r)),
                PathSegment::LineTo(p(x1, y1 - r)),
                corner(p(x1, y1 - k), p(x1 - k, y1), p(x1 - r, y1)),
                PathSegment::LineTo(p(x0 + r, y1)),
                corner(p(x0 + k, y1), p(x0, y1 - k), p(x0, y1 - r)),
                PathSegment::LineTo(p(x0, y0 + r)),
                corner(p(x0, y0 + k), p(x0 + k, y0), p(x0 + r, y0)),
            ],
            closed: true,
        }]
    }
    fn is_empty(&self) -> bool {
        false
    }
    fn write_path(&self, writer: &mut OperationWriter) {
        if self.effective_corner_radius() == Pt(0.0) {
            let Rect { position, size } = self.rect;
            writer.add_operation(
                PathConstructionOperators::PathRectangle,
                vec![
                    position.x.into(),
                    position.y.into(),
                    size.width.into(),
                    size.height.into(),
                ],
            );
        } else {
            for subpath in self.subpaths() {
                subpath.write(writer);
            }
        }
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
        units::UnitType,
    };

    fn rect() -> Rect {
        Rect::new_from_bottom_left((10f32.pt(), 20f32.pt()), (30f32.pt(), 40f32.pt()))
    }

    #[test]
    fn to_array_is_lower_left_upper_right() {
        let expected: Vec<Object> = vec![10i64.into(), 20i64.into(), 40i64.into(), 60i64.into()];
        assert_eq!(rect().to_array(), expected);
    }

    #[test]
    fn corners_and_center() {
        let r = rect();
        assert_eq!(r.lower_left(), PdfPosition::new(Pt(10.0), Pt(20.0)));
        assert_eq!(r.upper_right(), PdfPosition::new(Pt(40.0), Pt(60.0)));
        assert_eq!(r.center(), PdfPosition::new(Pt(25.0), Pt(40.0)));
    }

    #[test]
    fn centered_round_trips() {
        let center = PdfPosition::new(Pt(100.0), Pt(50.0));
        let r = Rect::centered(center, Size::new(Pt(20.0), Pt(10.0)));
        assert_eq!(r.position, PdfPosition::new(Pt(90.0), Pt(45.0)));
        assert_eq!(r.center(), center);
    }

    #[test]
    fn sharp_rectangle_uses_re() {
        let ops = ops(Rectangle::new(Pt(1.0), Pt(2.0), Pt(3.0), Pt(4.0)));
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].0, "re");
        assert_eq!(floats(&ops[0].1), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(ops[1].0, "f");
    }

    #[test]
    fn rounded_rectangle_uses_four_curves() {
        let rounded =
            Rectangle::new(Pt(0.0), Pt(0.0), Pt(100.0), Pt(50.0)).with_corner_radius(Pt(10.0));
        let names = names(rounded);
        assert_eq!(names.iter().filter(|n| *n == "c").count(), 4);
        assert_eq!(names.iter().filter(|n| *n == "l").count(), 4);
        assert_eq!(names.first().map(String::as_str), Some("m"));
        assert_eq!(&names[names.len() - 2..], ["h", "f"]);
    }

    #[test]
    fn rounded_rectangle_stays_inside_its_rect() {
        let rounded =
            Rectangle::new(Pt(0.0), Pt(0.0), Pt(100.0), Pt(50.0)).with_corner_radius(Pt(10.0));
        for subpath in rounded.subpaths() {
            for segment in subpath.segments {
                let end = segment.end();
                assert!((0.0..=100.0).contains(&end.x.0) && (0.0..=50.0).contains(&end.y.0));
            }
        }
    }

    #[test]
    fn corner_radius_is_clamped() {
        let r = Rectangle::new(Pt(0.0), Pt(0.0), Pt(100.0), Pt(40.0));
        assert_eq!(
            r.clone()
                .with_corner_radius(Pt(500.0))
                .effective_corner_radius(),
            Pt(20.0)
        );
        assert_eq!(
            r.clone()
                .with_corner_radius(Pt(-5.0))
                .effective_corner_radius(),
            Pt(0.0)
        );
        assert_eq!(names(r.with_corner_radius(Pt(-5.0)))[0], "re");
    }

    #[test]
    fn square_and_centered() {
        let center = PdfPosition::new(Pt(50.0), Pt(50.0));
        let square = Rectangle::square(center, Pt(10.0));
        assert_eq!(square.rect.position, PdfPosition::new(Pt(45.0), Pt(45.0)));
        assert_eq!(square.rect.size, Size::new(Pt(10.0), Pt(10.0)));
    }

    #[test]
    fn every_paint_mode() {
        let base = || Rectangle::new(Pt(0.0), Pt(0.0), Pt(1.0), Pt(1.0));
        let cases = [
            (PaintMode::Fill, WindingOrder::EvenOdd, vec!["re", "f*"]),
            (PaintMode::Stroke, WindingOrder::NonZero, vec!["re", "S"]),
            (
                PaintMode::FillStroke,
                WindingOrder::NonZero,
                vec!["re", "B"],
            ),
            (PaintMode::Clip, WindingOrder::NonZero, vec!["re", "W", "n"]),
        ];
        for (mode, winding, expected) in cases {
            let names = names(base().with_mode(mode).with_winding_order(winding));
            assert_eq!(names, expected, "{mode:?}");
        }
    }

    #[test]
    fn style_wraps_and_picks_mode() {
        let rect = Rectangle::new(Pt(0.0), Pt(0.0), Pt(1.0), Pt(1.0))
            .with_style(GraphicStyle::stroke(BLACK_RGB, Pt(2.0)));
        assert_eq!(rect.effective_paint_mode(), PaintMode::Stroke);
        assert_eq!(names(rect), ["q", "w", "RG", "re", "S", "Q"]);
    }
}
