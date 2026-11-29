use crate::{
    TuxPdfError,
    document::{ResourceNotRegistered, XObjectId, XObjectRef},
    layouts::LayoutItemType,
    units::{Pt, Px},
};

use super::{
    HasPosition, LayerType, PdfObject, PdfObjectType, PdfPosition, primitives::ctm::CurTransMat,
    size::Size,
};

/// Where and how large an image is drawn.
///
/// The image's pixel size is first converted to points using [`dpi`](Self::dpi), then
/// multiplied by the scale factors.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ImageTransform<U = Pt> {
    /// Position of the image's bottom-left corner.
    pub position: PdfPosition<U>,
    /// Rotate (counter-clockwise) around a point, in degree angles.
    ///
    /// The center is in the image's own pixels, measured from its bottom-left corner.
    pub rotate: Option<ImageRotation>,
    /// Horizontal scale factor. `None` means `1.0`.
    pub scale_x: Option<f32>,
    /// Vertical scale factor. `None` means `1.0`.
    pub scale_y: Option<f32>,
    /// DPI of the image, default is 300.0
    pub dpi: f32,
}

impl<U> ImageTransform<U> {
    /// Returns the DPI used to convert pixels to points.
    pub fn dpi(&self) -> f32 {
        self.dpi
    }
    /// Returns `(scale_x, scale_y)`, using `1.0` for any scale that is not set.
    pub fn scales_or_default(&self) -> (f32, f32) {
        let scale_x = self.scale_x.unwrap_or(1.0);
        let scale_y = self.scale_y.unwrap_or(1.0);
        (scale_x, scale_y)
    }
    /// Returns `true` if either scale factor is set.
    pub fn has_scale(&self) -> bool {
        self.scale_x.is_some() || self.scale_y.is_some()
    }
}
impl<U> Default for ImageTransform<U>
where
    U: Default,
{
    fn default() -> Self {
        Self {
            position: PdfPosition::default(),
            rotate: None,
            scale_x: None,
            scale_y: None,
            dpi: 300.0,
        }
    }
}
/// A rotation around a point of an image.
#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub struct ImageRotation<U = Px> {
    /// Counter-clockwise rotation in degrees.
    pub angle_ccw_degrees: f32,
    /// X coordinate of the rotation center.
    pub rotation_center_x: U,
    /// Y coordinate of the rotation center.
    pub rotation_center_y: U,
}

/// This is a struct used to show an image on the page/layer of the PDF
///
/// The image itself must first be registered with
/// [`PdfDocument::add_xobject`](crate::document::PdfDocument::add_xobject).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfImage {
    /// The registered image `XObject` to draw.
    pub image: XObjectId,
    /// Position, scale, and DPI of the image.
    pub transform: ImageTransform<Pt>,
}
impl LayoutItemType for PdfImage {
    fn calculate_size(
        &mut self,
        document: &crate::document::PdfDocument,
    ) -> Result<Size, TuxPdfError> {
        let Some(x_object_ref) = document.resources.xobjects.get_xobject(&self.image) else {
            return Err(ResourceNotRegistered::from(self.image.clone()).into());
        };
        let XObjectRef::Image(image) = x_object_ref else {
            return Err(TuxPdfError::InvalidReference("Image"));
        };

        let scaled_size = self.scaled_size(image.image.size);
        Ok(scaled_size)
    }

    fn render<L: LayerType>(
        self,
        _: &crate::document::PdfDocument,
        page: &mut L,
    ) -> Result<(), TuxPdfError>
    where
        Self: Sized,
    {
        page.add_to_layer(self)
    }
}
impl HasPosition for PdfImage {
    fn position(&self) -> PdfPosition {
        self.transform.position
    }

    fn set_position(&mut self, position: PdfPosition) {
        self.transform.position = position;
    }
}
impl From<PdfImage> for PdfObject {
    fn from(image_op: PdfImage) -> Self {
        Self::Image(image_op)
    }
}
impl From<XObjectId> for PdfImage {
    fn from(image_ref: XObjectId) -> Self {
        Self {
            image: image_ref,
            transform: ImageTransform::default(),
        }
    }
}
impl PdfObjectType for PdfImage {
    fn write(
        self,
        resources: &crate::document::PdfResources,
        writer: &mut crate::graphics::OperationWriter,
    ) -> Result<(), TuxPdfError> {
        writer.save_graphics_state();
        let Some(x_object_ref) = resources.xobjects.get_xobject(&self.image) else {
            return Err(ResourceNotRegistered::from(self.image).into());
        };
        let XObjectRef::Image(image) = x_object_ref else {
            return Err(TuxPdfError::InvalidReference("Image"));
        };

        self.transforms(image.image.size).write(resources, writer)?;

        writer.add_operation(
            crate::graphics::OperationKeys::PaintXObject,
            vec![self.image.into()],
        );
        writer.restore_graphics_state();
        Ok(())
    }
}

