//! Appearance streams (`/AP`) for form widgets.
//!
//! Each stream is a form `XObject` in the widget's own coordinate space, where `(0, 0)` is
//! the widget's lower-left corner.
use std::borrow::Cow;

use tux_pdf_low::{
    dictionary,
    types::{Object, ObjectId, PdfString, Stream},
};

use crate::{
    TuxPdfResult,
    document::{FontRef, FontRenderSizeParams, FontType, PdfResources, ResourceNotRegistered},
    graphics::{
        OperationWriter, PdfObjectType,
        color::{Color, ColorWriter, Greyscale},
        operation_keys,
    },
    units::Pt,
};

use super::{
    BorderStyle, CheckStyle, ChoiceField, ChoiceKind, FieldTextStyle, PushButton, TextAlignment,
    TextField, WidgetStyle,
};

operation_keys!(AppearanceOps => {
    /// Append a rectangle to the path
    Rectangle => "re",
    /// Begin a subpath
    MoveTo => "m",
    /// Append a straight line
    LineTo => "l",
    /// Append a cubic Bézier curve
    CurveTo => "c",
    /// Close the current subpath
    ClosePath => "h",
    /// Fill the path
    Fill => "f",
    /// Stroke the path
    Stroke => "S",
    /// Intersect the clipping path with the current path
    Clip => "W",
    /// End the path without painting it
    EndPath => "n",
    /// Set the line width
    LineWidth => "w",
    /// Set the dash pattern
    Dash => "d",
    /// Set the line cap style
    LineCap => "J",
    /// Set the line join style
    LineJoin => "j",
    /// Begin a text object
    BeginText => "BT",
    /// End a text object
    EndText => "ET",
    /// Set the font and size
    Font => "Tf",
    /// Set the text matrix
    TextMatrix => "Tm",
    /// Show text
    ShowText => "Tj"
});

/// Fill color Acrobat uses for selected list box rows.
const LIST_HIGHLIGHT: Color =
    Color::Rgb(crate::graphics::color::Rgb::new_no_profile(0.6, 0.75, 0.85));
/// Gap between the border and the text.
const TEXT_PADDING: f32 = 2.0;
/// Line height as a multiple of the font size.
const LEADING: f32 = 1.15;
/// Font size used when the size is automatic but cannot follow the field height.
const DEFAULT_AUTO_SIZE: f32 = 12.0;
/// Bézier control point distance for approximating a quarter circle.
const CIRCLE_KAPPA: f32 = 0.552_284_8;

/// Builds appearance streams that share one `/Resources` dictionary.
pub(crate) struct AppearanceBuilder<'a> {
    pub resources: &'a PdfResources,
    pub resources_id: ObjectId,
}

/// The four appearance states of a checkbox or radio button.
pub(crate) struct ToggleAppearances {
    pub on: Stream,
    pub off: Stream,
    pub down_on: Stream,
    pub down_off: Stream,
}

struct SizeParams(Pt);
impl FontRenderSizeParams for SizeParams {
    fn font_size(&self) -> Pt {
        self.0
    }
    fn character_spacing(&self) -> Option<Pt> {
        None
    }
    fn word_spacing(&self) -> Option<Pt> {
        None
    }
    fn text_rise(&self) -> Option<Pt> {
        None
    }
}

fn real(value: f32) -> Object {
    Object::Real(value)
}
fn grey(percent: f32) -> Color {
    Color::Greyscale(Greyscale {
        percent,
        icc_profile: None,
    })
}
fn darken(color: &Color) -> Color {
    const FACTOR: f32 = 0.75;
    let mut color = color.clone();
    match &mut color {
        Color::Rgb(rgb) => {
            rgb.r *= FACTOR;
            rgb.g *= FACTOR;
            rgb.b *= FACTOR;
        }
        Color::Cmyk(cmyk) => cmyk.k = 1.0 - (1.0 - cmyk.k) * FACTOR,
        Color::Greyscale(grey) => grey.percent *= FACTOR,
        Color::SpotColor(spot) => spot.tint = 1.0 - (1.0 - spot.tint) * FACTOR,
    }
    color
}

