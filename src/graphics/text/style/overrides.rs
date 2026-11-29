use std::borrow::Cow;

use crate::{
    TuxPdfError,
    document::PdfResources,
    graphics::{
        OperationWriter, PdfObjectType, TextOperations,
        color::{BLACK_RGB, ColorWriter},
        state::{TextBlockState, UpdatingTextBlockState},
        text::content::{TextCursor, reenter_text},
    },
    units::Pt,
    utils::IsEmpty,
};

use super::{TextStyle, write_paint};

fn apply_to_state(style: &TextStyle, state: &mut UpdatingTextBlockState<'_, '_>) {
    state.font_size = style.font_size;
    state.font = style.font_ref.clone();
    state.text_rise = style.text_rise;
    state.character_spacing = style.character_spacing;
    state.word_spacing = style.word_spacing;
    state.fill_color = style.fill_color.clone();
    state.stroke_color = style.stroke_color.clone();
}

/// Writes `body` with `style` layered over `parent`, then puts `parent` back.
///
/// `q`/`Q` are not allowed inside a text object, so each changed parameter is reset to the
/// parent's value instead. An extended graphics state (`gs`) cannot be reset that way, so a
/// style that sets one leaves the text object and draws inside its own `q`/`Q`.
pub(crate) fn with_style_override<'resources, R>(
    style: Option<&TextStyle>,
    parent: &TextBlockState<'resources>,
    writer: &mut OperationWriter,
    cursor: &mut TextCursor,
    body: impl FnOnce(
        &TextBlockState<'resources>,
        &mut OperationWriter,
        &mut TextCursor,
    ) -> Result<R, TuxPdfError>,
) -> Result<R, TuxPdfError> {
    let Some(style) = style.filter(|style| !style.is_empty()) else {
        return body(parent, writer, cursor);
    };
    let resources = parent.resources;
    if style.graphics_state.is_some() {
        writer.push_empty_op(TextOperations::EndText);
        writer.save_graphics_state();
        let state = write_style_override(Some(style), parent, resources, writer)?;
        reenter_text(&state, writer, cursor);
        let result = body(&state, writer, cursor)?;
        writer.push_empty_op(TextOperations::EndText);
        writer.restore_graphics_state();
        reenter_text(parent, writer, cursor);
        return Ok(result);
    }
    let state = write_style_override(Some(style), parent, resources, writer)?;
    let result = body(&state, writer, cursor)?;
    restore_style_override(style, parent, resources, writer)?;
    Ok(result)
}

fn restore_style_override(
    style: &TextStyle,
    parent: &TextBlockState<'_>,
    resources: &PdfResources,
    writer: &mut OperationWriter,
) -> Result<(), TuxPdfError> {
    if style.font_ref.is_some() || style.font_size.is_some() {
        writer.add_operation(
            TextOperations::TextFont,
            vec![parent.font.clone().into(), parent.font_size.into()],
        );
    }
    let or_zero = |value: Option<Pt>| value.unwrap_or_default().into();
    if style.text_rise.is_some() {
        writer.add_operation(TextOperations::TextRise, vec![or_zero(parent.text_rise)]);
    }
    if style.character_spacing.is_some() {
        writer.add_operation(
            TextOperations::CharacterSpace,
            vec![or_zero(parent.character_spacing)],
        );
    }
    if style.word_spacing.is_some() {
        writer.add_operation(
            TextOperations::WordSpace,
            vec![or_zero(parent.word_spacing)],
        );
    }
    // The block is drawn inside its own q/Q, so a parent without a color means the default.
    let restore_color = |set: bool, parent: &Option<_>| {
        set.then(|| Cow::Owned(parent.clone().unwrap_or(BLACK_RGB)))
    };
    ColorWriter {
        fill_color: restore_color(style.fill_color.is_some(), &parent.fill_color),
        stroke_color: restore_color(style.stroke_color.is_some(), &parent.stroke_color),
    }
    .write(resources, writer)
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
