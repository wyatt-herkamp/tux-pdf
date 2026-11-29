use tux_pdf_low::types::Object;

use crate::{
    TuxPdfError,
    document::{
        ExtGraphicsStateId, IdType, PdfResources, PdfXObjectImage, ResourceNotRegistered,
        XObjectId, XObjectRef,
    },
    layouts::LayoutItemType,
    units::{Pt, Px},
};

use super::{
    HasPosition, LayerType, OperationKeys, OperationWriter, PdfObject, PdfObjectType, PdfPosition,
    primitives::{PathConstructionOperators, PathPaintOperationKeys, ctm::CurTransMat},
    size::Size,
};

/// The DPI used when neither the transform nor the image file gives one.
pub const DEFAULT_IMAGE_DPI: f32 = 300.0;

/// Where and how large an image is drawn.
///
/// Without a [`size`](Self::size), the image's pixel size is converted to points using the DPI
/// and then multiplied by the scale factors. With a size, the image is fitted to it and the
/// DPI only matters for the aspect ratio of non-uniform scales.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ImageTransform<U = Pt> {
    /// Position of the bottom-left corner of the space the image takes up.
    pub position: PdfPosition<U>,
    /// Rotate (counter-clockwise) around a point, in degree angles.
    ///
    /// The center is in the image's own pixels, measured from its bottom-left corner.
    pub rotate: Option<ImageRotation>,
    /// Horizontal scale factor. `None` means `1.0`.
    pub scale_x: Option<f32>,
    /// Vertical scale factor. `None` means `1.0`.
    pub scale_y: Option<f32>,
    /// DPI of the image. `None` uses the DPI stored in the image file, or
    /// [`DEFAULT_IMAGE_DPI`] if it has none.
    pub dpi: Option<f32>,
    /// Draw the image at this size instead of its natural size.
    pub size: Option<ImageSize<U>>,
    /// Mirror the image left to right.
    pub flip_horizontal: bool,
    /// Mirror the image top to bottom.
    pub flip_vertical: bool,
}

impl<U> ImageTransform<U> {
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
            dpi: None,
            size: None,
            flip_horizontal: false,
            flip_vertical: false,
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

/// A target size for an image.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum ImageSize<U = Pt> {
    /// Set the width. The height follows the image's aspect ratio.
    Width(U),
    /// Set the height. The width follows the image's aspect ratio.
    Height(U),
    /// Place the image in a box. The image takes up the whole box, and `fit` decides how the
    /// image is drawn inside it.
    Box {
        /// Size of the box.
        size: Size<U>,
        /// How the image fills the box.
        fit: ImageFit,
    },
}

/// How an image is drawn inside an [`ImageSize::Box`]. The image is centered in the box.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum ImageFit {
    /// Stretch to exactly the box, ignoring the aspect ratio.
    Fill,
    /// Scale to fit inside the box, keeping the aspect ratio. Leaves empty space on two sides
    /// if the aspect ratios differ.
    #[default]
    Contain,
    /// Scale to cover the whole box, keeping the aspect ratio. The overflow is clipped.
    Cover,
    /// Keep the natural size. Overflow is clipped.
    None,
}

/// A region of the image to draw, in the image's pixels measured from its top-left corner.
///
/// Coordinates refer to the image as displayed, after its EXIF orientation is applied.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub struct ImageCrop {
    /// Left edge.
    pub x: Px,
    /// Top edge.
    pub y: Px,
    /// Width of the region.
    pub width: Px,
    /// Height of the region.
    pub height: Px,
}
impl ImageCrop {
    /// Creates a crop region from its top-left corner and size.
    pub fn new(x: Px, y: Px, width: Px, height: Px) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// This is a struct used to show an image on the page/layer of the PDF
///
/// The image itself must first be registered with
/// [`PdfDocument::add_xobject`](crate::document::PdfDocument::add_xobject).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfImage {
    /// The registered image `XObject` to draw.
    pub image: XObjectId,
    /// Position, size, scale, and DPI of the image.
    pub transform: ImageTransform<Pt>,
    /// Only draw this region of the image.
    pub crop: Option<ImageCrop>,
    /// Graphics state applied while drawing, for example an opacity registered with
    /// [`PdfDocument::add_graphics_state`](crate::document::PdfDocument::add_graphics_state).
    pub graphics_state: Option<ExtGraphicsStateId>,
}

