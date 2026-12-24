//! Rules every picture must keep, whatever it shows: it stays in its frame, Arabic is the
//! mirror of English, colours are readable, bad data never panics, and the exporters write
//! well-formed XML that carries the data back.

mod common;

use common::all_cases;
use serde_json::{Value, json};
use waraq_infographics::export_drawingml::{DmlOptions, Flavor, FontPolicy, to_drawingml};
use waraq_infographics::export_svg::to_svg;
use waraq_infographics::palette::TONES;
use waraq_infographics::scene::{HAlign, Shape};
use waraq_infographics::{ALL, Infographic, Kind, Options, Palette, Payload, Theme, layout, text};

// ---------------------------------------------------------------------------------------------
// Frame and text
// ---------------------------------------------------------------------------------------------

#[test]
fn every_shape_stays_inside_the_frame() {
    for case in all_cases() {
        let s = case.scene();
        let (w, h) = (s.width, s.height);
        for sh in s.flat() {
            let b = sh.bbox();
            assert!(b.x >= -0.6 && b.y >= -0.6 && b.right() <= w + 0.6 && b.bottom() <= h + 0.6, "{}: {:?} leaves the {w}x{h} frame", case.name(), b);
        }
        assert!(h > 10.0 && w > 10.0, "{}: empty frame", case.name());
    }
}

#[test]
fn text_lines_fit_their_boxes() {
    for case in all_cases() {
        let s = case.scene();
        for sh in s.flat() {
            if let Shape::Text(t) = sh {
                assert!(t.size >= 9.0 - 1e-3, "{}: text below 9 pt", case.name());
                for line in &t.lines {
                    let w = text::width(line, t.size, t.bold);
                    assert!(w <= t.rect.w * 1.05 + 2.0, "{}: line {line:?} is {w:.1} wide in a {:.1} box", case.name(), t.rect.w);
                }
                assert!(t.rect.h + 0.01 >= t.line_height * t.lines.len() as f32 * 0.99, "{}: box too short for {} lines", case.name(), t.lines.len());
            }
        }
    }
}

