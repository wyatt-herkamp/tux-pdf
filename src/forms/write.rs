//! Converts form fields into field and widget annotation dictionaries.
use tux_pdf_low::{
    dictionary,
    types::{Dictionary, Name, Object, ObjectId, PdfObjectType, PdfString, Stream},
};

use crate::{
    TuxPdfResult,
    document::{BuiltinFont, DocumentWriter, FontRef, PdfResources},
    graphics::color::Color,
};

use super::{
    AnnotationFlags, CheckBox, ChoiceField, ChoiceKind, FieldFlags, FieldOptions, FieldTextStyle,
    FormField, PushButton, RadioGroup, TextField, WidgetStyle,
    appearance::{AppearanceBuilder, ToggleAppearances},
    widget::default_appearance_color,
};

const OFF_STATE: &str = "Off";

/// Object IDs of a field written to the document.
pub(crate) struct WrittenField {
    /// The field's top-level dictionary, listed in the `/AcroForm` `/Fields` array.
    pub field_id: ObjectId,
    /// Widget annotations, listed in the page's `/Annots` array.
    pub widget_ids: Vec<ObjectId>,
}

/// Writes the fields of one page.
pub(crate) struct FieldWriter<'a> {
    appearance: AppearanceBuilder<'a>,
    page_id: ObjectId,
}

impl<'a> FieldWriter<'a> {
    pub fn new(resources: &'a PdfResources, resources_id: ObjectId, page_id: ObjectId) -> Self {
        Self {
            appearance: AppearanceBuilder {
                resources,
                resources_id,
            },
            page_id,
        }
    }

    pub fn write(
        &self,
        field: &FormField,
        writer: &mut DocumentWriter,
    ) -> TuxPdfResult<WrittenField> {
        let single = |dictionary: Dictionary, writer: &mut DocumentWriter| {
            let id = writer.insert_object(dictionary.into());
            WrittenField {
                field_id: id,
                widget_ids: vec![id],
            }
        };
        Ok(match field {
            FormField::Text(field) => single(self.text_field(field, writer)?, writer),
            FormField::CheckBox(field) => single(self.check_box(field, writer)?, writer),
            FormField::Choice(field) => single(self.choice(field, writer)?, writer),
            FormField::PushButton(field) => single(self.push_button(field, writer)?, writer),
            FormField::RadioGroup(field) => self.radio_group(field, writer)?,
        })
    }

    fn widget_entries(&self, widget: &WidgetStyle, dictionary: &mut Dictionary) {
        let lower_left = widget.rect.lower_left();
        let upper_right = widget.rect.upper_right();
        dictionary.set("Type", Object::name("Annot"));
        dictionary.set("Subtype", Object::name("Widget"));
        dictionary.set(
            "Rect",
            Object::Array(vec![
                lower_left.x.into(),
                lower_left.y.into(),
                upper_right.x.into(),
                upper_right.y.into(),
            ]),
        );
        dictionary.set("P", self.page_id);
        dictionary.set("F", AnnotationFlags::PRINT.bits());
        dictionary.set("BS", widget.border_dictionary());
    }

    fn text_field(
        &self,
        field: &TextField,
        writer: &mut DocumentWriter,
    ) -> TuxPdfResult<Dictionary> {
        let mut dictionary = field_entries(&field.options, "Tx", field.flags());
        text_entries(&field.text_style, &mut dictionary);
        if let Some(value) = &field.value {
            dictionary.set("V", PdfString::text_string(value));
        }
        if let Some(value) = &field.default_value {
            dictionary.set("DV", PdfString::text_string(value));
        }
        if let Some(max_len) = field.max_len {
            dictionary.set("MaxLen", i64::from(max_len));
        }
        self.widget_entries(&field.widget, &mut dictionary);
        set_mk(&mut dictionary, field.widget.appearance_characteristics());
        let normal = insert_stream(writer, self.appearance.text_field(field)?);
        dictionary.set("AP", dictionary! { "N" => normal });
        Ok(dictionary)
    }

