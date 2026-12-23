//! Proofs for putting an infographic into a `.pptx` (the Slides plan, steps P0 to P2).
//!
//! The exporter's group is injected into every slide of a deck written by `waraq-pptx`, then
//! read back with `waraq-pptx`. The decks are also written to `WARAQ_PROOF_DIR` (default
//! `target/proofs`) so the workflow can validate them with the Open XML SDK and draw them with
//! LibreOffice. Nothing here opens a window.

mod common;

use std::sync::Arc;

use common::{Case, all_cases};
use waraq_infographics::Payload;
use waraq_infographics::export_drawingml::{DmlOptions, Flavor, FontPolicy, to_drawingml};
use waraq_pptx::{Defaults, Plain, Presentation, Shape, ShapeKind, Size, Slide, SlideId};
use waraq_zip::{Archive, Compression, Limits, Writer};

const X: f32 = 20.0;
const Y: f32 = 20.0;
const GROUP_PAYLOAD_URI: &str = "urn:waraq:infographic";

fn proof_dir() -> std::path::PathBuf {
    let d = std::env::var("WARAQ_PROOF_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("proofs"));
    std::fs::create_dir_all(&d).expect("proof dir");
    d
}

/// The group XML of one case, as the exporter writes it for a slide.
fn group_xml(case: &Case) -> (waraq_infographics::Scene, String) {
    let scene = case.scene();
    let payload = Payload::new(&case.kind.sample(case.rtl), &case.options()).to_json();
    let xml =
        to_drawingml(&scene, &DmlOptions { flavor: Flavor::Pptx, fonts: FontPolicy::Compatible, x: X, y: Y, id_start: 100, payload: Some(payload) });
    (scene, xml)
}

fn read_all(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut zip = Archive::open(bytes, Limits { max_entries: 20_000, max_total_bytes: 512 << 20 }).expect("open zip");
    let names: Vec<String> = zip.names().map(|n| n.to_string()).collect();
    names.into_iter().map(|n| (n.clone(), zip.read(&n, 64 << 20).expect("read").expect("entry"))).collect()
}

fn write_all(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut w = Writer::new();
    for (n, d) in parts {
        w.add(n, d, Compression::Deflated).expect("add");
    }
    w.finish().expect("finish")
}

/// A deck of blank slides, one per case, sized to hold the biggest group.
fn blank_deck(cases: &[Case], scenes: &[waraq_infographics::Scene]) -> Presentation {
    let w = scenes.iter().map(|s| s.width).fold(0.0f32, f32::max) + 2.0 * X;
    let h = scenes.iter().map(|s| s.height).fold(0.0f32, f32::max) + 2.0 * Y;
    let mut p = Presentation { slide_size: Size::new(f64::from(w), f64::from(h)), ..Default::default() };
    let (m, last) = Plain.master(p.slide_size, 0);
    let layout = m.layouts[0].id;
    p.masters.push(Arc::new(m));
    p.next_id = last;
    for _ in cases {
        let id = SlideId(p.alloc_id().expect("id"));
        p.slides.push(Arc::new(Slide { id, layout, ..Default::default() }));
    }
    p
}

/// The deck written by `waraq-pptx` with the exporter's group put into each slide.
fn proof_deck(cases: &[Case]) -> (Vec<u8>, Vec<(waraq_infographics::Scene, String)>) {
    let groups: Vec<_> = cases.iter().map(group_xml).collect();
    let scenes: Vec<_> = groups.iter().map(|g| g.0.clone()).collect();
    let blank = waraq_pptx::export(&blank_deck(cases, &scenes), &Plain).expect("export blank deck");
    let mut parts = read_all(&blank);
    for (name, data) in parts.iter_mut() {
        let Some(n) = name.strip_prefix("ppt/slides/slide").and_then(|r| r.strip_suffix(".xml")).and_then(|r| r.parse::<usize>().ok()) else {
            continue;
        };
        let xml = String::from_utf8(std::mem::take(data)).expect("utf8 slide");
        let at = xml.find("</p:spTree>").expect("spTree end");
        let mut out = String::with_capacity(xml.len() + groups[n - 1].1.len());
        out.push_str(&xml[..at]);
        out.push_str(&groups[n - 1].1);
        out.push_str(&xml[at..]);
        *data = out.into_bytes();
    }
    (write_all(&parts), groups)
}

fn leaves<'a>(shapes: &'a [Shape], out: &mut Vec<&'a Shape>) {
    for s in shapes {
        match &s.kind {
            ShapeKind::Group { children, .. } => leaves(children, out),
            _ => out.push(s),
        }
    }
}

fn texts_of_xml(xml: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(xml).expect("well-formed group");
    let mut v: Vec<String> = doc.descendants().filter(|n| n.tag_name().name() == "t").map(|n| n.text().unwrap_or("").to_string()).collect();
    v.sort();
    v
}

