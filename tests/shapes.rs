//! Every shape, paint mode, winding rule, and clip, drawn into `shapes.pdf` with labels so the
//! output can be checked by eye, plus operator-level checks through the public API.
use test_utils::{create_test_document, destination_dir, save_pdf_doc};
use tux_pdf::{
    document::{BuiltinFont, ExtGraphicsState, FontRef, PdfResources},
    graphics::{
        GraphicItems, GraphicStyle, GraphicsGroup, LayerType, LineDash, OperationWriter,
        PdfObjectType, PdfPosition, TextBlock,
        color::{BLACK_RGB, Color, GRAY_RGB, Rgb},
        primitives::{Line, PaintMode, PathSegment, StraightLine, WindingOrder},
        shapes::{Circle, Ellipse, Path, Polygon, Rect, Rectangle, Shape, Triangle},
        size::Size,
        text::TextStyle,
    },
    page::{PdfPage, page_sizes::A4},
    units::Pt,
};
mod test_utils;

const FILL: Color = Color::Rgb(Rgb::new_no_profile(0.25, 0.55, 0.85));
const ACCENT: Color = Color::Rgb(Rgb::new_no_profile(0.9, 0.45, 0.2));
const STROKE: Color = Color::Rgb(Rgb::new_no_profile(0.1, 0.15, 0.3));

fn p(x: f32, y: f32) -> PdfPosition {
    PdfPosition::new(Pt(x), Pt(y))
}

fn fill_stroke() -> GraphicStyle {
    GraphicStyle {
        fill_color: Some(FILL),
        stroke_color: Some(STROKE),
        stroke_width: Some(Pt(2.0)),
        ..Default::default()
    }
}

fn label(page: &mut PdfPage, font: &FontRef, at: PdfPosition, text: &str) -> anyhow::Result<()> {
    page.add_to_layer(
        TextBlock::from(text)
            .with_style(TextStyle {
                font_ref: Some(font.clone()),
                font_size: Some(Pt(8.0)),
                ..Default::default()
            })
            .with_position(at),
    )?;
    Ok(())
}

fn names(object: impl PdfObjectType) -> Vec<String> {
    let mut writer = OperationWriter::default();
    object
        .write(&PdfResources::default(), &mut writer)
        .expect("shape writes");
    writer
        .operations()
        .into_iter()
        .map(|op| op.operation)
        .collect()
}

