use test_utils::{create_test_document, fonts_dir, save_pdf_doc};
use tux_pdf::{
    TuxPdfError,
    document::{
        BuiltinFont, FontId, FontRef, owned_font::OwnedPdfTtfFont, types::JavascriptAction,
    },
    forms::{
        BorderStyle, CheckBox, CheckStyle, ChoiceField, FieldBuilder, PushButton, RadioGroup,
        TextAlignment, TextField, WidgetStyle,
    },
    graphics::{
        LayerType, PdfPosition, TextBlock,
        color::{BLUE_RGB, Color, Rgb},
        shapes::OutlineRect,
        text::TextStyle,
    },
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};
mod test_utils;

fn rect(x: f32, y: f32, width: f32, height: f32) -> OutlineRect {
    OutlineRect::new_from_bottom_left((x.pt(), y.pt()), (width.pt(), height.pt()))
}

fn label(page: &mut PdfPage, font: &FontRef, text: &str, x: f32, y: f32) -> anyhow::Result<()> {
    page.add_to_layer(
        TextBlock::from(text)
            .with_position(PdfPosition::new(x.pt(), y.pt()))
            .with_style(TextStyle {
                font_ref: Some(font.clone()),
                font_size: Some(11f32.pt()),
                ..Default::default()
            }),
    )?;
    Ok(())
}

#[test]
fn text_fields() -> anyhow::Result<()> {
    let mut doc = create_test_document("text_fields");
    let helvetica = doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
    let mut page = PdfPage::new_from_page_size(A4);

    label(&mut page, &helvetica, "Name", 72.0, 756.0)?;
    page.add_field(
        TextField::new("name", rect(160.0, 750.0, 200.0, 20.0))
            .with_value("Jane Doe")
            .with_tooltip("Your full name")
            .required(),
    );
    label(&mut page, &helvetica, "Centered", 72.0, 716.0)?;
    page.add_field(
        TextField::new("centered", rect(160.0, 710.0, 200.0, 20.0))
            .with_value("Centered text")
            .with_alignment(TextAlignment::Center)
            .with_font(FontRef::Builtin(BuiltinFont::TimesRoman), 12f32.pt())
            .with_text_color(BLUE_RGB),
    );
    label(&mut page, &helvetica, "Password", 72.0, 676.0)?;
    page.add_field(
        TextField::new("password", rect(160.0, 670.0, 200.0, 20.0))
            .password()
            .with_value("secret"),
    );
    label(&mut page, &helvetica, "Zip code", 72.0, 636.0)?;
    page.add_field(
        TextField::new("zip", rect(160.0, 630.0, 100.0, 20.0))
            .comb(5)
            .with_value("12345"),
    );
    label(&mut page, &helvetica, "Notes", 72.0, 596.0)?;
    page.add_field(
        TextField::new("notes", rect(160.0, 520.0, 300.0, 90.0))
            .multiline()
            .with_font(helvetica.clone(), 10f32.pt())
            .with_value("Multiline text wraps onto as many lines as the field allows.\nA newline starts a new paragraph.")
            .with_widget(
                WidgetStyle::new(rect(160.0, 520.0, 300.0, 90.0))
                    .with_fill_color(Color::Rgb(Rgb::new_no_profile(0.95, 0.95, 1.0)))
                    .with_border_style(BorderStyle::Inset)
                    .with_stroke_width(2f32.pt()),
            ),
    );
    label(&mut page, &helvetica, "Read only", 72.0, 486.0)?;
    page.add_field(
        TextField::new("read_only", rect(160.0, 480.0, 200.0, 20.0))
            .with_value("Cannot change")
            .with_widget(
                WidgetStyle::new(rect(160.0, 480.0, 200.0, 20.0))
                    .with_border_style(BorderStyle::Underline),
            )
            .read_only(),
    );
    doc.add_page(page);
    save_pdf_doc(doc, "text_fields")
}

