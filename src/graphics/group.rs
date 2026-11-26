use derive_more::derive::From;

use crate::{TuxPdfError, document::PdfResources};

use super::{
    GraphicStyles, OperationKeys, OperationWriter, PdfObject, PdfObjectType,
    primitives::{Line, StraightLine},
    shapes::{OutlineRect, PaintedRect},
};

/// By default every graphic item you add to be rendered will end with a call to restore the graphics state.
///
/// By putting them all in a graphics group, you can avoid this by calling `restore` only once at the end of the group.
/// allowing them to share the same graphics state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphicsGroup {
    /// Styles applied once at the start of the group and shared by every item.
    pub styles: Option<GraphicStyles>,
    /// The items to draw, in order.
    pub items: Vec<GraphicItems>,
    /// If set, the group is wrapped in a marked-content section with this name.
    pub section_name: Option<String>,
}
impl<Item, Iter> From<Iter> for GraphicsGroup
where
    Iter: Iterator<Item = Item>,
    Item: Into<GraphicItems>,
{
    fn from(group: Iter) -> Self {
        Self {
            styles: None,
            items: group.map(|item| item.into()).collect(),
            section_name: None,
        }
    }
}

impl GraphicsGroup {
    /// Creates an empty group with no styles.
    pub fn new() -> Self {
        Self::default()
    }
    /// Appends every item from the iterator.
    pub fn add_from_iter<Item, Iter>(&mut self, group: Iter)
    where
        Iter: Iterator<Item = Item>,
        Item: Into<GraphicItems>,
    {
        self.items.reserve(group.size_hint().0);
        for item in group {
            self.add_item(item.into());
        }
    }
    /// Sets the styles shared by every item in the group.
    pub fn with_styles(mut self, styles: GraphicStyles) -> Self {
        self.styles = Some(styles);
        self
    }
    /// Appends one item.
    pub fn add_item<I>(&mut self, item: I)
    where
        I: Into<GraphicItems>,
    {
        self.items.push(item.into());
    }
}
impl PdfObjectType for GraphicsGroup {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        let marked_session = if let Some(name) = self.section_name {
            writer.begin_marked_content(name);
            true
        } else {
            false
        };
        writer.add_operation(OperationKeys::SaveGraphicsState, vec![]);
        if let Some(styles) = self.styles {
            styles.write(resources, writer)?;
        }
        for item in self.items {
            writer.add_operation(OperationKeys::SaveGraphicsState, vec![]);
            item.write(resources, writer)?;
            writer.add_operation(OperationKeys::RestoreGraphicsState, vec![]);
        }
        writer.add_operation(OperationKeys::RestoreGraphicsState, vec![]);
        if marked_session {
            writer.end_section();
        }
        Ok(())
    }
}

/// A vector graphic that can be drawn on a page or placed in a [`GraphicsGroup`].
#[derive(Debug, Clone, PartialEq, From)]
pub enum GraphicItems {
    /// A line made of straight segments.
    StraightLine(StraightLine),
    /// A line that can contain Bézier curves.
    Line(Line),
    /// A filled and/or stroked rectangle.
    Rectangle(PaintedRect),
    /// A stroked rectangle outline.
    OutlineRectangle(OutlineRect),
    /// A nested group.
    Group(GraphicsGroup),
}

impl<I> From<I> for PdfObject
where
    I: Into<GraphicItems>,
{
    fn from(item: I) -> Self {
        PdfObject::Graphics(item.into())
    }
}
impl PdfObjectType for GraphicItems {
    fn write(
        self,
        resources: &PdfResources,
        writer: &mut OperationWriter,
    ) -> Result<(), TuxPdfError> {
        match self {
            GraphicItems::StraightLine(line) => line.write(resources, writer),
            GraphicItems::Line(line) => line.write(resources, writer),
            GraphicItems::Rectangle(rect) => rect.write(resources, writer),
            GraphicItems::OutlineRectangle(rect) => rect.write(resources, writer),
            GraphicItems::Group(group) => group.write(resources, writer),
        }
    }
}
