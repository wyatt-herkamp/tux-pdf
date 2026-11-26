use std::{borrow::Cow, mem};

use crate::{
    TuxPdfError,
    document::PdfDocument,
    graphics::{
        LayerType, Margin, TextBlock, TextStyle,
        size::{RenderSize, Size},
    },
    page::{PdfPage, page_sizes::A4},
    units::Pt,
    utils::Merge,
};
/// The grid layout engine behind [`Table`], plus column and border styling types.
pub mod builder;
mod style;
use builder::{GridStyleGroup, TableColumnMaxWidth, TableLayout};
pub use style::*;
mod rows;

use crate::layouts::table::builder::{
    GridColumnRules, GridStyles, NewTableColumn, TableLayoutBuilder,
};
pub use rows::*;
use thiserror::Error;
use tracing::{Level, debug, info};

/// Errors from building or rendering a [`Table`].
#[derive(Debug, Clone, PartialEq, Error)]
pub enum TableError {
    /// A row is wider than the space available to the table.
    #[error("Row is too wide for the table")]
    RowTooWide,
    /// A row has a different number of values than the table has columns.
    #[error("Number of Columns and Values do not match expected {columns} got {values}")]
    ColumnValueMismatch {
        /// Number of columns in the table.
        columns: usize,
        /// Number of values in the offending row.
        values: usize,
        /// Index of the offending row, if known.
        in_row: Option<usize>,
    },
    /// The header row does not fit in the space given by [`TablePageRules`].
    #[error("Header row is too wide for the table")]
    HeaderDoesNotFit,
    /// A row was added to the layout builder before its columns were set up.
    #[error("Columns have not been initialized")]
    GridBuilderColumnsNotInitialized,
    /// More than one column uses [`TableColumnMinWidth::AutoFill`](builder::TableColumnMinWidth::AutoFill).
    #[error("A Grid can only have at max 1 autofill columns")]
    MultipleAutoFillColumns,

    /// The table ran out of room and its [`NewPageFn`] refused to create another page.
    #[error("Table is not allowed to create more pages")]
    NoNewPageAllowed,
}

/// Where a table may be drawn on a page.
///
/// Y coordinates follow PDF convention: `0` is the bottom of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct TablePageRules {
    /// Size of the page the table is drawn on.
    pub page_size: Size,
    /// Y coordinate of the table's top edge. Defaults to the top of the page.
    pub table_start_y: Option<Pt>,
    /// Y coordinate below which no rows are placed. Defaults to the bottom of the page.
    pub table_stop_y: Option<Pt>,
    /// Horizontal page margin. Only the left and right values are used.
    pub margin: Option<Margin>,
}
impl Default for TablePageRules {
    fn default() -> Self {
        Self {
            page_size: A4,
            table_start_y: None,
            table_stop_y: None,
            margin: None,
        }
    }
}
/// Called when a table overflows its current page. Returns the next page and where on it the
/// table may continue.
///
/// The returned page is added to the document by [`Table::render`], so do not add it yourself.
pub type NewPageFn =
    fn(document: &mut PdfDocument) -> Result<(TablePageRules, PdfPage), TuxPdfError>;

/// The default [`NewPageFn`], which forbids the table from spanning more than one page.
///
/// # Errors
/// Always returns [`TableError::NoNewPageAllowed`].
pub fn no_new_page_allowed(_: &mut PdfDocument) -> Result<(TablePageRules, PdfPage), TuxPdfError> {
    Err(TableError::NoNewPageAllowed.into())
}