impl AppearanceBuilder<'_> {
    fn finish(&self, ops: OperationWriter, widget: &WidgetStyle) -> TuxPdfResult<Stream> {
        let dictionary = dictionary! {
            "Type" => Object::name("XObject"),
            "Subtype" => Object::name("Form"),
            "BBox" => Object::Array(vec![real(0.0), real(0.0), real(widget.width()), real(widget.height())]),
            "Resources" => Object::Reference(self.resources_id)
        };
        ops.into_stream(dictionary)
    }

    fn fill_color(&self, ops: &mut OperationWriter, color: &Color) -> TuxPdfResult<()> {
        ColorWriter {
            outline_color: None,
            fill_color: Some(Cow::Borrowed(color)),
        }
        .write(self.resources, ops)
    }
    fn stroke_color(&self, ops: &mut OperationWriter, color: &Color) -> TuxPdfResult<()> {
        ColorWriter {
            outline_color: Some(Cow::Borrowed(color)),
            fill_color: None,
        }
        .write(self.resources, ops)
    }

    fn measure(&self, font: &FontRef, size: f32, text: &str) -> TuxPdfResult<f32> {
        let font_type = self
            .resources
            .get_font_type(font)
            .ok_or_else(|| ResourceNotRegistered::from(font.clone()))?;
        Ok(font_type
            .calculate_size_of_text(text, &SizeParams(Pt(size)))
            .width
            .0)
    }

    fn show_text(
        &self,
        ops: &mut OperationWriter,
        font: &FontRef,
        x: f32,
        y: f32,
        text: &str,
    ) -> TuxPdfResult<()> {
        let font_type = self
            .resources
            .get_font_type(font)
            .ok_or_else(|| ResourceNotRegistered::from(font.clone()))?;
        ops.add_operation(
            AppearanceOps::TextMatrix,
            vec![real(1.0), real(0.0), real(0.0), real(1.0), real(x), real(y)],
        );
        ops.add_operation(
            AppearanceOps::ShowText,
            vec![Object::String(PdfString::Hexadecimal(
                font_type.encode_text(text),
            ))],
        );
        Ok(())
    }

    /// Draws the background and border. With `round`, both are circles inscribed in the box.
    fn draw_box(
        &self,
        ops: &mut OperationWriter,
        widget: &WidgetStyle,
        round: bool,
        pressed: bool,
    ) -> TuxPdfResult<()> {
        let (w, h) = (widget.width(), widget.height());
        let border = widget.effective_border_width();
        let background = match (&widget.background_color, pressed) {
            (Some(color), false) => Some(color.clone()),
            (Some(color), true) => Some(darken(color)),
            (None, true) => Some(grey(0.75)),
            (None, false) => None,
        };
        if let Some(background) = background {
            self.fill_color(ops, &background)?;
            if round {
                circle_path(ops, w / 2.0, h / 2.0, w.min(h) / 2.0);
            } else {
                ops.add_operation(
                    AppearanceOps::Rectangle,
                    vec![real(0.0), real(0.0), real(w), real(h)],
                );
            }
            ops.push_empty_op(AppearanceOps::Fill);
        }
        let Some(border_color) = widget.border_color.as_ref().filter(|_| border > 0.0) else {
            return Ok(());
        };
        if round {
            ops.add_operation(AppearanceOps::LineWidth, vec![real(border)]);
            self.stroke_color(ops, border_color)?;
            circle_path(ops, w / 2.0, h / 2.0, (w.min(h) - border) / 2.0);
            ops.push_empty_op(AppearanceOps::Stroke);
            return Ok(());
        }
        match widget.border_style {
            BorderStyle::Underline => {
                ops.add_operation(AppearanceOps::LineWidth, vec![real(border)]);
                self.stroke_color(ops, border_color)?;
                ops.add_operation(AppearanceOps::MoveTo, vec![real(0.0), real(border / 2.0)]);
                ops.add_operation(AppearanceOps::LineTo, vec![real(w), real(border / 2.0)]);
                ops.push_empty_op(AppearanceOps::Stroke);
            }
            style => {
                ops.add_operation(AppearanceOps::LineWidth, vec![real(border)]);
                if style == BorderStyle::Dashed {
                    ops.add_operation(
                        AppearanceOps::Dash,
                        vec![Object::Array(vec![Object::Integer(3)]), Object::Integer(0)],
                    );
                }
                self.stroke_color(ops, border_color)?;
                ops.add_operation(
                    AppearanceOps::Rectangle,
                    vec![
                        real(border / 2.0),
                        real(border / 2.0),
                        real(w - border),
                        real(h - border),
                    ],
                );
                ops.push_empty_op(AppearanceOps::Stroke);
                if matches!(style, BorderStyle::Beveled | BorderStyle::Inset) {
                    self.draw_bevel(ops, widget, style, pressed)?;
                }
            }
        }
        Ok(())
    }

    /// Draws the two-tone inner edge of beveled and inset borders. Pressed beveled buttons
    /// look inset.
    fn draw_bevel(
        &self,
        ops: &mut OperationWriter,
        widget: &WidgetStyle,
        style: BorderStyle,
        pressed: bool,
    ) -> TuxPdfResult<()> {
        let (w, h) = (widget.width(), widget.height());
        let b = widget.effective_border_width();
        let inset = style == BorderStyle::Inset || pressed;
        let (top_left, bottom_right) = if inset {
            (grey(0.5), grey(0.75))
        } else {
            let shadow = widget
                .background_color
                .as_ref()
                .map_or_else(|| grey(0.5), darken);
            (grey(1.0), shadow)
        };
        let top_left_points = [
            (b, b),
            (b, h - b),
            (w - b, h - b),
            (w - 2.0 * b, h - 2.0 * b),
            (2.0 * b, h - 2.0 * b),
            (2.0 * b, 2.0 * b),
        ];
        let bottom_right_points = [
            (w - b, h - b),
            (w - b, b),
            (b, b),
            (2.0 * b, 2.0 * b),
            (w - 2.0 * b, 2.0 * b),
            (w - 2.0 * b, h - 2.0 * b),
        ];
        for (color, points) in [
            (top_left, top_left_points),
            (bottom_right, bottom_right_points),
        ] {
            self.fill_color(ops, &color)?;
            polygon_path(ops, &points);
            ops.push_empty_op(AppearanceOps::Fill);
        }
        Ok(())
    }

    /// Clips to the content area and opens the `/Tx` marked content section viewers expect
    /// around variable text.
    fn begin_variable_text(&self, ops: &mut OperationWriter, widget: &WidgetStyle) {
        let inset = widget.content_inset();
        ops.begin_marked_content("Tx");
        ops.save_graphics_state();
        ops.add_operation(
            AppearanceOps::Rectangle,
            vec![
                real(inset),
                real(inset),
                real(widget.width() - 2.0 * inset),
                real(widget.height() - 2.0 * inset),
            ],
        );
        ops.push_empty_op(AppearanceOps::Clip);
        ops.push_empty_op(AppearanceOps::EndPath);
    }
    fn end_variable_text(&self, ops: &mut OperationWriter) {
        ops.restore_graphics_state();
        ops.end_section();
    }
    fn begin_text(
        &self,
        ops: &mut OperationWriter,
        style: &FieldTextStyle,
        size: f32,
    ) -> TuxPdfResult<()> {
        ops.push_empty_op(AppearanceOps::BeginText);
        ops.add_operation(
            AppearanceOps::Font,
            vec![Object::name(style.font.id()), real(size)],
        );
        self.fill_color(ops, &style.color)
    }

    /// Size for single-line text: the configured size, or one that fits the height and then
    /// shrinks to fit `text` across the width.
    fn single_line_size(
        &self,
        style: &FieldTextStyle,
        widget: &WidgetStyle,
        text: &str,
    ) -> TuxPdfResult<f32> {
        if style.font_size.0 > 0.0 {
            return Ok(style.font_size.0);
        }
        let inset = widget.content_inset() + TEXT_PADDING;
        let mut size = ((widget.height() - 2.0 * inset) / LEADING).max(4.0);
        let available_width = widget.width() - 2.0 * inset;
        let text_width = self.measure(&style.font, size, text)?;
        if text_width > available_width && text_width > 0.0 {
            size = (size * available_width / text_width).max(4.0);
        }
        Ok(size)
    }
    fn aligned_x(
        &self,
        style: &FieldTextStyle,
        widget: &WidgetStyle,
        size: f32,
        text: &str,
    ) -> TuxPdfResult<f32> {
        let inset = widget.content_inset() + TEXT_PADDING;
        Ok(match style.alignment {
            TextAlignment::Left => inset,
            TextAlignment::Center => {
                (widget.width() - self.measure(&style.font, size, text)?) / 2.0
            }
            TextAlignment::Right => {
                widget.width() - inset - self.measure(&style.font, size, text)?
            }
        })
    }
    /// Baseline that vertically centers a line of text in a band from `bottom` to `top`.
    fn centered_baseline(bottom: f32, top: f32, size: f32) -> f32 {
        (bottom + top) / 2.0 - size * 0.3
    }

    fn single_line(
        &self,
        ops: &mut OperationWriter,
        style: &FieldTextStyle,
        widget: &WidgetStyle,
        text: &str,
    ) -> TuxPdfResult<()> {
        if text.is_empty() {
            return Ok(());
        }
        let size = self.single_line_size(style, widget, text)?;
        let x = self.aligned_x(style, widget, size, text)?;
        let y = Self::centered_baseline(0.0, widget.height(), size);
        self.begin_text(ops, style, size)?;
        self.show_text(ops, &style.font, x, y, text)?;
        ops.push_empty_op(AppearanceOps::EndText);
        Ok(())
    }

    fn wrap_lines(
        &self,
        font: &FontRef,
        size: f32,
        width: f32,
        text: &str,
    ) -> TuxPdfResult<Vec<String>> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && self.measure(font, size, &candidate)? > width {
                    lines.push(std::mem::replace(&mut line, word.to_owned()));
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
        }
        Ok(lines)
    }

    pub fn text_field(&self, field: &TextField) -> TuxPdfResult<Stream> {
        let widget = &field.widget;
        let style = &field.text_style;
        let mut ops = OperationWriter::default();
        self.draw_box(&mut ops, widget, false, false)?;

        let value = field.value.as_deref().unwrap_or_default();
        let value: Cow<'_, str> = if field.password {
            Cow::Owned("*".repeat(value.chars().count()))
        } else {
            Cow::Borrowed(value)
        };
        self.begin_variable_text(&mut ops, widget);
        if field.is_comb() {
            self.comb_text(&mut ops, field, &value)?;
        } else if field.multiline {
            self.multiline_text(&mut ops, style, widget, &value)?;
        } else {
            self.single_line(&mut ops, style, widget, &value)?;
        }
        self.end_variable_text(&mut ops);
        self.finish(ops, widget)
    }

    fn multiline_text(
        &self,
        ops: &mut OperationWriter,
        style: &FieldTextStyle,
        widget: &WidgetStyle,
        text: &str,
    ) -> TuxPdfResult<()> {
        if text.is_empty() {
            return Ok(());
        }
        let inset = widget.content_inset() + TEXT_PADDING;
        let size = if style.font_size.0 > 0.0 {
            style.font_size.0
        } else {
            DEFAULT_AUTO_SIZE
        };
        let lines = self.wrap_lines(&style.font, size, widget.width() - 2.0 * inset, text)?;
        self.begin_text(ops, style, size)?;
        let mut baseline = widget.height() - inset - size * 0.9;
        for line in lines {
            if baseline < -size {
                break;
            }
            if !line.is_empty() {
                let x = self.aligned_x(style, widget, size, &line)?;
                self.show_text(ops, &style.font, x, baseline, &line)?;
            }
            baseline -= size * LEADING;
        }
        ops.push_empty_op(AppearanceOps::EndText);
        Ok(())
    }

    fn comb_text(
        &self,
        ops: &mut OperationWriter,
        field: &TextField,
        text: &str,
    ) -> TuxPdfResult<()> {
        let widget = &field.widget;
        let style = &field.text_style;
        let cells = field.max_len.unwrap_or(1).max(1);
        let cell_width = widget.width() / cells as f32;
        let size = if style.font_size.0 > 0.0 {
            style.font_size.0
        } else {
            let inset = widget.content_inset() + TEXT_PADDING;
            ((widget.height() - 2.0 * inset) / LEADING)
                .min(cell_width)
                .max(4.0)
        };
        if text.is_empty() {
            return Ok(());
        }
        let y = Self::centered_baseline(0.0, widget.height(), size);
        self.begin_text(ops, style, size)?;
        let mut buffer = [0u8; 4];
        for (index, c) in text.chars().take(cells as usize).enumerate() {
            let c = c.encode_utf8(&mut buffer);
            let char_width = self.measure(&style.font, size, c)?;
            let x = index as f32 * cell_width + (cell_width - char_width) / 2.0;
            self.show_text(ops, &style.font, x, y, c)?;
        }
        ops.push_empty_op(AppearanceOps::EndText);
        Ok(())
    }

    pub fn choice(&self, field: &ChoiceField) -> TuxPdfResult<Stream> {
        let widget = &field.widget;
        let mut ops = OperationWriter::default();
        self.draw_box(&mut ops, widget, false, false)?;
        self.begin_variable_text(&mut ops, widget);
        match field.kind {
            ChoiceKind::Combo { .. } => {
                let text = field.selected_display().unwrap_or_default();
                self.single_line(&mut ops, &field.text_style, widget, text)?;
            }
            ChoiceKind::List { .. } => self.list_rows(&mut ops, field)?,
        }
        self.end_variable_text(&mut ops);
        self.finish(ops, widget)
    }

    fn list_rows(&self, ops: &mut OperationWriter, field: &ChoiceField) -> TuxPdfResult<()> {
        let widget = &field.widget;
        let style = &field.text_style;
        let inset = widget.content_inset();
        let size = if style.font_size.0 > 0.0 {
            style.font_size.0
        } else {
            DEFAULT_AUTO_SIZE
        };
        let row_height = size * LEADING;
        let top = widget.height() - inset;
        let selected = field.selected_indices();
        let visible_rows = ((top - inset) / row_height).ceil().max(0.0) as usize;

        for &index in selected.iter().filter(|&&index| index < visible_rows) {
            let row_bottom = top - (index + 1) as f32 * row_height;
            self.fill_color(ops, &LIST_HIGHLIGHT)?;
            ops.add_operation(
                AppearanceOps::Rectangle,
                vec![
                    real(inset),
                    real(row_bottom),
                    real(widget.width() - 2.0 * inset),
                    real(row_height),
                ],
            );
            ops.push_empty_op(AppearanceOps::Fill);
        }
        if field.choices.is_empty() {
            return Ok(());
        }
        self.begin_text(ops, style, size)?;
        for (index, choice) in field.choices.iter().take(visible_rows).enumerate() {
            let row_bottom = top - (index + 1) as f32 * row_height;
            let x = self.aligned_x(style, widget, size, &choice.display)?;
            let y = Self::centered_baseline(row_bottom, row_bottom + row_height, size);
            self.show_text(ops, &style.font, x, y, &choice.display)?;
        }
        ops.push_empty_op(AppearanceOps::EndText);
        Ok(())
    }

    pub fn push_button(&self, button: &PushButton, pressed: bool) -> TuxPdfResult<Stream> {
        let widget = &button.widget;
        let mut ops = OperationWriter::default();
        self.draw_box(&mut ops, widget, false, pressed)?;
        if !button.caption.is_empty() {
            let style = &button.text_style;
            let size = self.single_line_size(style, widget, &button.caption)?;
            let x = self.aligned_x(style, widget, size, &button.caption)?;
            let y = Self::centered_baseline(0.0, widget.height(), size);
            self.begin_text(&mut ops, style, size)?;
            self.show_text(&mut ops, &style.font, x, y, &button.caption)?;
            ops.push_empty_op(AppearanceOps::EndText);
        }
        self.finish(ops, widget)
    }

    pub fn toggle(
        &self,
        widget: &WidgetStyle,
        check_style: CheckStyle,
        check_color: &Color,
        round: bool,
    ) -> TuxPdfResult<ToggleAppearances> {
        let build = |checked: bool, pressed: bool| -> TuxPdfResult<Stream> {
            let mut ops = OperationWriter::default();
            self.draw_box(&mut ops, widget, round, pressed)?;
            if checked {
                self.check_mark(&mut ops, widget, check_style, check_color)?;
            }
            self.finish(ops, widget)
        };
        Ok(ToggleAppearances {
            on: build(true, false)?,
            off: build(false, false)?,
            down_on: build(true, true)?,
            down_off: build(false, true)?,
        })
    }

    /// Draws the mark as vector paths rather than a `ZapfDingbats` glyph, because viewers
    /// without that font installed (common on Linux) would draw nothing.
    fn check_mark(
        &self,
        ops: &mut OperationWriter,
        widget: &WidgetStyle,
        style: CheckStyle,
        color: &Color,
    ) -> TuxPdfResult<()> {
        let (w, h) = (widget.width(), widget.height());
        let size = (w.min(h) - 2.0 * widget.content_inset()).max(1.0);
        let (origin_x, origin_y) = ((w - size) / 2.0, (h - size) / 2.0);
        let at = |u: f32, v: f32| (origin_x + u * size, origin_y + v * size);

        match style {
            CheckStyle::Check | CheckStyle::Cross => {
                self.stroke_color(ops, color)?;
                ops.add_operation(AppearanceOps::LineWidth, vec![real(size * 0.12)]);
                ops.add_operation(AppearanceOps::LineCap, vec![Object::Integer(1)]);
                ops.add_operation(AppearanceOps::LineJoin, vec![Object::Integer(1)]);
                let strokes: &[&[(f32, f32)]] = if style == CheckStyle::Check {
                    &[&[(0.22, 0.52), (0.42, 0.28), (0.78, 0.74)]]
                } else {
                    &[&[(0.28, 0.28), (0.72, 0.72)], &[(0.28, 0.72), (0.72, 0.28)]]
                };
                for stroke in strokes {
                    let points: Vec<_> = stroke.iter().map(|&(u, v)| at(u, v)).collect();
                    line_path(ops, &points);
                }
                ops.push_empty_op(AppearanceOps::Stroke);
            }
            CheckStyle::Circle => {
                self.fill_color(ops, color)?;
                let (cx, cy) = at(0.5, 0.5);
                circle_path(ops, cx, cy, size * 0.25);
                ops.push_empty_op(AppearanceOps::Fill);
            }
            CheckStyle::Square | CheckStyle::Diamond | CheckStyle::Star => {
                self.fill_color(ops, color)?;
                let points: Vec<_> = match style {
                    CheckStyle::Square => {
                        vec![(0.27, 0.27), (0.73, 0.27), (0.73, 0.73), (0.27, 0.73)]
                    }
                    CheckStyle::Diamond => vec![(0.5, 0.18), (0.82, 0.5), (0.5, 0.82), (0.18, 0.5)],
                    _ => star_points(0.34, 0.14),
                }
                .into_iter()
                .map(|(u, v)| at(u, v))
                .collect();
                polygon_path(ops, &points);
                ops.push_empty_op(AppearanceOps::Fill);
            }
        }
        Ok(())
    }
}

