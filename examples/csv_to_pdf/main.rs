use std::{fs::File, path::PathBuf};

use clap::Parser;
use tux_pdf::{
    TuxPdfError,
    document::{PdfDocument, static_font::StaticTtfFace},
    graphics::{
        GraphicStyle, TextStyle,
        color::{BLACK_RGB, GRAY_RGB, WHITE_RGB},
        styles::Margin,
    },
    layouts::table::builder::TableColumnMaxWidth,
    layouts::table::{
        Column, ColumnStyle, Row, RowStyle, Table, TablePageRules, TableStyle, TableValueWithStyle,
    },
    page::{PdfPage, page_sizes::A4},
    units::{Pt, UnitType},
};
static ROBOTO_FONT: &[u8] = include_bytes!("../../tests/fonts/Roboto/Roboto-Regular.ttf");
#[derive(Debug, Clone, Parser)]
struct CsvToPdf {
    csv_file: PathBuf,
    #[clap(short, long)]
    output_file: Option<PathBuf>,
}
fn table_page(_: &mut PdfDocument) -> Result<(TablePageRules, PdfPage), TuxPdfError> {
    let page = PdfPage::new_from_page_size(A4.landscape());
    let table_start = A4.landscape().height - 10f32.pt();
    let table_end = 10f32.pt();
    let page_rules = TablePageRules {
        page_size: A4.landscape(),
        table_start_y: Some(table_start),
        table_stop_y: Some(table_end),
        margin: Some(Margin::left_and_right(10f32.pt(), 10f32.pt())),
    };
    Ok((page_rules, page))
}
fn width_per_column(number_of_columns: usize) -> Pt {
    let width = A4.landscape().width - 20f32.pt();
    width / (number_of_columns as f32).pt()
}
fn main() -> anyhow::Result<()> {
    let args = CsvToPdf::parse();
    if !args.csv_file.exists() {
        eprintln!("The file {:?} does not exist", args.csv_file);
        std::process::exit(1);
    }
    let output_file = if let Some(output_file) = args.output_file {
        output_file
    } else {
        PathBuf::from("table.pdf")
    };
    let (columns, rows) = read_csv(&args.csv_file)?;

    let mut doc = PdfDocument::new(format!(
        "Table from {}",
        args.csv_file.file_name().unwrap().to_string_lossy()
    ));

    doc.metadata.info.producer = Some("tux-pdf/examples/cvs-to-pdf".to_string());
    doc.metadata.info.author = Some("tux-pdf/examples/cvs-to-pdf".to_string());
    doc.metadata.info.creation_date = Some(jiff::ZonedDateTime::now());

    let roboto_font = StaticTtfFace::from_slice(ROBOTO_FONT, 0)?;
    let roboto = doc.font_map().register_external_font(roboto_font)?;

    let table = Table {
        columns,
        rows,
        style: TableStyle {
            text: TextStyle::default()
                .with_font(roboto)
                .with_font_size(15f32.pt()),
            outer: Some(GraphicStyle::stroke(BLACK_RGB, 1f32.pt())),
            ..Default::default()
        },
        new_page: table_page,
    };

    let first_page = table_page(&mut doc)?;
    table.render(&mut doc, first_page)?;
    let pdf = doc.write_into_pdf_document_writer()?;
    let mut file = std::fs::File::create(output_file)?;
    pdf.save(&mut file)?;
    Ok(())
}

fn read_csv(file: &PathBuf) -> anyhow::Result<(Vec<Column>, Vec<Row>)> {
    let csv_file = File::open(file)?;

    let mut cvs_reader = csv::Reader::from_reader(csv_file);
    if !cvs_reader.has_headers() {
        eprintln!("The CSV file must have headers");
        std::process::exit(1);
    }

    let headers = cvs_reader.headers()?.clone();
    let width_per_column = width_per_column(headers.len());
    println!("Width per column: {}", width_per_column);
    let header_columns = headers
        .into_iter()
        .map(|value| Column {
            header: value.into(),
            style: Some(ColumnStyle {
                max_width: Some(TableColumnMaxWidth::Fixed(width_per_column)),
                ..Default::default()
            }),
        })
        .collect::<Vec<_>>();

    let mut rows = Vec::new();
    for (index, row) in cvs_reader.records().enumerate() {
        let row = row?;
        let values: Vec<_> = row
            .into_iter()
            .map(|value| TableValueWithStyle {
                value: value.into(),
                style: None,
            })
            .collect();
        if values.len() != header_columns.len() {
            eprintln!(
                "Row {} has {} columns but the header has {} columns",
                index,
                values.len(),
                header_columns.len()
            );
            std::process::exit(1);
        }
        let background = if index % 2 == 0 { GRAY_RGB } else { WHITE_RGB };
        let style = Some(RowStyle {
            graphic: GraphicStyle::fill(background),
            ..Default::default()
        });
        let row = Row { values, style };
        rows.push(row);
    }

    Ok((header_columns, rows))
}