/// A table with a header row that breaks across pages as needed.
///
/// ```
/// use tux_pdf::{
///     document::{BuiltinFont, PdfDocument},
///     graphics::TextStyle,
///     layouts::table::{Column, Row, Table, TablePageRules, TableStyles},
///     page::{PdfPage, page_sizes::A4},
///     units::UnitType,
/// };
///
/// # fn main() -> tux_pdf::TuxPdfResult<()> {
/// let mut doc = PdfDocument::new("Orders");
/// let font_ref = doc.font_map().register_builtin_font(BuiltinFont::Helvetica);
///
/// let table = Table {
///     columns: vec![Column::from("Order"), Column::from("Customer")],
///     rows: vec![Row::from(vec!["1001", "Alice"])],
///     styles: TableStyles {
///         text_styles: TextStyle {
///             font_ref,
///             font_size: 12.0.pt(),
///             ..Default::default()
///         },
///         ..Default::default()
///     },
///     ..Default::default()
/// };
///
/// let rules = TablePageRules {
///     table_start_y: Some(A4.height - 20.0.pt()),
///     ..Default::default()
/// };
/// table.render(&mut doc, (rules, PdfPage::new_from_page_size(A4)))?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Table {
    /// Column definitions, which also supply the header row.
    pub columns: Vec<Column>,
    /// Body rows. Each row must have one value per column.
    pub rows: Vec<Row>,
    /// Styling for the whole table.
    pub styles: TableStyles,
    /// Supplies extra pages when the rows overflow. Defaults to [`no_new_page_allowed`].
    pub new_page: NewPageFn,
}
impl Default for Table {
    fn default() -> Self {
        Self {
            columns: Default::default(),
            rows: Default::default(),
            styles: Default::default(),
            new_page: no_new_page_allowed,
        }
    }
}
impl Table {
    /// Appends a column.
    pub fn add_column(&mut self, column: Column) {
        self.columns.push(column);
    }
    /// Appends a body row.
    pub fn add_row(&mut self, row: Row) {
        self.rows.push(row);
    }
    /// Number of columns.
    pub fn number_of_columns(&self) -> usize {
        self.columns.len()
    }
    /// Number of body rows, not counting the header.
    pub fn number_of_rows(&self) -> usize {
        self.rows.len()
    }
    /// Checks that every row has one value per column.
    ///
    /// # Errors
    /// Returns [`TableError::ColumnValueMismatch`] for the first row that does not match.
    pub fn validate(&self) -> Result<(), TableError> {
        let columns = self.number_of_columns();
        for (row_index, row) in self.rows.iter().enumerate() {
            let values = row.number_of_columns();
            if columns != values {
                return Err(TableError::ColumnValueMismatch {
                    columns,
                    values,
                    in_row: Some(row_index),
                });
            }
        }
        Ok(())
    }

