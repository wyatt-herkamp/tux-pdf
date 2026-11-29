//! Closed shapes that can be filled, stroked, or used as a clip.
//!
//! Every shape stores its geometry plus a [`ShapePaint`], and shares the same builder methods:
//! `with_style`, `with_mode`, and `with_winding_order`. Any shape can be turned into a
//! general [`Path`] with [`Shape::to_path`].
//!
//! [`Rect`] is plain geometry (page boxes, form widget areas) and is drawn by converting it
//! into a [`Rectangle`].
mod ellipse;
mod path;
mod polygon;
mod rect;
pub use ellipse::*;
pub use path::*;
pub use polygon::*;
pub use rect::*;

use crate::{
    TuxPdfError,
    document::PdfResources,
    graphics::{
        GraphicStyle, OperationWriter,
        primitives::{PaintMode, PathPaintOperationKeys, SubPath, WindingOrder},
        styles::write_with_style,
    },
};

/// How a shape is painted: its style, paint mode, and winding rule.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapePaint {
    /// Style applied to this shape only.
    ///
    /// When `None`, colors come from the current graphics state, for example a
    /// [`GraphicsGroup`](crate::graphics::GraphicsGroup)'s style.
    pub style: Option<GraphicStyle>,
    /// Whether the shape is filled, stroked, both, or used as a clip.
    ///
    /// When `None`, the mode follows the colors set on [`style`](Self::style), falling back
    /// to [`PaintMode::Fill`].
    pub mode: Option<PaintMode>,
    /// Winding rule used when filling or clipping.
    pub winding_order: WindingOrder,
}
impl ShapePaint {
    /// The paint mode used when drawing.
    pub fn effective_mode(&self) -> PaintMode {
        self.mode
            .or_else(|| self.style.as_ref().and_then(GraphicStyle::paint_mode))
            .unwrap_or_default()
    }
}

/// A closed shape built from one or more [`SubPath`]s.
pub trait Shape {
    /// How the shape is painted.
    fn paint(&self) -> &ShapePaint;
    /// Mutable access to how the shape is painted.
    fn paint_mut(&mut self) -> &mut ShapePaint;
    /// The shape's outline as subpaths.
    fn subpaths(&self) -> Vec<SubPath>;

    /// Whether the shape has no outline, in which case nothing is drawn.
    fn is_empty(&self) -> bool {
        self.subpaths().is_empty()
    }
    /// Writes the path construction operators for the shape.
    fn write_path(&self, writer: &mut OperationWriter) {
        for subpath in self.subpaths() {
            subpath.write(writer);
        }
    }
    /// Converts the shape into a general [`Path`] with the same paint.
    fn to_path(&self) -> Path {
        Path {
            subpaths: self.subpaths(),
            paint: self.paint().clone(),
        }
    }
}

/// Writes a shape's path followed by its paint operator, wrapped in its style.
pub(crate) fn write_shape(
    shape: &impl Shape,
    resources: &PdfResources,
    writer: &mut OperationWriter,
) -> Result<(), TuxPdfError> {
    if shape.is_empty() {
        return Ok(());
    }
    let paint = shape.paint();
    let mode = paint.effective_mode();
    let winding_order = paint.winding_order;
    let draw = |writer: &mut OperationWriter| {
        shape.write_path(writer);
        writer.push_empty_op(mode.operation_key(winding_order));
        if mode == PaintMode::Clip {
            writer.push_empty_op(PathPaintOperationKeys::PathPaintEnd);
        }
        Ok(())
    };
    if mode == PaintMode::Clip {
        // Wrapping a clip in `q`/`Q` would discard it immediately.
        return draw(writer);
    }
    write_with_style(paint.style.as_ref(), resources, writer, draw)
}

/// Implements [`Shape`]'s accessors, the shared builder methods, and
/// [`PdfObjectType`](crate::graphics::PdfObjectType) for a shape with a `paint` field.
macro_rules! impl_shape {
    ($type:ty) => {
        impl $type {
            /// Sets the style for this shape.
            pub fn with_style(mut self, style: $crate::graphics::GraphicStyle) -> Self {
                self.paint.style = Some(style);
                self
            }
            /// Sets the paint mode.
            pub fn with_mode(mut self, mode: $crate::graphics::primitives::PaintMode) -> Self {
                self.paint.mode = Some(mode);
                self
            }
            /// Sets the winding rule.
            pub fn with_winding_order(
                mut self,
                order: $crate::graphics::primitives::WindingOrder,
            ) -> Self {
                self.paint.winding_order = order;
                self
            }
            /// The paint mode used when drawing.
            pub fn effective_paint_mode(&self) -> $crate::graphics::primitives::PaintMode {
                self.paint.effective_mode()
            }
        }
        impl $crate::graphics::PdfObjectType for $type {
            fn write(
                self,
                resources: &$crate::document::PdfResources,
                writer: &mut $crate::graphics::OperationWriter,
            ) -> Result<(), $crate::TuxPdfError> {
                $crate::graphics::shapes::write_shape(&self, resources, writer)
            }
        }
    };
}
pub(crate) use impl_shape;

/// Approximates a quarter circle with a cubic Bézier: control points sit this fraction of the
/// radius along the tangents.
pub(crate) const KAPPA: f32 = 0.552_284_8;

#[cfg(test)]
pub(crate) mod test_helpers {
    use tux_pdf_low::types::Object;

    use crate::{
        document::PdfResources,
        graphics::{OperationWriter, PdfObjectType},
    };

    pub fn ops(object: impl PdfObjectType) -> Vec<(String, Vec<Object>)> {
        let mut writer = OperationWriter::default();
        object.write(&PdfResources::default(), &mut writer).unwrap();
        writer
            .operations()
            .into_iter()
            .map(|op| (op.operation, op.arguments))
            .collect()
    }
    pub fn names(object: impl PdfObjectType) -> Vec<String> {
        ops(object).into_iter().map(|(name, _)| name).collect()
    }
    pub fn floats(args: &[Object]) -> Vec<f32> {
        args.iter()
            .map(|arg| match arg {
                Object::Real(value) => *value,
                Object::Integer(value) => *value as f32,
                other => panic!("not a number: {other:?}"),
            })
            .collect()
    }
}
