# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/wyatt-herkamp/tux-pdf/compare/tux-pdf-v0.1.0...tux-pdf-v0.2.0) - 2026-11-29

### Added

- *(shapes)* Improve Shapes and Add more shapes
- *(styling)* Improve styling api design.
- *(forms)* Add form support
- *(image)* Add image placement features.
- Add deterministic seed for reproducible resource IDs

### Fixed

- A lot of bug fixes
- Wasm support
- *(image)* A bunch of image related bug fixes

### Maintenance

- Example Website
- PDF Lib Comparison
- README update

### Added

- `Circle`, `Ellipse`, `Triangle`, `Polygon` (with `regular` and `star` constructors, and holes via extra rings) and a general `Path` shape.
- Rounded corners on `Rectangle` with `with_corner_radius`.
- Every shape shares `ShapePaint` (style, paint mode, winding rule), the same builder methods, and the `Shape` trait, including `Shape::to_path`.
- `Line` and `StraightLine` convert into a fillable `Path`.
- `os-rng` feature (default). Turning it off removes the `getrandom` dependency so the crate builds for `wasm32-unknown-unknown`.
- CI builds for `wasm32-unknown-unknown` and `wasm32-wasip2`.

### Changed

- **Breaking:** `OutlineRect` is now `Rect` and is geometry only; it is no longer drawable. Draw rectangles with `Rectangle`.
- **Breaking:** `PaintedRect` is now `Rectangle`; its `style`, `paint_mode` and `winding_order` fields moved into `paint: ShapePaint`.
- **Breaking:** `LinePoint` is now `PathSegment` with `LineTo`, `CurveTo`, `CurveToV` and `CurveToY` variants. A 3-tuple converts as `(control1, control2, end)`.
- **Breaking:** `ExternalLoadedFont::glyph_ids` returns a `rustc_hash::FxHashMap`. The `ahash` dependency is gone.
- `GraphicsGroup` no longer wraps each item in its own `q`/`Q`, so a clipping shape masks the items after it in the group.
- Shapes painted with `PaintMode::Clip` ignore their style so the clip is not discarded, and `n` is only written after a clip.

### Removed

- The unimplemented `primitives::Polygon` and the `Triangle`/`Circle` placeholders, replaced by the shapes above.

## [0.1.0]

Initial release.

### Added

- PDF document creation with pages, layers, and a builder-style API.
- Text rendering with automatic line breaking via `TextBlockContent`.
- Custom TrueType/OpenType fonts with metrics from `skrifa`.
- Emoji rendering, with SVG emoji glyphs rasterized by `resvg` (`svg` feature).
- PNG and JPEG images.
- Line graphics.
- Tables built from text blocks.
- CSS Grid and Flexbox layouts powered by `taffy` (`taffy` feature); `export-taffy` re-exports `taffy`.
- Examples: `hello_world` and `csv_to_pdf`.
