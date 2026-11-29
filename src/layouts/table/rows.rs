use crate::{
    TuxPdfError,
    document::PdfDocument,
    graphics::{
        GraphicStyle, TextBlockContent, TextStyle,
        size::{RenderSize, Size},
    },
    layouts::table::builder::{TableColumnMaxWidth, TableColumnMinWidth},
};

use super::{ColumnStyle, RowStyle};

/// A table column. Its header text forms the table's header row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Column {
    /// Text shown in the header row.
    pub header: TextBlockContent,
    /// Width limits and cell styling for this column.
    pub style: Option<ColumnStyle>,
}
impl Column {
    fn style_mut(&mut self) -> &mut ColumnStyle {
        self.style.get_or_insert_with(ColumnStyle::default)
    }
    /// Sets the style of this column's body cells.
    pub fn with_cell_style(mut self, style: GraphicStyle) -> Self {
        self.style_mut().cell = Some(style);
        self
    }
    /// Caps the column width. Longer text in the column is wrapped to fit.
    pub fn with_max_width(mut self, max_width: TableColumnMaxWidth) -> Self {
        self.style_mut().max_width = Some(max_width);
        self
    }
    /// Sets a minimum column width.
    pub fn with_min_width(mut self, min_width: TableColumnMinWidth) -> Self {
        self.style_mut().min_width = Some(min_width);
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
    /// Layered over the column's cell style for this cell only.
    pub style: Option<GraphicStyle>,
}
impl TableValueWithStyle {
    /// Sets the style for this cell.
    pub fn with_style(mut self, style: GraphicStyle) -> Self {
        self.style = Some(style);
        self
    }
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
    /// Layered over the table's row defaults for this row.
    pub style: Option<RowStyle>,
}
impl Row {
    /// Sets the style of the row.
    pub fn with_style(mut self, style: RowStyle) -> Self {
        self.style = Some(style);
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
    pub(crate) fn cell_styles(&self) -> Vec<Option<GraphicStyle>> {
        self.values
            .iter()
            .map(|value| value.style.clone())
            .collect()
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
            style: None,
        }
    }
}
