//! A CSV file rendered as a striped table that flows onto as many pages as it needs.
use anyhow::{Context, bail};
use serde::Deserialize;
use tux_pdf::{
    TuxPdfError,
    document::PdfDocument,
    graphics::{
        GraphicStyle, TextStyle,
        color::WHITE_RGB,
        styles::{Margin, Padding},
    },
    layouts::table::{
        Column, Row, RowStyle, Table, TablePageRules, TableStyle, TableValue,
        builder::TableColumnMinWidth,
    },
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};

use super::{Roboto, hex_color};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Params {
    pub csv: String,
    pub font_size: f32,
    pub header_color: String,
    pub stripe_color: String,
    pub border_color: String,
    /// Index of the column that grows to fill the page width.
    pub fill_column: usize,
}
impl Default for Params {
    fn default() -> Self {
        let mut csv = String::from("Order,Customer,Item,Quantity,Total\n");
        let items = [
            "Penguin plush",
            "Kernel mug",
            "Tux sticker pack",
            "Terminal hoodie",
        ];
        for n in 1..=40 {
            let quantity = n % 7 + 1;
            csv.push_str(&format!(
                "#{:05},Customer {n},{},{quantity},${}.00\n",
                10_000 + n * 37,
                items[n % items.len()],
                quantity * 12,
            ));
        }
        Self {
            csv,
            font_size: 11.0,
            header_color: "#c7d7f0".to_string(),
            stripe_color: "#e8eef7".to_string(),
            border_color: "#1f2937".to_string(),
            fill_column: 2,
        }
    }
}

/// Every page uses the same landscape A4 layout with a 30pt margin.
fn table_page(_: &mut PdfDocument) -> Result<(TablePageRules, PdfPage), TuxPdfError> {
    let size = A4.landscape();
    let rules = TablePageRules {
        page_size: size,
        table_start_y: Some(size.height - 30.0.pt()),
        table_stop_y: Some(30.0.pt()),
        margin: Some(Margin::left_and_right(30.0.pt(), 30.0.pt())),
    };
    Ok((rules, PdfPage::new_from_page_size(size)))
}

pub fn build(params: Params) -> anyhow::Result<PdfDocument> {
    let mut reader = csv::Reader::from_reader(params.csv.as_bytes());
    let columns: Vec<Column> = reader
        .headers()
        .context("Could not read the CSV header row")?
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let column = Column::from(header);
            if index == params.fill_column {
                column.with_min_width(TableColumnMinWidth::AutoFill)
            } else {
                column
            }
        })
        .collect();
    if columns.is_empty() {
        bail!("The CSV needs a header row");
    }

    let stripe = RowStyle {
        graphic: GraphicStyle::fill(hex_color(&params.stripe_color)?),
        ..Default::default()
    };
    let mut rows = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let record = record.with_context(|| format!("Row {} is not valid CSV", index + 1))?;
        let values: Vec<TableValue> = record.iter().map(TableValue::from).collect();
        let mut row = Row::from(values);
        if index % 2 == 0 {
            row = row.with_style(stripe.clone());
        }
        rows.push(row);
    }

    let mut doc = PdfDocument::new("CSV Table");
    let roboto = Roboto::register(&mut doc)?;
    let border = hex_color(&params.border_color)?;

    let table = Table {
        columns,
        rows,
        style: TableStyle {
            text: TextStyle::default()
                .with_font(roboto.regular)
                .with_font_size(params.font_size.pt()),
            header: Some(RowStyle {
                text: Some(TextStyle::default().with_font(roboto.bold)),
                graphic: GraphicStyle::fill(hex_color(&params.header_color)?),
            }),
            row: GraphicStyle {
                fill_color: Some(WHITE_RGB),
                stroke_color: Some(border.clone()),
                stroke_width: Some(0.5.pt()),
                ..Default::default()
            },
            cell_padding: Padding::all(5.0.pt()),
            outer: Some(GraphicStyle::stroke(border, 1.0.pt())),
            ..Default::default()
        },
        new_page: table_page,
    };
    let first_page = table_page(&mut doc)?;
    table.render(&mut doc, first_page)?;
    Ok(doc)
}
