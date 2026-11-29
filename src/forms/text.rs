use crate::{
    document::FontRef,
    graphics::{color::Color, shapes::OutlineRect},
    units::Pt,
};

use super::{FieldFlags, FieldOptions, FieldTextStyle, TextAlignment, WidgetStyle};

/// A text box (`/FT /Tx`).
#[derive(Debug, Clone, PartialEq)]
pub struct TextField {
    /// Shared field settings.
    pub options: FieldOptions,
    /// Position and box styling.
    pub widget: WidgetStyle,
    /// Text styling.
    pub text_style: FieldTextStyle,
    /// The current value (`/V`).
    pub value: Option<String>,
    /// The value the field resets to (`/DV`).
    pub default_value: Option<String>,
    /// Maximum number of characters (`/MaxLen`).
    pub max_len: Option<u32>,
    /// Allows multiple lines of text.
    pub multiline: bool,
    /// Hides the value, showing `*` for each character.
    pub password: bool,
    /// Splits the field into `max_len` equal cells, one character each. Ignored unless
    /// `max_len` is set and the field is neither multiline nor a password.
    pub comb: bool,
    /// Stops the field from accepting more text than fits.
    pub do_not_scroll: bool,
    /// Turns off the viewer's spell checking.
    pub do_not_spell_check: bool,
}
impl TextField {
    /// Creates an empty single-line text field.
    pub fn new(name: impl Into<String>, widget: impl Into<WidgetStyle>) -> Self {
        Self {
            options: FieldOptions::new(name),
            widget: widget.into(),
            text_style: FieldTextStyle::default(),
            value: None,
            default_value: None,
            max_len: None,
            multiline: false,
            password: false,
            comb: false,
            do_not_scroll: false,
            do_not_spell_check: false,
        }
    }
    /// Sets the current value.
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }
    /// Sets the value the field resets to.
    pub fn with_default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }
    /// Sets the maximum number of characters.
    pub fn with_max_len(mut self, max_len: u32) -> Self {
        self.max_len = Some(max_len);
        self
    }
    /// Allows multiple lines of text.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
    /// Hides the value.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }
    /// Splits the field into `max_len` cells.
    pub fn comb(mut self, max_len: u32) -> Self {
        self.comb = true;
        self.max_len = Some(max_len);
        self
    }
    /// Sets the font and size. A size of zero fits the text to the field.
    pub fn with_font(mut self, font: FontRef, font_size: Pt) -> Self {
        self.text_style.font_ref = font;
        self.text_style.font_size = font_size;
        self
    }
    /// Sets the text color.
    pub fn with_text_color(mut self, color: Color) -> Self {
        self.text_style.fill_color = color;
        self
    }
    /// Sets the text alignment.
    pub fn with_alignment(mut self, alignment: TextAlignment) -> Self {
        self.text_style.alignment = alignment;
        self
    }
    /// Replaces the widget styling, keeping its rectangle if `widget` is built from one.
    pub fn with_widget(mut self, widget: impl Into<WidgetStyle>) -> Self {
        self.widget = widget.into();
        self
    }
    /// Moves the widget to `rect`, keeping its styling.
    pub fn with_rect(mut self, rect: OutlineRect) -> Self {
        self.widget.rect = rect;
        self
    }
    pub(crate) fn is_comb(&self) -> bool {
        self.comb && self.max_len.is_some_and(|len| len > 0) && !self.multiline && !self.password
    }
    pub(crate) fn flags(&self) -> FieldFlags {
        let mut flags = self.options.flags();
        flags.set(FieldFlags::MULTILINE, self.multiline);
        flags.set(FieldFlags::PASSWORD, self.password);
        flags.set(FieldFlags::DO_NOT_SPELL_CHECK, self.do_not_spell_check);
        flags.set(FieldFlags::DO_NOT_SCROLL, self.do_not_scroll);
        flags.set(FieldFlags::COMB, self.is_comb());
        flags
    }
}
