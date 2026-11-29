//! Interactive form fields (`AcroForm`).
//!
//! Fields are placed on a page with [`PdfPage::add_field`](crate::page::PdfPage::add_field).
//! When the document is saved, tux-pdf writes the document's `/AcroForm` dictionary and an
//! appearance stream for every widget, so fields render and print in any viewer without
//! relying on `/NeedAppearances`.
//!
//! ```
//! use tux_pdf::{
//!     document::PdfDocument,
//!     forms::{CheckBox, FieldBuilder, RadioGroup, TextField},
//!     graphics::shapes::OutlineRect,
//!     page::{PdfPage, page_sizes::A4},
//!     units::UnitType,
//! };
//!
//! # fn main() -> tux_pdf::TuxPdfResult<()> {
//! let mut doc = PdfDocument::new("Order form");
//! let mut page = PdfPage::new_from_page_size(A4);
//! let rect = |x: f32, y: f32, w: f32, h: f32| {
//!     OutlineRect::new_from_bottom_left((x.pt(), y.pt()), (w.pt(), h.pt()))
//! };
//!
//! page.add_field(
//!     TextField::new("customer", rect(72.0, 700.0, 200.0, 20.0))
//!         .with_value("Jane Doe")
//!         .required(),
//! );
//! page.add_field(CheckBox::new("gift_wrap", rect(72.0, 660.0, 14.0, 14.0)).checked(true));
//! page.add_field(
//!     RadioGroup::new("size")
//!         .with_option("S", rect(72.0, 620.0, 14.0, 14.0))
//!         .with_option("M", rect(100.0, 620.0, 14.0, 14.0))
//!         .with_selected("M"),
//! );
//! doc.add_page(page);
//!
//! let mut output = Vec::new();
//! doc.save_to(&mut output)?;
//! # Ok(())
//! # }
//! ```
//!
//! Fields can use built-in fonts or fonts registered with
//! [`PdfFontMap::register_external_font`](crate::document::PdfFontMap::register_external_font).
//! Built-in fonts used by fields are registered automatically. With embedded fonts, some
//! viewers substitute their own font while a field is being edited.
mod appearance;
mod button;
mod choice;
mod flags;
mod text;
mod widget;
pub(crate) mod write;

pub use button::*;
pub use choice::*;
pub use flags::*;
pub use text::*;
pub use widget::*;

use derive_more::From;

use crate::document::FontRef;

/// Settings every field has, regardless of its type.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldOptions {
    /// The field's name (`/T`). Must be unique within the document.
    pub name: String,
    /// Text shown when hovering the field (`/TU`). Screen readers also use it.
    pub tooltip: Option<String>,
    /// The user cannot change the field's value.
    pub read_only: bool,
    /// The field must have a value before the form is submitted.
    pub required: bool,
    /// The field's value is left out when the form is submitted.
    pub no_export: bool,
}
impl FieldOptions {
    /// Creates options for a field named `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
    pub(crate) fn flags(&self) -> FieldFlags {
        let mut flags = FieldFlags::empty();
        flags.set(FieldFlags::READ_ONLY, self.read_only);
        flags.set(FieldFlags::REQUIRED, self.required);
        flags.set(FieldFlags::NO_EXPORT, self.no_export);
        flags
    }
}

/// Builder methods shared by every field type.
pub trait FieldBuilder: Sized {
    /// The field's shared options.
    fn options_mut(&mut self) -> &mut FieldOptions;

    /// Sets the hover text (`/TU`).
    fn with_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.options_mut().tooltip = Some(tooltip.into());
        self
    }
    /// Prevents the user from changing the value.
    fn read_only(mut self) -> Self {
        self.options_mut().read_only = true;
        self
    }
    /// Marks the field as required.
    fn required(mut self) -> Self {
        self.options_mut().required = true;
        self
    }
    /// Leaves the field out when the form is submitted.
    fn no_export(mut self) -> Self {
        self.options_mut().no_export = true;
        self
    }
}

macro_rules! field_builder {
    ($($type:ty),*) => {
        $(
            impl FieldBuilder for $type {
                fn options_mut(&mut self) -> &mut FieldOptions {
                    &mut self.options
                }
            }
        )*
    };
}
field_builder!(TextField, CheckBox, RadioGroup, ChoiceField, PushButton);

/// Any form field that can be placed on a page.
#[derive(Debug, Clone, PartialEq, From)]
pub enum FormField {
    /// A text box.
    Text(TextField),
    /// An on/off checkbox.
    CheckBox(CheckBox),
    /// A set of mutually exclusive options.
    RadioGroup(RadioGroup),
    /// A combo box or list box.
    Choice(ChoiceField),
    /// A clickable button that runs an action.
    PushButton(PushButton),
}
impl FormField {
    /// The field's shared options.
    pub fn options(&self) -> &FieldOptions {
        match self {
            FormField::Text(field) => &field.options,
            FormField::CheckBox(field) => &field.options,
            FormField::RadioGroup(field) => &field.options,
            FormField::Choice(field) => &field.options,
            FormField::PushButton(field) => &field.options,
        }
    }
    /// Fonts the field's text uses. Check marks always use `ZapfDingbats` and are not listed.
    pub(crate) fn font(&self) -> Option<&FontRef> {
        match self {
            FormField::Text(field) => Some(&field.text_style.font_ref),
            FormField::Choice(field) => Some(&field.text_style.font_ref),
            FormField::PushButton(field) => Some(&field.text_style.font_ref),
            FormField::CheckBox(_) | FormField::RadioGroup(_) => None,
        }
    }
    pub(crate) fn uses_check_marks(&self) -> bool {
        matches!(self, FormField::CheckBox(_) | FormField::RadioGroup(_))
    }
}
