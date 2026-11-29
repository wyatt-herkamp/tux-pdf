use crate::{
    graphics::{GraphicStyle, Merge, TextStyle, color::BLACK_RGB, styles::Padding},
    layouts::table::TableColumnMaxWidth,
    units::{Pt, UnitType},
};

use super::builder::TableColumnMinWidth;
/// Width limits and cell styling for a single table column.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColumnStyle {
    /// Will set the maximum width of the column
    pub max_width: Option<TableColumnMaxWidth>,
    /// Will set the minimum width of the column
    pub min_width: Option<TableColumnMinWidth>,
    /// Layered over [`TableStyle::cell`] for this column's body cells.
    pub cell: Option<GraphicStyle>,
}
/// Styling applied to an entire row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RowStyle {
    /// Layered over [`TableStyle::text`].
    pub text: Option<TextStyle>,
    /// Layered over [`TableStyle::row`] for the row's background and border.
    pub graphic: GraphicStyle,
}
impl Merge for RowStyle {
    fn merge(&mut self, other: Self) {
        match (&mut self.text, other.text) {
            (Some(text), Some(other)) => text.merge(other),
            (text, other @ Some(_)) => *text = other,
            (_, None) => {}
        }
        self.graphic.merge(other.graphic);
    }
}

/// Styling for a whole [`Table`](super::Table).
///
/// Header, row, column, and cell styles are layered on top of these defaults with [`Merge`].
#[derive(Debug, Clone, PartialEq)]
pub struct TableStyle {
    /// Base text style for every cell.
    pub text: TextStyle,
    /// Layered over the row defaults for the header row.
    pub header: Option<RowStyle>,
    /// Background and border of every row. Defaults to a black border with no fill.
    pub row: GraphicStyle,
    /// Drawn around every cell. `None` draws no cell boxes unless a column or value sets one.
    pub cell: Option<GraphicStyle>,
    /// The border around the whole table.
    pub outer: Option<GraphicStyle>,
    /// The padding around the cell content
    ///
    /// Recommended to be at least 5pt in all directions
    pub cell_padding: Padding,
    /// If less than what is required it will be ignored.
    /// This is used if you want to have extra space
    pub min_row_height: Option<Pt>,
    /// If true then the header will be repeated on a new page
    pub repeat_header_on_new_page: bool,
}
impl TableStyle {
    pub(crate) fn header_text(&self) -> TextStyle {
        self.text
            .merge_with_option_into_new(self.header.as_ref().and_then(|header| header.text.clone()))
    }
    pub(crate) fn header_row(&self) -> GraphicStyle {
        self.row
            .merge_with_option_into_new(self.header.as_ref().map(|header| header.graphic.clone()))
    }
}
impl Default for TableStyle {
    fn default() -> Self {
        Self {
            header: None,
            text: Default::default(),
            cell_padding: Padding::all(5f32.pt()),
            outer: Some(GraphicStyle::stroke(BLACK_RGB, 1f32.pt())),
            row: GraphicStyle::stroke(BLACK_RGB, 1f32.pt()),
            repeat_header_on_new_page: true,
            cell: None,
            min_row_height: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TableStyle;

    #[test]
    fn default_rows_have_no_fill() {
        assert_eq!(TableStyle::default().row.fill_color, None);
    }
}