/// The computed drawing of a [`PdfImage`].
///
/// The image is drawn by applying [`outer`](Self::outer), then clipping to
/// [`clip`](Self::clip), then applying [`inner`](Self::inner) to the image's unit square.
#[derive(Debug, Clone, PartialEq)]
pub struct ImagePlacement {
    /// Size of the space the image takes up.
    pub size: Size<Pt>,
    /// Moves the image's space into place and rotates it.
    pub outer: Vec<CurTransMat>,
    /// Clip rectangle within the image's space, as lower-left corner and size.
    pub clip: Option<(PdfPosition<Pt>, Size<Pt>)>,
    /// Maps the image's unit square into its space.
    pub inner: Vec<CurTransMat>,
}
impl ImagePlacement {
    /// Returns every transform in application order: inner, then outer.
    pub fn combined(&self) -> Vec<CurTransMat> {
        self.inner.iter().chain(&self.outer).copied().collect()
    }
}

impl LayoutItemType for PdfImage {
    fn calculate_size(
        &mut self,
        document: &crate::document::PdfDocument,
    ) -> Result<Size, TuxPdfError> {
        let image = lookup_image(&document.resources, &self.image)?;
        Ok(self.placement(image).size)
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
        Self::new(image_ref)
    }
}

fn lookup_image<'resources>(
    resources: &'resources PdfResources,
    id: &XObjectId,
) -> Result<&'resources PdfXObjectImage, TuxPdfError> {
    match resources.xobjects.get_xobject(id) {
        Some(XObjectRef::Image(image)) => Ok(image),
        Some(_) => Err(TuxPdfError::InvalidReference("Image")),
        None => Err(ResourceNotRegistered::from(id.clone()).into()),
    }
}

impl PdfObjectType for PdfImage {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        let image = lookup_image(resources, &self.image)?;
        let placement = self.placement(image);

        writer.save_graphics_state();
        if let Some(state) = &self.graphics_state {
            if resources.graphics_states.get(state).is_none() {
                return Err(ResourceNotRegistered::ExtGraphicsStateId(state.clone()).into());
            }
            writer.add_operation(
                OperationKeys::SetGraphicsState,
                vec![Object::name(state.as_str())],
            );
        }
        match placement.clip {
            Some((origin, size)) => {
                placement.outer.write(resources, writer)?;
                writer.add_operation(
                    PathConstructionOperators::PathRectangle,
                    vec![
                        Object::Real(origin.x.0),
                        Object::Real(origin.y.0),
                        Object::Real(size.width.0),
                        Object::Real(size.height.0),
                    ],
                );
                writer.add_operation(PathPaintOperationKeys::ClipNonZero, vec![]);
                writer.add_operation(PathPaintOperationKeys::PathPaintEnd, vec![]);
                placement.inner.write(resources, writer)?;
            }
            None => placement.combined().write(resources, writer)?,
        }
        writer.add_operation(OperationKeys::PaintXObject, vec![self.image.into()]);
        writer.restore_graphics_state();
        Ok(())
    }
}

impl PdfImage {
    /// Draws the registered image at the origin, at its natural size.
    pub fn new(image_ref: XObjectId) -> Self {
        Self {
            image: image_ref,
            transform: ImageTransform::default(),
            crop: None,
            graphics_state: None,
        }
    }
    /// Sets the position of the bottom-left corner of the space the image takes up.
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
    /// Set the DPI of the image, overriding any DPI stored in the image file.
    pub fn set_dpi(&mut self, dpi: f32) {
        self.transform.dpi = Some(dpi);
    }
    /// Builder form of [`set_dpi`](Self::set_dpi).
    pub fn with_dpi(mut self, dpi: f32) -> Self {
        self.set_dpi(dpi);
        self
    }
    /// Sets the position of the bottom-left corner of the space the image takes up.
    pub fn set_position(&mut self, position: PdfPosition<Pt>) {
        self.transform.position = position;
    }
    /// Draws the image with this width, keeping its aspect ratio.
    pub fn with_width(mut self, width: Pt) -> Self {
        self.transform.size = Some(ImageSize::Width(width));
        self
    }
    /// Draws the image with this height, keeping its aspect ratio.
    pub fn with_height(mut self, height: Pt) -> Self {
        self.transform.size = Some(ImageSize::Height(height));
        self
    }
    /// Draws the image inside a box of this size, fitted as `fit` says.
    pub fn with_size(mut self, size: Size<Pt>, fit: ImageFit) -> Self {
        self.transform.size = Some(ImageSize::Box { size, fit });
        self
    }
    /// Mirrors the image left to right.
    pub fn with_flip_horizontal(mut self) -> Self {
        self.transform.flip_horizontal = !self.transform.flip_horizontal;
        self
    }
    /// Mirrors the image top to bottom.
    pub fn with_flip_vertical(mut self) -> Self {
        self.transform.flip_vertical = !self.transform.flip_vertical;
        self
    }
    /// Only draws this region of the image. Sizing then applies to the region.
    pub fn with_crop(mut self, crop: ImageCrop) -> Self {
        self.crop = Some(crop);
        self
    }
    /// Applies a registered graphics state, such as an opacity, while drawing.
    pub fn with_graphics_state(mut self, state: ExtGraphicsStateId) -> Self {
        self.graphics_state = Some(state);
        self
    }

