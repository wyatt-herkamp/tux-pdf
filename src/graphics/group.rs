use derive_more::derive::From;

use crate::{TuxPdfError, document::PdfResources};

use super::{
    GraphicStyle, OperationKeys, OperationWriter, PdfObject, PdfObjectType,
    primitives::{Line, StraightLine},
    shapes::{Circle, Ellipse, Path, Polygon, Rectangle, Triangle},
};

/// Items drawn inside one saved graphics state (`q` ... `Q`), sharing the group's style.
///
/// Items with their own style are still isolated from each other. A shape painted with
/// [`PaintMode::Clip`](super::primitives::PaintMode::Clip) clips every item after it in the
/// group, and the clip ends with the group.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphicsGroup {
    /// Style applied once at the start of the group and shared by every item.
    pub style: Option<GraphicStyle>,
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
            style: None,
            items: group.map(|item| item.into()).collect(),
            section_name: None,
        }
    }
}

impl GraphicsGroup {
    /// Creates an empty group with no style.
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
    /// Sets the style shared by every item in the group.
    pub fn with_style(mut self, style: GraphicStyle) -> Self {
        self.style = Some(style);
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
        if let Some(style) = self.style {
            style.write(resources, writer)?;
        }
        for item in self.items {
            item.write(resources, writer)?;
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
    /// A general path of lines and curves.
    Path(Path),
    /// A rectangle, optionally with rounded corners.
    Rectangle(Rectangle),
    /// A circle.
    Circle(Circle),
    /// An ellipse.
    Ellipse(Ellipse),
    /// A triangle.
    Triangle(Triangle),
    /// A polygon, possibly with holes.
    Polygon(Polygon),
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
            GraphicItems::Path(path) => path.write(resources, writer),
            GraphicItems::Rectangle(rect) => rect.write(resources, writer),
            GraphicItems::Circle(circle) => circle.write(resources, writer),
            GraphicItems::Ellipse(ellipse) => ellipse.write(resources, writer),
            GraphicItems::Triangle(triangle) => triangle.write(resources, writer),
            GraphicItems::Polygon(polygon) => polygon.write(resources, writer),
            GraphicItems::Group(group) => group.write(resources, writer),
        }
    }
}