#[test]
fn samples_draw_without_warnings() {
    let mut bad = Vec::new();
    for case in all_cases() {
        let s = case.scene();
        if !s.warnings.is_empty() {
            bad.push(format!("{}: {:?}", case.name(), s.warnings));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn samples_have_no_company_words() {
    // Generic samples only: the library never ships company or client names.
    let banned = ["ltd", "llc", "inc.", "gmbh", "@", "http"];
    for kind in ALL {
        for rtl in [false, true] {
            let json = waraq_infographics::samples::json(kind.id(), rtl).to_lowercase();
            for b in banned {
                assert!(!json.contains(b), "{} contains {b}", kind.id());
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Right-to-left
// ---------------------------------------------------------------------------------------------

/// Types whose picture draws no fixed words of the library, so the Arabic scene is the exact
/// mirror of the English one for the same data.
const WORD_FREE: [Kind; 10] = [
    Kind::KpiCards,
    Kind::StatRows,
    Kind::ProcessCards,
    Kind::QuarterTiles,
    Kind::HBars,
    Kind::StageColumns,
    Kind::NumberedPoints,
    Kind::StatusTable,
    Kind::StatusPills,
    Kind::DotRow,
];

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn arabic_is_the_mirror_of_english() {
    for kind in WORD_FREE {
        let info = kind.sample(false);
        let en = layout(&info, &Options { rtl: false, ..Options::default() });
        let ar = layout(&info, &Options { rtl: true, ..Options::default() });
        assert!(close(en.width, ar.width) && close(en.height, ar.height), "{}: frame differs", kind.id());
        let (a, b) = (en.flat(), ar.flat());
        assert_eq!(a.len(), b.len(), "{}: shape count differs", kind.id());
        for (x, y) in a.iter().zip(b.iter()) {
            let (bx, by) = (x.bbox(), y.bbox());
            let keep = matches!(x, Shape::Poly { keep: true, .. });
            let expect_x = if keep { en.width - (bx.x + bx.w / 2.0) - by.w / 2.0 } else { en.width - bx.x - bx.w };
            assert!(
                close(by.x, expect_x) && close(by.y, bx.y) && close(by.w, bx.w) && close(by.h, bx.h),
                "{}: {:?} is not the mirror of {:?}",
                kind.id(),
                by,
                bx
            );
            if let (Shape::Text(p), Shape::Text(q)) = (x, y) {
                let swapped = match p.halign {
                    HAlign::Left => HAlign::Right,
                    HAlign::Right => HAlign::Left,
                    HAlign::Center => HAlign::Center,
                };
                assert_eq!(q.halign, swapped, "{}: text alignment is not swapped", kind.id());
                assert!(q.rtl && !p.rtl, "{}: text direction", kind.id());
            }
        }
    }
}

#[test]
fn mirroring_twice_is_the_identity() {
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Light) {
        let s = case.scene();
        let back = s.mirrored().mirrored();
        let (a, b) = (s.flat(), back.flat());
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            let (p, q) = (x.bbox(), y.bbox());
            assert!(close(p.x, q.x) && close(p.y, q.y) && close(p.w, q.w), "{}: {:?} vs {:?}", case.name(), p, q);
        }
    }
}

#[test]
fn arabic_text_is_marked_right_to_left() {
    for case in all_cases().into_iter().filter(|c| c.rtl) {
        for sh in case.scene().flat() {
            if let Shape::Text(t) = sh {
                assert!(t.rtl, "{}: a text is not right-to-left", case.name());
                assert!(!t.italic, "{}: Arabic is never slanted", case.name());
            }
        }
    }
}

#[test]
fn arabic_digits_option_changes_only_digits() {
    let info = Kind::KpiCards.sample(true);
    let plain = layout(&info, &Options { rtl: true, ..Options::default() });
    let ind = layout(&info, &Options { rtl: true, arabic_digits: true, ..Options::default() });
    let digits = |s: &waraq_infographics::Scene| -> String {
        s.flat().iter().filter_map(|x| if let Shape::Text(t) = x { Some(t.text.clone()) } else { None }).collect::<Vec<_>>().join("|")
    };
    let (a, b) = (digits(&plain), digits(&ind));
    assert!(a.chars().any(|c| c.is_ascii_digit()));
    assert!(!b.chars().any(|c| c.is_ascii_digit()), "Western digits left: {b}");
    assert!(b.chars().any(|c| ('\u{660}'..='\u{669}').contains(&c)));
}

// ---------------------------------------------------------------------------------------------
// Colours
// ---------------------------------------------------------------------------------------------

#[test]
fn text_on_every_tone_is_readable() {
    for theme in [Theme::Light, Theme::Dark] {
        let pal = Palette::of(theme);
        for t in TONES {
            let fill = pal.tone(t);
            let on = pal.on(fill);
            assert!(on.contrast(fill) >= 4.5, "{theme:?} {t}: {:.2}", on.contrast(fill));
            // A tone must also be visible as a fill on the paper.
            if t != "ink" {
                assert!(fill.contrast(pal.paper) >= 2.0, "{theme:?} {t} on paper: {:.2}", fill.contrast(pal.paper));
            }
        }
        assert!(pal.ink.contrast(pal.paper) >= 7.0);
        assert!(pal.mute.contrast(pal.paper) >= 4.5);
        assert!(pal.inv_ink.contrast(pal.inv_bg) >= 7.0);
        assert!(pal.inv_accent.contrast(pal.inv_bg) >= 4.5);
    }
}

#[test]
fn custom_colours_and_unknown_tones_do_not_break_anything() {
    let pal = Palette::of(Theme::Light);
    assert_eq!(pal.tone("#ff0000"), waraq_infographics::Rgb(255, 0, 0));
    assert_eq!(pal.tone("not-a-tone"), pal.blue);
    assert_eq!(pal.tone(""), pal.blue);
}

// ---------------------------------------------------------------------------------------------
// Data
// ---------------------------------------------------------------------------------------------

#[test]
fn every_sample_loads_and_has_its_own_kind() {
    for kind in ALL {
        for rtl in [false, true] {
            let raw = waraq_infographics::samples::json(kind.id(), rtl);
            let info: Infographic = serde_json::from_str(raw).unwrap_or_else(|e| panic!("{} {rtl}: {e}", kind.id()));
            assert_eq!(info.kind(), kind);
            assert_eq!(Kind::from_id(kind.id()), Some(kind));
            // The data survives a trip through JSON.
            let again: Infographic = serde_json::from_str(&serde_json::to_string(&info).expect("json")).expect("reload");
            assert_eq!(again, info, "{}", kind.id());
        }
    }
}

#[test]
fn empty_data_never_panics() {
    for kind in ALL {
        for rtl in [false, true] {
            let s = layout(&kind.empty(), &Options { rtl, ..Options::default() });
            assert!(s.height > 0.0, "{}", kind.id());
            let _ = to_svg(&s, 1.0);
        }
    }
}

fn walk(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    f(v);
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| walk(x, f)),
        Value::Object(m) => m.values_mut().for_each(|x| walk(x, f)),
        _ => {}
    }
}

#[test]
fn odd_values_never_panic() {
    for kind in ALL {
        let base = kind.sample(false).data_value();
        let variants: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
            (
                "negative",
                Box::new(|v: &mut Value| {
                    if v.is_number() {
                        *v = json!(-5.5)
                    }
                }),
            ),
            (
                "zero",
                Box::new(|v: &mut Value| {
                    if v.is_number() {
                        *v = json!(0)
                    }
                }),
            ),
            (
                "huge",
                Box::new(|v: &mut Value| {
                    if v.is_number() {
                        *v = json!(1.0e12)
                    }
                }),
            ),
            (
                "long text",
                Box::new(|v: &mut Value| {
                    if v.is_string() {
                        *v = json!("long ".repeat(400))
                    }
                }),
            ),
            (
                "empty text",
                Box::new(|v: &mut Value| {
                    if v.is_string() {
                        *v = json!("")
                    }
                }),
            ),
            (
                "arabic text",
                Box::new(|v: &mut Value| {
                    if v.is_string() {
                        *v = json!("نص عربي طويل جدًا يحتوي على أرقام ١٢٣ و 456")
                    }
                }),
            ),
        ];
        for (label, f) in &variants {
            let mut data = base.clone();
            walk(&mut data, &mut |v| f(v));
            let Ok(info) = Infographic::from_data(kind, &data) else { continue };
            for rtl in [false, true] {
                for width in [80.0, 200.0, 720.0, 4000.0] {
                    let s = layout(&info, &Options { width, rtl, ..Options::default() });
                    assert!(s.width.is_finite() && s.height.is_finite() && s.height > 0.0, "{} {label} {width}", kind.id());
                    let svg = to_svg(&s, 1.0);
                    assert!(
                        !svg.contains("NaN") && !svg.contains("=\"inf") && !svg.contains("=\"-inf"),
                        "{} {label}: non-finite number in the SVG",
                        kind.id()
                    );
                }
            }
        }
    }
}

#[test]
fn many_rows_warn_instead_of_breaking() {
    let mut warned = 0;
    for kind in ALL {
        let mut data = kind.sample(false).data_value();
        walk(&mut data, &mut |v| {
            if let Value::Array(a) = v {
                if let Some(first) = a.first().cloned() {
                    if first.is_object() {
                        while a.len() < 40 {
                            a.push(first.clone());
                        }
                    }
                }
            }
        });
        let Ok(info) = Infographic::from_data(kind, &data) else { continue };
        let s = layout(&info, &Options::default());
        if s.warnings.iter().any(|w| w.code == "too_many") {
            warned += 1;
        }
        assert!(s.height.is_finite());
    }
    assert!(warned >= 10, "only {warned} types warn about too many rows");
}

#[test]
fn bad_widths_are_clamped() {
    let info = Kind::KpiCards.sample(false);
    for width in [f32::NAN, f32::INFINITY, -5.0, 0.0, 1.0e9] {
        let s = layout(&info, &Options { width, ..Options::default() });
        assert!(s.width.is_finite() && s.width >= 80.0 && s.width <= 4000.0, "{width}: {}", s.width);
    }
}

#[test]
fn background_option_adds_a_padded_card() {
    let info = Kind::CalloutBand.sample(false);
    let a = layout(&info, &Options::default());
    let b = layout(&info, &Options { background: true, ..Options::default() });
    assert!(b.height > a.height);
    assert!(matches!(b.shapes[0], Shape::Rect { .. }));
}

// ---------------------------------------------------------------------------------------------
// Exporters
// ---------------------------------------------------------------------------------------------

fn parse<'a>(xml: &'a str, what: &str) -> roxmltree::Document<'a> {
    roxmltree::Document::parse(xml).unwrap_or_else(|e| panic!("{what} is not well-formed: {e}"))
}

