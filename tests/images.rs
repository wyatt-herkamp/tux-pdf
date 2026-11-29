//! Image placement features. Each case is drawn inside an outlined box with a label, so the
//! output PDF can be checked by eye.
use std::io::Cursor;

use image::{DynamicImage, ImageBuffer, Rgb, Rgba, codecs::jpeg::JpegEncoder};
use test_utils::{create_test_document, destination_dir, save_pdf_doc};
use tux_pdf::{
    document::{BuiltinFont, ExtGraphicsState, FontRef, ImageOrientation, PdfXObjectImage},
    graphics::{
        GraphicStyle, GraphicsGroup, LayerType, PdfPosition, TextBlock,
        color::{Color, Rgb as PdfRgb},
        image::{ImageCrop, ImageFit, ImageRotation, ImageSize, ImageTransform, PdfImage},
        primitives::PaintMode,
        shapes::Rectangle,
        size::Size,
        text::TextStyle,
    },
    page::{PdfPage, page_sizes::A4},
    units::{Pt, Px, UnitType},
};
mod test_utils;

const RED: [u8; 3] = [220, 40, 40];
const GREEN: [u8; 3] = [40, 180, 60];
const BLUE: [u8; 3] = [40, 80, 220];
const YELLOW: [u8; 3] = [240, 200, 40];

/// A 200x100 image split into quadrants: red top-left, green top-right, blue bottom-left,
/// yellow bottom-right. Orientation, crops, and flips are easy to see on it.
fn quadrants() -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    ImageBuffer::from_fn(200, 100, |x, y| {
        Rgb(match (x < 100, y < 50) {
            (true, true) => RED,
            (false, true) => GREEN,
            (true, false) => BLUE,
            (false, false) => YELLOW,
        })
    })
}

/// Encodes `quadrants()` as a JPEG with an EXIF orientation tag.
fn jpeg_with_orientation(orientation: u8) -> Vec<u8> {
    let mut encoded = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut encoded, 90)
        .encode_image(&quadrants())
        .unwrap();
    let encoded = encoded.into_inner();
    #[rustfmt::skip]
    let app1: [u8; 36] = [
        0xFF, 0xE1, 0x00, 0x22, b'E', b'x', b'i', b'f', 0, 0,
        b'M', b'M', 0, 42, 0, 0, 0, 8,
        0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, orientation, 0, 0, 0, 0, 0, 0,
    ];
    let mut jpeg = encoded[..2].to_vec();
    jpeg.extend_from_slice(&app1);
    jpeg.extend_from_slice(&encoded[2..]);
    jpeg
}

const CELL: Size<Pt> = Size {
    width: Pt(150.0),
    height: Pt(100.0),
};

/// Bottom-left of the box for grid cell `index`, three cells per row from the top of the page.
fn cell_origin(index: usize) -> PdfPosition {
    let col = (index % 3) as f32;
    let row = (index / 3) as f32;
    PdfPosition::new(Pt(40.0 + col * 180.0), Pt(680.0 - row * 150.0))
}

fn label(page: &mut PdfPage, font: &FontRef, index: usize, text: &str) -> anyhow::Result<()> {
    let origin = cell_origin(index);
    page.add_to_layer(
        TextBlock::from(text)
            .with_style(TextStyle {
                font_ref: Some(font.clone()),
                font_size: Some(Pt(9.0)),
                ..Default::default()
            })
            .with_position(PdfPosition::new(
                origin.x,
                origin.y + CELL.height + 14f32.pt(),
            )),
    )?;
    let mut outline = GraphicsGroup::new().with_style(GraphicStyle {
        stroke_width: Some(0.5.pt()),
        stroke_color: Some(Color::Rgb(PdfRgb::new_no_profile(0.6, 0.6, 0.6))),
        ..Default::default()
    });
    outline.add_item(Rectangle::from((origin, CELL)).with_mode(PaintMode::Stroke));
    page.add_to_layer(outline)?;
    Ok(())
}