    /// Returns the DPI the image is drawn at.
    pub fn dpi(&self, image: &PdfXObjectImage) -> f32 {
        self.transform
            .dpi
            .or(image.dpi)
            .filter(|dpi| *dpi > 0.0)
            .unwrap_or(DEFAULT_IMAGE_DPI)
    }

    /// Returns the size of the space the image takes up.
    pub fn scaled_size(&self, image: &PdfXObjectImage) -> Size<Pt> {
        self.placement(image).size
    }

    /// Computes where and how the image is drawn.
    pub fn placement(&self, image: &PdfXObjectImage) -> ImagePlacement {
        let display = image.display_size();
        let image_w = display.width.0.max(1) as f32;
        let image_h = display.height.0.max(1) as f32;
        let (crop_x, crop_y, crop_w, crop_h) = self
            .crop
            .map(|crop| clamp_crop(crop, image_w, image_h))
            .unwrap_or((0.0, 0.0, image_w, image_h));

        let pt_per_px = 72.0 / self.dpi(image);
        let (scale_x, scale_y) = self.transform.scales_or_default();
        let natural = (crop_w * pt_per_px * scale_x, crop_h * pt_per_px * scale_y);

        let (space, drawn) = match self.transform.size {
            None => (natural, natural),
            Some(ImageSize::Width(width)) => {
                let drawn = (width.0, width.0 * natural.1 / natural.0);
                (drawn, drawn)
            }
            Some(ImageSize::Height(height)) => {
                let drawn = (height.0 * natural.0 / natural.1, height.0);
                (drawn, drawn)
            }
            Some(ImageSize::Box { size, fit }) => {
                let space = (size.width.0, size.height.0);
                let fit_ratio = |pick: fn(f32, f32) -> f32| {
                    let ratio = pick(space.0 / natural.0, space.1 / natural.1);
                    (natural.0 * ratio, natural.1 * ratio)
                };
                let drawn = match fit {
                    ImageFit::Fill => space,
                    ImageFit::Contain => fit_ratio(f32::min),
                    ImageFit::Cover => fit_ratio(f32::max),
                    ImageFit::None => natural,
                };
                (space, drawn)
            }
        };

        let offset = ((space.0 - drawn.0) / 2.0, (space.1 - drawn.1) / 2.0);
        let pt_per_px_x = drawn.0 / crop_w;
        let pt_per_px_y = drawn.1 / crop_h;
        let full = (image_w * pt_per_px_x, image_h * pt_per_px_y);
        let image_origin = (
            offset.0 - crop_x * pt_per_px_x,
            offset.1 - (image_h - crop_y - crop_h) * pt_per_px_y,
        );

        let overflows = drawn.0 > space.0 + 0.001 || drawn.1 > space.1 + 0.001;
        let clip = (self.crop.is_some() || overflows).then(|| {
            let x0 = offset.0.max(0.0);
            let y0 = offset.1.max(0.0);
            let x1 = (offset.0 + drawn.0).min(space.0);
            let y1 = (offset.1 + drawn.1).min(space.1);
            (
                PdfPosition::new(Pt(x0), Pt(y0)),
                Size {
                    width: Pt(x1 - x0),
                    height: Pt(y1 - y0),
                },
            )
        });

        let mut inner = vec![
            image.orientation.unit_square_transform(),
            CurTransMat::Scale(Pt(full.0), Pt(full.1)),
            CurTransMat::Position(PdfPosition::new(Pt(image_origin.0), Pt(image_origin.1))),
        ];
        // Mirror around the image's space rather than the full image, so a cropped region
        // stays in place.
        if self.transform.flip_horizontal {
            inner.push(CurTransMat::Raw([-1.0, 0.0, 0.0, 1.0, space.0, 0.0]));
        }
        if self.transform.flip_vertical {
            inner.push(CurTransMat::Raw([1.0, 0.0, 0.0, -1.0, 0.0, space.1]));
        }

        let mut outer = Vec::with_capacity(4);
        if let Some(rotation) = self.transform.rotate {
            let center = PdfPosition::new(
                Pt(image_origin.0 + rotation.rotation_center_x.0 as f32 * pt_per_px_x),
                Pt(image_origin.1 + rotation.rotation_center_y.0 as f32 * pt_per_px_y),
            );
            outer.extend([
                CurTransMat::Position(PdfPosition::new(-center.x, -center.y)),
                CurTransMat::Rotate(rotation.angle_ccw_degrees),
                CurTransMat::Position(center),
            ]);
        }
        outer.push(CurTransMat::Position(self.transform.position));

        ImagePlacement {
            size: Size {
                width: Pt(space.0),
                height: Pt(space.1),
            },
            outer,
            clip,
            inner,
        }
    }
}

