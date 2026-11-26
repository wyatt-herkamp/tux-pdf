use std::ops::{Add, Sub};

use tux_pdf_low::types::Object;

use crate::{
    graphics::{
        OperationWriter, PdfObjectType, PdfPosition,
        primitives::{
            PaintMode, PathConstructionOperators, PathPaintOperationKeys, Polygon, StraightLine,
            WindingOrder,
        },
        size::Size,
    },
    units::{Pt, UnitType},
    utils::copy_into,
};
/// A rectangle drawn with the `re` operator and then filled, stroked, or used as a clip.
///
/// Fill and stroke colors come from the current graphics state, for example from a
/// [`GraphicsGroup`](crate::graphics::GraphicsGroup)'s styles.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PaintedRect<U = Pt> {
    /// Lower left corner of the rectangle
    pub position: PdfPosition<U>,
    /// Width and height of the rectangle.
    pub size: Size<U>,
    /// Winding rule used when filling or clipping.
    pub winding_order: WindingOrder,
    /// Whether the rectangle is filled, stroked, both, or used as a clip.
    pub paint_mode: PaintMode,
}

impl<U> From<(PdfPosition<U>, Size<U>)> for PaintedRect<U>
where
    U: Default,
{
    fn from((position, size): (PdfPosition<U>, Size<U>)) -> Self {
        Self {
            position,
            size,
            ..Default::default()
        }
    }
}

impl PaintedRect {
    /// Creates a filled rectangle whose lower-left corner is at `(x, y)`.
    pub fn new(x: Pt, y: Pt, width: Pt, height: Pt) -> Self {
        let position = PdfPosition { x, y };
        let size = Size { width, height };
        Self {
            position,
            size,
            ..Default::default()
        }
    }
    /// Sets the paint mode.
    pub fn with_mode(mut self, mode: PaintMode) -> Self {
        self.paint_mode = mode;
        self
    }
    /// Sets the winding rule.
    pub fn with_winding_order(mut self, order: WindingOrder) -> Self {
        self.winding_order = order;
        self
    }
    /// Creates a new rectangle with the center point being the center of the rectangle.
    ///
    /// Then it calculates the rest of the points based on the center point and the width and height.
    pub fn new_rectangle(width: Pt, height: Pt, center_point: PdfPosition) -> Self {
        let PdfPosition { x, y } = center_point;

        let position = PdfPosition {
            x: x - width / 2f32.pt(),
            y: y - height / 2f32.pt(),
        };
        let size = Size { width, height };
        Self {
            position,
            size,
            ..Default::default()
        }
    }
    /// Creates a filled square of side `size` centered on `center_point`.
    pub fn new_square(size: Pt, center_point: PdfPosition) -> Self {
        let PdfPosition { x, y } = center_point;
        let position = PdfPosition {
            x: x - size / 2f32.pt(),
            y: y - size / 2f32.pt(),
        };
        let size = Size {
            width: size,
            height: size,
        };
        Self {
            position,
            size,
            ..Default::default()
        }
    }
}

impl PdfObjectType for PaintedRect {
    fn write(
        self,
        _: &crate::document::PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        let Size { width, height } = self.size;
        let PdfPosition { x, y } = self.position;
        writer.add_operation(
            PathConstructionOperators::PathRectangle,
            vec![x.into(), y.into(), width.into(), height.into()],
        );
        writer.add_operation(self.paint_mode.operation_key(self.winding_order), vec![]);
        writer.add_operation(PathPaintOperationKeys::PathPaintEnd, vec![]);

        Ok(())
    }
}

/// Corner rounding for a rectangle. Not used when drawing yet.
pub struct RectangleStyle {
    /// Curves the corners of the rectangle
    pub top_left_radius: Option<f32>,
    /// Radius of the top-right corner.
    pub top_right_radius: Option<f32>,
    /// Radius of the bottom-left corner.
    pub bottom_left_radius: Option<f32>,
    /// Radius of the bottom-right corner.
    pub bottom_right_radius: Option<f32>,
}

/// A style that may set a fill and/or outline color.
pub trait RectangleStyleType {
    /// Returns `true` if a fill color is set.
    fn has_fill_color(&self) -> bool;
    /// Returns `true` if an outline color is set.
    fn has_outline_color(&self) -> bool;

