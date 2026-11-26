use crate::{TuxPdfError, layouts::LayoutItemType};

use super::{HasPosition, PdfPosition, size::Size};

/// Blank space is good if you wanna leave a "text space" or writing space for later
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlankSpace {
    /// Size used by layouts when [`set_size`](Self::set_size) is `None`.
    pub min_size: Option<Size>,
    /// Largest size the space may take. Not used by the built-in layouts yet.
    pub max_size: Option<Size>,
    /// Exact size of the space. Takes priority over [`min_size`](Self::min_size).
    pub set_size: Option<Size>,
    /// Where the space is placed. Usually set by a layout.
    pub position: Option<PdfPosition>,
}

impl HasPosition for BlankSpace {
    fn position(&self) -> PdfPosition {
        self.position.unwrap_or_default()
    }

    fn set_position(&mut self, position: PdfPosition) {
        self.position = Some(position);
    }
}

impl LayoutItemType for BlankSpace {
    fn calculate_size(
        &mut self,
        _document: &crate::document::PdfDocument,
    ) -> Result<Size, TuxPdfError> {
        if let Some(size) = self.set_size {
            Ok(size)
        } else if let Some(size) = self.min_size {
            Ok(size)
        } else {
            Ok(Size::default())
        }
    }

    fn render<L: super::LayerType>(
        self,
        _: &crate::document::PdfDocument,
        _: &mut L,
    ) -> Result<(), TuxPdfError>
    where
        Self: Sized,
    {
        Ok(())
    }
}
