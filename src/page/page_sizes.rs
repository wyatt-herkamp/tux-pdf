use crate::{graphics::size::Size, units::Pt};

/// A4 paper size
pub const A4: Size = Size::new(Pt(595f32), Pt(842f32));
/// US Letter paper size (8.5 x 11 in)
pub const LETTER: Size = Size::new(Pt(612f32), Pt(792f32));
/// US Legal paper size (8.5 x 14 in)
pub const LEGAL: Size = Size::new(Pt(612f32), Pt(1008f32));
