use derive_more::derive::From;

use crate::{
    graphics::{
        GraphicStyles, color::Color, shapes::RectangleStyleType, size::Size, styles::Padding,
    },
    units::Pt,
    utils::{IsEmpty, Merge},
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
}

/// Fill and outline styling for a grid cell.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridCellStylingRules {
    /// Background color of the cell.
    pub fill_color: Option<Color>,
    /// Color of the cell outline.
    pub outline_color: Option<Color>,
    /// Width of the cell outline.
    pub outline_width: Option<Pt>,
}
/// A row in the table
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct GridBuilderRow {
    pub y: Pt,
    pub content_start_y: Pt,
    pub height: Pt,
    pub styles: Option<GridStyleGroup>,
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
    /// Styling for this row.
    pub styles: Option<GridStyleGroup>,
}
/// A new Grid Column based on the the size of the column header text
#[derive(Debug, Clone, PartialEq)]
pub struct NewTableColumn {
    /// Measured size of the header text.
    pub initial_size: Size,
    /// Width constraints for the column.
    pub rules: GridColumnRules,
}
/// Border and background styling for part of a table grid.
///
/// Unset fields are inherited when groups are merged.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridStyleGroup {
    /// Color of the border lines.
    pub border_color: Option<Color>,
    /// Width of the border lines.
    pub border_width: Option<Pt>,
    /// Background fill color.
    pub background_color: Option<Color>,
}
impl IsEmpty for GridStyleGroup {
    fn is_empty(&self) -> bool {
        self.border_color.is_none()
            && self.border_width.is_none()
            && self.background_color.is_none()
    }
}
impl Merge for GridStyleGroup {
    fn merge(&mut self, other: Self) {
        if let Some(border_color) = other.border_color {
            self.border_color = Some(border_color);
        }
        if let Some(border_width) = other.border_width {
            self.border_width = Some(border_width);
        }
        if let Some(background_color) = other.background_color {
            self.background_color = Some(background_color);
        }
    }
}

/// Styling used by a [`TableLayoutBuilder`](super::TableLayoutBuilder).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridStyles {
    /// Padding between a cell's border and its content.
    pub cell_content_padding: Padding,
    /// The outermost object styles.So the lines around the table
    pub outer_styles: Option<GridStyleGroup>,
    /// The styles for the cells
    pub cell_styles: Option<GridStyleGroup>,
    /// The styles for the rows
    pub row_styles: Option<GridStyleGroup>,
}
impl From<GridStyleGroup> for GraphicStyles {
    fn from(value: GridStyleGroup) -> Self {
        Self {
            line_width: value.border_width,
            dash: None,
            fill_color: value.background_color,
            outline_color: value.border_color,
        }
    }
}
impl From<&GridStyleGroup> for GraphicStyles {
    fn from(value: &GridStyleGroup) -> Self {
        Self {
            line_width: value.border_width,
            dash: None,
            fill_color: value.background_color.clone(),
            outline_color: value.border_color.clone(),
        }
    }
}

impl RectangleStyleType for GridStyleGroup {
    fn has_fill_color(&self) -> bool {
        self.background_color.is_some()
    }

    fn has_outline_color(&self) -> bool {
        self.border_color.is_some()
    }
}