    fn header_text_styles(&self) -> Cow<'_, TextStyle> {
        if let Some(header_text_style) = self
            .styles
            .header_styles
            .as_ref()
            .and_then(|style| style.text_style.as_ref())
        {
            header_text_style.merge_with_full(&self.styles.text_styles)
        } else {
            Cow::Borrowed(&self.styles.text_styles)
        }
    }
    fn size_of_header_columns(
        &self,
        document: &mut PdfDocument,
    ) -> Result<Vec<NewTableColumn>, TuxPdfError> {
        let style = self.header_text_styles();
        self.columns
            .iter()
            .map(|column| {
                let size = column.header.render_size(document, style.as_ref())?;
                let rules = GridColumnRules {
                    min_width: column.styles.as_ref().and_then(|s| s.min_width),
                    max_width: column.styles.as_ref().and_then(|s| s.max_width),
                };
                Ok(NewTableColumn {
                    initial_size: size,
                    rules,
                })
            })
            .collect()
    }
    fn prepare_content(
        &mut self,
        document: &mut PdfDocument,
        available_size: Size,
    ) -> Result<(), TuxPdfError> {
        let header_text_styles: TextStyle = self.header_text_styles().into_owned();

        for (column_index, column) in self.columns.iter_mut().enumerate() {
            if let Some(max_width) = column.styles.as_ref().and_then(|s| s.max_width) {
                let max_width = match max_width {
                    TableColumnMaxWidth::Fixed(pt) => pt,
                    TableColumnMaxWidth::Percentage(percentage) => {
                        available_size.width * percentage
                    }
                };
                column
                    .header
                    .apply_max_width(max_width, document, &header_text_styles)?;

                for row in self.rows.iter_mut() {
                    let value = row.values.get_mut(column_index).unwrap();
                    #[allow(clippy::single_match)]
                    match &mut value.value {
                        TableValue::Text(text) => {
                            text.apply_max_width(max_width, document, &self.styles.text_styles)?;
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
    fn build_pages(
        &mut self,
        document: &mut PdfDocument,
        first_page: (TablePageRules, PdfPage),
    ) -> Result<Vec<InternalTablePage>, TuxPdfError> {
        let mut pages = Vec::with_capacity(1);
        let mut page = first_page.1;
        let header_row_as_column_group: Option<GridStyleGroup> =
            self.styles.header_styles.as_ref().map(|s| s.into());
        let header_row_styles = self
            .styles
            .row_styles
            .merge_with_option_into_new(header_row_as_column_group);
        let grid_styles = GridStyles {
            cell_content_padding: self.styles.cell_content_padding,
            outer_styles: self.styles.outer_styles.clone(),
            row_styles: None,
            cell_styles: self.styles.cell_styles.clone(),
        };
        // Initialize the first grid builder
        let column_sizes = self.size_of_header_columns(document)?;

        let mut grid_builder = TableLayoutBuilder::new(
            &first_page.0,
            grid_styles.clone(),
            column_sizes,
            Some(header_row_styles.clone()),
        )?;

        self.prepare_content(document, grid_builder.available_size())?;
        info!(?grid_builder);
        let mut rows = Vec::with_capacity(5);

        for row in mem::take(&mut self.rows).into_iter() {
            let column_sizes = row.calculate_sizes(document, &self.styles.text_styles)?;
            let grid_styling: GridStyleGroup = self
                .styles
                .row_styles
                .merge_with_option_into_new(row.grid_row_styles());

            debug!(?grid_styling, "Row Styling");

            if !grid_builder.next_row(&column_sizes, Some(grid_styling.clone()))? {
                pages.push(InternalTablePage {
                    page,
                    rows: mem::take(&mut rows),
                    grid_layout: grid_builder.build(),
                });
                let (page_rules, new_page) = (self.new_page)(document)?;

                let header_column_sizes = self.size_of_header_columns(document)?;

                grid_builder = TableLayoutBuilder::new(
                    &page_rules,
                    grid_styles.clone(),
                    header_column_sizes,
                    Some(header_row_styles.clone()),
                )?;
                grid_builder.next_row(&column_sizes, Some(grid_styling))?;
                page = new_page;
            }
            rows.push(row);
        }
        let grid = grid_builder.build();

        pages.push(InternalTablePage {
            page,
            rows,
            grid_layout: grid,
        });
        Ok(pages)
    }
    /// Lays out the table, starting on `first_page`, and adds every page it uses to `document`.
    ///
    /// # Errors
    /// - [`TableError::ColumnValueMismatch`] if a row fails [`validate`](Self::validate).
    /// - [`TableError::HeaderDoesNotFit`] or [`TableError::RowTooWide`] if content does not fit.
    /// - Whatever [`new_page`](Self::new_page) returns, such as
    ///   [`TableError::NoNewPageAllowed`] from the default.
    /// - An error if a font in the table styles is not registered on `document`.
    ///
    /// # Panics
    /// Panics if a row has fewer values than there are columns with a `max_width`. This
    /// cannot happen once [`validate`](Self::validate) passes, which `render` checks first.
    pub fn render(
        mut self,
        document: &mut PdfDocument,
        first_page: (TablePageRules, PdfPage),
    ) -> Result<(), TuxPdfError> {
        self.validate()?;
        let pages = self.build_pages(document, first_page)?;
        for table_page in pages {
            let InternalTablePage {
                mut page,
                rows,
                grid_layout,
            } = table_page;
            // Todo: Use actual styles
            let graphics_items = grid_layout.table_graphics();
            if tracing::enabled!(Level::TRACE) {
                tracing::trace!(?graphics_items);
            }
            page.add_to_layer(graphics_items)?;
            let mut row_iter = grid_layout.row_iter();
            {
                // Render head row
                let header_row_locations = row_iter.next().unwrap();
                let header_styles = self.header_text_styles();

                for text in
                    self.columns
                        .iter()
                        .zip(header_row_locations)
                        .map(|(column, location)| TextBlock {
                            content: column.header.clone(),
                            position: location,
                            style: header_styles.clone().into_owned(),
                            draw_as_lines: false,
                        })
                {
                    page.add_to_layer(text)?;
                }
            }
            for (row, locations) in rows.into_iter().zip(row_iter) {
                let row_text_style = if let Some(styles) = row.styles.and_then(|s| s.text_style) {
                    styles
                        .merge_with_full(&self.styles.text_styles)
                        .into_owned()
                } else {
                    self.styles.text_styles.clone()
                };
                for (column, location) in row.values.into_iter().zip(locations) {
                    #[allow(clippy::single_match)]
                    match column.value {
                        TableValue::Text(value) => {
                            let text = TextBlock {
                                content: value,
                                position: location,
                                style: row_text_style.clone(),
                                draw_as_lines: false,
                            };
                            page.add_to_layer(text)?;
                        }
                        _ => {}
                    }
                }
            }
            document.add_page(page);
        }

        Ok(())
    }
}

struct InternalTablePage {
    page: PdfPage,
    rows: Vec<Row>,
    grid_layout: TableLayout,
}