/// Points of a five-pointed star centered in the unit square, starting at the top.
fn star_points(outer: f32, inner: f32) -> Vec<(f32, f32)> {
    (0..10)
        .map(|i| {
            let radius = if i % 2 == 0 { outer } else { inner };
            let angle = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            (0.5 + radius * angle.cos(), 0.5 + radius * angle.sin())
        })
        .collect()
}

fn line_path(ops: &mut OperationWriter, points: &[(f32, f32)]) {
    let mut points = points.iter();
    if let Some(&(x, y)) = points.next() {
        ops.add_operation(AppearanceOps::MoveTo, vec![real(x), real(y)]);
    }
    for &(x, y) in points {
        ops.add_operation(AppearanceOps::LineTo, vec![real(x), real(y)]);
    }
}

fn polygon_path(ops: &mut OperationWriter, points: &[(f32, f32)]) {
    line_path(ops, points);
    ops.push_empty_op(AppearanceOps::ClosePath);
}

fn circle_path(ops: &mut OperationWriter, cx: f32, cy: f32, r: f32) {
    let k = r * CIRCLE_KAPPA;
    ops.add_operation(AppearanceOps::MoveTo, vec![real(cx + r), real(cy)]);
    let quarters = [
        [(cx + r, cy + k), (cx + k, cy + r), (cx, cy + r)],
        [(cx - k, cy + r), (cx - r, cy + k), (cx - r, cy)],
        [(cx - r, cy - k), (cx - k, cy - r), (cx, cy - r)],
        [(cx + k, cy - r), (cx + r, cy - k), (cx + r, cy)],
    ];
    for quarter in quarters {
        let operands = quarter
            .into_iter()
            .flat_map(|(x, y)| [real(x), real(y)])
            .collect();
        ops.add_operation(AppearanceOps::CurveTo, operands);
    }
    ops.push_empty_op(AppearanceOps::ClosePath);
}
