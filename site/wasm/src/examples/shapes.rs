//! Every built-in shape in your colors, plus a clipping mask and translucent overlap.
use anyhow::bail;
use serde::Deserialize;
use tux_pdf::{
    document::{ExtGraphicsState, FontRef, PdfDocument},
    graphics::{
        GraphicItems, GraphicStyle, GraphicsGroup, LayerType, LineDash, PdfPosition, TextBlock,
        TextStyle,
        primitives::PaintMode,
        shapes::{Circle, Ellipse, Path, Polygon, Rectangle, Triangle},
    },
    page::{PdfPage, page_sizes::A4},
    units::{Pt, UnitType},
};

use super::{Roboto, hex_color};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Params {
    pub fill_color: String,
    pub accent_color: String,
    pub stroke_color: String,
    pub stroke_width: f32,
    pub paint_mode: String,
    pub dashed: bool,
    pub opacity: f32,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            fill_color: "#4089d9".to_string(),
            accent_color: "#e67333".to_string(),
            stroke_color: "#1a264d".to_string(),
            stroke_width: 2.0,
            paint_mode: "fill_stroke".to_string(),
            dashed: false,
            opacity: 0.5,
        }
    }
}

fn p(x: f32, y: f32) -> PdfPosition {
    PdfPosition::new(Pt(x), Pt(y))
}

/// One of each shape, sized to fit a 60x60 box around `center`.
fn gallery(center: PdfPosition) -> Vec<(&'static str, GraphicItems)> {
    let PdfPosition { x, y } = center;
    let (x, y) = (x.0, y.0);
    vec![
        ("Rectangle", Rectangle::square(center, Pt(56.0)).into()),
        (
            "Rounded",
            Rectangle::centered(center, Pt(60.0), Pt(44.0))
                .with_corner_radius(Pt(10.0))
                .into(),
        ),
        ("Circle", Circle::new(center, Pt(28.0)).into()),
        ("Ellipse", Ellipse::new(center, Pt(30.0), Pt(18.0)).into()),
        (
            "Triangle",
            Triangle::new(p(x - 28.0, y - 24.0), p(x + 28.0, y - 24.0), p(x, y + 26.0)).into(),
        ),
        ("Hexagon", Polygon::regular(center, Pt(28.0), 6, 0.0).into()),
        (
            "Star",
            Polygon::star(center, Pt(30.0), Pt(12.0), 5, 0.0).into(),
        ),
        (
            "Path",
            Path::new()
                .move_to(p(x - 28.0, y - 20.0))
                .curve_to(
                    p(x - 28.0, y + 40.0),
                    p(x + 28.0, y + 40.0),
                    p(x + 28.0, y - 20.0),
                )
                .curve_to_y(p(x, y), p(x - 28.0, y - 20.0))
                .close()
                .into(),
        ),
    ]
}

fn with_paint(item: GraphicItems, mode: PaintMode, style: GraphicStyle) -> GraphicItems {
    match item {
        GraphicItems::Rectangle(s) => s.with_mode(mode).with_style(style).into(),
        GraphicItems::Circle(s) => s.with_mode(mode).with_style(style).into(),
        GraphicItems::Ellipse(s) => s.with_mode(mode).with_style(style).into(),
        GraphicItems::Triangle(s) => s.with_mode(mode).with_style(style).into(),
        GraphicItems::Polygon(s) => s.with_mode(mode).with_style(style).into(),
        GraphicItems::Path(s) => s.with_mode(mode).with_style(style).into(),
        other => other,
    }
}

fn label(page: &mut PdfPage, font: &FontRef, at: PdfPosition, text: &str) -> anyhow::Result<()> {
    page.add_to_layer(
        TextBlock::from(text)
            .with_style(
                TextStyle::default()
                    .with_font(font.clone())
                    .with_font_size(10.0.pt()),
            )
            .with_position(at),
    )?;
    Ok(())
}

