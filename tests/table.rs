mod test_utils;
use rand::RngExt;
use test_utils::{destination_dir, fonts_dir};
use tux_pdf::{
    document::{PdfDocument, owned_font::OwnedPdfTtfFont},
    graphics::{
        GraphicStyle, TextStyle,
        color::{BLACK_RGB, GRAY_RGB, WHITE_RGB},
        styles::{Margin, Padding},
    },
    layouts::table::{
        Column, Row, RowStyle, Table, TablePageRules, TableStyle, TableValue,
        builder::{TableColumnMaxWidth, TableColumnMinWidth},
    },
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};

#[test]
fn table_test() -> anyhow::Result<()> {
    test_utils::init_logger();
    let columns: Vec<_> = vec![
        Column::from("Location"),
        Column::from("Order Number"),
        Column::from("Customer Name"),
        Column::from("Order Type"),
        Column::from("Order Size"),
        Column::from("Work Order"),
        Column::from("Notes").with_min_width(TableColumnMinWidth::AutoFill),
    ];
    let even_row_style = RowStyle {
        graphic: GraphicStyle::fill(GRAY_RGB),
        ..Default::default()
    };
    let odd_row_style = RowStyle {
        graphic: GraphicStyle::fill(WHITE_RGB),
        ..Default::default()
    };
    let mut actual_rows = Vec::new();
    for number in 0..50 {
        let location = format!("Location {}", number);
        let order_number = format!("12345{}", number);
        let customer_name = format!("Customer {}", number);
        let order_type = format!("Type {}", number);
        let order_size = format!("Size {}", number);
        let work_order = format!("Work Order {}", number);
        let mut row = Row::from(vec![
            location.into(),
            order_number.into(),
            customer_name.into(),
            order_type.into(),
            order_size.into(),
            work_order.into(),
            TableValue::BlankSpace,
        ]);
        if number % 2 == 0 {
            row = row.with_style(even_row_style.clone());
        } else {
            row = row.with_style(odd_row_style.clone());
        }
        actual_rows.push(row);
    }
    let mut doc = PdfDocument::new("Table Test");
    test_utils::set_metadata_for_test(&mut doc);

    let roboto_font_reader =
        std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?;
    let roboto_font = OwnedPdfTtfFont::new_from_reader(roboto_font_reader, 0)?;

    let roboto = doc.font_map().register_external_font(roboto_font)?;

    let table = Table {
        columns,
        rows: actual_rows,
        style: TableStyle {
            text: TextStyle::default()
                .with_font(roboto)
                .with_font_size(15.0.pt()),
            cell_padding: Padding::all(5f32.pt()),
            outer: Some(GraphicStyle::stroke(BLACK_RGB, 1f32.pt())),
            ..Default::default()
        },
        new_page: |_| {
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
        },
    };

    let table_start = A4.landscape().height - 10f32.pt();

    let table_end = 10f32.pt();

    let page = PdfPage::new_from_page_size(A4.landscape());
    let page_rules = TablePageRules {
        page_size: A4.landscape(),
        table_start_y: Some(table_start),
        table_stop_y: Some(table_end),
        margin: Some(Margin::left_and_right(10f32.pt(), 10f32.pt())),
    };
    table.render(&mut doc, (page_rules, page))?;
    let pdf = doc.write_into_pdf_document_writer()?;
    let mut file = std::fs::File::create(destination_dir().join("table.pdf"))?;
    pdf.save(&mut file)?;

    Ok(())
}

