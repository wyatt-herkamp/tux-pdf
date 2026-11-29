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
        .with_style(TextStyle::default().with_font(font_ref).with_font_size(12.0.pt()))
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
- `os-rng`: generates resource IDs from OS entropy through `getrandom`. Without it, IDs come from a process-local counter, which is enough to keep them unique.

### WebAssembly

`wasm32-wasip1` and `wasm32-wasip2` work with the default features.

On `wasm32-unknown-unknown`, either turn off `os-rng`:

```toml
tux-pdf = { version = "0.1", default-features = false, features = ["svg", "taffy"] }
```

or keep it and enable [getrandom's `wasm_js` backend](https://docs.rs/getrandom/#webassembly-support) in your own crate. Write output with `PdfDocument::save_to` into any `std::io::Write`, such as a `Vec<u8>`. Call `PdfDocument::set_deterministic_seed` when you need reproducible output.

### Playground

[wyatt-herkamp.github.io/tux-pdf](https://wyatt-herkamp.github.io/tux-pdf/) builds example documents in the browser with tux-pdf compiled to WebAssembly. Its source is in `site/`; run it locally with `cd site/web && npm install && npm run dev`.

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
  - [x] Opacity via `ExtGraphicsState` for images, shapes and text
  - [ ] SVG
  - [ ] Other External Object Types
- [ ] Graphics
  - [x] Lines
  - [x] Shapes
    - [x] Rectangles (including rounded corners)
    - [x] Circles and ellipses
    - [x] Triangles, polygons (with holes), regular polygons and stars
    - [x] Fill, stroke, fill + stroke and clipping with non-zero or even-odd winding
  - [x] Paths (lines and Bézier curves)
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

- [ ] Built-in Fonts are barely supported

## Comparison With Other Rust PDF Libraries

| Library | Level | Notes |
| --- | --- | --- |
| **tux-pdf** | High | Report/invoice oriented: text blocks, tables, flex/grid layouts via Taffy, images, forms. Uses its own writer (`tux-pdf-low`). |
| [printpdf](https://github.com/fschutt/printpdf) | Mid–High | Mature and widely used. Page/layer drawing API with fonts, images and SVG; newer releases add basic HTML-to-PDF layout. Built on `lopdf`. |
| [genpdf](https://git.sr.ht/~ireas/genpdf-rs) | High | Document layout (paragraphs, tables, page breaking) on top of `printpdf`. Upstream development has stalled; forks such as `genpdfi` continue it. |
| [krilla](https://github.com/LaurenzV/krilla) | Mid | Drawing primitives (paths, gradients, masks, glyphs, images, SVG), font subsetting, PDF/A and PDF/UA export. Built on `pdf-writer`. Leaves layout (text wrapping, tables, page breaks) to the user. |
| [pdf-writer](https://github.com/typst/pdf-writer) | Low | Fast, step-by-step writer for PDF objects and content streams. You handle fonts, layout and resources yourself. |
| [lopdf](https://github.com/J-F-Liu/lopdf) | Low | Reads, modifies and writes PDF object trees. Best for editing or merging existing PDFs rather than generating documents. |
| [typst](https://github.com/typst/typst) | Full typesetting | A markup-based typesetting system. A good choice when documents are authored as templates instead of built in code. |

**When to pick tux-pdf:** you're generating data-driven documents in code (reports, invoices, CSV exports, fillable forms) and want tables and layouts without writing a layout engine yourself.

**When to pick something else:** you need a mature, stable API (printpdf), precise graphics and standards compliance such as PDF/A or tagged PDFs (krilla), full control over the PDF objects (pdf-writer), editing existing PDFs (lopdf), or template-driven typesetting (typst).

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
