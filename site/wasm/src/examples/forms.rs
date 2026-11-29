//! An interactive form: text fields, checkboxes, radio buttons, and dropdowns that work in any
//! PDF viewer with form support.
use serde::Deserialize;
use tux_pdf::{
    document::{FontRef, PdfDocument},
    forms::{
        BorderStyle, CheckBox, CheckStyle, ChoiceField, FieldBuilder, RadioGroup, TextAlignment,
        TextField, WidgetStyle,
    },
    graphics::{LayerType, PdfPosition, TextBlock, TextStyle, shapes::Rect},
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};

use super::{Roboto, hex_color};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Params {
    pub form_title: String,
    pub name: String,
    pub email: String,
    pub countries: String,
    pub selected_country: String,
    pub newsletter: bool,
    pub size: String,
    pub notes: String,
    pub field_color: String,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            form_title: "Conference Registration".to_string(),
            name: "Jane Doe".to_string(),
            email: "jane@example.com".to_string(),
            countries: "United States\nCanada\nMexico\nGermany\nJapan".to_string(),
            selected_country: "Canada".to_string(),
            newsletter: true,
            size: "M".to_string(),
            notes: "Vegetarian lunch, please.".to_string(),
            field_color: "#eef2ff".to_string(),
        }
    }
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::new_from_bottom_left((x.pt(), y.pt()), (width.pt(), height.pt()))
}

fn label(page: &mut PdfPage, font: &FontRef, text: &str, x: f32, y: f32) -> anyhow::Result<()> {
    page.add_to_layer(
        TextBlock::from(text)
            .with_position(PdfPosition::new(x.pt(), y.pt()))
            .with_style(
                TextStyle::default()
                    .with_font(font.clone())
                    .with_font_size(11.0.pt()),
            ),
    )?;
    Ok(())
}

pub fn build(params: Params) -> anyhow::Result<PdfDocument> {
    let mut doc = PdfDocument::new(params.form_title.clone());
    let roboto = Roboto::register(&mut doc)?;
    let field_color = hex_color(&params.field_color)?;
    let boxed = |area: Rect| {
        WidgetStyle::new(area)
            .with_fill_color(field_color.clone())
            .with_border_style(BorderStyle::Solid)
    };
    let mut page = PdfPage::new_from_page_size(A4);

    page.add_to_layer(
        TextBlock::from(params.form_title)
            .with_position(PdfPosition::new(72.0.pt(), 780.0.pt()))
            .with_style(
                TextStyle::default()
                    .with_font(roboto.bold.clone())
                    .with_font_size(22.0.pt()),
            ),
    )?;

    label(&mut page, &roboto.regular, "Name", 72.0, 726.0)?;
    let area = rect(180.0, 720.0, 260.0, 22.0);
    page.add_field(
        TextField::new("name", area)
            .with_value(params.name)
            .with_font(roboto.regular.clone(), 12.0.pt())
            .with_widget(boxed(area))
            .required(),
    );

    label(&mut page, &roboto.regular, "Email", 72.0, 686.0)?;
    let area = rect(180.0, 680.0, 260.0, 22.0);
    page.add_field(
        TextField::new("email", area)
            .with_value(params.email)
            .with_font(roboto.regular.clone(), 12.0.pt())
            .with_widget(boxed(area)),
    );

    label(&mut page, &roboto.regular, "Country", 72.0, 646.0)?;
    let countries: Vec<String> = params
        .countries
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect();
    let area = rect(180.0, 640.0, 260.0, 22.0);
    let mut country = ChoiceField::combo("country", area)
        .with_choices(countries)
        .with_widget(boxed(area));
    if !params.selected_country.is_empty() {
        country = country.with_selected(params.selected_country);
    }
    page.add_field(country);

    label(&mut page, &roboto.regular, "T-shirt size", 72.0, 606.0)?;
    let mut sizes = RadioGroup::new("size").with_check_style(CheckStyle::Circle);
    for (index, size) in ["S", "M", "L", "XL"].into_iter().enumerate() {
        let x = 180.0 + index as f32 * 55.0;
        label(&mut page, &roboto.regular, size, x + 22.0, 606.0)?;
        sizes = sizes.with_option(size, rect(x, 603.0, 16.0, 16.0));
    }
    if !params.size.is_empty() {
        sizes = sizes.with_selected(params.size);
    }
    page.add_field(sizes);

    label(
        &mut page,
        &roboto.regular,
        "Send me the newsletter",
        202.0,
        566.0,
    )?;
    page.add_field(
        CheckBox::new("newsletter", rect(180.0, 563.0, 16.0, 16.0))
            .with_check_style(CheckStyle::Check)
            .checked(params.newsletter),
    );

    label(&mut page, &roboto.regular, "Notes", 72.0, 526.0)?;
    let area = rect(180.0, 440.0, 260.0, 100.0);
    page.add_field(
        TextField::new("notes", area)
            .multiline()
            .with_value(params.notes)
            .with_font(roboto.regular.clone(), 11.0.pt())
            .with_widget(boxed(area).with_border_style(BorderStyle::Inset)),
    );

    label(&mut page, &roboto.regular, "Signature", 72.0, 396.0)?;
    let area = rect(180.0, 390.0, 260.0, 22.0);
    page.add_field(
        TextField::new("signature", area)
            .with_alignment(TextAlignment::Center)
            .with_widget(WidgetStyle::new(area).with_border_style(BorderStyle::Underline)),
    );

    doc.add_page(page);
    Ok(doc)
}
