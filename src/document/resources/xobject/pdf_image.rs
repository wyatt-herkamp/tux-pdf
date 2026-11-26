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
use utils::pull_alpha_out_of_rgb;
pub mod jpeg;
mod utils;
use crate::{
    TuxPdfError,
    graphics::{
        color::{ColorBits, ColorSpace},
        primitives::ctm::CurTransMat,
        size::Size,
    },
    units::Px,
};

/// An image to embed in the document. Register it with
/// [`PdfDocument::add_xobject`](crate::document::PdfDocument::add_xobject).
#[derive(Debug, Clone, PartialEq)]
pub struct PdfXObjectImage {
    /// The color data.
    pub image: PdfXObjectImageData,
    /// The alpha channel split out of an RGBA image, as a grayscale image.
    pub mask: Option<PdfXObjectImageData>,
}

impl PdfXObjectImage {
    /// Load an image from an image decoder
    ///
    /// # Errors
    /// Returns an error if decoding fails or the image's color type is not supported.
    pub fn load_from_decoder<T>(image: T) -> Result<Self, TuxPdfError>
    where
        T: ImageDecoder,
    {
        let dim = image.dimensions();
        let color_type = image.color_type();
        let num_image_bytes = image.total_bytes();

        let mut image_data = vec![0; num_image_bytes as usize];
        image.read_image(&mut image_data)?;
        let (image, mask) = PdfXObjectImageData::process_image(color_type, image_data, dim)?;
        Ok(PdfXObjectImage { image, mask })
    }
    /// Embed already-encoded JPEG data without decoding it. The bytes are written with `/DCTDecode`.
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
        let bits_per_component = match info.bits_per_component {
            16 => ColorBits::Bit16,
            _ => ColorBits::Bit8,
        };
        Ok(PdfXObjectImage {
            image: PdfXObjectImageData {
                size: Size {
                    width: Px(info.width as i64),
                    height: Px(info.height as i64),
                },
                color_space,
                bits_per_component,
                interpolate: true,
                image_data: data,
                image_filter: Some(ImageFilter::DCT),
                smask: None,
                clipping_bbox: None,
                invert_cmyk: info.components == 4 && info.adobe,
            },
            mask: None,
        })
    }
    /// Load an image from a dynamic image
    ///
    /// # Errors
    /// Returns an error if the image's color type is not supported.
    pub fn load_from_dynamic_image(image: DynamicImage) -> Result<Self, TuxPdfError> {
        let color_type = image.color();
        let (width, height) = image.dimensions();
        let image_data = image.into_bytes();
        let (image, mask) =
            PdfXObjectImageData::process_image(color_type, image_data, (width, height))?;
        Ok(PdfXObjectImage { image, mask })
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
    /// Required bounds to clip the image, in unit space
    /// Default value: Identity matrix (`[1 0 0 1 0 0]`) - used when value is `None`
    pub clipping_bbox: Option<CurTransMat>,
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
            .field("clipping_bbox", &self.clipping_bbox)
            .field("invert_cmyk", &self.invert_cmyk)
            .finish()
    }
}
impl PdfXObjectImageData {
    /// Internal function to process image data
    #[doc(hidden)]
    pub fn process_image(
        color_type: ColorType,
        image_data: Vec<u8>,
        dim: (u32, u32),
    ) -> Result<(PdfXObjectImageData, Option<PdfXObjectImageData>), TuxPdfError> {
        let (color_type, image_data, smask_data) = match color_type {
            ColorType::Rgba8 => {
                let (rgb, alpha) = pull_alpha_out_of_rgb(image_data);
                (ColorType::Rgb8, rgb, Some(alpha))
            }
            _ => (color_type, image_data, None),
        };
        let color_bits = ColorBits::try_from(color_type)?;
        let color_space = ColorSpace::try_from(color_type)?;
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
            clipping_bbox: None,
            smask: None,
            invert_cmyk: false,
        };
        let img_mask = smask_data.map(|smask| PdfXObjectImageData {
            size,
            color_space: ColorSpace::Greyscale,
            bits_per_component: ColorBits::Bit8,
            interpolate: false,
            image_data: smask,
            image_filter: None,
            clipping_bbox: None,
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
        let bbox: Vec<Object> = self.clipping_bbox.unwrap_or(CurTransMat::Identity).into();
        let bbox: Object = Object::Array(bbox);

        let mut dictionary = dictionary! {
            "Type" => Object::name("XObject"),
            "Subtype" =>Object::name( "Image"),
            "Width" => self.size.width,
            "Height" => self.size.height,
            "ColorSpace" => color_space,
            "BitsPerComponent" => self.bits_per_component as i64,
            "Interpolate" => self.interpolate,
            "BBox" => bbox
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
