use std::borrow::Cow;

use crate::{
    TuxPdfError,
    document::PdfResources,
    graphics::{
        OperationWriter, TextOperations,
        state::{TextBlockState, UpdatingTextBlockState},
    },
    utils::IsEmpty,
};

use super::{TextStyle, write_paint};

fn apply_to_state(style: &TextStyle, state: &mut UpdatingTextBlockState<'_, '_>) {
    state.font_size = style.font_size;
    state.font = style.font_ref.clone();
    state.text_rise = style.text_rise;
    state.character_spacing = style.character_spacing;
    state.word_spacing = style.word_spacing;
}

/// Writes the operators for a line or item style override and returns the resulting state.
pub(crate) fn write_style_override<'state, 'resources>(
    style: Option<&TextStyle>,
    current_state: &'state TextBlockState<'resources>,
    resources: &PdfResources,
    writer: &mut OperationWriter,
) -> Result<Cow<'state, TextBlockState<'resources>>, TuxPdfError> {
    let Some(style) = style.filter(|style| !style.is_empty()) else {
        return Ok(Cow::Borrowed(current_state));
    };
    if let Some(rise) = style.text_rise {
        writer.add_operation(TextOperations::TextRise, vec![rise.into()]);
    }
    if let Some(spacing) = style.character_spacing {
        writer.add_operation(TextOperations::CharacterSpace, vec![spacing.into()]);
    }
    if let Some(spacing) = style.word_spacing {
        writer.add_operation(TextOperations::WordSpace, vec![spacing.into()]);
    }
    write_paint(style, resources, writer)?;

    let mut updating_state = current_state.create_updating();
    apply_to_state(style, &mut updating_state);
    Ok(match updating_state.build(Some(writer))? {
        Some(new_state) => Cow::Owned(new_state),
        None => Cow::Borrowed(current_state),
    })
}

/// Returns the state a line or item style override produces, without writing anything.
pub(crate) fn state_from_style_override<'state, 'resources>(
    style: Option<&TextStyle>,
    current_state: &'state TextBlockState<'resources>,
) -> Result<Cow<'state, TextBlockState<'resources>>, TuxPdfError> {
    let Some(style) = style.filter(|style| !style.is_empty()) else {
        return Ok(Cow::Borrowed(current_state));
    };
    let mut updating_state = current_state.create_updating();
    apply_to_state(style, &mut updating_state);
    Ok(match updating_state.build(None)? {
        Some(new_state) => Cow::Owned(new_state),
        None => Cow::Borrowed(current_state),
    })
}