pub fn build(params: Params) -> anyhow::Result<PdfDocument> {
    let mode = match params.paint_mode.as_str() {
        "fill" => PaintMode::Fill,
        "stroke" => PaintMode::Stroke,
        "fill_stroke" => PaintMode::FillStroke,
        other => bail!("Unknown paint mode {other:?}"),
    };
    let fill = hex_color(&params.fill_color)?;
    let accent = hex_color(&params.accent_color)?;
    let stroke = hex_color(&params.stroke_color)?;
    let style = GraphicStyle {
        fill_color: Some(fill.clone()),
        stroke_color: Some(stroke.clone()),
        stroke_width: Some(params.stroke_width.pt()),
        stroke_dash: params
            .dashed
            .then(|| LineDash::new(vec![Pt(6.0), Pt(3.0)], Pt(0.0))),
        ..Default::default()
    };

    let mut doc = PdfDocument::new("Shapes");
    let roboto = Roboto::register(&mut doc)?;
    let translucent =
        doc.add_graphics_state(ExtGraphicsState::opacity(params.opacity.clamp(0.0, 1.0)));
    let mut page = PdfPage::new_from_page_size(A4);

    page.add_to_layer(
        TextBlock::from("Shapes")
            .with_style(
                TextStyle::default()
                    .with_font(roboto.bold.clone())
                    .with_font_size(24.0.pt()),
            )
            .with_position(p(40.0, 790.0)),
    )?;

    // Two rows of four shapes.
    for index in 0..8 {
        let (column, row) = ((index % 4) as f32, (index / 4) as f32);
        let center = p(100.0 + column * 130.0, 690.0 - row * 130.0);
        let (name, item) = gallery(center).swap_remove(index);
        page.add_to_layer(with_paint(item, mode, style.clone()))?;
        label(
            &mut page,
            &roboto.regular,
            p(center.x.0 - 25.0, center.y.0 - 50.0),
            name,
        )?;
    }

    label(
        &mut page,
        &roboto.bold,
        p(40.0, 440.0),
        "Circle clip masking stripes",
    )?;
    let mut clipped = GraphicsGroup::new();
    clipped.add_item(Circle::new(p(140.0, 330.0), Pt(80.0)).with_mode(PaintMode::Clip));
    for i in 0..10 {
        let color = if i % 2 == 0 {
            fill.clone()
        } else {
            accent.clone()
        };
        clipped.add_item(
            Rectangle::new(Pt(60.0 + i as f32 * 16.0), Pt(250.0), Pt(16.0), Pt(160.0))
                .with_style(GraphicStyle::fill(color)),
        );
    }
    page.add_to_layer(clipped)?;
    page.add_to_layer(
        Circle::new(p(140.0, 330.0), Pt(80.0)).with_style(GraphicStyle::stroke(
            stroke.clone(),
            params.stroke_width.pt(),
        )),
    )?;

    label(
        &mut page,
        &roboto.bold,
        p(320.0, 440.0),
        "Translucent overlap",
    )?;
    for (i, color) in [fill.clone(), accent.clone(), stroke.clone()]
        .into_iter()
        .enumerate()
    {
        let angle = i as f32 * std::f32::consts::TAU / 3.0;
        let center = p(420.0 + 35.0 * angle.sin(), 320.0 + 35.0 * angle.cos());
        let style = GraphicStyle::fill(color).with_graphics_state(translucent.clone());
        page.add_to_layer(Circle::new(center, Pt(55.0)).with_style(style))?;
    }

    label(
        &mut page,
        &roboto.bold,
        p(40.0, 160.0),
        "Regular polygons, 3 to 8 sides",
    )?;
    for sides in 3..=8 {
        let center = p(80.0 + (sides - 3) as f32 * 85.0, 90.0);
        page.add_to_layer(
            Polygon::regular(center, Pt(35.0), sides, 0.0)
                .with_mode(mode)
                .with_style(style.clone()),
        )?;
    }

    doc.add_page(page);
    Ok(doc)
}