    fn choice(&self, field: &ChoiceField, writer: &mut DocumentWriter) -> TuxPdfResult<Dictionary> {
        let mut dictionary = field_entries(&field.options, "Ch", field.flags());
        text_entries(&field.text_style, &mut dictionary);
        let options = field
            .choices
            .iter()
            .map(|choice| {
                if choice.export_value == choice.display {
                    PdfString::text_string(&choice.display).into()
                } else {
                    Object::Array(vec![
                        PdfString::text_string(&choice.export_value).into(),
                        PdfString::text_string(&choice.display).into(),
                    ])
                }
            })
            .collect();
        dictionary.set("Opt", Object::Array(options));
        match field.selected.as_slice() {
            [] => {}
            [value] => dictionary.set("V", PdfString::text_string(value)),
            values => dictionary.set(
                "V",
                Object::Array(
                    values
                        .iter()
                        .map(|value| PdfString::text_string(value).into())
                        .collect(),
                ),
            ),
        }
        if matches!(field.kind, ChoiceKind::List { .. }) {
            let indices = field.selected_indices();
            if !indices.is_empty() {
                dictionary.set(
                    "I",
                    Object::Array(
                        indices
                            .into_iter()
                            .map(|i| Object::Integer(i as i64))
                            .collect(),
                    ),
                );
            }
        }
        self.widget_entries(&field.widget, &mut dictionary);
        set_mk(&mut dictionary, field.widget.appearance_characteristics());
        let normal = insert_stream(writer, self.appearance.choice(field)?);
        dictionary.set("AP", dictionary! { "N" => normal });
        Ok(dictionary)
    }

    fn push_button(
        &self,
        button: &PushButton,
        writer: &mut DocumentWriter,
    ) -> TuxPdfResult<Dictionary> {
        let mut dictionary = field_entries(&button.options, "Btn", button.flags());
        text_entries(&button.text_style, &mut dictionary);
        self.widget_entries(&button.widget, &mut dictionary);
        let mut mk = button.widget.appearance_characteristics();
        mk.set("CA", PdfString::text_string(&button.caption));
        set_mk(&mut dictionary, mk);
        let normal = insert_stream(writer, self.appearance.push_button(button, false)?);
        let down = insert_stream(writer, self.appearance.push_button(button, true)?);
        dictionary.set("AP", dictionary! { "N" => normal, "D" => down });
        if let Some(action) = &button.action {
            dictionary.set("A", action.clone());
        }
        Ok(dictionary)
    }

    fn check_box(&self, field: &CheckBox, writer: &mut DocumentWriter) -> TuxPdfResult<Dictionary> {
        let mut dictionary = field_entries(&field.options, "Btn", field.options.flags());
        dictionary.set("DA", check_default_appearance(&field.check_color));
        let state = if field.checked {
            field.export_value.as_str()
        } else {
            OFF_STATE
        };
        dictionary.set("V", Object::name(state));
        dictionary.set("AS", Object::name(state));
        self.widget_entries(&field.widget, &mut dictionary);
        let mut mk = field.widget.appearance_characteristics();
        mk.set(
            "CA",
            PdfString::Literal(vec![field.check_style.zapf_code()]),
        );
        set_mk(&mut dictionary, mk);
        let appearances =
            self.appearance
                .toggle(&field.widget, field.check_style, &field.check_color, false)?;
        dictionary.set(
            "AP",
            toggle_dictionary(writer, &field.export_value, appearances),
        );
        Ok(dictionary)
    }