/// One of each shape, sized to fit a 60x60 box around `center`.
fn gallery_shapes(center: PdfPosition) -> Vec<(&'static str, GraphicItems)> {
    let PdfPosition { x, y } = center;
    vec![
        ("Rectangle", Rectangle::square(center, Pt(56.0)).into()),
        (
            "Rounded rectangle",
            Rectangle::centered(center, Pt(60.0), Pt(44.0))
                .with_corner_radius(Pt(10.0))
                .into(),
        ),
        ("Circle", Circle::new(center, Pt(28.0)).into()),
        ("Ellipse", Ellipse::new(center, Pt(30.0), Pt(18.0)).into()),
        (
            "Triangle",
            Triangle::new(
                p(x.0 - 28.0, y.0 - 24.0),
                p(x.0 + 28.0, y.0 - 24.0),
                p(x.0, y.0 + 26.0),
            )
            .into(),
        ),
        ("Hexagon", Polygon::regular(center, Pt(28.0), 6, 0.0).into()),
        (
            "Star",
            Polygon::star(center, Pt(30.0), Pt(12.0), 5, 0.0).into(),
        ),
        (
            "Path",
            Path::new()
                .move_to(p(x.0 - 28.0, y.0 - 20.0))
                .curve_to(
                    p(x.0 - 28.0, y.0 + 40.0),
                    p(x.0 + 28.0, y.0 + 40.0),
                    p(x.0 + 28.0, y.0 - 20.0),
                )
                .curve_to_y(p(x.0, y.0), p(x.0 - 28.0, y.0 - 20.0))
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

/// Page 1: every shape in each paint mode, styled per shape.
fn gallery_page(font: &FontRef) -> anyhow::Result<PdfPage> {
    let mut page = PdfPage::new_from_page_size(A4);
    let modes = [
        ("Fill", PaintMode::Fill),
        ("Stroke", PaintMode::Stroke),
        ("Fill + Stroke", PaintMode::FillStroke),
    ];
    for (column, (mode_name, _)) in modes.iter().enumerate() {
        label(
            &mut page,
            font,
            p(170.0 + column as f32 * 130.0, 810.0),
            mode_name,
        )?;
    }
    for row in 0..8 {
        let y = 760.0 - row as f32 * 92.0;
        for (column, (_, mode)) in modes.iter().enumerate() {
            let center = p(200.0 + column as f32 * 130.0, y);
            let (name, item) = gallery_shapes(center).swap_remove(row);
            if column == 0 {
                label(&mut page, font, p(40.0, y), name)?;
            }
            page.add_to_layer(with_paint(item, *mode, fill_stroke()))?;
        }
    }
    Ok(page)
}

/// Page 2: winding rules, holes, corner radii, group styles, dashes, and opacity.
fn winding_page(font: &FontRef, translucent: GraphicStyle) -> anyhow::Result<PdfPage> {
    let mut page = PdfPage::new_from_page_size(A4);
    let pentagram = || {
        let corners = Polygon::regular(p(0.0, 0.0), Pt(40.0), 5, 0.0)
            .rings
            .remove(0);
        [0, 2, 4, 1, 3].map(|i| corners[i])
    };
    for (column, winding) in [WindingOrder::NonZero, WindingOrder::EvenOdd]
        .into_iter()
        .enumerate()
    {
        let cx = 110.0 + column as f32 * 160.0;
        label(
            &mut page,
            font,
            p(cx - 40.0, 800.0),
            &format!("{winding:?}"),
        )?;

        let star = Polygon::new(pentagram().map(|v| p(v.x.0 + cx, v.y.0 + 740.0)))
            .with_winding_order(winding)
            .with_style(fill_stroke());
        page.add_to_layer(star)?;

        let outer = [(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)];
        let same_direction = |s: f32| outer.map(|(x, y)| p(cx + x * s, 620.0 + y * s));
        let square_with_hole = Polygon::new(same_direction(1.0))
            .with_ring(same_direction(0.5))
            .with_winding_order(winding)
            .with_style(fill_stroke());
        page.add_to_layer(square_with_hole)?;

        let donut = Path::new()
            .with_subpath(Circle::new(p(cx, 490.0), Pt(40.0)).subpaths().remove(0))
            .with_subpath(Circle::new(p(cx, 490.0), Pt(20.0)).subpaths().remove(0))
            .with_winding_order(winding)
            .with_style(fill_stroke());
        page.add_to_layer(donut)?;
    }
    label(&mut page, font, p(400.0, 740.0), "Self-intersecting star")?;
    label(&mut page, font, p(400.0, 620.0), "Ring, same direction")?;
    label(&mut page, font, p(400.0, 490.0), "Two circles as one path")?;

    label(
        &mut page,
        font,
        p(40.0, 410.0),
        "Corner radius 0, 5, 15, 30, 999 (clamped)",
    )?;
    for (i, radius) in [0.0, 5.0, 15.0, 30.0, 999.0].into_iter().enumerate() {
        let rect = Rectangle::new(Pt(40.0 + i as f32 * 105.0), Pt(320.0), Pt(90.0), Pt(70.0))
            .with_corner_radius(Pt(radius))
            .with_style(fill_stroke());
        page.add_to_layer(rect)?;
    }

    label(
        &mut page,
        font,
        p(40.0, 290.0),
        "Group style, dashed strokes, own style wins",
    )?;
    let mut group = GraphicsGroup::new().with_style(GraphicStyle {
        stroke_color: Some(STROKE),
        stroke_width: Some(Pt(1.5)),
        stroke_dash: Some(LineDash::new(vec![Pt(6.0), Pt(3.0)], Pt(0.0))),
        ..Default::default()
    });
    group.add_item(Circle::new(p(80.0, 230.0), Pt(35.0)).with_mode(PaintMode::Stroke));
    group.add_item(Ellipse::new(p(190.0, 230.0), Pt(50.0), Pt(30.0)).with_mode(PaintMode::Stroke));
    group.add_item(
        Triangle::new(p(260.0, 195.0), p(330.0, 195.0), p(295.0, 265.0))
            .with_mode(PaintMode::Stroke),
    );
    group.add_item(
        Polygon::regular(p(400.0, 230.0), Pt(35.0), 8, 22.5).with_style(GraphicStyle::fill(ACCENT)),
    );
    page.add_to_layer(group)?;

    label(
        &mut page,
        font,
        p(40.0, 160.0),
        "50% opacity through a graphics state",
    )?;
    for (i, color) in [FILL, ACCENT, GRAY_RGB].into_iter().enumerate() {
        let mut style = translucent.clone();
        style.fill_color = Some(color);
        let circle = Circle::new(p(100.0 + i as f32 * 40.0, 90.0), Pt(40.0)).with_style(style);
        page.add_to_layer(circle)?;
    }
    Ok(page)
}

/// Page 3: Bézier segments, clipping, regular polygons, and lines turned into fills.
fn paths_page(font: &FontRef) -> anyhow::Result<PdfPage> {
    let mut page = PdfPage::new_from_page_size(A4);

    label(
        &mut page,
        font,
        p(40.0, 800.0),
        "Curves: c, v, y and a filled open path",
    )?;
    let curves = Path::new()
        .move_to(p(50.0, 700.0))
        .curve_to(p(80.0, 790.0), p(140.0, 790.0), p(170.0, 700.0))
        .curve_to_v(p(230.0, 610.0), p(290.0, 700.0))
        .curve_to_y(p(340.0, 790.0), p(400.0, 700.0))
        .line_to(p(400.0, 660.0))
        .line_to(p(50.0, 660.0))
        .with_style(fill_stroke());
    page.add_to_layer(curves)?;

    label(
        &mut page,
        font,
        p(40.0, 620.0),
        "Circle clip masking stripes",
    )?;
    let mut clipped = GraphicsGroup::new();
    clipped.add_item(Circle::new(p(140.0, 520.0), Pt(80.0)).with_mode(PaintMode::Clip));
    for i in 0..10 {
        let color = if i % 2 == 0 { FILL } else { ACCENT };
        clipped.add_item(
            Rectangle::new(Pt(60.0 + i as f32 * 16.0), Pt(440.0), Pt(16.0), Pt(160.0))
                .with_style(GraphicStyle::fill(color)),
        );
    }
    page.add_to_layer(clipped)?;
    page.add_to_layer(
        Circle::new(p(140.0, 520.0), Pt(80.0)).with_style(GraphicStyle::stroke(STROKE, Pt(1.0))),
    )?;
    page.add_to_layer(
        Rectangle::from(Rect::centered(
            p(400.0, 520.0),
            Size::new(Pt(160.0), Pt(160.0)),
        ))
        .with_style(GraphicStyle::stroke(GRAY_RGB, Pt(0.5))),
    )?;
    label(
        &mut page,
        font,
        p(330.0, 610.0),
        "Unclipped stripes for comparison",
    )?;
    for i in 0..10 {
        let color = if i % 2 == 0 { FILL } else { ACCENT };
        page.add_to_layer(
            Rectangle::new(Pt(320.0 + i as f32 * 16.0), Pt(440.0), Pt(16.0), Pt(160.0))
                .with_style(GraphicStyle::fill(color)),
        )?;
    }

    label(
        &mut page,
        font,
        p(40.0, 400.0),
        "Regular polygons, 3 to 8 sides",
    )?;
    for sides in 3..=8 {
        let center = p(70.0 + (sides - 3) as f32 * 90.0, 340.0);
        page.add_to_layer(
            Polygon::regular(center, Pt(38.0), sides, 0.0).with_style(fill_stroke()),
        )?;
    }

    label(
        &mut page,
        font,
        p(40.0, 270.0),
        "Stroked lines, and the same lines filled as paths",
    )?;
    let zigzag = StraightLine::from(vec![
        p(50.0, 160.0),
        p(90.0, 240.0),
        p(130.0, 160.0),
        p(170.0, 240.0),
        p(210.0, 160.0),
    ])
    .with_style(GraphicStyle::stroke(STROKE, Pt(2.0)));
    let wave = Line {
        start: p(230.0, 200.0),
        points: vec![
            PathSegment::CurveTo {
                control1: p(260.0, 260.0),
                control2: p(290.0, 140.0),
                end: p(320.0, 200.0),
            },
            PathSegment::LineTo(p(320.0, 160.0)),
        ],
        is_closed: true,
        style: Some(GraphicStyle::stroke(STROKE, Pt(2.0))),
    };
    page.add_to_layer(zigzag.clone())?;
    page.add_to_layer(wave.clone())?;
    let shift = |path: Path, dy: f32| Path {
        subpaths: path
            .subpaths
            .into_iter()
            .map(|mut subpath| {
                let move_point = |point: PdfPosition| p(point.x.0, point.y.0 - dy);
                subpath.start = move_point(subpath.start);
                for segment in &mut subpath.segments {
                    *segment = match *segment {
                        PathSegment::LineTo(end) => PathSegment::LineTo(move_point(end)),
                        PathSegment::CurveTo {
                            control1,
                            control2,
                            end,
                        } => PathSegment::CurveTo {
                            control1: move_point(control1),
                            control2: move_point(control2),
                            end: move_point(end),
                        },
                        other => other,
                    };
                }
                subpath
            })
            .collect(),
        ..path
    };
    page.add_to_layer(shift(Path::from(zigzag), 110.0).with_style(GraphicStyle::fill(ACCENT)))?;
    page.add_to_layer(shift(Path::from(wave), 110.0).with_style(fill_stroke()))?;
    Ok(page)
}

#[test]
fn shapes_showcase() -> anyhow::Result<()> {
    test_utils::init_logger();
    let mut doc = create_test_document("shapes");
    let font = doc
        .resources
        .fonts
        .register_builtin_font(BuiltinFont::Helvetica);
    let translucent = GraphicStyle::default()
        .with_graphics_state(doc.add_graphics_state(ExtGraphicsState::opacity(0.5)));

    doc.add_page(gallery_page(&font)?);
    doc.add_page(winding_page(&font, translucent)?);
    doc.add_page(paths_page(&font)?);
    save_pdf_doc(doc, "shapes")?;

    let bytes = std::fs::read(destination_dir().join("shapes.pdf"))?;
    assert!(bytes.starts_with(b"%PDF"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/ExtGState"));
    Ok(())
}

#[test]
fn every_shape_emits_its_construction_and_paint_operators() {
    let center = p(100.0, 100.0);
    let expected: [&[&str]; 8] = [
        &["re", "f"],
        &["m", "l", "c", "l", "c", "l", "c", "l", "c", "h", "f"],
        &["m", "c", "c", "c", "c", "h", "f"],
        &["m", "c", "c", "c", "c", "h", "f"],
        &["m", "l", "l", "h", "f"],
        &["m", "l", "l", "l", "l", "l", "h", "f"],
        &["m", "l", "l", "l", "l", "l", "l", "l", "l", "l", "h", "f"],
        &["m", "c", "y", "h", "f"],
    ];
    for ((name, item), expected) in gallery_shapes(center).into_iter().zip(expected) {
        assert_eq!(names(item), expected, "{name}");
    }
}

#[test]
fn paint_mode_operators_are_consistent_across_shapes() {
    let cases = [
        (PaintMode::Fill, WindingOrder::NonZero, &["f"][..]),
        (PaintMode::Fill, WindingOrder::EvenOdd, &["f*"]),
        (PaintMode::Stroke, WindingOrder::NonZero, &["S"]),
        (PaintMode::FillStroke, WindingOrder::NonZero, &["B"]),
        (PaintMode::FillStroke, WindingOrder::EvenOdd, &["B*"]),
        (PaintMode::Clip, WindingOrder::NonZero, &["W", "n"]),
        (PaintMode::Clip, WindingOrder::EvenOdd, &["W*", "n"]),
    ];
    for (name, item) in gallery_shapes(p(0.0, 0.0)) {
        for (mode, winding, tail) in cases {
            let item = match item.clone() {
                GraphicItems::Rectangle(s) => s.with_mode(mode).with_winding_order(winding).into(),
                GraphicItems::Circle(s) => s.with_mode(mode).with_winding_order(winding).into(),
                GraphicItems::Ellipse(s) => s.with_mode(mode).with_winding_order(winding).into(),
                GraphicItems::Triangle(s) => s.with_mode(mode).with_winding_order(winding).into(),
                GraphicItems::Polygon(s) => s.with_mode(mode).with_winding_order(winding).into(),
                GraphicItems::Path(s) => s.with_mode(mode).with_winding_order(winding).into(),
                other => other,
            };
            let names = names(item);
            assert!(
                names[names.len() - tail.len()..] == *tail,
                "{name} {mode:?} {winding:?}: {names:?}"
            );
            assert_eq!(
                names.iter().filter(|n| *n == "n").count(),
                usize::from(mode == PaintMode::Clip),
                "{name} {mode:?}"
            );
        }
    }
}

#[test]
fn shape_style_wraps_in_saved_state_and_sets_mode() {
    for (name, item) in gallery_shapes(p(0.0, 0.0)) {
        let names = names(with_paint(
            item.clone(),
            PaintMode::FillStroke,
            fill_stroke(),
        ));
        assert_eq!(names.first().map(String::as_str), Some("q"), "{name}");
        assert_eq!(&names[names.len() - 2..], ["B", "Q"], "{name}");
        assert!(!self::names(item).contains(&"q".to_string()), "{name}");
    }
}

#[test]
fn style_without_mode_picks_mode_from_colors() {
    let circle = || Circle::new(p(0.0, 0.0), Pt(1.0));
    assert_eq!(circle().effective_paint_mode(), PaintMode::Fill);
    assert_eq!(
        circle()
            .with_style(GraphicStyle::stroke(BLACK_RGB, Pt(1.0)))
            .effective_paint_mode(),
        PaintMode::Stroke
    );
    assert_eq!(
        circle().with_style(fill_stroke()).effective_paint_mode(),
        PaintMode::FillStroke
    );
    assert_eq!(
        circle()
            .with_style(fill_stroke())
            .with_mode(PaintMode::Fill)
            .effective_paint_mode(),
        PaintMode::Fill
    );
}

#[test]
fn clip_in_group_applies_to_following_items() {
    let mut group = GraphicsGroup::new();
    group.add_item(
        Rectangle::new(Pt(0.0), Pt(0.0), Pt(10.0), Pt(10.0))
            .with_style(GraphicStyle::fill(FILL))
            .with_mode(PaintMode::Clip),
    );
    group.add_item(Circle::new(p(5.0, 5.0), Pt(10.0)));
    assert_eq!(
        names(group),
        ["q", "re", "W", "n", "m", "c", "c", "c", "c", "h", "f", "Q"]
    );
}

#[test]
fn any_shape_converts_to_an_equivalent_path() {
    for (name, item) in gallery_shapes(p(50.0, 50.0)) {
        let (direct, path) = match item {
            GraphicItems::Rectangle(s) => (s.subpaths(), s.to_path()),
            GraphicItems::Circle(s) => (s.subpaths(), s.to_path()),
            GraphicItems::Ellipse(s) => (s.subpaths(), s.to_path()),
            GraphicItems::Triangle(s) => (s.subpaths(), s.to_path()),
            GraphicItems::Polygon(s) => (s.subpaths(), s.to_path()),
            GraphicItems::Path(s) => (s.subpaths(), s.to_path()),
            _ => unreachable!(),
        };
        assert_eq!(direct, path.subpaths, "{name}");
    }
}

#[test]
fn lines_stay_stroked() {
    let line = StraightLine::from((vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)], true));
    assert_eq!(names(line.clone()), ["m", "l", "l", "s"]);
    assert_eq!(names(Line::from(line.clone())), ["m", "l", "l", "s"]);
    assert_eq!(names(Path::from(line)), ["m", "l", "l", "h", "f"]);
    assert!(names(StraightLine::from(vec![p(0.0, 0.0)])).is_empty());
}