#[test]
fn svg_is_well_formed_and_has_the_text() {
    for case in all_cases() {
        let s = case.scene();
        let svg = to_svg(&s, 1.0);
        let doc = parse(&svg, &case.name());
        assert_eq!(doc.root_element().tag_name().name(), "svg");
        let texts = doc.descendants().filter(|n| n.has_tag_name("text")).count();
        let lines: usize =
            s.flat().iter().map(|x| if let Shape::Text(t) = x { t.lines.iter().filter(|l| !l.trim().is_empty()).count() } else { 0 }).sum();
        assert_eq!(texts, lines, "{}: SVG text lines", case.name());
        // The alternative text is in the file.
        assert!(doc.descendants().any(|n| n.has_tag_name("desc") && n.text().is_some_and(|t| t == s.alt)), "{}", case.name());
    }
}

fn dml(case_scene: &waraq_infographics::Scene, flavor: Flavor, payload: Option<String>) -> String {
    to_drawingml(case_scene, &DmlOptions { flavor, fonts: FontPolicy::Compatible, x: 36.0, y: 72.0, id_start: 10, payload })
}

#[test]
fn drawingml_is_well_formed_in_both_flavours() {
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Light) {
        let s = case.scene();
        for flavor in [Flavor::Pptx, Flavor::Docx] {
            let xml = dml(&s, flavor, None);
            let doc = parse(&xml, &format!("{} {flavor:?}", case.name()));
            let root = doc.root_element().tag_name().name();
            assert_eq!(root, if flavor == Flavor::Pptx { "grpSp" } else { "drawing" });
            // One text box per text shape that has text.
            let boxes = doc.descendants().filter(|n| n.has_tag_name("t")).count();
            let want = s.flat().iter().filter(|x| matches!(x, Shape::Text(t) if !t.text.trim().is_empty())).count();
            assert_eq!(boxes, want, "{} {flavor:?}: text boxes", case.name());
        }
    }
}

#[test]
fn pptx_shape_ids_are_unique() {
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Light && !c.rtl) {
        let xml = dml(&case.scene(), Flavor::Pptx, None);
        let doc = parse(&xml, &case.name());
        let mut ids: Vec<&str> = doc.descendants().filter(|n| n.has_tag_name("cNvPr")).filter_map(|n| n.attribute("id")).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "{}: duplicate shape ids", case.name());
    }
}

#[test]
fn drawingml_is_a_group_of_the_scene_size() {
    let s = Kind::KpiCards.sample(false);
    let scene = layout(&s, &Options::default());
    let xml = dml(&scene, Flavor::Pptx, None);
    let doc = parse(&xml, "kpi");
    let ext = doc.descendants().find(|n| n.has_tag_name("ext") && n.attribute("cx").is_some()).expect("group extent");
    let cx: i64 = ext.attribute("cx").expect("cx").parse().expect("number");
    assert_eq!(cx, (scene.width * 12700.0).round() as i64);
    let off = doc.descendants().find(|n| n.has_tag_name("off")).expect("offset");
    assert_eq!(off.attribute("x"), Some("457200"));
    assert_eq!(off.attribute("y"), Some("914400"));
}

#[test]
fn the_payload_rides_in_the_file_and_rebuilds_the_picture() {
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Light) {
        let info = case.kind.sample(case.rtl);
        let opts = case.options();
        let scene = layout(&info, &opts);
        let json = Payload::new(&info, &opts).to_json();
        for flavor in [Flavor::Pptx, Flavor::Docx] {
            let xml = dml(&scene, flavor, Some(json.clone()));
            let doc = parse(&xml, &case.name());
            let ig = doc
                .descendants()
                .find(|n| n.has_tag_name((waraq_infographics::payload::NS, "ig")))
                .unwrap_or_else(|| panic!("{} {flavor:?}: no payload", case.name()));
            let back = Payload::from_json(ig.text().expect("payload text")).expect("payload parses");
            let info2 = back.infographic().expect("data");
            assert_eq!(info2, info, "{}", case.name());
            assert_eq!(to_svg(&layout(&info2, &back.options()), 1.0), to_svg(&scene, 1.0), "{}: the rebuilt picture differs", case.name());
        }
    }
}

#[test]
fn texts_with_xml_characters_are_escaped() {
    let info =
        Infographic::from_data(Kind::CalloutBand, &json!({"label": "A & B <C>", "text": "\"quoted\" 'x' < > &", "tone": "good"})).expect("data");
    let s = layout(&info, &Options::default());
    for xml in [to_svg(&s, 1.0), dml(&s, Flavor::Pptx, None), dml(&s, Flavor::Docx, None)] {
        let _ = parse(&xml, "escaped text");
    }
}

