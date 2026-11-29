//! One image placed several ways: fit modes, cropping, flips, rotation, and opacity.
//!
//! JPEGs are embedded as-is without re-encoding; other formats are decoded with the `image` crate.
use image::{DynamicImage, ImageBuffer, Rgb};
use serde::Deserialize;
use tux_pdf::{
    document::{ExtGraphicsState, FontRef, PdfDocument, PdfXObjectImage},
    graphics::{
        GraphicStyle, LayerType, PdfPosition, TextBlock, TextStyle,
        color::GRAY_RGB,
        image::{ImageFit, ImageRotation, ImageSize, ImageTransform, PdfImage},
        primitives::PaintMode,
        shapes::Rectangle,
        size::Size,
    },
    page::{PdfPage, page_sizes::A4},
    units::{Pt, Px, UnitType},
};

use super::Roboto;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Params {
    /// PNG, JPEG, or other image bytes. `None` uses a generated test pattern.
    #[serde(with = "serde_bytes")]
    pub image: Option<Vec<u8>>,
    pub rotation: f32,
    pub opacity: f32,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            image: None,
            rotation: 15.0,
            opacity: 0.5,
        }
    }
}

/// A 200x100 image split into colored quadrants, so crops and flips are easy to see.
fn test_pattern() -> DynamicImage {
    DynamicImage::ImageRgb8(ImageBuffer::from_fn(200, 100, |x, y| {
        Rgb(match (x < 100, y < 50) {
            (true, true) => [220, 40, 40],
            (false, true) => [40, 180, 60],
            (true, false) => [40, 80, 220],
            (false, false) => [240, 200, 40],
        })
    }))
}

fn load_image(bytes: Option<Vec<u8>>) -> anyhow::Result<PdfXObjectImage> {
    Ok(match bytes {
        None => PdfXObjectImage::load_from_dynamic_image(test_pattern())?,
        Some(bytes) if bytes.starts_with(&[0xFF, 0xD8]) => PdfXObjectImage::from_jpeg_bytes(bytes)?,
        Some(bytes) => PdfXObjectImage::load_from_dynamic_image(image::load_from_memory(&bytes)?)?,
    })
}

const CELL: Size<Pt> = Size {
    width: Pt(150.0),
    height: Pt(110.0),
};

/// Bottom-left of grid cell `index`, three cells per row from the top of the page.
fn cell_origin(index: usize) -> PdfPosition {
    let column = (index % 3) as f32;
    let row = (index / 3) as f32;
    PdfPosition::new(Pt(45.0 + column * 180.0), Pt(610.0 - row * 170.0))
}

fn cell_frame(page: &mut PdfPage, font: &FontRef, index: usize, text: &str) -> anyhow::Result<()> {
    let origin = cell_origin(index);
    page.add_to_layer(
        TextBlock::from(text)
            .with_style(
                TextStyle::default()
                    .with_font(font.clone())
                    .with_font_size(10.0.pt()),
            )
            .with_position(PdfPosition::new(
                origin.x,
                origin.y + CELL.height + 12.0.pt(),
            )),
    )?;
    page.add_to_layer(
        Rectangle::from((origin, CELL))
            .with_mode(PaintMode::Stroke)
            .with_style(GraphicStyle::stroke(GRAY_RGB, 0.5.pt())),
    )?;
    Ok(())
}

pub fn build(params: Params) -> anyhow::Result<PdfDocument> {
    let mut doc = PdfDocument::new("Images");
    let roboto = Roboto::register(&mut doc)?;
    let image = doc.add_xobject(load_image(params.image)?);
    let faded = doc.add_graphics_state(ExtGraphicsState::opacity(params.opacity.clamp(0.0, 1.0)));

    let mut page = PdfPage::new_from_page_size(A4);
    page.add_to_layer(
        TextBlock::from("Image placement")
            .with_style(
                TextStyle::default()
                    .with_font(roboto.bold)
                    .with_font_size(24.0.pt()),
            )
            .with_position(PdfPosition::new(45.0.pt(), 790.0.pt())),
    )?;

    let in_cell = |index: usize| PdfImage::new(image.clone()).with_position(cell_origin(index));
    let cases = [
        ("Contain", in_cell(0).with_size(CELL, ImageFit::Contain)),
        (
            "Cover (clipped)",
            in_cell(1).with_size(CELL, ImageFit::Cover),
        ),
        (
            "Fill (stretched)",
            in_cell(2).with_size(CELL, ImageFit::Fill),
        ),
        (
            "Flip horizontal",
            in_cell(3)
                .with_size(CELL, ImageFit::Contain)
                .with_flip_horizontal(),
        ),
        (
            "Flip vertical",
            in_cell(4)
                .with_size(CELL, ImageFit::Contain)
                .with_flip_vertical(),
        ),
        (
            "Opacity",
            in_cell(5)
                .with_size(CELL, ImageFit::Contain)
                .with_graphics_state(faded),
        ),
        (
            "Rotated",
            in_cell(6).with_transform(ImageTransform {
                position: cell_origin(6),
                rotate: Some(ImageRotation {
                    angle_ccw_degrees: params.rotation,
                    rotation_center_x: Px(0),
                    rotation_center_y: Px(0),
                }),
                size: Some(ImageSize::Box {
                    size: CELL,
                    fit: ImageFit::Contain,
                }),
                ..Default::default()
            }),
        ),
    ];
    for (index, (text, placed)) in cases.into_iter().enumerate() {
        cell_frame(&mut page, &roboto.regular, index, text)?;
        page.add_to_layer(placed)?;
    }

    doc.add_page(page);
    Ok(doc)
}
