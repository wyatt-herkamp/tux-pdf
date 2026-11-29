/*!
 * PDF Image `XObject`
 *
 * Loading them will require you to use the `image` crate.
 *
 * I have all features disabled for the `image` crate as I just need the Decoder type and the `DynamicImage` type.
 *
 * If you would like to add images add the image crate to your `Cargo.toml` file.
 */
use image::{ColorType, DynamicImage, GenericImageView, ImageDecoder};
use tux_pdf_low::{
    dictionary,
    types::{Object, ObjectId, Stream},
};
use utils::{split_alpha, u16_samples_to_big_endian};
pub mod jpeg;
mod orientation;
mod utils;
use crate::{
    TuxPdfError,
    graphics::{
        color::{ColorBits, ColorSpace},
        size::Size,
    },
    units::Px,
};
pub use orientation::ImageOrientation;

/// An image to embed in the document. Register it with
/// [`PdfDocument::add_xobject`](crate::document::PdfDocument::add_xobject).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfXObjectImage {
    /// The color data.
    pub image: PdfXObjectImageData,
    /// The alpha channel split out of an RGBA image, as a grayscale image.
    pub mask: Option<PdfXObjectImageData>,
    /// Resolution stored in the image file. Used to size the image when the
    /// [`ImageTransform`](crate::graphics::image::ImageTransform) does not set a DPI.
    pub dpi: Option<f32>,
    /// How the stored pixels are turned to display upright.
    pub orientation: ImageOrientation,
}