    fn radio_group(
        &self,
        group: &RadioGroup,
        writer: &mut DocumentWriter,
    ) -> TuxPdfResult<WrittenField> {
        let parent_id = writer.new_object_id();
        let round = group.check_style == super::CheckStyle::Circle;
        let mut widget_ids = Vec::with_capacity(group.buttons.len());
        for button in &group.buttons {
            let selected = group.selected.as_deref() == Some(button.export_value.as_str());
            let mut widget = Dictionary::new();
            self.widget_entries(&button.widget, &mut widget);
            widget.set("Parent", parent_id);
            widget.set(
                "AS",
                Object::name(if selected {
                    button.export_value.as_str()
                } else {
                    OFF_STATE
                }),
            );
            let mut mk = button.widget.appearance_characteristics();
            mk.set(
                "CA",
                PdfString::Literal(vec![group.check_style.zapf_code()]),
            );
            set_mk(&mut widget, mk);
            let appearances = self.appearance.toggle(
                &button.widget,
                group.check_style,
                &group.check_color,
                round,
            )?;
            widget.set(
                "AP",
                toggle_dictionary(writer, &button.export_value, appearances),
            );
            widget_ids.push(writer.insert_object(widget.into()));
        }

        let mut parent = field_entries(&group.options, "Btn", group.flags());
        parent.set("DA", check_default_appearance(&group.check_color));
        parent.set(
            "V",
            Object::name(group.selected.as_deref().unwrap_or(OFF_STATE)),
        );
        parent.set(
            "Kids",
            Object::Array(widget_ids.iter().copied().map(Object::from).collect()),
        );
        writer.set_object(parent_id, parent);
        Ok(WrittenField {
            field_id: parent_id,
            widget_ids,
        })
    }
}

fn field_entries(options: &FieldOptions, field_type: &str, flags: FieldFlags) -> Dictionary {
    let mut dictionary = dictionary! {
        "FT" => Object::name(field_type),
        "T" => PdfString::text_string(&options.name)
    };
    if let Some(tooltip) = &options.tooltip {
        dictionary.set("TU", PdfString::text_string(tooltip));
    }
    if !flags.is_empty() {
        dictionary.set("Ff", flags.bits());
    }
    dictionary
}

fn text_entries(style: &FieldTextStyle, dictionary: &mut Dictionary) {
    dictionary.set(
        "DA",
        PdfString::literal_owned(default_appearance(
            &style.font_ref,
            style.font_size.0,
            &style.fill_color,
        )),
    );
    dictionary.set("Q", style.alignment.quadding());
}

fn set_mk(dictionary: &mut Dictionary, mk: Dictionary) {
    if !mk.is_empty() {
        dictionary.set("MK", mk);
    }
}

fn check_default_appearance(color: &Color) -> PdfString {
    PdfString::literal_owned(default_appearance(
        &FontRef::Builtin(BuiltinFont::ZapfDingbats),
        0.0,
        color,
    ))
}

/// A `/DA` string such as `/F5 12 Tf 0 g`.
pub(crate) fn default_appearance(font: &FontRef, size: f32, color: &Color) -> String {
    let mut name = Vec::new();
    // Writing to a Vec cannot fail.
    let _ = Name::from(font.id()).encode(&mut name);
    format!(
        "{} {} Tf {}",
        String::from_utf8_lossy(&name),
        size,
        default_appearance_color(color)
    )
}

fn insert_stream(writer: &mut DocumentWriter, stream: Stream) -> ObjectId {
    writer.insert_object(stream.into())
}

fn toggle_dictionary(
    writer: &mut DocumentWriter,
    on_state: &str,
    appearances: ToggleAppearances,
) -> Dictionary {
    let ToggleAppearances {
        on,
        off,
        down_on,
        down_off,
    } = appearances;
    let mut normal = Dictionary::new();
    normal.set(on_state, insert_stream(writer, on));
    normal.set(OFF_STATE, insert_stream(writer, off));
    let mut down = Dictionary::new();
    down.set(on_state, insert_stream(writer, down_on));
    down.set(OFF_STATE, insert_stream(writer, down_off));
    dictionary! { "N" => normal, "D" => down }
}

#[cfg(test)]
mod tests {
    use tux_pdf_low::types::{Dictionary, Object};

    use super::*;
    use crate::{
        document::PdfDocument,
        forms::{CheckBox, ChoiceField, FieldBuilder, RadioGroup, TextField},
        graphics::shapes::OutlineRect,
        units::UnitType,
    };

    fn rect() -> OutlineRect {
        OutlineRect::new_from_bottom_left((10f32.pt(), 10f32.pt()), (100f32.pt(), 20f32.pt()))
    }