impl PdfImage {
    /// Draws the registered image at the origin, at 300 DPI and no scaling.
    pub fn new(image_ref: XObjectId) -> Self {
        Self {
            image: image_ref,
            transform: ImageTransform::default(),
        }
    }
    /// Returns the DPI used to convert pixels to points.
    pub fn dpi(&self) -> f32 {
        self.transform.dpi
    }
    /// Sets the position of the image's bottom-left corner.
    pub fn with_position(mut self, position: PdfPosition<Pt>) -> Self {
        self.transform.position = position;
        self
    }
    /// Sets the horizontal and vertical scale factors.
    pub fn with_scale(mut self, scale_x: f32, scale_y: f32) -> Self {
        self.transform.scale_x = Some(scale_x);
        self.transform.scale_y = Some(scale_y);
        self
    }
    /// Replaces the whole transform.
    pub fn with_transform(mut self, transform: ImageTransform<Pt>) -> Self {
        self.transform = transform;
        self
    }
    /// Set the DPI of the image
    pub fn set_dpi(&mut self, dpi: f32) {
        self.transform.dpi = dpi;
    }
    /// Builder form of [`set_dpi`](Self::set_dpi).
    pub fn with_dpi(mut self, dpi: f32) -> Self {
        self.set_dpi(dpi);
        self
    }
    /// Sets the position of the image's bottom-left corner.
    pub fn set_position(&mut self, position: PdfPosition<Pt>) {
        self.transform.position = position;
    }

    /// Returns the scaled size of the image
    ///
    /// After the DPI is applied, the image is scaled by the `scale_x` and `scale_y` values.
    pub fn scaled_size(&self, size: Size<Px>) -> Size<Pt> {
        let size: Size = size.into_pt_with_dpi(self.dpi());

        match (self.transform.scale_x, self.transform.scale_y) {
            (Some(scale_x), Some(scale_y)) => size.scale(scale_x, scale_y),
            (Some(scale_x), None) => size.scale_width(scale_x),
            (None, Some(scale_y)) => size.scale_height(scale_y),
            (None, None) => size,
        }
    }
    /// Get the transforms for the image
    pub fn transforms(&self, size: Size<Px>) -> Vec<CurTransMat> {
        let scaled_size = self.scaled_size(size);
        let mut transforms = vec![CurTransMat::Scale(scaled_size.width, scaled_size.height)];
        if let Some(rotation) = self.transform.rotate {
            let (scale_x, scale_y) = self.transform.scales_or_default();
            let dpi = self.dpi();
            let center = PdfPosition {
                x: rotation.rotation_center_x.into_pt_with_dpi(dpi) * scale_x,
                y: rotation.rotation_center_y.into_pt_with_dpi(dpi) * scale_y,
            };
            transforms.extend([
                CurTransMat::Position(PdfPosition {
                    x: -center.x,
                    y: -center.y,
                }),
                CurTransMat::Rotate(rotation.angle_ccw_degrees),
                CurTransMat::Position(center),
            ]);
        }
        transforms.push(CurTransMat::Position(self.transform.position));
        transforms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::XObjectId;

    const ONE_INCH: Size<Px> = Size {
        width: Px(300),
        height: Px(300),
    };

    fn combined(image: &PdfImage) -> [f32; 6] {
        let matrix: CurTransMat = image.transforms(ONE_INCH).into_iter().product();
        matrix.into()
    }

    fn assert_matrix_eq(actual: [f32; 6], expected: [f32; 6]) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-3, "{actual:?} != {expected:?}");
        }
    }

    #[test]
    fn scale_then_position() {
        let image = PdfImage::new(XObjectId("img".into()))
            .with_position(PdfPosition::new(Pt(10.0), Pt(20.0)))
            .with_scale(2.0, 0.5);
        assert_matrix_eq(combined(&image), [144.0, 0.0, 0.0, 36.0, 10.0, 20.0]);
    }

    #[test]
    fn rotate_around_center() {
        let image = PdfImage::new(XObjectId("img".into())).with_transform(ImageTransform {
            position: PdfPosition::new(Pt(10.0), Pt(20.0)),
            rotate: Some(ImageRotation {
                angle_ccw_degrees: 90.0,
                rotation_center_x: Px(150),
                rotation_center_y: Px(150),
            }),
            ..Default::default()
        });
        // The 72pt square turns in place, so its origin lands on the bottom-right corner.
        assert_matrix_eq(combined(&image), [0.0, 72.0, -72.0, 0.0, 82.0, 20.0]);
    }
}
