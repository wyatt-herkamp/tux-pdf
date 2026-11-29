use test_utils::{create_test_document, fonts_dir, save_pdf_doc};
use tux_pdf::{
    document::owned_font::OwnedPdfTtfFont,
    graphics::{LayerType, TextBlock, text::TextStyle},
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};
mod test_utils;
#[test]
pub fn one_page_two_layers() -> anyhow::Result<()> {
    let mut doc = create_test_document("one_page_two_layers");

    let roboto_font_reader =
        std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?;

    let roboto_font = OwnedPdfTtfFont::new_from_reader(roboto_font_reader, 0)?;

    let roboto_font_ref = doc.resources.fonts.register_external_font(roboto_font)?;

    let font = doc
        .resources
        .fonts
        .register_builtin_font(tux_pdf::document::BuiltinFont::Helvetica);

    let mut page = PdfPage::new_from_page_size(A4);

    {
        let layer_one_text = TextBlock::from("I am on layer 1")
            .with_position((250f32.pt(), 250f32.pt()).into())
            .with_style(TextStyle {
                font_ref: Some(font.clone()),
                ..Default::default()
            });
        let layer_one_ref = doc.create_layer("Layer 1");
        let layer = doc.resources.layers.get_layer_mut(&layer_one_ref).unwrap();
        layer.add_to_layer(layer_one_text)?;
        page.add_layer(layer_one_ref);
    }

    {
        let layer_two_text = TextBlock::from("I am on layer 2")
            .with_position((250f32.pt(), 300f32.pt()).into())
            .with_style(TextStyle {
                font_ref: Some(roboto_font_ref),
                ..Default::default()
            });

        let layer_two_ref = doc.create_layer("Layer 2");
        let layer = doc.resources.layers.get_layer_mut(&layer_two_ref).unwrap();
        layer.add_to_layer(layer_two_text)?;
        page.add_layer(layer_two_ref);
    }

    doc.add_page(page);

    save_pdf_doc(doc, "one_page_two_layers")?;
    Ok(())
}
