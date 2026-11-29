use std::io::Cursor;

use image::{ImageBuffer, Rgb, codecs::jpeg::JpegEncoder};
use test_utils::{destination_dir, init_logger};
use tux_pdf::{
    document::{PdfDocument, PdfXObjectImage},
    graphics::{
        GraphicStyle, GraphicsGroup, LayerType, LineDash, PdfPosition,
        color::{Color, Rgb as PdfRgb},
        image::PdfImage,
        primitives::StraightLine,
    },
    page::{PdfPage, page_sizes::LETTER},
    units::{Mm, Pt, UnitType},
};
mod test_utils;

fn sample_jpeg(width: u32, height: u32) -> Vec<u8> {
    let img = ImageBuffer::from_fn(width, height, |x, y| {
        Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
    });
    let mut out = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&img)
        .unwrap();
    out.into_inner()
}

/// A 3x3 sheet of passthrough JPEG "cards" with dashed cut lines, like a proxy print sheet.
#[test]
fn jpeg_card_sheet() -> anyhow::Result<()> {
    init_logger();
    let jpeg = sample_jpeg(672, 936);
    let jpeg_len = jpeg.len();

    let mut doc = PdfDocument::new("Card Sheet");
    test_utils::set_metadata_for_test(&mut doc);
    let image = PdfXObjectImage::from_jpeg_bytes(jpeg)?;
    assert_eq!(image.image.size.width.0, 672);
    let id = doc.add_xobject(image);

    let card_w: Pt = Mm(63.0).into();
    let card_h: Pt = Mm(88.0).into();
    let left = (LETTER.width - card_w * 3.0) / 2.0;
    let bottom = (LETTER.height - card_h * 3.0) / 2.0;
    let dpi = 672.0 / (63.0 / 25.4);

    let mut page = PdfPage::new_from_page_size(LETTER);
    for row in 0..3 {
        for col in 0..3 {
            page.add_to_layer(
                PdfImage::new(id.clone())
                    .with_position(PdfPosition::new(
                        left + card_w * col as f32,
                        bottom + card_h * row as f32,
                    ))
                    .with_dpi(dpi),
            )?;
        }
    }
    let mut cuts = GraphicsGroup::new().with_style(GraphicStyle {
        stroke_width: Some(0.5.pt()),
        stroke_dash: Some(LineDash::new(vec![Pt(4.0), Pt(2.0)], Pt(0.0))),
        stroke_color: Some(Color::Rgb(PdfRgb::new_no_profile(0.5, 0.5, 0.5))),
        ..Default::default()
    });
    for i in 0..=3 {
        let x = left + card_w * i as f32;
        cuts.add_item(StraightLine::from(vec![
            PdfPosition::new(x, Pt(0.0)),
            PdfPosition::new(x, LETTER.height),
        ]));
        let y = bottom + card_h * i as f32;
        cuts.add_item(StraightLine::from(vec![
            PdfPosition::new(Pt(0.0), y),
            PdfPosition::new(LETTER.width, y),
        ]));
    }
    page.add_to_layer(cuts)?;
    doc.add_page(page);

    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    std::fs::write(destination_dir().join("jpeg_card_sheet.pdf"), &bytes)?;

    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/DCTDecode"));
    assert!(text.contains("/FlateDecode"));
    // The JPEG is embedded once despite being drawn nine times, and isn't re-encoded as raw pixels.
    assert!(
        bytes.len() < jpeg_len * 2,
        "pdf {} jpeg {}",
        bytes.len(),
        jpeg_len
    );
    Ok(())
}

#[test]
fn rejects_non_jpeg() {
    assert!(PdfXObjectImage::from_jpeg_bytes(b"not a jpeg".to_vec()).is_err());
}
