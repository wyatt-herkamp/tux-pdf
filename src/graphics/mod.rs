//! Everything that can be drawn on a page: text, images, lines, shapes, and their styling.
//!
//! Items are added to a page or layer through [`LayerType::add_to_layer`] and are written
//! as PDF content-stream operators when the document is saved. Positions use PDF coordinates,
//! where `(0, 0)` is the bottom-left corner of the page.
mod group;
/// Low-level drawing primitives: lines, the current transformation matrix, and painting modes.
pub mod primitives;
pub use group::*;
use tux_pdf_low::types::Object;
mod ops;
/// Rectangles and other closed shapes.
pub mod shapes;
use std::fmt::Debug;
/// Graphics state styling (line width, dash pattern, colors) and margin/padding.
pub mod styles;
pub use ops::*;
pub use styles::*;
/// Fill and stroke colors, and image color spaces.
pub mod color;
/// Placing form `XObject`s on a page.
pub mod form;
/// Placing image `XObject`s on a page.
pub mod image;
mod position;
/// Sizes and size calculation for renderable items.
pub mod size;
pub use position::*;
mod other;
pub use other::*;
/// Text blocks, text styles, and text layout.
pub mod text;
pub use text::*;
/// A rotation in degrees. PDF only accepts multiples of 90.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rotation(pub i64);
impl From<Rotation> for Object {
    fn from(rotation: Rotation) -> Object {
        rotation.0.into()
    }
}