    /// Picks the paint mode from the colors that are set, or `None` if neither is.
    fn paint_mode(&self) -> Option<PaintMode> {
        if self.has_fill_color() && self.has_outline_color() {
            Some(PaintMode::FillStroke)
        } else if self.has_fill_color() {
            Some(PaintMode::Fill)
        } else if self.has_outline_color() {
            Some(PaintMode::Stroke)
        } else {
            None
        }
    }
}
/// A rectangle that does not have any fill just an outline
///
/// Also used for page boundary boxes such as the media box.
#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct OutlineRect<U = Pt> {
    /// Lower-left corner of the rectangle.
    pub position: PdfPosition<U>,
    /// Width and height of the rectangle.
    pub size: Size<U>,
}
impl PdfObjectType for OutlineRect {
    fn write(
        self,
        resources: &crate::document::PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), crate::TuxPdfError> {
        let line: StraightLine = self.into();
        line.write(resources, writer)
    }
}
impl OutlineRect {
    /// Creates a rectangle anchored at `position` as its lower-left corner.
    pub fn new_from_bottom_left(position: impl Into<PdfPosition>, size: impl Into<Size>) -> Self {
        let size = size.into();

        let position = position.into();
        Self { position, size }
    }
    /// Returns a copy of the rectangle, for use as a page media box.
    pub fn media_box(&self) -> OutlineRect {
        *self
    }
    /// Creates a rectangle where the squares center is the `center_point`
    pub fn new_square(size: Pt, center_point: PdfPosition) -> Self {
        let PdfPosition { x, y } = center_point;
        let position = PdfPosition {
            x: x - size / 2f32.pt(),
            y: y - size / 2f32.pt(),
        };
        let size = Size {
            width: size,
            height: size,
        };
        Self { position, size }
    }
}
copy_into!(OutlineRect => StraightLine);
impl From<OutlineRect> for StraightLine {
    fn from(rect: OutlineRect) -> Self {
        let (start, points) = rect.gen_points_and_start();
        StraightLine {
            start,
            points,
            is_closed: true,
        }
    }
}
copy_into!(OutlineRect => Polygon);
impl From<OutlineRect> for Polygon {
    fn from(rect: OutlineRect) -> Self {
        let points = gen_points_from_position_and_size(rect.position, rect.size)
            .into_iter()
            .map(|point| (point, false))
            .collect();
        Polygon {
            rings: vec![points],
            mode: PaintMode::Fill,
            winding_order: WindingOrder::NonZero,
        }
    }
}

impl<U> OutlineRect<U> {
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
        U: Copy + std::ops::Add<Output = U>,
    {
        let PdfPosition { x, y } = self.position;
        let Size { width, height } = self.size;
        PdfPosition {
            x: x + width,
            y: y + height,
        }
    }
    /// Creates a rectangle of the given size anchored at the origin.
    pub fn from_wh(width: U, height: U) -> Self
    where
        U: Default,
    {
        let size = Size { width, height };
        Self {
            position: PdfPosition::default(),
            size,
        }
    }

    fn gen_points_and_start(&self) -> (PdfPosition<U>, Vec<PdfPosition<U>>)
    where
        U: Copy + Sub<Output = U> + Add<Output = U> + Default,
    {
        gen_start_and_points_from_position_and_size(self.position, self.size)
    }
}

impl OutlineRect {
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

impl<U> From<OutlineRect<U>> for Object
where
    U: Into<Object> + Add<Output = U> + Copy,
{
    fn from(rect: OutlineRect<U>) -> Self {
        Object::Array(rect.into())
    }
}

impl<U, T> From<OutlineRect<U>> for Vec<T>
where
    U: Into<T> + Add<Output = U> + Copy,
{
    fn from(value: OutlineRect<U>) -> Self {
        let PdfPosition { x, y } = value.position;
        let Size { width, height } = value.size;
        vec![x.into(), y.into(), (x + width).into(), (y + height).into()]
    }
}

fn gen_start_and_points_from_position_and_size<U>(
    position: PdfPosition<U>,
    size: Size<U>,
) -> (PdfPosition<U>, Vec<PdfPosition<U>>)
where
    U: Copy + Sub<Output = U> + Add<Output = U> + Default,
{
    let PdfPosition { x, y } = position;
    let Size { width, height } = size;
    let top = y + height;
    let bottom = y;
    let left = x;
    let right = x + width;

    let tl = PdfPosition { x: left, y: top };
    let tr = PdfPosition { x: right, y: top };
    let br = PdfPosition {
        x: right,
        y: bottom,
    };
    let bl = PdfPosition { x: left, y: bottom };
    (tl, vec![tr, br, bl])
}
fn gen_points_from_position_and_size<U>(
    position: PdfPosition<U>,
    size: Size<U>,
) -> Vec<PdfPosition<U>>
where
    U: Copy + Sub<Output = U> + Add<Output = U> + Default,
{
    let PdfPosition { x, y } = position;
    let Size { width, height } = size;
    let top = y + height;
    let bottom = y;
    let left = x;
    let right = x + width;

    let tl = PdfPosition { x: left, y: top };
    let tr = PdfPosition { x: right, y: top };
    let br = PdfPosition {
        x: right,
        y: bottom,
    };
    let bl = PdfPosition { x: left, y: bottom };
    vec![tl, tr, br, bl]
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::UnitType;

    fn rect() -> OutlineRect {
        OutlineRect::new_from_bottom_left((10f32.pt(), 20f32.pt()), (30f32.pt(), 40f32.pt()))
    }

    #[test]
    fn outline_extends_up_from_position() {
        let (start, points) = rect().gen_points_and_start();
        let ys: Vec<f32> = std::iter::once(start)
            .chain(points)
            .map(|p| p.y.0)
            .collect();
        assert_eq!(ys.iter().cloned().fold(f32::MAX, f32::min), 20.0);
        assert_eq!(ys.iter().cloned().fold(f32::MIN, f32::max), 60.0);
    }

    #[test]
    fn to_array_is_lower_left_upper_right() {
        let arr = rect().to_array();
        let expected: Vec<Object> = vec![10i64.into(), 20i64.into(), 40i64.into(), 60i64.into()];
        assert_eq!(arr, expected);
    }
}
