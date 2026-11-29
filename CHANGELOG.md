# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/wyatt-herkamp/tux-pdf/compare/tux-pdf-v0.1.0...tux-pdf-v0.2.0) - 2026-11-29

### Fixed

- *(image)* A bunch of image related bug fixes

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
