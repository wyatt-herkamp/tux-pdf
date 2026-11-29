# Tux-PDF

[![Crates.io](https://img.shields.io/crates/v/tux-pdf.svg)](https://crates.io/crates/tux-pdf)
[![CI](https://github.com/wyatt-herkamp/tux-pdf/actions/workflows/ci.yml/badge.svg)](https://github.com/wyatt-herkamp/tux-pdf/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-main-blue)](https://wyatt-herkamp.github.io/tux-pdf/tux_pdf/)

A PDF generator for reports, invoices, and other documents built from tables and text.

## Goals

The goal of this library is to provide an easy way to generate PDFs, specifically documents such as reports and invoices that are made up of tables and formatted text, without spending all the time in the world generating them.

## Getting Started

```sh
cargo add tux-pdf
```

```rust
use std::fs::File;

use tux_pdf::{
    document::{BuiltinFont, PdfDocument},
    graphics::{LayerType, PdfPosition, TextBlock, text::TextStyle},
    page::{PdfPage, page_sizes::A4},
    units::UnitType,
};

fn main() -> tux_pdf::TuxPdfResult<()> {
    let mut doc = PdfDocument::new("Hello World");
    let font_ref = doc.resources.fonts.register_builtin_font(BuiltinFont::Helvetica);

    let mut page = PdfPage::new_from_page_size(A4);
    let text = TextBlock::from("Hello World")
        .with_style(TextStyle {
            font_ref,
            font_size: 12.0.pt(),
            ..Default::default()
        })
        .with_position(PdfPosition::new(10.0.pt(), 800.0.pt()));
    page.add_to_layer(text)?;
    doc.add_page(page);

    doc.save_to(&mut File::create("hello_world.pdf")?)?;
    Ok(())
}
```

### Cargo Features

All features are enabled by default.

- `svg`: rasterizes SVG emoji glyphs with [`resvg`](https://github.com/linebender/resvg).
- `taffy`: flex and grid layouts through `layouts::taffy_layout`.
- `export-taffy`: re-exports the `taffy` crate as `layouts::taffy_crate`.

### Workspace

- `tux-pdf`: the high-level document API.
- [`tux-pdf-low`](tux-pdf-low): the low-level PDF object model and writer that `tux-pdf` is built on.

## Current State

Early development. The API is unstable and may change between releases.

- [x] Basic PDF Creation
- [x] Text Rendering
- [ ] Fonts
  - [x] Custom Fonts
  - [x] Emoji Fonts (SVG, CBDT and sbix color glyphs)
  - [ ] Built In PDF Fonts (They work however, no metrics are provided meaning text is not correctly positioned)
- [ ] External Objects
  - [x] Images (PNG and JPEG, including EXIF orientation)
  - [x] Image placement (position, scale, size and fit, DPI, crop, flip, rotation)
  - [x] Image opacity via `ExtGraphicsState`
  - [ ] SVG
  - [ ] Other External Object Types
- [ ] Graphics
  - [x] Lines
  - [ ] Shapes
    - [x] Rectangles
    - [ ] Circles, Triangles, etc
  - [ ] Paths
  - [ ] ICC Color Profiles
- [x] Forms (AcroForm)
  - [x] Text fields, checkboxes, radio groups, choice fields and push buttons
  - [x] Generated appearance streams (no reliance on `/NeedAppearances`)
- [x] Layers
  - [ ] More Intuitive API
- [ ] Layouts and Tables
  - [x] Tables (Works but needs to be improved)
  - [x] Grid Layout And Flex Layout using [Taffy](https://github.com/DioxusLabs/taffy)
- [x] Deterministic output (`PdfDocument::set_deterministic_seed`)
- [ ] Wasm Support (Not tested yet would like to have an example web app)

### Known Issues

- [ ] Opacity is only exposed for images
- [ ] Built-in Fonts are barely supported
- [ ] Inconsistent shapes system
- [ ] Inconsistent and confusing styling API

## Examples

- [Hello World](examples/hello_world/main.rs): shows hello world and an image.
  ```sh
  cargo run --example hello_world
  ```
- [CSV to PDF](examples/csv_to_pdf/main.rs): converts a CSV file into a paginated table.
  ```sh
  cargo run --example csv_to_pdf -- path/to/file.csv -o output.pdf
  ```

The [tests](tests) also double as usage references for forms, images, tables, layers and grid layouts.

## References

- [PDF 32000-1:2008 Specification](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf)

## License

Licensed under either of these:

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
