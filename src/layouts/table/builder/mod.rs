mod builder_internal;

pub use builder_internal::*;
use tracing::{debug, error};
pub use types::*;

use crate::{
    graphics::{
        GraphicItems, GraphicStyle, GraphicsGroup, PdfPosition, primitives::PaintMode,
        shapes::PaintedRect, size::Size,
    },
    utils::{IsEmpty, Merge},
};
mod types;
/// Iterates over the rows of a [`TableLayout`], header row first.
pub struct TableRowPlacementIter<'a> {
    table_rect: &'a TableLayout,
    current_row: usize,
}
impl<'a> Iterator for TableRowPlacementIter<'a> {
    type Item = TableColumnPlacementIter<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_row >= self.table_rect.rows.len() {
            return None;
        }
        let column_locations = TableColumnPlacementIter {
            table_rect: self.table_rect,
            row: self.current_row,
            current_column: 0,
        };
        self.current_row += 1;
        Some(column_locations)
    }
}
/// Yields the content position of each cell in a single row, in column order.
pub struct TableColumnPlacementIter<'a> {
    table_rect: &'a TableLayout,
    row: usize,
    current_column: usize,
}
impl Iterator for TableColumnPlacementIter<'_> {
    type Item = PdfPosition;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_column >= self.table_rect.columns.len() {
            return None;
        }
        let column = &self.table_rect.columns[self.current_column];
        let row = &self.table_rect.rows[self.row];
        let result = PdfPosition {
            x: column.content_x,
            y: row.content_y,
        };

        self.current_column += 1;
        Some(result)
    }
}

/// A per table representation of the table
///
/// A new one these must be created for each page
#[derive(Debug, Clone, PartialEq)]
pub struct TableLayout {
    pub(crate) final_size: Size,
    pub(crate) start: PdfPosition,
    pub(crate) style: GridStyle,
    pub(crate) rows: Vec<TableRow>,
    pub(crate) columns: Vec<GridColumn>,
}
impl TableLayout {
    /// Gets the column location for a row and column
    pub fn get_cell_location(&self, row: usize, column: usize) -> Option<PdfPosition> {
        if row >= self.rows.len() {
            error!("Row {} is out of bounds", row);
            return None;
        }
        if column >= self.columns.len() {
            error!("Column {} is out of bounds", column);
            return None;
        }
        let x = self.columns[column].content_x;
        let y = self.rows[row].content_y;

        Some(PdfPosition { x, y })
    }

    /// Iterates over each row's cell content positions, header row first.
    pub fn row_iter(&self) -> TableRowPlacementIter<'_> {
        TableRowPlacementIter {
            table_rect: self,
            current_row: 0,
        }
    }
    fn table_outline(&self) -> Option<GraphicItems> {
        let style = self.style.outer.clone()?;
        let position = PdfPosition {
            x: self.start.x,
            y: self.start.y - self.final_size.height,
        };
        // A style with only a width still draws the border in the current stroke color.
        let paint_mode = style.paint_mode().unwrap_or(PaintMode::Stroke);
        let outline = PaintedRect {
            position,
            size: self.final_size,
            paint_mode: Some(paint_mode),
            style: Some(style),
            ..Default::default()
        };
        debug!(?outline, "Rendering Table Outline");
        Some(outline.into())
    }

    fn rows(&self) -> Vec<GraphicItems> {
        let mut rows = Vec::new();
        for row in &self.rows {
            let style = match (&self.style.row, &row.style) {
                (Some(base), Some(row_style)) => base.merge_into_new(row_style),
                (Some(style), None) | (None, Some(style)) => style.clone(),
                (None, None) => continue,
            };
            let row_rect = PaintedRect {
                position: PdfPosition {
                    x: self.start.x,
                    y: row.border_line_y,
                },
                size: Size {
                    width: self.final_size.width,
                    height: row.height,
                },
                style: Some(style),
                ..Default::default()
            };
            debug!(?row_rect, "Rendering Row");
            rows.push(row_rect.into());
        }
        rows
    }

    /// The style of one cell: the grid's cell style, then the column's, then the cell's own.
    ///
    /// The header row (row 0) only uses the grid's cell style.
    fn cell_style(&self, row_index: usize, column_index: usize) -> Option<GraphicStyle> {
        let mut style = self.style.cell.clone().unwrap_or_default();
        if row_index > 0 {
            style.merge_with_option(self.columns[column_index].cell_style.clone());
            style.merge_with_option(
                self.rows[row_index]
                    .cell_styles
                    .get(column_index)
                    .cloned()
                    .flatten(),
            );
        }
        (!style.is_empty()).then_some(style)
    }

    fn cells(&self) -> Vec<GraphicItems> {
        let mut cells = Vec::new();
        for (row_index, row) in self.rows.iter().enumerate() {
            for (column_index, column) in self.columns.iter().enumerate() {
                let Some(style) = self.cell_style(row_index, column_index) else {
                    continue;
                };
                let paint_mode = style.paint_mode().unwrap_or(PaintMode::Stroke);
                let cell = PaintedRect {
                    position: PdfPosition {
                        x: column.x,
                        y: row.border_line_y,
                    },
                    size: Size {
                        width: column.width,
                        height: row.height,
                    },
                    paint_mode: Some(paint_mode),
                    style: Some(style),
                    ..Default::default()
                };
                cells.push(cell.into());
            }
        }
        cells
    }
    /// Creates the Graphics to render the table
    ///
    /// Such as Backgrounds and borders, and other lines
    pub fn table_graphics(&self) -> GraphicsGroup {
        let mut lines: Vec<GraphicItems> = self.rows();
        lines.extend(self.cells());
        lines.extend(self.table_outline());

        GraphicsGroup {
            style: None,
            items: lines,
            ..Default::default()
        }
    }
}
