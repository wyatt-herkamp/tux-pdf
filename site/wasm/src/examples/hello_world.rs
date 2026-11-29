//! A page of text in an embedded font.
use serde::Deserialize;
use tux_pdf::{
    document::PdfDocument,
    graphics::{LayerType, PdfPosition, TextBlock, TextStyle, color::BLACK_RGB},
    page::PdfPage,
    units::UnitType,
};

use super::{Roboto, hex_color, page_size};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Params {
    pub title: String,
    pub body: String,
    pub font_size: f32,
    pub color: String,
    pub page_size: String,
    pub landscape: bool,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            title: "Hello from WebAssembly!".to_string(),
            body: "This PDF was generated in your browser by tux-pdf.\n\
                   Edit the fields on the left and it rebuilds instantly.\n\
                   Zoë, Ångström, and naïve render with the embedded Roboto font."
                .to_string(),
            font_size: 14.0,
            color: "#1e3a8a".to_string(),
            page_size: "a4".to_string(),
            landscape: false,
        }
    }
}

pub fn build(params: Params) -> anyhow::Result<PdfDocument> {
    let mut doc = PdfDocument::new("Hello World");
    let roboto = Roboto::register(&mut doc)?;

    let size = page_size(&params.page_size, params.landscape)?;
    let margin = 50.0.pt();
    let mut page = PdfPage::new_from_page_size(size);

    let title = TextBlock::from(params.title)
        .with_style(TextStyle {
            font_ref: Some(roboto.bold),
            font_size: Some((params.font_size * 2.0).pt()),
            fill_color: Some(hex_color(&params.color)?),
            ..Default::default()
        })
        .with_position(PdfPosition::new(margin, size.height - margin - 20.0.pt()));
    page.add_to_layer(title)?;

    // A TextBlock's position is its bottom-left corner and extra lines stack upward, so each
    // line is placed separately to flow down the page.
    let body_style = TextStyle {
        font_ref: Some(roboto.regular),
        font_size: Some(params.font_size.pt()),
        fill_color: Some(BLACK_RGB),
        ..Default::default()
    };
    let line_height = params.font_size * 1.5;
    let mut y = size.height - margin - 20.0.pt() - (params.font_size * 3.0).pt();
    for line in params.body.lines() {
        page.add_to_layer(
            TextBlock::from(line)
                .with_style(body_style.clone())
                .with_position(PdfPosition::new(margin, y)),
        )?;
        y -= line_height.pt();
    }

    doc.add_page(page);
    Ok(doc)
}
