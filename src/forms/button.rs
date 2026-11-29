use crate::{
    document::{FontRef, types::PdfAction},
    graphics::{
        color::{BLACK_RGB, Color, Greyscale},
        shapes::OutlineRect,
    },
    units::Pt,
};

use super::{FieldFlags, FieldOptions, FieldTextStyle, TextAlignment, WidgetStyle};

/// The mark drawn in a checked checkbox or selected radio button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckStyle {
    /// A check mark.
    #[default]
    Check,
    /// A filled circle.
    Circle,
    /// A cross.
    Cross,
    /// A filled diamond.
    Diamond,
    /// A filled square.
    Square,
    /// A filled star.
    Star,
}
impl CheckStyle {
    /// The character code of the mark in the `ZapfDingbats` font.
    pub(crate) fn zapf_code(self) -> u8 {
        match self {
            CheckStyle::Check => b'4',
            CheckStyle::Circle => b'l',
            CheckStyle::Cross => b'8',
            CheckStyle::Diamond => b'u',
            CheckStyle::Square => b'n',
            CheckStyle::Star => b'H',
        }
    }
}

/// An on/off checkbox (`/FT /Btn`).
#[derive(Debug, Clone, PartialEq)]
pub struct CheckBox {
    /// Shared field settings.
    pub options: FieldOptions,
    /// Position and box styling.
    pub widget: WidgetStyle,
    /// Whether the box starts checked.
    pub checked: bool,
    /// The value submitted when checked. Defaults to `Yes`.
    pub export_value: String,
    /// The mark drawn when checked.
    pub check_style: CheckStyle,
    /// Color of the mark.
    pub check_color: Color,
}
impl CheckBox {
    /// Creates an unchecked checkbox.
    pub fn new(name: impl Into<String>, widget: impl Into<WidgetStyle>) -> Self {
        Self {
            options: FieldOptions::new(name),
            widget: widget.into(),
            checked: false,
            export_value: "Yes".to_owned(),
            check_style: CheckStyle::Check,
            check_color: BLACK_RGB,
        }
    }
    /// Sets whether the box starts checked.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    /// Sets the value submitted when checked.
    pub fn with_export_value(mut self, value: impl Into<String>) -> Self {
        self.export_value = value.into();
        self
    }
    /// Sets the mark drawn when checked.
    pub fn with_check_style(mut self, style: CheckStyle) -> Self {
        self.check_style = style;
        self
    }
    /// Sets the color of the mark.
    pub fn with_check_color(mut self, color: Color) -> Self {
        self.check_color = color;
        self
    }
    /// Replaces the widget styling.
    pub fn with_widget(mut self, widget: impl Into<WidgetStyle>) -> Self {
        self.widget = widget.into();
        self
    }
}

/// One button of a [`RadioGroup`].
#[derive(Debug, Clone, PartialEq)]
pub struct RadioOption {
    /// The value the group takes when this button is selected.
    pub export_value: String,
    /// Position and box styling.
    pub widget: WidgetStyle,
}

/// A set of mutually exclusive buttons sharing one value (`/FT /Btn` with the radio flag).
///
/// All buttons of a group are placed on the page the group is added to.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioGroup {
    /// Shared field settings.
    pub options: FieldOptions,
    /// The group's buttons.
    pub buttons: Vec<RadioOption>,
    /// Export value of the selected button, if any.
    pub selected: Option<String>,
    /// Stops the user from deselecting every button once one is selected.
    pub no_toggle_to_off: bool,
    /// Buttons with the same export value turn on and off together.
    pub radios_in_unison: bool,
    /// The mark drawn in the selected button. [`CheckStyle::Circle`] also draws round buttons.
    pub check_style: CheckStyle,
    /// Color of the mark.
    pub check_color: Color,
}
impl RadioGroup {
    /// Creates a group with no buttons.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            options: FieldOptions::new(name),
            buttons: Vec::new(),
            selected: None,
            no_toggle_to_off: true,
            radios_in_unison: false,
            check_style: CheckStyle::Circle,
            check_color: BLACK_RGB,
        }
    }
    /// Adds a button that sets the group's value to `export_value`.
    pub fn with_option(
        mut self,
        export_value: impl Into<String>,
        widget: impl Into<WidgetStyle>,
    ) -> Self {
        self.buttons.push(RadioOption {
            export_value: export_value.into(),
            widget: widget.into(),
        });
        self
    }
    /// Selects the button with this export value.
    pub fn with_selected(mut self, export_value: impl Into<String>) -> Self {
        self.selected = Some(export_value.into());
        self
    }
    /// Sets the mark drawn in the selected button.
    pub fn with_check_style(mut self, style: CheckStyle) -> Self {
        self.check_style = style;
        self
    }
    /// Sets the color of the mark.
    pub fn with_check_color(mut self, color: Color) -> Self {
        self.check_color = color;
        self
    }
    /// Lets the user deselect every button.
    pub fn allow_toggle_to_off(mut self) -> Self {
        self.no_toggle_to_off = false;
        self
    }
    pub(crate) fn flags(&self) -> FieldFlags {
        let mut flags = self.options.flags() | FieldFlags::RADIO;
        flags.set(FieldFlags::NO_TOGGLE_TO_OFF, self.no_toggle_to_off);
        flags.set(FieldFlags::RADIOS_IN_UNISON, self.radios_in_unison);
        flags
    }
}

/// A clickable button that runs an action (`/FT /Btn` with the push button flag).
#[derive(Debug, Clone, PartialEq)]
pub struct PushButton {
    /// Shared field settings.
    pub options: FieldOptions,
    /// Position and box styling. Defaults to a light grey beveled button.
    pub widget: WidgetStyle,
    /// The label drawn on the button.
    pub caption: String,
    /// Caption styling. Defaults to centered text.
    pub text_style: FieldTextStyle,
    /// The action run when the button is clicked (`/A`).
    pub action: Option<PdfAction>,
}
impl PushButton {
    /// Creates a button labelled `caption`.
    pub fn new(name: impl Into<String>, rect: OutlineRect, caption: impl Into<String>) -> Self {
        Self {
            options: FieldOptions::new(name),
            widget: WidgetStyle::new(rect)
                .with_fill_color(Color::Greyscale(Greyscale {
                    percent: 0.85,
                    icc_profile: None,
                }))
                .with_border_style(super::BorderStyle::Beveled),
            caption: caption.into(),
            text_style: FieldTextStyle {
                alignment: TextAlignment::Center,
                ..Default::default()
            },
            action: None,
        }
    }
    /// Sets the action run when the button is clicked.
    pub fn with_action(mut self, action: impl Into<PdfAction>) -> Self {
        self.action = Some(action.into());
        self
    }
    /// Sets the caption font and size. A size of zero fits the caption to the button.
    pub fn with_font(mut self, font: FontRef, font_size: Pt) -> Self {
        self.text_style.font_ref = font;
        self.text_style.font_size = font_size;
        self
    }
    /// Sets the caption color.
    pub fn with_text_color(mut self, color: Color) -> Self {
        self.text_style.fill_color = color;
        self
    }
    /// Replaces the widget styling.
    pub fn with_widget(mut self, widget: impl Into<WidgetStyle>) -> Self {
        self.widget = widget.into();
        self
    }
    pub(crate) fn flags(&self) -> FieldFlags {
        self.options.flags() | FieldFlags::PUSH_BUTTON
    }
}
