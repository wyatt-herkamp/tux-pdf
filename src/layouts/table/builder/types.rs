use derive_more::derive::From;

use crate::{
    graphics::{GraphicStyle, size::Size, styles::Padding},
    units::Pt,
};

/// The minimum width of a table column.
///
/// A minimum smaller than the column's measured content is ignored.
#[derive(Debug, Clone, Copy, PartialEq, From)]
pub enum TableColumnMinWidth {
    /// The column width is fixed and will not be recalculated
    Fixed(Pt),
    /// A fraction of the table's total width, where `0.25` means 25%.
    Percentage(f32),
    /// The column width set to the whatever is left after the other columns have been calculated
    /// Good for a notes column
    ///
    /// You are limited to one column with this setting
    AutoFill,
}
/// The maximum width of a table column. Text wider than this is wrapped.
#[derive(Debug, Clone, Copy, PartialEq, From)]
pub enum TableColumnMaxWidth {
    /// The column width is fixed and will not be recalculated
    Fixed(Pt),
    /// A fraction of the available width, where `0.25` means 25%.
    Percentage(f32),
}
/// Width constraints for one column of a [`TableLayoutBuilder`](super::TableLayoutBuilder).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridColumnRules {
    /// Minimum column width.
    pub min_width: Option<TableColumnMinWidth>,
    /// Maximum column width.
    pub max_width: Option<TableColumnMaxWidth>,
}
/// A column in the table
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct GridBuilderColumn {
    pub width: Pt,
    pub x: Pt,
    pub rules: GridColumnRules,
    pub cell_style: Option<GraphicStyle>,
}
/// The final placement of a column in a [`TableLayout`](super::TableLayout).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridColumn {
    /// Total column width, including cell padding.
    pub width: Pt,
    /// Column width without horizontal cell padding.
    pub width_no_padding: Pt,
    /// X coordinate of the column's left edge.
    pub x: Pt,
    /// X coordinate where cell content starts.
    pub content_x: Pt,
    /// X coordinate of the column's border line.
    pub border_line_x: Pt,
    /// Layered over [`GridStyle::cell`] for this column's body cells.
    pub cell_style: Option<GraphicStyle>,
}

/// A row in the table
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct GridBuilderRow {
    pub y: Pt,
    pub content_start_y: Pt,
    pub height: Pt,
    pub style: Option<GraphicStyle>,
    pub cell_styles: Vec<Option<GraphicStyle>>,
}
/// The final placement of a row in a [`TableLayout`](super::TableLayout).
#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    /// Y coordinate where cell content starts.
    pub content_y: Pt,
    /// Y coordinate of the row's border line.
    pub border_line_y: Pt,
    /// Row height, including vertical cell padding.
    pub height: Pt,
    /// Background and border of this row.
    pub style: Option<GraphicStyle>,
    /// Per-cell styles, in column order. Missing entries have no style of their own.
    pub cell_styles: Vec<Option<GraphicStyle>>,
}
/// A new Grid Column based on the the size of the column header text
#[derive(Debug, Clone, PartialEq)]
pub struct NewTableColumn {
    /// Measured size of the header text.
    pub initial_size: Size,
    /// Width constraints for the column.
    pub rules: GridColumnRules,
    /// Layered over [`GridStyle::cell`] for this column's body cells.
    pub cell_style: Option<GraphicStyle>,
}
/// Styling used by a [`TableLayoutBuilder`](super::TableLayoutBuilder).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridStyle {
    /// Padding between a cell's border and its content.
    pub cell_padding: Padding,
    /// The border around the whole table.
    pub outer: Option<GraphicStyle>,
    /// Drawn around every cell.
    pub cell: Option<GraphicStyle>,
    /// Layered under each row's own style.
    pub row: Option<GraphicStyle>,
}
