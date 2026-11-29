use crate::{
    document::FontRef,
    graphics::{color::Color, shapes::OutlineRect},
    units::Pt,
};

use super::{FieldFlags, FieldOptions, FieldTextStyle, TextAlignment, WidgetStyle};

/// Whether a [`ChoiceField`] is a drop-down or a scrollable list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceKind {
    /// A drop-down list.
    Combo {
        /// The user may type a value that is not in the list.
        editable: bool,
    },
    /// A scrollable list showing several options at once.
    List {
        /// The user may select more than one option.
        multi_select: bool,
    },
}

/// One entry of a [`ChoiceField`].
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceOption {
    /// The value submitted when this option is selected.
    pub export_value: String,
    /// The text shown to the user.
    pub display: String,
}
impl From<&str> for ChoiceOption {
    fn from(value: &str) -> Self {
        Self {
            export_value: value.to_owned(),
            display: value.to_owned(),
        }
    }
}
impl From<String> for ChoiceOption {
    fn from(value: String) -> Self {
        Self {
            display: value.clone(),
            export_value: value,
        }
    }
}
impl<E: Into<String>, D: Into<String>> From<(E, D)> for ChoiceOption {
    fn from((export_value, display): (E, D)) -> Self {
        Self {
            export_value: export_value.into(),
            display: display.into(),
        }
    }
}

/// A combo box or list box (`/FT /Ch`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceField {
    /// Shared field settings.
    pub options: FieldOptions,
    /// Position and box styling.
    pub widget: WidgetStyle,
    /// Text styling.
    pub text_style: FieldTextStyle,
    /// Drop-down or list.
    pub kind: ChoiceKind,
    /// The entries, in display order.
    pub choices: Vec<ChoiceOption>,
    /// Export values of the selected entries. Only multi-select lists use more than one.
    pub selected: Vec<String>,
    /// Asks the viewer to keep the entries sorted.
    pub sort: bool,
    /// Commits the value as soon as the user picks an entry.
    pub commit_on_select_change: bool,
}
impl ChoiceField {
    /// Creates a drop-down list.
    pub fn combo(name: impl Into<String>, widget: impl Into<WidgetStyle>) -> Self {
        Self::new(name, widget, ChoiceKind::Combo { editable: false })
    }
    /// Creates a list box.
    pub fn list(name: impl Into<String>, widget: impl Into<WidgetStyle>) -> Self {
        Self::new(
            name,
            widget,
            ChoiceKind::List {
                multi_select: false,
            },
        )
    }
    /// Creates a choice field of the given kind.
    pub fn new(name: impl Into<String>, widget: impl Into<WidgetStyle>, kind: ChoiceKind) -> Self {
        Self {
            options: FieldOptions::new(name),
            widget: widget.into(),
            text_style: FieldTextStyle::default(),
            kind,
            choices: Vec::new(),
            selected: Vec::new(),
            sort: false,
            commit_on_select_change: false,
        }
    }
    /// Adds an entry. Pass a string, or an `(export_value, display)` pair.
    pub fn with_choice(mut self, choice: impl Into<ChoiceOption>) -> Self {
        self.choices.push(choice.into());
        self
    }
    /// Adds several entries.
    pub fn with_choices<C: Into<ChoiceOption>>(
        mut self,
        choices: impl IntoIterator<Item = C>,
    ) -> Self {
        self.choices.extend(choices.into_iter().map(Into::into));
        self
    }
    /// Selects the entry with this export value, adding to the selection of multi-select lists
    /// and replacing it otherwise.
    pub fn with_selected(mut self, export_value: impl Into<String>) -> Self {
        if !self.is_multi_select() {
            self.selected.clear();
        }
        self.selected.push(export_value.into());
        self
    }
    /// Lets the user type a value that is not in the list. Only affects combo boxes.
    pub fn editable(mut self) -> Self {
        if let ChoiceKind::Combo { editable } = &mut self.kind {
            *editable = true;
        }
        self
    }
    /// Lets the user select several entries. Only affects list boxes.
    pub fn multi_select(mut self) -> Self {
        if let ChoiceKind::List { multi_select } = &mut self.kind {
            *multi_select = true;
        }
        self
    }
    /// Sets the font and size. A size of zero picks a size that fits the field.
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
    /// Replaces the widget styling.
    pub fn with_widget(mut self, widget: impl Into<WidgetStyle>) -> Self {
        self.widget = widget.into();
        self
    }
    /// Moves the widget to `rect`, keeping its styling.
    pub fn with_rect(mut self, rect: OutlineRect) -> Self {
        self.widget.rect = rect;
        self
    }
    pub(crate) fn is_multi_select(&self) -> bool {
        matches!(self.kind, ChoiceKind::List { multi_select: true })
    }
    /// Display text of the first selected entry. Editable combo boxes may hold a value that
    /// is not one of the entries, which is shown as-is.
    pub(crate) fn selected_display(&self) -> Option<&str> {
        let selected = self.selected.first()?;
        Some(
            self.choices
                .iter()
                .find(|choice| &choice.export_value == selected)
                .map_or(selected.as_str(), |choice| choice.display.as_str()),
        )
    }
    pub(crate) fn selected_indices(&self) -> Vec<usize> {
        self.choices
            .iter()
            .enumerate()
            .filter(|(_, choice)| self.selected.contains(&choice.export_value))
            .map(|(index, _)| index)
            .collect()
    }
    pub(crate) fn flags(&self) -> FieldFlags {
        let mut flags = self.options.flags();
        match self.kind {
            ChoiceKind::Combo { editable } => {
                flags |= FieldFlags::COMBO;
                flags.set(FieldFlags::EDIT, editable);
            }
            ChoiceKind::List { multi_select } => {
                flags.set(FieldFlags::MULTI_SELECT, multi_select);
            }
        }
        flags.set(FieldFlags::SORT, self.sort);
        flags.set(
            FieldFlags::COMMIT_ON_SEL_CHANGE,
            self.commit_on_select_change,
        );
        flags
    }
}
