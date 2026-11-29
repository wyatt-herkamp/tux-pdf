//! Helpers shared by the examples. The examples themselves are written to read like ordinary
//! tux-pdf user code, since the site shows their source.
pub mod forms;
pub mod hello_world;
pub mod images;
pub mod shapes;
pub mod table;

use anyhow::{Context, bail};
use tux_pdf::{
    document::{FontRef, PdfDocument, static_font::StaticTtfFace},
    graphics::{
        color::{Color, Rgb},
        size::Size,
    },
    page::page_sizes::{A4, LEGAL, LETTER},
};

static ROBOTO_REGULAR: &[u8] = include_bytes!("../../../../tests/fonts/Roboto/Roboto-Regular.ttf");
static ROBOTO_BOLD: &[u8] = include_bytes!("../../../../tests/fonts/Roboto/Roboto-Bold.ttf");

/// Seed so the same form values always produce byte-identical PDFs.
const SEED: u64 = 42;

/// Saves `doc` into memory.
pub fn render(mut doc: PdfDocument) -> anyhow::Result<Vec<u8>> {
    doc.set_deterministic_seed(SEED);
    doc.metadata.info.producer = Some("tux-pdf showcase".to_string());
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    Ok(bytes)
}

/// Roboto regular and bold, embedded in the document.
pub struct Roboto {
    pub regular: FontRef,
    pub bold: FontRef,
}
impl Roboto {
    pub fn register(doc: &mut PdfDocument) -> anyhow::Result<Self> {
        let fonts = &mut doc.resources.fonts;
        Ok(Self {
            regular: fonts.register_external_font(StaticTtfFace::from_slice(ROBOTO_REGULAR, 0)?)?,
            bold: fonts.register_external_font(StaticTtfFace::from_slice(ROBOTO_BOLD, 0)?)?,
        })
    }
}

/// Parses a `#rrggbb` color from an `<input type="color">`.
pub fn hex_color(hex: &str) -> anyhow::Result<Color> {
    let digits = hex.trim().trim_start_matches('#');
    if digits.len() != 6 {
        bail!("Expected a #rrggbb color, got {hex:?}");
    }
    let channel = |i: usize| -> anyhow::Result<f32> {
        let value = u8::from_str_radix(&digits[i..i + 2], 16)
            .with_context(|| format!("Invalid color {hex:?}"))?;
        Ok(value as f32 / 255.0)
    };
    Ok(Color::Rgb(Rgb::new_no_profile(
        channel(0)?,
        channel(2)?,
        channel(4)?,
    )))
}

pub fn page_size(name: &str, landscape: bool) -> anyhow::Result<Size> {
    let size = match name {
        "a4" => A4,
        "letter" => LETTER,
        "legal" => LEGAL,
        other => bail!("Unknown page size {other:?}"),
    };
    Ok(if landscape { size.landscape() } else { size })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pdf(doc: anyhow::Result<PdfDocument>) {
        let bytes = render(doc.unwrap()).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn every_example_builds_with_defaults() {
        assert_pdf(hello_world::build(Default::default()));
        assert_pdf(table::build(Default::default()));
        assert_pdf(shapes::build(Default::default()));
        assert_pdf(forms::build(Default::default()));
        assert_pdf(images::build(Default::default()));
    }

    #[test]
    fn output_is_deterministic() {
        let a = render(table::build(Default::default()).unwrap()).unwrap();
        let b = render(table::build(Default::default()).unwrap()).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn mismatched_csv_row_is_an_error() {
        let params = table::Params {
            csv: "a,b\n1,2,3".to_string(),
            ..Default::default()
        };
        assert!(table::build(params).is_err());
    }

    #[test]
    fn hex_colors() {
        assert!(hex_color("#ff8000").is_ok());
        assert!(hex_color("ff8000").is_ok());
        assert!(hex_color("#fff").is_err());
        assert!(hex_color("#gg0000").is_err());
    }
}