#[test]
fn bold_and_slanted_text_is_marked_in_drawingml() {
    let s = Kind::Decisions.sample(false);
    let scene = layout(&s, &Options::default());
    let xml = dml(&scene, Flavor::Pptx, None);
    assert!(xml.contains(" b=\"1\""));
    assert!(xml.contains(" i=\"1\""), "the conclusion is slanted in English");
    let ar = layout(&Kind::Decisions.sample(true), &Options { rtl: true, ..Options::default() });
    assert!(!dml(&ar, Flavor::Pptx, None).contains(" i=\"1\""), "Arabic is never slanted");
    assert!(dml(&ar, Flavor::Pptx, None).contains("rtl=\"1\""));
}

#[test]
fn svg_scale_changes_pixels_not_the_picture() {
    let s = Kind::HBars.sample(false);
    let scene = layout(&s, &Options::default());
    let a = to_svg(&scene, 1.0);
    let b = to_svg(&scene, 1.5);
    assert!(a.contains("viewBox=\"0 0 720 "));
    assert!(b.contains("width=\"1080\""));
    let strip = |x: &str| x.lines().filter(|l| !l.starts_with("<svg")).collect::<Vec<_>>().join("\n");
    assert_eq!(strip(&a), strip(&b));
}

// ---------------------------------------------------------------------------------------------
// Review-gate rules: status is never colour alone, signs stay with their digits in Arabic,
// every surface comes from the tokens, text is readable on whatever it sits on.
// ---------------------------------------------------------------------------------------------

fn shape_signature(sh: &Shape) -> String {
    match sh {
        Shape::Rect { r, radius, fill, stroke } => format!("R{:.0}x{:.0}r{:.0}f{}s{}", r.w, r.h, radius, fill.is_some(), stroke.is_some()),
        Shape::Ellipse { r, fill, stroke } => format!("E{:.0}x{:.0}f{}s{}", r.w, r.h, fill.is_some(), stroke.is_some()),
        Shape::Line { .. } => "L".to_string(),
        Shape::Poly { pts, closed, .. } => format!("P{}c{}", pts.len(), closed),
        Shape::Text(_) => "T".to_string(),
        Shape::Group { children, .. } => format!("G[{}]", children.iter().map(shape_signature).collect::<Vec<_>>().join(",")),
    }
}

fn groups_named<'a>(shapes: &'a [Shape], name: &str, out: &mut Vec<&'a Shape>) {
    for s in shapes {
        if let Shape::Group { name: n, children } = s {
            if n == name {
                out.push(s);
            } else {
                groups_named(children, name, out);
            }
        }
    }
}

#[test]
fn dot_row_status_is_not_colour_alone() {
    // Each group of dots must differ from every other in shape, not only in colour: the
    // signature below leaves colour out on purpose.
    let info = Kind::DotRow.sample(false);
    let Infographic::DotRow(d) = &info else { panic!("a dot row") };
    let scene = layout(&info, &Options::default());
    let mut dots = Vec::new();
    groups_named(&scene.shapes, "Dot", &mut dots);
    // Groups of the same tone must not be told apart either: use one tone for all.
    let mut same = d.clone();
    for g in same.groups.iter_mut() {
        g.tone = "blue".to_string();
    }
    let scene_same = layout(&Infographic::DotRow(same.clone()), &Options::default());
    let mut dots_same = Vec::new();
    groups_named(&scene_same.shapes, "Dot", &mut dots_same);
    let mut sigs: Vec<String> = Vec::new();
    let mut at = 0usize;
    for g in &same.groups {
        let n = (g.count as usize).min(300);
        if n > 0 {
            sigs.push(shape_signature(dots_same[at]));
        }
        at += n;
    }
    let mut distinct = sigs.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), sigs.len(), "dot groups share a shape: {sigs:?}");
    assert!(sigs.len() >= 3);
    assert!(!dots.is_empty());
}

#[test]
fn signed_numbers_keep_their_sign_in_arabic() {
    let mut checked = 0;
    for case in all_cases().into_iter().filter(|c| c.rtl) {
        let s = case.scene();
        for sh in s.flat() {
            if let Shape::Text(t) = sh {
                assert_eq!(text::isolate_numbers(&t.text), t.text, "{}: a number is not isolated in {:?}", case.name(), t.text);
                if t.text.contains('\u{2066}') {
                    checked += 1;
                }
            }
        }
    }
    // The Arabic samples of variance_bars and bullet_bars carry signed values.
    assert!(checked >= 20, "only {checked} isolated numbers found");
}

#[test]
fn surfaces_are_tokens_never_white_in_the_dark_theme() {
    let pal = Palette::of(Theme::Dark);
    assert!(pal.inv_bg.luminance() < 0.2, "the dark inverse panel is too light");
    assert!(pal.inv_accent.contrast(pal.inv_bg) >= 4.5);
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Dark) {
        for sh in case.scene().flat() {
            if let Shape::Rect { fill: Some(c), .. } | Shape::Ellipse { fill: Some(c), .. } = sh {
                assert!(c.luminance() < 0.9, "{}: a near-white surface {:?} in the dark theme", case.name(), c);
            }
        }
    }
}