fn boxes_of_xml(xml: &str) -> Vec<[f64; 4]> {
    // The `a:off` / `a:ext` of each `p:sp` and `p:cxnSp`, in points, in document order (the group's own frame
    // is not a `p:sp`).
    let doc = roxmltree::Document::parse(xml).expect("well-formed group");
    let emu = |n: roxmltree::Node, a: &str| n.attribute(a).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 12700.0;
    doc.descendants()
        .filter(|n| matches!(n.tag_name().name(), "sp" | "cxnSp"))
        .map(|sp| {
            let xf = sp.descendants().find(|n| n.tag_name().name() == "xfrm").expect("xfrm");
            let off = xf.children().find(|n| n.tag_name().name() == "off").expect("off");
            let ext = xf.children().find(|n| n.tag_name().name() == "ext").expect("ext");
            [emu(off, "x"), emu(off, "y"), emu(ext, "cx"), emu(ext, "cy")]
        })
        .collect()
}

/// P0 and P2 input: the decks, written where the workflow picks them up.
/// P1: the group reads back with the same shapes, boxes and words, and the report says what
/// happens to the payload.
#[test]
fn the_group_reads_back_with_the_same_shapes_boxes_and_words() {
    let cases = all_cases();
    let (bytes, groups) = proof_deck(&cases);
    let dir = proof_dir();
    std::fs::write(dir.join("proof_exporter.pptx"), &bytes).expect("write deck");

    let (p, notes) = waraq_pptx::import_checked(&bytes, &Plain).expect("our reader opens the deck");
    assert_eq!(p.slides.len(), cases.len(), "slide count; reader notes: {notes:?}");

    let mut problems: Vec<String> = Vec::new();
    let (mut tag_kept, mut ext_kept) = (0usize, 0usize);
    for (i, case) in cases.iter().enumerate() {
        let (scene, xml) = &groups[i];
        let name = case.name();
        let slide = &p.slides[i];
        if slide.shapes.len() != 1 {
            problems.push(format!("{name}: {} top-level shapes, expected 1", slide.shapes.len()));
            continue;
        }
        let g = &slide.shapes[0];
        let ShapeKind::Group { children, .. } = &g.kind else {
            problems.push(format!("{name}: the shape is not a group"));
            continue;
        };
        // The group frame.
        match g.xfrm {
            Some(x)
                if (x.x - f64::from(X)).abs() < 0.1
                    && (x.y - f64::from(Y)).abs() < 0.1
                    && (x.w - f64::from(scene.width)).abs() < 0.1
                    && (x.h - f64::from(scene.height)).abs() < 0.1 => {}
            other => problems.push(format!("{name}: group frame {other:?}, expected {X},{Y} {}x{}", scene.width, scene.height)),
        }
        let mut flat: Vec<&Shape> = Vec::new();
        leaves(children, &mut flat);
        // The exporter's invisible frame is the first `p:sp`; every `p:sp` and `p:cxnSp` must come back.
        let want = boxes_of_xml(xml);
        if flat.len() != want.len() {
            problems.push(format!("{name}: {} shapes read back, {} written", flat.len(), want.len()));
            continue;
        }
        for (k, (s, b)) in flat.iter().zip(want.iter()).enumerate() {
            let Some(x) = s.xfrm else {
                problems.push(format!("{name}: shape {k} has no box"));
                continue;
            };
            let got = [x.x, x.y, x.w, x.h];
            if got.iter().zip(b.iter()).any(|(a, e)| (a - e).abs() > 0.5) {
                problems.push(format!("{name}: shape {k} is {got:?}, written {b:?}"));
            }
        }
        // The words.
        let mut got_words: Vec<String> = flat
            .iter()
            .filter_map(|s| s.text.as_ref())
            .flat_map(|t| t.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>())
            .filter(|t| !t.is_empty())
            .collect();
        got_words.sort();
        let mut want_words: Vec<String> = texts_of_xml(xml).into_iter().filter(|t| !t.is_empty() && !t.starts_with('{')).collect();
        want_words.sort();
        // The payload JSON is an element text too (`wq:ig`), not a run: drop it from the written side.
        want_words.retain(|t| !t.contains(GROUP_PAYLOAD_URI));
        if got_words != want_words {
            problems.push(format!("{name}: words differ ({} read, {} written)", got_words.len(), want_words.len()));
        }
        if !g.tags.is_empty() {
            tag_kept += 1;
        }
        if g.raw_ext.as_deref().is_some_and(|r| r.contains(GROUP_PAYLOAD_URI)) {
            ext_kept += 1;
        }
    }

    // Save again with our writer: does the payload survive?
    let again = waraq_pptx::export(&p, &Plain).expect("export again");
    std::fs::write(dir.join("proof_resaved.pptx"), &again).expect("write deck");
    let survives = read_all(&again)
        .iter()
        .filter(|(n, _)| n.starts_with("ppt/slides/slide") || n.starts_with("ppt/tags/"))
        .filter(|(_, d)| String::from_utf8_lossy(d).contains(GROUP_PAYLOAD_URI))
        .count();

    let report = format!(
        "{{\n  \"slides\": {},\n  \"problems\": {},\n  \"payload_as_tag_after_reading\": {tag_kept},\n  \"payload_as_raw_ext_after_reading\": {ext_kept},\n  \"parts_with_the_payload_after_saving_again\": {survives}\n}}\n",
        cases.len(),
        problems.len()
    );
    std::fs::write(dir.join("p1_report.json"), &report).expect("write report");
    eprintln!("{report}");
    assert!(problems.is_empty(), "{} problems, first ones: {:#?}", problems.len(), &problems[..problems.len().min(12)]);
}