#[test]
fn image_placement() -> anyhow::Result<()> {
    test_utils::init_logger();
    let mut doc = create_test_document("image_placement");
    let font = doc
        .resources
        .fonts
        .register_builtin_font(BuiltinFont::Helvetica);

    let png = doc.add_xobject(
        PdfXObjectImage::load_from_dynamic_image(DynamicImage::ImageRgb8(quadrants()))?
            .with_dpi(144.0),
    );
    let rotated_jpeg = PdfXObjectImage::from_jpeg_bytes(jpeg_with_orientation(6))?;
    assert_eq!(rotated_jpeg.orientation, ImageOrientation::Rotate90);
    let rotated_jpeg = doc.add_xobject(rotated_jpeg);
    let half = doc.add_graphics_state(ExtGraphicsState::opacity(0.5));

    let mut page = PdfPage::new_from_page_size(A4);
    let in_cell = |index: usize| PdfImage::new(png.clone()).with_position(cell_origin(index));
    let cases: Vec<(&str, PdfImage)> = vec![
        ("Natural size (144 DPI from image)", in_cell(0)),
        ("with_width(150)", in_cell(1).with_width(CELL.width)),
        ("Contain", in_cell(2).with_size(CELL, ImageFit::Contain)),
        (
            "Cover (clipped)",
            in_cell(3).with_size(CELL, ImageFit::Cover),
        ),
        (
            "Fill (stretched)",
            in_cell(4).with_size(CELL, ImageFit::Fill),
        ),
        (
            "Crop: top-right quadrant",
            in_cell(5)
                .with_crop(ImageCrop::new(Px(100), Px(0), Px(100), Px(50)))
                .with_size(CELL, ImageFit::Contain),
        ),
        (
            "Flip horizontal",
            in_cell(6)
                .with_size(CELL, ImageFit::Contain)
                .with_flip_horizontal(),
        ),
        (
            "Flip vertical",
            in_cell(7)
                .with_size(CELL, ImageFit::Contain)
                .with_flip_vertical(),
        ),
        (
            "Opacity 0.5 over a stripe",
            in_cell(8)
                .with_size(CELL, ImageFit::Contain)
                .with_graphics_state(half),
        ),
        (
            "JPEG EXIF orientation 6",
            PdfImage::new(rotated_jpeg)
                .with_position(cell_origin(9))
                .with_size(CELL, ImageFit::Contain),
        ),
        (
            "Cover + rotate 15deg",
            in_cell(10).with_transform(ImageTransform {
                position: cell_origin(10),
                rotate: Some(ImageRotation {
                    angle_ccw_degrees: 15.0,
                    rotation_center_x: Px(100),
                    rotation_center_y: Px(50),
                }),
                size: Some(ImageSize::Box {
                    size: CELL,
                    fit: ImageFit::Cover,
                }),
                ..Default::default()
            }),
        ),
    ];

    let stripe_origin = cell_origin(8);
    let mut stripe = GraphicsGroup::new().with_style(GraphicStyle {
        fill_color: Some(Color::Rgb(PdfRgb::new_no_profile(0.0, 0.0, 0.0))),
        ..Default::default()
    });
    stripe.add_item(Rectangle::new(
        stripe_origin.x,
        stripe_origin.y + Pt(40.0),
        CELL.width,
        Pt(20.0),
    ));
    page.add_to_layer(stripe)?;

    for (index, (text, image)) in cases.into_iter().enumerate() {
        label(&mut page, &font, index, text)?;
        page.add_to_layer(image)?;
    }
    doc.add_page(page);

    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/ExtGState"));
    assert!(text.contains("/ca 0.5"));
    std::fs::write(destination_dir().join("image_placement.pdf"), &bytes)?;
    Ok(())
}

#[test]
fn rgba_image_with_transparency() -> anyhow::Result<()> {
    let mut doc = create_test_document("rgba_image");
    let image = ImageBuffer::from_fn(64, 64, |x, _| Rgba([0, 0, 0, (x * 4) as u8]));
    let id = doc.add_xobject(PdfXObjectImage::load_from_dynamic_image(
        DynamicImage::ImageRgba8(image),
    )?);
    let mut page = PdfPage::new_from_page_size(A4);
    page.add_to_layer(
        PdfImage::new(id)
            .with_position(PdfPosition::new(Pt(50.0), Pt(600.0)))
            .with_width(Pt(200.0)),
    )?;
    doc.add_page(page);
    save_pdf_doc(doc, "rgba_image")
}
