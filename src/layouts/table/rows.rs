use crate::{
    TuxPdfError,
    document::PdfDocument,
    graphics::{
        TextBlockContent, TextStyle,
        size::{RenderSize, Size},
    },
    layouts::table::builder::{GridStyleGroup, TableColumnMaxWidth, TableColumnMinWidth},
};

use super::{CellStyle, ColumnStyle, RowStyles};

/// A table column. Its header text forms the table's header row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Column {
    /// Text shown in the header row.
    pub header: TextBlockContent,
    /// Width limits and cell styling for this column.
    pub styles: Option<ColumnStyle>,
}
impl Column {
    /// Sets the [`CellStyle`] for this column's cells.
    pub fn with_cell_styles(mut self, styles: CellStyle) -> Self {
        if let Some(column_styles) = self.styles.as_mut() {
            column_styles.cell_styles = Some(styles);
        } else {
            self.styles = Some(ColumnStyle {
                cell_styles: Some(styles),
                ..Default::default()
            });
        }

        self
    }
    /// Caps the column width. Longer text in the column is wrapped to fit.
    pub fn with_max_width(mut self, max_width: TableColumnMaxWidth) -> Self {
        if let Some(column_styles) = self.styles.as_mut() {
            column_styles.max_width = Some(max_width);
        } else {
            self.styles = Some(ColumnStyle {
                max_width: Some(max_width),
                ..Default::default()
            });
        }
        self
    }
    /// Sets a minimum column width.
    pub fn with_min_width(mut self, min_width: TableColumnMinWidth) -> Self {
        if let Some(column_styles) = self.styles.as_mut() {
            column_styles.min_width = Some(min_width);
        } else {
            self.styles = Some(ColumnStyle {
                min_width: Some(min_width),
                ..Default::default()
            });
        }
        self
    }
}

impl<T> From<T> for Column
where
    T: Into<TextBlockContent>,
{
    fn from(header: T) -> Self {
        Self {
            header: header.into(),
            ..Default::default()
        }
    }
}

/// The content of a single table cell.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum TableValue {
    /// Text content.
    Text(TextBlockContent),
    /// An empty cell.
    #[default]
    BlankSpace,
}
impl<T> From<T> for TableValue
where
    T: Into<TextBlockContent>,
{
    fn from(header: T) -> Self {
        Self::Text(header.into())
    }
}
impl From<()> for TableValue {
    fn from(_: ()) -> Self {
        Self::BlankSpace
    }
}
/// A cell value with an optional per-cell style.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableValueWithStyle {
    /// The cell content.
    pub value: TableValue,
    /// Style for this cell only. See the note on [`CellStyle`] about current support.
    pub style: Option<CellStyle>,
}

impl<T> From<T> for TableValueWithStyle
where
    T: Into<TableValue>,
{
    fn from(value: T) -> Self {
        Self {
            value: value.into(),
            style: None,
        }
    }
}

/// A body row of a [`Table`](super::Table).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    /// One value per column, in column order.
    pub values: Vec<TableValueWithStyle>,
    /// Override the default styles for this row
    pub styles: Option<RowStyles>,
}
impl Row {
    /// Adds styles to the row
    pub fn with_styles(mut self, styles: RowStyles) -> Self {
        self.styles = Some(styles);
        self
    }
    /// Get the number of columns in the row
    pub fn number_of_columns(&self) -> usize {
        self.values.len()
    }
    /// Measures each cell in the row, in column order.
    ///
    /// # Errors
    /// Returns an error if a cell's font is not registered on `document`.
    ///
    /// # Panics
    /// Does not panic in practice. The only `unwrap` is on measuring a blank cell, which
    /// cannot fail.
    pub fn calculate_sizes(
        &self,
        document: &PdfDocument,
        default_text_style: &TextStyle,
    ) -> Result<Vec<Size>, TuxPdfError> {
        self.values
            .iter()
            .map(|value| match &value.value {
                TableValue::Text(text) => (*text).render_size(document, default_text_style),
                TableValue::BlankSpace => Ok(().render_size(document, &()).unwrap()),
            })
            .collect()
    }
    pub(crate) fn grid_row_styles(&self) -> Option<GridStyleGroup> {
        self.styles.as_ref().map(|styles| styles.into())
    }
}
impl<T> From<Vec<T>> for Row
where
    T: Into<TableValue>,
{
    fn from(values: Vec<T>) -> Self {
        Self {
            values: values
                .into_iter()
                .map(Into::into)
                .map(|value| TableValueWithStyle { value, style: None })
                .collect(),
            styles: None,
        }
    }
}