#[test]
fn buttons() -> anyhow::Result<()> {
    let mut doc = create_test_document("form_buttons");
    let helvetica = doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
    let mut page = PdfPage::new_from_page_size(A4);

    let styles = [
        CheckStyle::Check,
        CheckStyle::Circle,
        CheckStyle::Cross,
        CheckStyle::Diamond,
        CheckStyle::Square,
        CheckStyle::Star,
    ];
    for (index, style) in styles.into_iter().enumerate() {
        let y = 750.0 - index as f32 * 30.0;
        label(&mut page, &helvetica, &format!("{style:?}"), 100.0, y + 3.0)?;
        page.add_field(
            CheckBox::new(format!("check_{index}"), rect(72.0, y, 16.0, 16.0))
                .with_check_style(style)
                .checked(true),
        );
    }
    label(&mut page, &helvetica, "Unchecked", 300.0, 753.0)?;
    page.add_field(CheckBox::new("unchecked", rect(272.0, 750.0, 16.0, 16.0)));

    label(&mut page, &helvetica, "Size", 72.0, 553.0)?;
    let mut sizes = RadioGroup::new("size").with_selected("M");
    for (index, size) in ["S", "M", "L"].into_iter().enumerate() {
        let x = 120.0 + index as f32 * 50.0;
        label(&mut page, &helvetica, size, x + 20.0, 553.0)?;
        sizes = sizes.with_option(size, rect(x, 550.0, 16.0, 16.0));
    }
    page.add_field(sizes);

    label(&mut page, &helvetica, "Shipping", 72.0, 513.0)?;
    let shipping = RadioGroup::new("shipping")
        .with_check_style(CheckStyle::Check)
        .allow_toggle_to_off()
        .with_option("ground", rect(140.0, 510.0, 16.0, 16.0))
        .with_option("air", rect(190.0, 510.0, 16.0, 16.0));
    page.add_field(shipping);

    page.add_field(
        PushButton::new("hello", rect(72.0, 450.0, 100.0, 28.0), "Say hello")
            .with_action(JavascriptAction::from("app.alert('Hello from tux-pdf');")),
    );
    doc.add_page(page);
    save_pdf_doc(doc, "form_buttons")
}

#[test]
fn choice_fields() -> anyhow::Result<()> {
    let mut doc = create_test_document("choice_fields");
    let helvetica = doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
    let mut page = PdfPage::new_from_page_size(A4);

    label(&mut page, &helvetica, "Country", 72.0, 756.0)?;
    page.add_field(
        ChoiceField::combo("country", rect(160.0, 750.0, 200.0, 20.0))
            .with_choices([("us", "United States"), ("ca", "Canada"), ("mx", "Mexico")])
            .with_selected("ca"),
    );
    label(&mut page, &helvetica, "Other", 72.0, 716.0)?;
    page.add_field(
        ChoiceField::combo("other", rect(160.0, 710.0, 200.0, 20.0))
            .with_choices(["Alpha", "Beta"])
            .editable()
            .with_selected("Typed value"),
    );
    label(&mut page, &helvetica, "Toppings", 72.0, 676.0)?;
    page.add_field(
        ChoiceField::list("toppings", rect(160.0, 600.0, 200.0, 90.0))
            .with_font(helvetica.clone(), 11f32.pt())
            .with_choices(["Cheese", "Mushrooms", "Olives", "Peppers", "Onions"])
            .multi_select()
            .with_selected("Mushrooms")
            .with_selected("Peppers"),
    );
    doc.add_page(page);
    save_pdf_doc(doc, "choice_fields")
}

#[test]
fn embedded_font_fields() -> anyhow::Result<()> {
    let mut doc = create_test_document("embedded_font_fields");
    let roboto = OwnedPdfTtfFont::new_from_reader(
        std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?,
        0,
    )?;
    let roboto = doc.resources.fonts.register_external_font(roboto)?;

    let mut first = PdfPage::new_from_page_size(A4);
    label(&mut first, &roboto, "Name (Roboto)", 72.0, 756.0)?;
    first.add_field(
        TextField::new("roboto_name", rect(180.0, 750.0, 200.0, 20.0))
            .with_font(roboto.clone(), 12f32.pt())
            .with_value("Zoë Ångström"),
    );
    doc.add_page(first);

    let mut second = PdfPage::new_from_page_size(A4);
    label(&mut second, &roboto, "Second page", 72.0, 756.0)?;
    second.add_field(
        CheckBox::new("second_page_check", rect(180.0, 750.0, 16.0, 16.0)).checked(true),
    );
    second.add_field(
        PushButton::new(
            "roboto_button",
            rect(72.0, 700.0, 120.0, 28.0),
            "Roboto button",
        )
        .with_font(roboto, 0f32.pt()),
    );
    doc.add_page(second);
    save_pdf_doc(doc, "embedded_font_fields")
}

#[test]
fn duplicate_field_names_are_rejected() {
    let mut doc = create_test_document("duplicate_field_names");
    let mut page = PdfPage::new_from_page_size(A4);
    page.add_field(TextField::new("same", rect(72.0, 700.0, 100.0, 20.0)));
    page.add_field(CheckBox::new("same", rect(72.0, 650.0, 16.0, 16.0)));
    doc.add_page(page);
    let result = doc.write_into_pdf_document_writer();
    assert!(matches!(result, Err(TuxPdfError::DuplicateFieldName(name)) if name == "same"));
}

#[test]
fn unregistered_embedded_font_is_rejected() {
    let mut doc = create_test_document("unregistered_field_font");
    let mut page = PdfPage::new_from_page_size(A4);
    page.add_field(
        TextField::new("name", rect(72.0, 700.0, 100.0, 20.0))
            .with_font(FontRef::External(FontId::from("Missing")), 12f32.pt()),
    );
    doc.add_page(page);
    let result = doc.write_into_pdf_document_writer();
    assert!(matches!(result, Err(TuxPdfError::ResourceNotRegistered(_))));
}