impl PdfXObjectImage {
    /// Wraps image data with no stored DPI and upright orientation.
    pub fn new(image: PdfXObjectImageData, mask: Option<PdfXObjectImageData>) -> Self {
        Self {
            image,
            mask,
            dpi: None,
            orientation: ImageOrientation::Normal,
        }
    }
    /// Sets the resolution used when the drawing transform does not set one.
    pub fn with_dpi(mut self, dpi: f32) -> Self {
        self.dpi = Some(dpi);
        self
    }
    /// Sets how the stored pixels are turned to display upright.
    pub fn with_orientation(mut self, orientation: ImageOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// The size of the image as displayed, after [`orientation`](Self::orientation) is applied.
    pub fn display_size(&self) -> Size<Px> {
        let size = self.image.size;
        if self.orientation.swaps_dimensions() {
            Size {
                width: size.height,
                height: size.width,
            }
        } else {
            size
        }
    }
    /// Load an image from an image decoder
    ///
    /// The decoder's EXIF orientation is kept and applied when the image is drawn.
    ///
    /// # Errors
    /// Returns an error if decoding fails or the image's color type is not supported.
    pub fn load_from_decoder<T>(mut image: T) -> Result<Self, TuxPdfError>
    where
        T: ImageDecoder,
    {
        let orientation = ImageOrientation::from(image.orientation()?);
        let color_type = image.color_type();
        if matches!(color_type, ColorType::Rgb32F | ColorType::Rgba32F) {
            let image = Self::load_from_dynamic_image(DynamicImage::from_decoder(image)?)?;
            return Ok(image.with_orientation(orientation));
        }
        let dim = image.dimensions();
        let num_image_bytes = image.total_bytes();

        let mut image_data = vec![0; num_image_bytes as usize];
        image.read_image(&mut image_data)?;
        let (image, mask) = PdfXObjectImageData::process_image(color_type, image_data, dim)?;
        Ok(PdfXObjectImage::new(image, mask).with_orientation(orientation))
    }
    /// Embed already-encoded JPEG data without decoding it. The bytes are written with `/DCTDecode`.
    ///
    /// The JFIF resolution and EXIF orientation are read from the headers.
    ///
    /// # Errors
    /// Returns [`TuxPdfError::JpegHeaderError`] if the JPEG header cannot be read.
    pub fn from_jpeg_bytes(data: Vec<u8>) -> Result<Self, TuxPdfError> {
        let info = jpeg::read_jpeg_info(&data)?;
        let color_space = match info.components {
            1 => ColorSpace::Greyscale,
            3 => ColorSpace::Rgb,
            _ => ColorSpace::Cmyk,
        };
        if info.bits_per_component != 8 {
            return Err(jpeg::JpegHeaderError::UnsupportedBitDepth(info.bits_per_component).into());
        }
        Ok(PdfXObjectImage {
            dpi: info.dpi,
            orientation: ImageOrientation::from_exif(info.orientation),
            image: PdfXObjectImageData {
                size: Size {
                    width: Px(info.width as i64),
                    height: Px(info.height as i64),
                },
                color_space,
                bits_per_component: ColorBits::Bit8,
                interpolate: true,
                image_data: data,
                image_filter: Some(ImageFilter::DCT),
                smask: None,
                invert_cmyk: info.components == 4 && info.adobe,
            },
            mask: None,
        })
    }
    /// Load an image from a dynamic image
    ///
    /// Floating point images are converted to 16-bit, since PDF has no float samples.
    ///
    /// # Errors
    /// Returns an error if the image's color type is not supported.
    pub fn load_from_dynamic_image(image: DynamicImage) -> Result<Self, TuxPdfError> {
        let image = match image {
            DynamicImage::ImageRgb32F(_) => DynamicImage::ImageRgb16(image.to_rgb16()),
            DynamicImage::ImageRgba32F(_) => DynamicImage::ImageRgba16(image.to_rgba16()),
            other => other,
        };
        let color_type = image.color();
        let (width, height) = image.dimensions();
        let image_data = image.into_bytes();
        let (image, mask) =
            PdfXObjectImageData::process_image(color_type, image_data, (width, height))?;
        Ok(PdfXObjectImage::new(image, mask))
    }
}
/// One image stream: pixel data plus the properties needed to interpret it.
#[derive(Clone, PartialEq)]
pub struct PdfXObjectImageData {
    /// Width of the image (original width, not scaled width)
    pub size: Size<Px>,
    /// Color space (Greyscale, RGB, CMYK)
    pub color_space: ColorSpace,
    /// Bits per color component.
    pub bits_per_component: ColorBits,
    /// Should the image be interpolated when scaled?
    pub interpolate: bool,
    /// The actual data from the image
    pub image_data: Vec<u8>,
    /// Decompression filter for `image_data`, if `None` assumes uncompressed raw pixels in the expected color format.
    pub image_filter: Option<ImageFilter>,
    /// `SoftMask` for transparency, if `None` assumes no transparency. See page 444 of the adope pdf 1.4 reference
    pub smask: Option<ObjectId>,
    /// Adobe CMYK JPEGs store inverted channel values and need a `/Decode [1 0 1 0 1 0 1 0]` array.
    pub invert_cmyk: bool,
}

impl std::fmt::Debug for PdfXObjectImageData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfXObjectImageData")
            .field("size", &self.size)
            .field("color_space", &self.color_space)
            .field("bits_per_component", &self.bits_per_component)
            .field("interpolate", &self.interpolate)
            .field("image_data", &self.image_data.len())
            .field("image_filter", &self.image_filter)
            .field("smask", &self.smask)
            .field("invert_cmyk", &self.invert_cmyk)
            .finish()
    }
}
impl PdfXObjectImageData {
    /// Internal function to process image data
    ///
    /// `image_data` is in the layout the `image` crate produces: interleaved channels with
    /// native-endian 16-bit samples.
    #[doc(hidden)]
    pub fn process_image(
        color_type: ColorType,
        mut image_data: Vec<u8>,
        dim: (u32, u32),
    ) -> Result<(PdfXObjectImageData, Option<PdfXObjectImageData>), TuxPdfError> {
        let color_bits = ColorBits::try_from(color_type)?;
        let color_space = ColorSpace::try_from(color_type)?;
        let bytes_per_sample = match color_bits {
            ColorBits::Bit8 => 1,
            ColorBits::Bit16 => 2,
        };
        if bytes_per_sample == 2 {
            u16_samples_to_big_endian(&mut image_data);
        }
        let (image_data, smask_data) = if color_type.has_alpha() {
            let channels = color_type.channel_count() as usize;
            let (color, alpha) = split_alpha(&image_data, channels, bytes_per_sample);
            (color, Some(alpha))
        } else {
            (image_data, None)
        };
        let size = Size {
            width: Px(dim.0 as i64),
            height: Px(dim.1 as i64),
        };
        let img = PdfXObjectImageData {
            size,
            color_space,
            bits_per_component: color_bits,
            image_data,
            interpolate: true,
            image_filter: None,
            smask: None,
            invert_cmyk: false,
        };
        let img_mask = smask_data.map(|smask| PdfXObjectImageData {
            size,
            color_space: ColorSpace::Greyscale,
            bits_per_component: color_bits,
            interpolate: false,
            image_data: smask,
            image_filter: None,
            smask: None,
            invert_cmyk: false,
        });
        Ok((img, img_mask))
    }