    fn write_field(field: FormField) -> (DocumentWriter, WrittenField) {
        let mut doc = PdfDocument::new("test");
        doc.resources
            .fonts
            .register_builtin_font(BuiltinFont::Helvetica);
        doc.resources
            .fonts
            .register_builtin_font(BuiltinFont::ZapfDingbats);
        let mut writer = DocumentWriter::default();
        let resources_id = writer.new_object_id();
        let page_id = writer.new_object_id();
        let written = FieldWriter::new(&doc.resources, resources_id, page_id)
            .write(&field, &mut writer)
            .unwrap();
        (writer, written)
    }

    fn dictionary(writer: &DocumentWriter, id: ObjectId) -> Dictionary {
        match writer.get_object(id) {
            Some(Object::Dictionary(dictionary)) => dictionary.clone(),
            other => panic!("expected dictionary, got {other:?}"),
        }
    }

    #[test]
    fn text_field_flags_and_value() {
        let field = TextField::new("name", rect())
            .with_value("Jane")
            .multiline()
            .required();
        let (writer, written) = write_field(field.into());
        let dict = dictionary(&writer, written.field_id);
        assert_eq!(dict.get("FT"), Some(&Object::name("Tx")));
        assert_eq!(dict.get("Ff"), Some(&Object::Integer((1 << 1) | (1 << 12))));
        assert_eq!(dict.get("V"), Some(&PdfString::text_string("Jane").into()));
        assert_eq!(dict.get("Subtype"), Some(&Object::name("Widget")));
        assert!(dict.get("AP").is_some());
        assert_eq!(written.widget_ids, vec![written.field_id]);
    }

    #[test]
    fn checked_check_box_uses_export_state() {
        let field = CheckBox::new("agree", rect())
            .checked(true)
            .with_export_value("On");
        let (writer, written) = write_field(field.into());
        let dict = dictionary(&writer, written.field_id);
        assert_eq!(dict.get("V"), Some(&Object::name("On")));
        assert_eq!(dict.get("AS"), Some(&Object::name("On")));
    }

    #[test]
    fn radio_group_kids_reference_parent() {
        let group = RadioGroup::new("size")
            .with_option("S", rect())
            .with_option("M", rect())
            .with_selected("M");
        let (writer, written) = write_field(group.into());
        let parent = dictionary(&writer, written.field_id);
        assert_eq!(parent.get("V"), Some(&Object::name("M")));
        assert_eq!(
            parent.get("Ff"),
            Some(&Object::Integer((1 << 14) | (1 << 15)))
        );
        assert_eq!(written.widget_ids.len(), 2);
        let states: Vec<_> = written
            .widget_ids
            .iter()
            .map(|id| {
                let kid = dictionary(&writer, *id);
                assert_eq!(
                    kid.get("Parent"),
                    Some(&Object::Reference(written.field_id))
                );
                kid.get("AS").cloned()
            })
            .collect();
        assert_eq!(
            states,
            vec![Some(Object::name("Off")), Some(Object::name("M"))]
        );
    }

    #[test]
    fn choice_options_and_selection() {
        let field = ChoiceField::list("color", rect())
            .with_choice("Red")
            .with_choice(("g", "Green"))
            .multi_select()
            .with_selected("Red")
            .with_selected("g");
        let (writer, written) = write_field(field.into());
        let dict = dictionary(&writer, written.field_id);
        assert_eq!(dict.get("FT"), Some(&Object::name("Ch")));
        assert_eq!(dict.get("Ff"), Some(&Object::Integer(1 << 21)));
        assert_eq!(
            dict.get("I"),
            Some(&Object::Array(vec![Object::Integer(0), Object::Integer(1)]))
        );
        let Some(Object::Array(options)) = dict.get("Opt") else {
            panic!("missing /Opt");
        };
        assert_eq!(options.len(), 2);
        assert!(matches!(options[1], Object::Array(_)));
    }

    #[test]
    fn default_appearance_escapes_font_names() {
        let font = FontRef::External(crate::document::FontId::from("My Font"));
        assert_eq!(
            default_appearance(&font, 12.0, &crate::graphics::color::BLACK_RGB),
            "/My#20Font 12 Tf 0 0 0 rg"
        );
    }
}