/// Clamps a crop region to the image, falling back to the whole image if nothing is left.
fn clamp_crop(crop: ImageCrop, image_w: f32, image_h: f32) -> (f32, f32, f32, f32) {
    let x = (crop.x.0 as f32).clamp(0.0, image_w);
    let y = (crop.y.0 as f32).clamp(0.0, image_h);
    let w = (crop.width.0 as f32).min(image_w - x);
    let h = (crop.height.0 as f32).min(image_h - y);
    if w <= 0.0 || h <= 0.0 {
        (0.0, 0.0, image_w, image_h)
    } else {
        (x, y, w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document::{ImageOrientation, PdfXObjectImageData},
        graphics::color::{ColorBits, ColorSpace},
    };

    fn test_image(width: i64, height: i64) -> PdfXObjectImage {
        PdfXObjectImage::new(
            PdfXObjectImageData {
                size: Size {
                    width: Px(width),
                    height: Px(height),
                },
                color_space: ColorSpace::Rgb,
                bits_per_component: ColorBits::Bit8,
                interpolate: true,
                image_data: vec![0; (width * height * 3) as usize],
                image_filter: None,
                smask: None,
                invert_cmyk: false,
            },
            None,
        )
    }

    fn pdf_image() -> PdfImage {
        PdfImage::new(XObjectId("img".into()))
    }

    fn combined(image: &PdfImage, source: &PdfXObjectImage) -> [f32; 6] {
        let matrix: CurTransMat = image.placement(source).combined().into_iter().product();
        matrix.into()
    }

    fn assert_matrix_eq(actual: [f32; 6], expected: [f32; 6]) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-3, "{actual:?} != {expected:?}");
        }
    }

    fn assert_size(size: Size<Pt>, width: f32, height: f32) {
        assert!(
            (size.width.0 - width).abs() < 1e-3 && (size.height.0 - height).abs() < 1e-3,
            "{size:?} != {width}x{height}"
        );
    }

    #[test]
    fn scale_then_position() {
        let image = pdf_image()
            .with_position(PdfPosition::new(Pt(10.0), Pt(20.0)))
            .with_scale(2.0, 0.5);
        assert_matrix_eq(
            combined(&image, &test_image(300, 300)),
            [144.0, 0.0, 0.0, 36.0, 10.0, 20.0],
        );
    }

    #[test]
    fn rotate_around_center() {
        let image = pdf_image().with_transform(ImageTransform {
            position: PdfPosition::new(Pt(10.0), Pt(20.0)),
            rotate: Some(ImageRotation {
                angle_ccw_degrees: 90.0,
                rotation_center_x: Px(150),
                rotation_center_y: Px(150),
            }),
            ..Default::default()
        });
        // The 72pt square turns in place, so its origin lands on the bottom-right corner.
        assert_matrix_eq(
            combined(&image, &test_image(300, 300)),
            [0.0, 72.0, -72.0, 0.0, 82.0, 20.0],
        );
    }

    #[test]
    fn image_dpi_used_when_transform_has_none() {
        let source = test_image(144, 72).with_dpi(144.0);
        assert_size(pdf_image().scaled_size(&source), 72.0, 36.0);
        assert_size(pdf_image().with_dpi(72.0).scaled_size(&source), 144.0, 72.0);
    }

    #[test]
    fn width_keeps_aspect_ratio() {
        let source = test_image(200, 100);
        assert_size(
            pdf_image().with_width(Pt(50.0)).scaled_size(&source),
            50.0,
            25.0,
        );
        assert_size(
            pdf_image().with_height(Pt(50.0)).scaled_size(&source),
            100.0,
            50.0,
        );
    }

    #[test]
    fn contain_centers_without_clip() {
        let source = test_image(200, 100);
        let placement = pdf_image()
            .with_size(Size::from((Pt(100.0), Pt(100.0))), ImageFit::Contain)
            .placement(&source);
        assert_size(placement.size, 100.0, 100.0);
        assert!(placement.clip.is_none());
        let matrix: CurTransMat = placement.inner.into_iter().product();
        assert_matrix_eq(matrix.into(), [100.0, 0.0, 0.0, 50.0, 0.0, 25.0]);
    }

    #[test]
    fn cover_clips_to_box() {
        let source = test_image(200, 100);
        let placement = pdf_image()
            .with_size(Size::from((Pt(100.0), Pt(100.0))), ImageFit::Cover)
            .placement(&source);
        let (origin, size) = placement.clip.expect("cover overflows the box");
        assert_eq!(origin, PdfPosition::new(Pt(0.0), Pt(0.0)));
        assert_size(size, 100.0, 100.0);
        let matrix: CurTransMat = placement.inner.into_iter().product();
        assert_matrix_eq(matrix.into(), [200.0, 0.0, 0.0, 100.0, -50.0, 0.0]);
    }

    #[test]
    fn fill_stretches() {
        let source = test_image(200, 100);
        let placement = pdf_image()
            .with_size(Size::from((Pt(30.0), Pt(60.0))), ImageFit::Fill)
            .placement(&source);
        assert!(placement.clip.is_none());
        let matrix: CurTransMat = placement.inner.into_iter().product();
        assert_matrix_eq(matrix.into(), [30.0, 0.0, 0.0, 60.0, 0.0, 0.0]);
    }

    #[test]
    fn crop_offsets_full_image_and_clips() {
        // 72 DPI so one pixel is one point. Crop the top-right 50x25 of a 100x100 image.
        let source = test_image(100, 100).with_dpi(72.0);
        let placement = pdf_image()
            .with_crop(ImageCrop::new(Px(50), Px(0), Px(50), Px(25)))
            .placement(&source);
        assert_size(placement.size, 50.0, 25.0);
        let (origin, size) = placement.clip.unwrap();
        assert_eq!(origin, PdfPosition::new(Pt(0.0), Pt(0.0)));
        assert_size(size, 50.0, 25.0);
        let matrix: CurTransMat = placement.inner.into_iter().product();
        assert_matrix_eq(matrix.into(), [100.0, 0.0, 0.0, 100.0, -50.0, -75.0]);
    }

    #[test]
    fn flip_horizontal_mirrors_within_space() {
        let source = test_image(72, 72).with_dpi(72.0);
        let image = pdf_image().with_flip_horizontal();
        assert_matrix_eq(
            combined(&image, &source),
            [-72.0, 0.0, 0.0, 72.0, 72.0, 0.0],
        );
    }

    #[test]
    fn orientation_swaps_display_size() {
        let source = test_image(200, 100)
            .with_dpi(72.0)
            .with_orientation(ImageOrientation::Rotate90);
        let placement = pdf_image().placement(&source);
        assert_size(placement.size, 100.0, 200.0);
        // The stored top-left pixel (unit (0, 1)) shows at the top-right of the 100x200 space.
        let [_, _, c, d, e, f]: [f32; 6] = combined(&pdf_image(), &source);
        let (x, y) = (c + e, d + f);
        assert!(
            (x - 100.0).abs() < 1e-3 && (y - 200.0).abs() < 1e-3,
            "({x}, {y})"
        );
    }
}