    /// Builds the image `XObject` stream.
    ///
    /// # Errors
    /// Returns [`TuxPdfError::EmptyImageData`] if `image_data` is empty.
    pub fn into_stream(mut self) -> Result<Stream, TuxPdfError> {
        if self.image_data.is_empty() {
            return Err(TuxPdfError::EmptyImageData);
        }
        let color_space: Object = self.color_space.into();

        let mut dictionary = dictionary! {
            "Type" => Object::name("XObject"),
            "Subtype" =>Object::name( "Image"),
            "Width" => self.size.width,
            "Height" => self.size.height,
            "ColorSpace" => color_space,
            "BitsPerComponent" => self.bits_per_component as i64,
            "Interpolate" => self.interpolate
        };
        if let Some(smask) = self.smask {
            dictionary.set("SMask", Object::Reference(smask));
        }
        if self.invert_cmyk {
            let decode: Vec<Object> = [1, 0, 1, 0, 1, 0, 1, 0]
                .into_iter()
                .map(Object::Integer)
                .collect();
            dictionary.set("Decode", Object::Array(decode));
        }
        let data = std::mem::take(&mut self.image_data);
        match self.image_filter {
            None => Ok(Stream::new(dictionary, data)),
            Some(filter) => {
                dictionary.set("Filter", Object::name(filter.filter_name()));
                Ok(Stream::new(dictionary, data).with_compression(false))
            }
        }
    }
}

/// Raw pixel data by sample type.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum ImageData {
    /// 8-bit image data
    U8(Vec<u8>),
    /// 16-bit image data
    U16(Vec<u16>),
    /// HDR image data
    F32(Vec<f32>),
}

/// Pixel layout: channel order and sample size.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageFormat {
    /// 8-bit single channel.
    R8,
    /// 8-bit two channels.
    RG8,
    /// 8-bit RGB.
    RGB8,
    /// 8-bit RGB with alpha.
    RGBA8,
    /// 16-bit single channel.
    R16,
    /// 16-bit two channels.
    RG16,
    /// 16-bit RGB.
    RGB16,
    /// 16-bit RGB with alpha.
    RGBA16,
    /// 8-bit BGR.
    BGR8,
    /// 8-bit BGR with alpha.
    BGRA8,
    /// 32-bit float RGB.
    RGBF32,
    /// 32-bit float RGB with alpha.
    RGBAF32,
}
/// Describes the format the image bytes are compressed with.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageFilter {
    /// ASCII base-85 encoding.
    Ascii85,
    /// LZW compression.
    Lzw,
    /// JPEG (DCT) compression.
    DCT,
    /// JPEG 2000 compression.
    JPX,
}
impl ImageFilter {
    /// Returns the PDF filter name, such as `DCTDecode`.
    pub fn filter_name(&self) -> &'static str {
        match self {
            ImageFilter::Ascii85 => "ASCII85Decode",
            ImageFilter::Lzw => "LZWDecode",
            ImageFilter::DCT => "DCTDecode",
            ImageFilter::JPX => "JPXDecode",
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{ImageBuffer, Luma, LumaA, Rgb, Rgba};

    use super::*;

    fn stream_of(image: PdfXObjectImageData) -> Stream {
        image.into_stream().unwrap()
    }

    fn assert_color_space(stream: &Stream, expected: &str) {
        assert_eq!(
            stream.dictionary.get("ColorSpace"),
            Some(&Object::name(expected))
        );
    }

    #[test]
    fn no_bbox_on_images() {
        let image = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(2, 2, Rgb([1, 2, 3])));
        let pdf_image = PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert!(pdf_image.mask.is_none());
        let stream = stream_of(pdf_image.image);
        assert!(stream.dictionary.get("BBox").is_none());
        assert_color_space(&stream, "DeviceRGB");
    }