#[test]
fn table_test_large_column_but_limited_space() -> anyhow::Result<()> {
    test_utils::init_logger();
    let columns: Vec<_> = vec![
        Column::from("Timestamp").with_max_width(TableColumnMaxWidth::Fixed(100f32.pt())),
        Column::from("Order Number"),
        Column::from("Customer Name"),
        Column::from("Order Type"),
        Column::from("Order Size"),
        Column::from("Work Order"),
        Column::from("Notes").with_min_width(TableColumnMinWidth::AutoFill),
    ];
    let even_row_style = RowStyle {
        graphic: GraphicStyle::fill(GRAY_RGB),
        ..Default::default()
    };
    let odd_row_style = RowStyle {
        graphic: GraphicStyle::fill(WHITE_RGB),
        ..Default::default()
    };
    let mut random = test_utils::test_rng();
    let now = test_utils::test_creation_date();
    let timestamp = now.to_string();
    let short_timestamp = now.strftime("%Y-%m-%d %H:%M").to_string();
    let mut actual_rows = Vec::new();
    for number in 0..50 {
        let location = if random.random_bool(0.5) {
            timestamp.clone()
        } else {
            short_timestamp.clone()
        };
        let order_number = format!("12345{}", number);
        let customer_name = format!("Customer {}", number);
        let order_type = format!("Type {}", number);
        let order_size = format!("Size {}", number);
        let work_order = format!("Work Order {}", number);
        let mut row = Row::from(vec![
            location.into(),
            order_number.into(),
            customer_name.into(),
            order_type.into(),
            order_size.into(),
            work_order.into(),
            TableValue::BlankSpace,
        ]);
        if number % 2 == 0 {
            row = row.with_style(even_row_style.clone());
        } else {
            row = row.with_style(odd_row_style.clone());
        }
        actual_rows.push(row);
    }
    let mut doc = PdfDocument::new("Table Test");
    test_utils::set_metadata_for_test(&mut doc);

    let roboto_font_reader =
        std::fs::File::open(fonts_dir().join("Roboto").join("Roboto-Regular.ttf"))?;
    let roboto_font = OwnedPdfTtfFont::new_from_reader(roboto_font_reader, 0)?;

    let roboto = doc.font_map().register_external_font(roboto_font)?;

    let table = Table {
        columns,
        rows: actual_rows,
        style: TableStyle {
            text: TextStyle::default()
                .with_font(roboto)
                .with_font_size(15.0.pt()),
            cell_padding: Padding::all(5f32.pt()),
            outer: Some(GraphicStyle::stroke(BLACK_RGB, 1f32.pt())),
            ..Default::default()
        },
        new_page: |_| {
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
        },
    };

    let table_start = A4.landscape().height - 10f32.pt();

    let table_end = 10f32.pt();

    let page = PdfPage::new_from_page_size(A4.landscape());
    let page_rules = TablePageRules {
        page_size: A4.landscape(),
        table_start_y: Some(table_start),
        table_stop_y: Some(table_end),
        margin: Some(Margin::left_and_right(10f32.pt(), 10f32.pt())),
    };
    table.render(&mut doc, (page_rules, page))?;
    let pdf = doc.write_into_pdf_document_writer()?;
    let mut file = std::fs::File::create(
        destination_dir().join("table_test_large_column_but_limited_space.pdf"),
    )?;
    pdf.save(&mut file)?;

    Ok(())
}

#[test]
fn cell_styles_layer_table_column_and_value() -> anyhow::Result<()> {
    use tux_pdf::{
        graphics::{GraphicItems, color::Color, size::Size},
        layouts::table::builder::{GridStyle, NewTableColumn, TableLayoutBuilder},
    };
    let red = Color::Rgb(tux_pdf::graphics::color::Rgb::new_no_profile(1.0, 0.0, 0.0));
    let column = |cell_style| NewTableColumn {
        initial_size: Size::new(20f32.pt(), 10f32.pt()),
        rules: Default::default(),
        cell_style,
    };
    let grid_style = GridStyle {
        cell: Some(GraphicStyle::stroke(BLACK_RGB, 1f32.pt())),
        ..Default::default()
    };
    let mut builder = TableLayoutBuilder::new(
        &TablePageRules::default(),
        grid_style,
        vec![column(Some(GraphicStyle::fill(GRAY_RGB))), column(None)],
        None,
    )?;
    let sizes = [Size::new(20f32.pt(), 10f32.pt()); 2];
    builder.next_row(
        &sizes,
        None,
        vec![None, Some(GraphicStyle::fill(red.clone()))],
    )?;
    let graphics = builder.build().table_graphics();

    let cell_styles: Vec<GraphicStyle> = graphics
        .items
        .iter()
        .filter_map(|item| match item {
            GraphicItems::Rectangle(rect) => rect.paint.style.clone(),
            _ => None,
        })
        .collect();
    // Header row: only the grid's cell style. Body row: column, then value styles layered on top.
    let header = GraphicStyle::stroke(BLACK_RGB, 1f32.pt());
    let mut column_cell = header.clone();
    column_cell.fill_color = Some(GRAY_RGB);
    let mut value_cell = header.clone();
    value_cell.fill_color = Some(red);
    assert_eq!(
        cell_styles,
        vec![header.clone(), header, column_cell, value_cell]
    );
    Ok(())
}
