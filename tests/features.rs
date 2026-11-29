use test_utils::{create_test_document, destination_dir, save_pdf_doc};
use tux_pdf::{
    TuxPdfError,
    document::{ResourceNotRegistered, SpotColorDefinition},
    graphics::{
        GraphicStyle, GraphicsGroup, LayerType,
        color::{Cmyk, Color, SpotColor},
        shapes::PaintedRect,
    },
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};
mod test_utils;

fn filled_rect(x: f32, y: f32, fill: Color) -> GraphicsGroup {
    GraphicsGroup {
        items: vec![PaintedRect::new(x.pt(), y.pt(), 100f32.pt(), 100f32.pt()).into()],
        style: Some(GraphicStyle {
            fill_color: Some(fill),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn spot_color() -> anyhow::Result<()> {
    let mut doc = create_test_document("spot_color");
    let spot = doc.add_spot_color(SpotColorDefinition::new(
        "PANTONE 185 C",
        Cmyk {
            c: 0.0,
            m: 0.91,
            y: 0.76,
            k: 0.0,
            icc_profile: None,
        },
    ));
    let mut page = PdfPage::new_from_page_size(A4);
    for (i, tint) in [1.0, 0.5, 0.2].into_iter().enumerate() {
        let color = Color::SpotColor(SpotColor::new(spot.clone(), tint));
        page.add_to_layer(filled_rect(50.0 + 120.0 * i as f32, 600.0, color))?;
    }
    doc.add_page(page);
    save_pdf_doc(doc, "spot_color")?;

    let bytes = std::fs::read(destination_dir().join("spot_color.pdf"))?;
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Separation"));
    assert!(text.contains("/ColorSpace"));
    Ok(())
}

#[test]
fn unregistered_spot_color_is_an_error() {
    let mut doc = create_test_document("unregistered_spot_color");
    let mut other = create_test_document("other");
    let foreign = other.add_spot_color(SpotColorDefinition::new(
        "Foreign",
        Cmyk {
            c: 1.0,
            m: 0.0,
            y: 0.0,
            k: 0.0,
            icc_profile: None,
        },
    ));
    let mut page = PdfPage::new_from_page_size(A4);
    page.add_to_layer(filled_rect(
        50.0,
        50.0,
        Color::SpotColor(SpotColor::new(foreign, 1.0)),
    ))
    .unwrap();
    doc.add_page(page);
    let err = doc.write_into_pdf_document_writer().unwrap_err();
    assert!(matches!(
        err,
        TuxPdfError::ResourceNotRegistered(ResourceNotRegistered::SpotColorId(_))
    ));
}

#[test]
fn form_xobject_drawn_twice() -> anyhow::Result<()> {
    use tux_pdf::{
        document::{BuiltinFont, FormXObject},
        graphics::{
            PdfPosition, TextBlock, form::PdfForm, primitives::ctm::CurTransMat,
            shapes::OutlineRect, text::TextStyle,
        },
    };
    let mut doc = create_test_document("form_xobject");
    let font = doc
        .resources
        .fonts
        .register_builtin_font(BuiltinFont::Helvetica);

    let mut form = FormXObject::new(OutlineRect::new_from_bottom_left(
        (0f32.pt(), 0f32.pt()),
        (150f32.pt(), 120f32.pt()),
    ));
    form.add_to_layer(filled_rect(
        0.0,
        0.0,
        Color::Cmyk(Cmyk {
            c: 0.8,
            m: 0.2,
            y: 0.0,
            k: 0.0,
            icc_profile: None,
        }),
    ))?;
    form.add_to_layer(
        TextBlock::from("Stamp")
            .with_style(TextStyle {
                font_ref: Some(font),
                ..Default::default()
            })
            .with_position(PdfPosition::new(10f32.pt(), 105f32.pt())),
    )?;
    let form_id = doc.add_xobject(form);

    let mut page = PdfPage::new_from_page_size(A4);
    for (x, y) in [(50.0, 600.0), (300.0, 400.0)] {
        page.add_to_layer(
            PdfForm::new(form_id.clone())
                .with_transform(CurTransMat::Position(PdfPosition::new(x.pt(), y.pt()))),
        )?;
    }
    doc.add_page(page);
    save_pdf_doc(doc, "form_xobject")?;

    let bytes = std::fs::read(destination_dir().join("form_xobject.pdf"))?;
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Subtype/Form"));
    Ok(())
}

#[test]
fn text_drawn_as_lines() -> anyhow::Result<()> {
    use test_utils::fonts_dir;
    use tux_pdf::{
        document::owned_font::OwnedPdfTtfFont,
        graphics::{PdfPosition, TextBlock, text::TextStyle},
    };
    let mut doc = create_test_document("text_as_lines");
    let roboto = OwnedPdfTtfFont::new_from_reader(
        std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?,
        0,
    )?;
    let roboto = doc.resources.fonts.register_external_font(roboto)?;

    let mut page = PdfPage::new_from_page_size(A4);
    let style = TextStyle {
        font_ref: Some(roboto),
        font_size: Some(32f32.pt()),
        ..Default::default()
    };
    page.add_to_layer(
        TextBlock::from("Selectable text")
            .with_style(style.clone())
            .with_position(PdfPosition::new(50f32.pt(), 700f32.pt())),
    )?;
    let mut outlined = TextBlock::from("Outlined text\nSecond line")
        .with_style(style)
        .with_position(PdfPosition::new(50f32.pt(), 550f32.pt()));
    outlined.draw_as_lines = true;
    page.add_to_layer(outlined)?;
    doc.add_page(page);
    save_pdf_doc(doc, "text_as_lines")?;
    Ok(())
}

#[test]
fn builtin_font_cannot_draw_as_lines() {
    use tux_pdf::{
        document::BuiltinFont,
        graphics::{TextBlock, text::TextStyle},
    };
    let mut doc = create_test_document("builtin_as_lines");
    let helvetica = doc
        .resources
        .fonts
        .register_builtin_font(BuiltinFont::Helvetica);
    let mut page = PdfPage::new_from_page_size(A4);
    let mut text = TextBlock::from("Hello").with_style(TextStyle {
        font_ref: Some(helvetica),
        ..Default::default()
    });
    text.draw_as_lines = true;
    page.add_to_layer(text).unwrap();
    doc.add_page(page);
    assert!(matches!(
        doc.write_into_pdf_document_writer().unwrap_err(),
        TuxPdfError::OutlinesUnavailable
    ));
}