    #[test]
    fn luma_alpha_8_splits_mask() {
        let image = DynamicImage::ImageLumaA8(ImageBuffer::from_pixel(2, 1, LumaA([10, 200])));
        let PdfXObjectImage { image, mask, .. } =
            PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        let mask = mask.expect("alpha becomes a soft mask");
        assert_eq!(image.color_space, ColorSpace::Greyscale);
        assert_eq!(image.image_data, [10, 10]);
        assert_eq!(mask.image_data, [200, 200]);
        assert_color_space(&stream_of(image), "DeviceGray");
    }

    #[test]
    fn luma_16_is_big_endian() {
        let image = DynamicImage::ImageLuma16(ImageBuffer::from_pixel(1, 1, Luma([0x1234])));
        let pdf_image = PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert_eq!(pdf_image.image.bits_per_component, ColorBits::Bit16);
        assert_eq!(pdf_image.image.image_data, [0x12, 0x34]);
    }

    #[test]
    fn luma_alpha_16_splits_mask() {
        let image =
            DynamicImage::ImageLumaA16(ImageBuffer::from_pixel(1, 1, LumaA([0x1234, 0xABCD])));
        let PdfXObjectImage { image, mask, .. } =
            PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        let mask = mask.unwrap();
        assert_eq!(image.image_data, [0x12, 0x34]);
        assert_eq!(mask.image_data, [0xAB, 0xCD]);
        assert_eq!(mask.bits_per_component, ColorBits::Bit16);
    }

    #[test]
    fn rgba_8_splits_mask() {
        let image = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(1, 1, Rgba([1, 2, 3, 4])));
        let PdfXObjectImage { image, mask, .. } =
            PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert_eq!(image.image_data, [1, 2, 3]);
        assert_eq!(mask.unwrap().image_data, [4]);
    }

    #[test]
    fn rgba_16_splits_mask() {
        let image = DynamicImage::ImageRgba16(ImageBuffer::from_pixel(
            1,
            1,
            Rgba([0x0102, 0x0304, 0x0506, 0x0708]),
        ));
        let PdfXObjectImage { image, mask, .. } =
            PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert_eq!(image.image_data, [1, 2, 3, 4, 5, 6]);
        assert_eq!(mask.unwrap().image_data, [7, 8]);
        assert_color_space(&stream_of(image), "DeviceRGB");
    }

    #[test]
    fn rgb_f32_converts_to_16_bit() {
        let image = DynamicImage::ImageRgb32F(ImageBuffer::from_pixel(1, 1, Rgb([1.0, 0.0, 1.0])));
        let pdf_image = PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert_eq!(pdf_image.image.bits_per_component, ColorBits::Bit16);
        assert_eq!(pdf_image.image.image_data, [0xFF, 0xFF, 0, 0, 0xFF, 0xFF]);
        assert!(pdf_image.mask.is_none());
    }

    #[test]
    fn rgba_f32_converts_to_16_bit_with_mask() {
        let image =
            DynamicImage::ImageRgba32F(ImageBuffer::from_pixel(1, 1, Rgba([0.0, 0.0, 0.0, 1.0])));
        let pdf_image = PdfXObjectImage::load_from_dynamic_image(image).unwrap();
        assert_eq!(pdf_image.mask.unwrap().image_data, [0xFF, 0xFF]);
    }

    #[test]
    fn rejects_12_bit_jpeg() {
        let data: Vec<u8> = vec![
            0xFF, 0xD8, 0xFF, 0xC1, 0x00, 0x0B, 0x0C, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11,
            0x00,
        ];
        assert!(matches!(
            PdfXObjectImage::from_jpeg_bytes(data),
            Err(TuxPdfError::JpegHeaderError(
                jpeg::JpegHeaderError::UnsupportedBitDepth(12)
            ))
        ));
    }
}
