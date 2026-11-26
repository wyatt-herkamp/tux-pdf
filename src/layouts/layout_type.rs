use crate::{
    TuxPdfError,
    document::PdfDocument,
    graphics::{
        BlankSpace, HasPosition, LayerType, PdfPosition, TextBlock, image::PdfImage, size::Size,
    },
    units::Pt,
};

use super::LayoutError;
/// A layout item is a item that lives within a layout
pub trait LayoutItemType: HasPosition {
    /// Minimum size of the layout item if it has one
    fn min_size(&self) -> Option<Size<Option<Pt>>> {
        None
    }
    /// Set the minimum size of the layout item
    ///
    /// # Errors
    /// The default implementation returns [`LayoutError::UnableToResize`].
    fn set_min_size(&mut self, _size: Size<Option<Pt>>) -> Result<(), TuxPdfError> {
        Err(LayoutError::UnableToResize.into())
    }

    /// Maximum size of the layout item if it has one
    fn max_size(&self) -> Option<Size<Option<Pt>>> {
        None
    }
    /// Set the maximum size of the layout item
    ///
    /// # Errors
    /// The default implementation returns [`LayoutError::UnableToResize`].
    fn set_max_size(&mut self, _size: Size<Option<Pt>>) -> Result<(), TuxPdfError> {
        Err(LayoutError::UnableToResize.into())
    }
    /// Can the layout item be resized?
    fn can_resize(&self) -> bool {
        false
    }

    /// Resizes the item. Only meaningful when [`can_resize`](Self::can_resize) returns `true`.
    ///
    /// # Errors
    /// The default implementation returns [`LayoutError::UnableToResize`].
    fn resize(&mut self, _new_size: Size<Option<Pt>>) -> Result<(), TuxPdfError> {
        Err(LayoutError::UnableToResize.into())
    }
    /// Measures the item as it will be rendered.
    ///
    /// # Errors
    /// Returns an error if the size cannot be measured, for example when the item's font
    /// is not registered on `document`.
    fn calculate_size(&mut self, document: &PdfDocument) -> Result<Size, TuxPdfError>;
    /// Renders the item onto `page` at its current position.
    ///
    /// # Errors
    /// Returns an error if the item cannot be rendered, for example when a resource it
    /// references is not registered on `document`.
    fn render<L: LayerType>(self, document: &PdfDocument, page: &mut L) -> Result<(), TuxPdfError>
    where
        Self: Sized;
}
/// A layout item is a single item that can be placed on a page
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutItem {
    /// A nested flex or grid layout.
    #[cfg(feature = "taffy")]
    TaffyLayout(Box<super::taffy_layout::PdfTaffyLayout>),
    /// A block of text.
    Text(TextBlock),
    /// An image.
    Image(PdfImage),
    /// Empty space that takes up room in the layout.
    BlankSpace(BlankSpace),
}
macro_rules! from {
    (
        $(
            $type:ty => $variant:ident
         ),*
    ) => {
        $(
            impl From<$type> for LayoutItem {
                fn from(item: $type) -> Self {
                    LayoutItem::$variant(item)
                }
            }
        )*
    };
    (
        $(
            $type:ty => boxed($variant:ident),
         )*
    ) => {
        $(
            impl From<$type> for LayoutItem {
                fn from(item: $type) -> Self {
                    LayoutItem::$variant(Box::new(item))
                }
            }
            from! {
                Box<$type> => $variant
            }
        )*
    };
}
from! {
    TextBlock => Text,
    PdfImage => Image,
    BlankSpace => BlankSpace
}
#[cfg(feature = "taffy")]
from! {
    super::taffy_layout::PdfTaffyLayout => boxed(TaffyLayout),
}

impl HasPosition for LayoutItem {
    fn position(&self) -> PdfPosition {
        match self {
            LayoutItem::Text(text) => text.position(),
            LayoutItem::Image(image) => image.position(),
            LayoutItem::BlankSpace(blank_space) => blank_space.position(),
            #[cfg(feature = "taffy")]
            LayoutItem::TaffyLayout(layout) => layout.position(),
        }
    }

    fn set_position(&mut self, position: PdfPosition) {
        match self {
            LayoutItem::Text(text) => text.set_position(position),
            LayoutItem::Image(image) => image.set_position(position),
            LayoutItem::BlankSpace(blank_space) => blank_space.set_position(position),
            #[cfg(feature = "taffy")]
            LayoutItem::TaffyLayout(layout) => layout.set_position(position),
        }
    }
}
impl LayoutItemType for LayoutItem {
    fn calculate_size(&mut self, document: &PdfDocument) -> Result<Size, TuxPdfError> {
        match self {
            LayoutItem::Text(text) => text.calculate_size(document),
            LayoutItem::Image(image) => image.calculate_size(document),
            LayoutItem::BlankSpace(bs) => bs.calculate_size(document),
            #[cfg(feature = "taffy")]
            LayoutItem::TaffyLayout(layout) => layout.calculate_size(document),
        }
    }

    fn render<L: LayerType>(self, document: &PdfDocument, page: &mut L) -> Result<(), TuxPdfError>
    where
        Self: Sized,
    {
        match self {
            LayoutItem::Text(text) => text.render(document, page),
            LayoutItem::Image(image) => image.render(document, page),
            LayoutItem::BlankSpace(bs) => bs.render(document, page),
            #[cfg(feature = "taffy")]
            LayoutItem::TaffyLayout(layout) => layout.render(document, page),
        }
    }
}
