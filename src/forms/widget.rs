use tux_pdf_low::{
    dictionary,
    types::{Dictionary, Object},
};

use crate::{
    document::{BuiltinFont, FontRef},
    graphics::{
        color::{BLACK_RGB, Color},
        shapes::OutlineRect,
    },
    units::{Pt, UnitType},
};

/// How a widget's border is drawn (`/BS /S`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BorderStyle {
    /// A solid line.
    #[default]
    Solid,
    /// A dashed line.
    Dashed,
    /// A raised, embossed look.
    Beveled,
    /// A sunken, engraved look.
    Inset,
    /// A single line along the bottom edge.
    Underline,
}
impl BorderStyle {
    fn pdf_name(self) -> &'static str {
        match self {
            BorderStyle::Solid => "S",
            BorderStyle::Dashed => "D",
            BorderStyle::Beveled => "B",
            BorderStyle::Inset => "I",
            BorderStyle::Underline => "U",
        }
    }
}

/// Where a widget sits on the page and how its box looks.
#[derive(Debug, Clone, PartialEq)]
pub struct WidgetStyle {
    /// The widget's position and size on the page, in page coordinates.
    pub rect: OutlineRect,
    /// Border (stroke) color. `None` draws no border.
    pub stroke_color: Option<Color>,
    /// Background (fill) color. `None` leaves the background transparent.
    pub fill_color: Option<Color>,
    /// Border (stroke) width.
    pub stroke_width: Pt,
    /// Border style.
    pub border_style: BorderStyle,
}
impl WidgetStyle {
    /// A widget at `rect` with a 1pt solid black border and no background.
    pub fn new(rect: OutlineRect) -> Self {
        Self {
            rect,
            stroke_color: Some(BLACK_RGB),
            fill_color: None,
            stroke_width: 1f32.pt(),
            border_style: BorderStyle::Solid,
        }
    }
    /// Sets the border color.
    pub fn with_stroke_color(mut self, color: Color) -> Self {
        self.stroke_color = Some(color);
        self
    }
    /// Removes the border.
    pub fn without_border(mut self) -> Self {
        self.stroke_color = None;
        self
    }
    /// Sets the background color.
    pub fn with_fill_color(mut self, color: Color) -> Self {
        self.fill_color = Some(color);
        self
    }
    /// Sets the border width.
    pub fn with_stroke_width(mut self, width: Pt) -> Self {
        self.stroke_width = width;
        self
    }
    /// Sets the border style.
    pub fn with_border_style(mut self, style: BorderStyle) -> Self {
        self.border_style = style;
        self
    }
    pub(crate) fn width(&self) -> f32 {
        self.rect.size.width.0
    }
    pub(crate) fn height(&self) -> f32 {
        self.rect.size.height.0
    }
    /// Border width actually drawn: zero when there is no border color.
    pub(crate) fn effective_stroke_width(&self) -> f32 {
        if self.stroke_color.is_some() {
            self.stroke_width.0.max(0.0)
        } else {
            0.0
        }
    }
    /// Distance from the widget edge to its content.
    pub(crate) fn content_inset(&self) -> f32 {
        let border = self.effective_stroke_width();
        match self.border_style {
            BorderStyle::Beveled | BorderStyle::Inset => border * 2.0,
            _ => border,
        }
    }
    pub(crate) fn border_dictionary(&self) -> Dictionary {
        let mut border = dictionary! {
            "W" => Object::Real(self.effective_stroke_width()),
            "S" => Object::name(self.border_style.pdf_name())
        };
        if self.border_style == BorderStyle::Dashed {
            border.set("D", Object::Array(vec![Object::Integer(3)]));
        }
        border
    }
    /// The `/MK` dictionary, without a caption.
    pub(crate) fn appearance_characteristics(&self) -> Dictionary {
        let mut mk = Dictionary::new();
        if let Some(components) = self.stroke_color.as_ref().and_then(color_components) {
            mk.set("BC", Object::Array(components));
        }
        if let Some(components) = self.fill_color.as_ref().and_then(color_components) {
            mk.set("BG", Object::Array(components));
        }
        mk
    }
}
impl From<OutlineRect> for WidgetStyle {
    fn from(rect: OutlineRect) -> Self {
        Self::new(rect)
    }
}

/// Horizontal alignment of a field's text (`/Q`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlignment {
    /// Left-aligned.
    #[default]
    Left,
    /// Centered.
    Center,
    /// Right-aligned.
    Right,
}
impl TextAlignment {
    pub(crate) fn quadding(self) -> i64 {
        match self {
            TextAlignment::Left => 0,
            TextAlignment::Center => 1,
            TextAlignment::Right => 2,
        }
    }
}

/// Font, size, color, and alignment of a field's text.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldTextStyle {
    /// The font. Built-in fonts are registered automatically when the document is saved;
    /// embedded fonts must be registered on the document.
    pub font_ref: FontRef,
    /// Font size. Zero sizes the text to fit the field.
    pub font_size: Pt,
    /// Text color.
    pub fill_color: Color,
    /// Horizontal alignment.
    pub alignment: TextAlignment,
}
impl Default for FieldTextStyle {
    fn default() -> Self {
        Self {
            font_ref: FontRef::Builtin(BuiltinFont::Helvetica),
            font_size: Pt(0.0),
            fill_color: BLACK_RGB,
            alignment: TextAlignment::Left,
        }
    }
}

/// The color's components as written in `/MK` arrays and `/DA` strings.
///
/// Spot colors have no device equivalent there, so they return `None`.
pub(crate) fn color_components(color: &Color) -> Option<Vec<Object>> {
    match color {
        Color::Rgb(rgb) => Some(rgb.into()),
        Color::Cmyk(cmyk) => Some(cmyk.into()),
        Color::Greyscale(grey) => Some(vec![Object::Real(grey.percent)]),
        Color::SpotColor(_) => None,
    }
}

/// The color operator for a `/DA` string, such as `0 0 1 rg`.
pub(crate) fn default_appearance_color(color: &Color) -> String {
    match color {
        Color::Rgb(rgb) => format!("{} {} {} rg", rgb.r, rgb.g, rgb.b),
        Color::Cmyk(cmyk) => format!("{} {} {} {} k", cmyk.c, cmyk.m, cmyk.y, cmyk.k),
        Color::Greyscale(grey) => format!("{} g", grey.percent),
        Color::SpotColor(_) => "0 g".to_owned(),
    }
}