#[test]
fn text_is_readable_on_what_it_sits_on() {
    let mut bad = Vec::new();
    for case in all_cases() {
        let s = case.scene();
        let pal = Palette::of(case.theme);
        let flat = s.flat();
        for (i, sh) in flat.iter().enumerate() {
            let Shape::Text(t) = sh else { continue };
            if t.text.trim().is_empty() {
                continue;
            }
            let (cx, cy) = (t.rect.x + t.rect.w / 2.0, t.rect.y + t.rect.h / 2.0);
            let mut bg = pal.paper;
            for under in &flat[..i] {
                match under {
                    Shape::Rect { r, fill: Some(f), .. } if cx >= r.x && cx <= r.right() && cy >= r.y && cy <= r.bottom() => bg = *f,
                    Shape::Ellipse { r, fill: Some(f), .. } => {
                        let (rx, ry) = (r.w / 2.0, r.h / 2.0);
                        let (dx, dy) = (cx - (r.x + rx), cy - (r.y + ry));
                        if rx > 0.0 && ry > 0.0 && (dx / rx).powi(2) + (dy / ry).powi(2) <= 1.0 {
                            bg = *f;
                        }
                    }
                    _ => {}
                }
            }
            let large = t.size >= 18.0 || (t.bold && t.size >= 14.0);
            let need = if large { 3.0 } else { 4.5 };
            let got = t.color.contrast(bg);
            if got < need {
                bad.push(format!("{}: {:?} is {:.2}:1 on {:?} (needs {need})", case.name(), t.text, got, bg));
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "{} unreadable texts:\n{}", bad.len(), bad.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// Options (spec 3.41) and the caveat note
// ---------------------------------------------------------------------------------------------

fn scene_of(v: Value, rtl: bool) -> waraq_infographics::Scene {
    let info: Infographic = serde_json::from_value(v).expect("valid data");
    layout(&info, &Options { rtl, ..Options::default() })
}

#[test]
fn a_figure_without_a_note_is_flagged_and_with_one_it_is_taller() {
    for rtl in [false, true] {
        let bare = scene_of(json!({"kind":"kpi_cards","data":{"items":[{"value":"5","text":"things","tone":"ink"}]}}), rtl);
        assert!(bare.warnings.iter().any(|w| w.code == "no_caveat"), "no_caveat missing");
        let noted =
            scene_of(json!({"kind":"kpi_cards","data":{"caveat":"n = 12, indicative","items":[{"value":"5","text":"things","tone":"ink"}]}}), rtl);
        assert!(noted.warnings.iter().all(|w| w.code != "no_caveat"));
        assert!(noted.height > bare.height, "the note is part of the height");
    }
}

#[test]
fn options_change_the_picture_and_never_warn() {
    let note = "Sample.";
    let cases = [
        (
            json!({"kind":"kpi_cards","data":{"caveat":note,"items":[{"value":"5","text":"things","tone":"ink"},{"value":"7","text":"more","tone":"good"}]}}),
            json!({"kind":"kpi_cards","data":{"caveat":note,"progress":[64.0,null],"items":[{"value":"5","text":"things","tone":"ink"},{"value":"7","text":"more","tone":"good"}]}}),
        ),
        (
            json!({"kind":"chain","data":{"caveat":note,"items":[{"state":"done","text":"first"},{"state":"todo","text":"second"}]}}),
            json!({"kind":"chain","data":{"caveat":note,"numbered":true,"items":[{"state":"done","text":"first"},{"state":"todo","text":"second"}]}}),
        ),
        (
            json!({"kind":"stage_columns","data":{"caveat":note,"stages":[{"label":"A","count":10.0},{"label":"B","count":6.0}]}}),
            json!({"kind":"stage_columns","data":{"caveat":note,"plain":true,"stages":[{"label":"A","count":10.0},{"label":"B","count":6.0}]}}),
        ),
        (
            json!({"kind":"tier_cards","data":{"caveat":note,"tiers":[{"name":"T","tone":"blue","items":[{"value":"40","text":"x"}]}]}}),
            json!({"kind":"tier_cards","data":{"caveat":note,"text_only":true,"tiers":[{"name":"T","tone":"blue","items":[{"value":"40","text":"x"}]}]}}),
        ),
        (
            json!({"kind":"table","data":{"caveat":note,"header":["A","B"],"rows":[{"cells":["x","1"]},{"cells":["Total","1"]}]}}),
            json!({"kind":"table","data":{"caveat":note,"total_row":true,"header":["A","B"],"rows":[{"cells":["x","1"]},{"cells":["Total","1"]}]}}),
        ),
    ];
    for (plain, with) in cases {
        for rtl in [false, true] {
            let a = scene_of(plain.clone(), rtl);
            let b = scene_of(with.clone(), rtl);
            assert!(b.warnings.is_empty(), "{:?}: {:?}", with["kind"], b.warnings);
            assert!(to_svg(&a, 1.0) != to_svg(&b, 1.0), "{:?}: the option changes nothing", with["kind"]);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Arabic base direction, stated totals, margins, legends
// ---------------------------------------------------------------------------------------------

#[test]
fn every_arabic_line_is_ordered_right_to_left_in_every_exporter() {
    for case in all_cases().into_iter().filter(|c| c.rtl && c.theme == Theme::Light) {
        let s = case.scene();
        // SVG: the renderer picks the direction from the first strong character, so every line
        // starts and ends with a right-to-left mark.
        let svg = to_svg(&s, 1.0);
        let doc = parse(&svg, &case.name());
        let mut n = 0;
        for t in doc.descendants().filter(|n| n.has_tag_name("text")) {
            let txt = t.text().unwrap_or("");
            assert!(txt.starts_with('\u{200f}') && txt.ends_with('\u{200f}'), "{}: SVG line without a right-to-left base: {txt:?}", case.name());
            assert_eq!(t.attribute("direction"), Some("rtl"), "{}", case.name());
            n += 1;
        }
        assert!(n > 0, "{}: no text", case.name());
        // PowerPoint: every paragraph says rtl; Word: every paragraph is bidi.
        let pptx = dml(&s, Flavor::Pptx, None);
        assert_eq!(pptx.matches("<a:p>").count(), pptx.matches(" rtl=\"1\"/>").count(), "{}: pptx paragraphs", case.name());
        let docx = dml(&s, Flavor::Docx, None);
        assert_eq!(docx.matches("<w:p>").count(), docx.matches("<w:bidi/>").count(), "{}: docx paragraphs", case.name());
    }
}

#[test]
fn text_that_starts_or_ends_with_a_number_or_a_sign_keeps_its_order_in_arabic() {
    let samples = ["7 كتب، أُعيد منها 5", "30% من الطلبات.", "تمّ 12.", "م 2.2", "(+4.5%) أعلى من الخطة", "الإجمالي: 160 ريالًا", "-3 نقاط"];
    for s in samples {
        let scene = scene_of(json!({"kind":"callout_band","data":{"caveat":"ملاحظة.","label":"ن","text":s,"tone":"good"}}), true);
        let svg = to_svg(&scene, 1.0);
        let doc = parse(&svg, s);
        let line = doc
            .descendants()
            .filter(|n| n.has_tag_name("text"))
            .map(|n| n.text().unwrap_or("").to_string())
            .find(|t| text::strip_isolates(t).contains(s))
            .unwrap_or_else(|| panic!("no SVG line for {s:?}"));
        assert!(line.starts_with('\u{200f}') && line.ends_with('\u{200f}'), "{s:?}: {line:?}");
        // Each number is its own left-to-right run, so its digits and sign stay together.
        for num in s.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | '%'))).filter(|t| t.chars().any(|c| c.is_ascii_digit())) {
            let core = num.trim_end_matches('.');
            assert!(line.contains(&format!("\u{2066}{core}")), "{s:?}: {core} is not isolated in {line:?}");
        }
    }
}

#[test]
fn parts_add_up_to_the_total_the_title_states() {
    for rtl in [false, true] {
        let Infographic::SplitBar(d) = Kind::SplitBar.sample(rtl) else { panic!("not a split_bar") };
        let stated: Vec<f64> = d.title.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter_map(|t| t.parse().ok()).collect();
        let sum: f64 = d.segments.iter().map(|s| s.value).sum();
        if !stated.is_empty() {
            assert!(stated.iter().any(|v| (v - sum).abs() < 1e-9), "split_bar (rtl={rtl}): parts add up to {sum}, the title says {stated:?}");
        }
    }
}

#[test]
fn every_picture_keeps_a_margin_around_its_shapes() {
    for case in all_cases().into_iter().filter(|c| c.theme == Theme::Light) {
        let s = case.scene();
        for sh in s.flat() {
            let b = sh.bbox();
            assert!(
                b.x >= 1.5 && b.y >= 1.5 && b.right() <= s.width - 1.5 && b.bottom() <= s.height - 1.5,
                "{}: {:?} touches the frame edge of {}x{}",
                case.name(),
                b,
                s.width,
                s.height
            );
        }
    }
}

fn texts_of(case_kind: Kind, rtl: bool) -> Vec<String> {
    let s = layout(&case_kind.sample(rtl), &Options { width: case_kind.default_width(), rtl, ..Options::default() });
    s.flat().iter().filter_map(|x| if let Shape::Text(t) = x { Some(text::strip_isolates(&t.text)) } else { None }).collect()
}

#[test]
fn bullet_bars_print_the_actual_value_and_explain_their_marks() {
    for rtl in [false, true] {
        let Infographic::BulletBars(d) = Kind::BulletBars.sample(rtl) else { panic!() };
        let texts = texts_of(Kind::BulletBars, rtl);
        for r in &d.rows {
            let want = format!("{}%", text::num(r.actual));
            assert!(texts.iter().any(|t| *t == want), "bullet_bars (rtl={rtl}): the actual value {want} is not printed");
        }
        let words = waraq_infographics::strings::words(rtl);
        for w in [words.plan, words.on_plan, words.near_plan, words.far_below] {
            assert!(texts.iter().any(|t| t == w), "bullet_bars (rtl={rtl}): legend lacks {w:?}");
        }
    }
}

#[test]
fn range_dots_name_their_columns_and_their_highlighted_dot() {
    for rtl in [false, true] {
        let Infographic::RangeDots(d) = Kind::RangeDots.sample(rtl) else { panic!() };
        let texts = texts_of(Kind::RangeDots, rtl);
        assert!(!d.col_heads.is_empty() && !d.highlight.is_empty());
        for h in d.col_heads.iter().chain(std::iter::once(&d.highlight)) {
            assert!(texts.iter().any(|t| t == h), "range_dots (rtl={rtl}): {h:?} is not drawn");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Review gate, round 2: names, keys and figures that must agree with each other
// ---------------------------------------------------------------------------------------------

fn texts_in(scene: &waraq_infographics::Scene) -> Vec<String> {
    scene.flat().iter().filter_map(|x| if let Shape::Text(t) = x { Some(text::strip_isolates(&t.text)) } else { None }).collect()
}

#[test]
fn no_text_is_smaller_than_nine_points() {
    for case in all_cases() {
        for sh in case.scene().flat() {
            if let Shape::Text(t) = sh {
                assert!(t.size >= 9.0 - 1e-3, "{}: text of {} pt", case.name(), t.size);
            }
        }
    }
}

#[test]
fn priority_matrix_names_a_point_by_the_quadrant_its_axes_put_it_in() {
    // x is the cost, growing to the right; y is the benefit, growing upwards.
    let quadrants = ["Alpha", "Bravo", "Charlie", "Delta"];
    let cases = [((10.0, 90.0), 0), ((90.0, 90.0), 1), ((10.0, 10.0), 2), ((90.0, 10.0), 3)];
    for rtl in [false, true] {
        for ((x, y), want) in cases {
            let s = scene_of(
                json!({"kind":"priority_matrix","data":{"caveat":"n","x_label":"Cost","y_label":"Benefit","quadrants":quadrants,
                    "points":[{"n":1,"label":"One","x":x,"y":y}]}}),
                rtl,
            );
            let texts = texts_in(&s);
            for (k, q) in quadrants.iter().enumerate() {
                // The corner names are upper case; the list under a point keeps the name as written.
                assert_eq!(texts.iter().any(|t| t == q), k == want, "rtl={rtl} ({x},{y}): {q} listed wrongly");
            }
        }
    }
}

#[test]
fn the_priority_matrix_sample_calls_cheap_and_useful_a_quick_win() {
    for rtl in [false, true] {
        let Infographic::PriorityMatrix(d) = Kind::PriorityMatrix.sample(rtl) else { panic!() };
        assert_eq!(d.quadrants.len(), 4);
        let en = ["Quick wins", "Plan", "Low priority", "Skip"];
        let ar = ["مكاسب سريعة", "تخطيط", "أولوية منخفضة", "تجاهل"];
        let want = if rtl { ar } else { en };
        for (k, q) in d.quadrants.iter().enumerate() {
            assert_eq!(q, want[k], "quadrant {k} (rtl={rtl})");
        }
        // Every quadrant holds at least one point, so every name is used.
        for k in 0..4 {
            let n = d.points.iter().filter(|p| (if p.x >= 50.0 { 1 } else { 0 }) + (if p.y >= 50.0 { 0 } else { 2 }) == k).count();
            assert!(n > 0, "no point in quadrant {k}");
        }
    }
}

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    let k = v.len();
    if k % 2 == 1 { v[k / 2] } else { (v[k / 2 - 1] + v[k / 2]) / 2.0 }
}

#[test]
fn range_dots_median_is_computed_from_the_dots_and_the_figure_says_what_it_measures() {
    for rtl in [false, true] {
        let Infographic::RangeDots(d) = Kind::RangeDots.sample(rtl) else { panic!() };
        assert!(d.show_median && d.median.is_none(), "the sample leaves the median to the code");
        assert!(!d.title.trim().is_empty(), "the sample says what the dots measure");
        let mut all: Vec<f64> = d.rows.iter().flat_map(|r| r.values.iter().copied()).collect();
        let m = median(&mut all);
        let words = waraq_infographics::strings::words(rtl);
        let texts = texts_of(Kind::RangeDots, rtl);
        let want = format!("{} {}", words.median_all, text::num(m));
        assert!(texts.iter().any(|t| *t == want), "range_dots (rtl={rtl}): {want:?} is not drawn; got {texts:?}");
        assert!(texts.iter().any(|t| t.to_uppercase() == d.title.to_uppercase()), "range_dots (rtl={rtl}): the title is not drawn");
    }
}

#[test]
fn a_median_given_by_hand_is_kept() {
    let s = scene_of(
        json!({"kind":"range_dots","data":{"caveat":"n","median":3.0,"show_median":true,"legend":["a","b"],
            "rows":[{"label":"r","values":[1.0,9.0],"end_label":"","cols":[]}]}}),
        false,
    );
    let words = waraq_infographics::strings::words(false);
    assert!(texts_in(&s).iter().any(|t| *t == format!("{} 3", words.median)));
}

#[test]
fn person_row_explains_its_dashed_figures() {
    for rtl in [false, true] {
        let Infographic::PersonRow(d) = Kind::PersonRow.sample(rtl) else { panic!() };
        assert!(d.missing > 0 && d.missing <= d.count);
        assert_eq!(d.labels.len() as u32, d.count, "the sample names every figure");
        let words = waraq_infographics::strings::words(rtl);
        let texts = texts_of(Kind::PersonRow, rtl);
        for w in [words.filled, words.vacant] {
            assert!(texts.iter().any(|t| t == w), "person_row (rtl={rtl}): the key lacks {w:?}");
        }
        for l in &d.labels {
            assert!(texts.iter().any(|t| t == l), "person_row (rtl={rtl}): label {l:?} is not drawn");
        }
    }
}

#[test]
fn person_row_flags_labels_that_do_not_match_the_figures() {
    let data = |count: u32, labels: &[&str]| json!({"kind":"person_row","data":{"caveat":"n","count":count,"missing":1,"labels":labels}});
    let seven = ["a", "b", "c", "d", "e", "f", "g"];
    for rtl in [false, true] {
        let too_many = scene_of(data(5, &seven), rtl);
        assert!(too_many.warnings.iter().any(|w| w.code == "labels_mismatch"), "labels beyond the figures are dropped without a word");
        let too_few = scene_of(data(7, &seven[..4]), rtl);
        assert!(too_few.warnings.iter().any(|w| w.code == "labels_mismatch"), "figures left without a name go unflagged");
        let right = scene_of(data(7, &seven), rtl);
        assert!(right.warnings.is_empty(), "{:?}", right.warnings);
        let none = scene_of(data(7, &[]), rtl);
        assert!(none.warnings.iter().all(|w| w.code != "labels_mismatch"), "no labels at all is allowed");
    }
}

#[test]
fn status_legend_and_rows_use_the_same_words() {
    for rtl in [false, true] {
        let Infographic::StatusDots(d) = Kind::StatusDots.sample(rtl) else { panic!() };
        let words = waraq_infographics::strings::words(rtl);
        let texts = texts_of(Kind::StatusDots, rtl);
        for w in [words.done, words.partly, words.not_started] {
            assert!(texts.iter().any(|t| t == w), "status_dots (rtl={rtl}): the key lacks {w:?}");
        }
        for r in d.rows.iter().filter(|r| r.status == "none") {
            assert_eq!(r.note, words.not_started, "status_dots (rtl={rtl}): a row says one thing, the key another");
        }
    }
}

#[test]
fn blocked_is_a_cross_in_every_design_not_an_exclamation_mark() {
    for kind in [Kind::Chain, Kind::Tracker, Kind::WbsTree, Kind::Table] {
        for rtl in [false, true] {
            assert!(!texts_of(kind, rtl).iter().any(|t| t == "!"), "{} (rtl={rtl}) still draws an exclamation mark", kind.id());
        }
    }
}

#[test]
fn colours_come_with_a_key() {
    for rtl in [false, true] {
        let words = waraq_infographics::strings::words(rtl);
        let has = |kind: Kind, w: &str| texts_of(kind, rtl).iter().any(|t| t == w);
        for w in [words.over_plan, words.under_plan] {
            assert!(has(Kind::VarianceBars, w), "variance_bars (rtl={rtl}) lacks {w:?}");
        }
        for w in [words.sev_good, words.sev_warn, words.sev_bad] {
            assert!(has(Kind::Table, w), "table (rtl={rtl}) lacks {w:?}");
        }
        for w in [words.date_only, words.outside, words.done, words.planned] {
            assert!(has(Kind::GanttRange, w), "gantt_range (rtl={rtl}) lacks {w:?}");
        }
    }
}

#[test]
fn heat_table_percentages_are_possible_for_the_size_of_each_column() {
    for rtl in [false, true] {
        let Infographic::HeatTable(d) = Kind::HeatTable.sample(rtl) else { panic!() };
        for r in &d.rows {
            for (j, v) in r.values.iter().enumerate() {
                let (Some(v), Some(n)) = (v, d.counts.get(j)) else { continue };
                let k = (v * n / 100.0).round();
                assert!((100.0 * k / n).round() == v.round(), "heat_table (rtl={rtl}): {v}% is not a whole number of {n} people ({})", r.label);
            }
        }
    }
}

#[test]
fn stacked_100_rows_add_up_and_agree_with_the_bars_of_the_same_loans() {
    for rtl in [false, true] {
        let Infographic::Stacked100(d) = Kind::Stacked100.sample(rtl) else { panic!() };
        let Infographic::HBars(h) = Kind::HBars.sample(rtl) else { panic!() };
        for r in &d.rows {
            let sum: f64 = r.counts.iter().sum();
            let stated: f64 = r.right[0].trim().parse().expect("a number");
            assert_eq!(sum, stated, "stacked_100 (rtl={rtl}) {}: the parts add up to {sum}, the row says {stated}", r.label);
            assert!(h.rows.iter().any(|b| b.value == stated), "stacked_100 (rtl={rtl}) {}: {stated} loans appear nowhere in h_bars", r.label);
        }
    }
}

#[test]
fn scenario_cards_count_in_one_period() {
    for rtl in [false, true] {
        let Infographic::ScenarioCards(d) = Kind::ScenarioCards.sample(rtl) else { panic!() };
        for k in 0..2 {
            let units: Vec<&str> = d.cards.iter().map(|c| c.numbers[k].text.as_str()).collect();
            assert!(units.windows(2).all(|w| w[0] == w[1]), "scenario_cards (rtl={rtl}): number {k} is counted in {units:?}");
        }
    }
}

#[test]
fn a_bigger_treemap_box_never_says_less_than_a_smaller_one() {
    for rtl in [false, true] {
        let scene = layout(&Kind::Treemap.sample(rtl), &Options { rtl, ..Options::default() });
        let mut said: Vec<usize> = Vec::new();
        for i in 1..=12 {
            let mut g = Vec::new();
            groups_named(&scene.shapes, &format!("Box {i}"), &mut g);
            let Some(Shape::Group { children, .. }) = g.first().copied() else { break };
            said.push(children.iter().filter(|c| matches!(c, Shape::Text(_))).count());
        }
        assert!(said.len() >= 4);
        for w in said.windows(2) {
            assert!(w[0] >= w[1].min(2), "treemap (rtl={rtl}): a smaller box says more than a bigger one: {said:?}");
        }
        let words_boxes = said.iter().filter(|n| **n >= 2).count();
        assert!(words_boxes >= 3, "treemap (rtl={rtl}): too few boxes carry their words: {said:?}");
    }
}

#[test]
fn clustered_columns_say_what_they_count() {
    for rtl in [false, true] {
        let Infographic::ClusteredColumns(d) = Kind::ClusteredColumns.sample(rtl) else { panic!() };
        assert!(!d.title.trim().is_empty());
        assert!(texts_of(Kind::ClusteredColumns, rtl).iter().any(|t| t.to_uppercase() == d.title.to_uppercase()), "the title is not drawn");
    }
}

#[test]
fn quarter_tiles_name_their_quarters_in_the_language_of_the_figure() {
    let Infographic::QuarterTiles(d) = Kind::QuarterTiles.sample(true) else { panic!() };
    for t in &d.tiles {
        assert!(!t.period.chars().any(|c| c.is_ascii_alphabetic()), "Latin letters in the Arabic period {:?}", t.period);
    }
}

#[test]
fn the_gantt_key_names_outside_parties_in_words_and_never_with_a_sample_word() {
    for rtl in [false, true] {
        let texts = texts_of(Kind::GanttRange, rtl);
        assert!(!texts.iter().any(|t| t == "Ab" || t == "أب"), "gantt_range (rtl={rtl}) still draws a sample word in its key");
    }
}

#[test]
fn the_clustered_columns_sample_is_on_the_scale_of_the_other_visit_figures() {
    // Elsewhere the samples say 3,480 visits in a month; the columns are in hundreds.
    for rtl in [false, true] {
        let big = texts_of(Kind::ClusteredColumns, rtl).iter().filter_map(|t| t.parse::<f64>().ok()).fold(0.0f64, f64::max);
        assert!(big * 100.0 < 5000.0 && big * 100.0 > 2500.0, "clustered_columns (rtl={rtl}): largest column is {big} hundreds");
    }
}
