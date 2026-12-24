//! Golden pictures: every type x {Arabic, English} x {light, dark}, as SVG text (exact) and as
//! rasters at 100 % and 150 % (size exact, ink within a tolerance).
//!
//! * `WARAQ_UPDATE_GOLDEN=1` rewrites `tests/golden/` instead of comparing.
//! * `WARAQ_RENDER_DIR=<dir>` also writes every picture as PNG (+ SVG) there, for the contact
//!   sheet. CI sets both in its own job; nothing here opens a window.

mod common;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use common::{Case, all_cases, png, render};

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn updating() -> bool {
    std::env::var("WARAQ_UPDATE_GOLDEN").is_ok_and(|v| v == "1")
}

fn read_text(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|s| s.replace("\r\n", "\n"))
}

#[test]
fn svg_matches_the_golden_files() {
    let dir = golden_dir();
    let mut missing = Vec::new();
    let mut different = Vec::new();
    for case in all_cases() {
        let name = case.name();
        let svg = case.svg();
        let path = dir.join(format!("{name}.svg"));
        if updating() {
            std::fs::create_dir_all(&dir).expect("golden dir");
            std::fs::write(&path, &svg).expect("write golden");
            continue;
        }
        match read_text(&path) {
            None => missing.push(name),
            Some(old) if old != svg => different.push(name),
            Some(_) => {}
        }
    }
    assert!(missing.is_empty(), "no golden file for: {missing:?} (run with WARAQ_UPDATE_GOLDEN=1)");
    assert!(different.is_empty(), "the picture changed for: {different:?} (if on purpose, run with WARAQ_UPDATE_GOLDEN=1 and commit)");
}

/// `name<TAB>scale<TAB>width<TAB>height<TAB>ink` per picture.
fn manifest_line(name: &str, scale: f32, w: u32, h: u32, ink: u32) -> String {
    format!("{name}\t{scale}\t{w}\t{h}\t{ink}\n")
}

#[test]
fn rasters_match_the_manifest() {
    let path = golden_dir().join("raster.tsv");
    let out_dir = std::env::var("WARAQ_RENDER_DIR").ok().map(PathBuf::from);
    if let Some(d) = &out_dir {
        std::fs::create_dir_all(d).expect("render dir");
    }
    let mut manifest = String::new();
    let mut lines: Vec<(String, f32, u32, u32, u32)> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    for case in all_cases() {
        let scene = case.scene();
        for scale in [1.0f32, 1.5] {
            let r = render(&scene, scale);
            let pct = (scale * 100.0).round() as u32;
            let name = case.name();
            // The picture must have the size of the scene at this scale.
            let (ew, eh) = ((scene.width * scale).ceil() as u32, (scene.height * scale).ceil() as u32);
            if r.width.abs_diff(ew) > 1 || r.height.abs_diff(eh) > 1 {
                problems.push(format!("{name}@{pct}: {}x{} but the scene is {ew}x{eh}", r.width, r.height));
            }
            // Something is drawn (filled panels may cover the whole frame, so there is no upper bound).
            if r.ink_permille < 5 {
                problems.push(format!("{name}@{pct}: ink {} per thousand", r.ink_permille));
            }
            let _ = writeln!(manifest, "{}", manifest_line(&name, scale, r.width, r.height, r.ink_permille).trim_end());
            lines.push((name.clone(), scale, r.width, r.height, r.ink_permille));
            if let Some(d) = &out_dir {
                std::fs::write(d.join(format!("{name}@{pct}.png")), png(&r)).expect("write png");
                if scale == 1.0 {
                    std::fs::write(d.join(format!("{name}.svg")), case.svg()).expect("write svg");
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    if updating() {
        std::fs::create_dir_all(golden_dir()).expect("golden dir");
        std::fs::write(&path, &manifest).expect("write manifest");
        return;
    }
    let old = read_text(&path).expect("tests/golden/raster.tsv (run with WARAQ_UPDATE_GOLDEN=1)");
    let mut bad = Vec::new();
    for l in old.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 5 {
            bad.push(format!("unreadable line: {l}"));
            continue;
        }
        let scale: f32 = f[1].parse().expect("scale");
        let (w, h, ink): (u32, u32, u32) = (f[2].parse().expect("w"), f[3].parse().expect("h"), f[4].parse().expect("ink"));
        match lines.iter().find(|x| x.0 == f[0] && (x.1 - scale).abs() < 1e-6) {
            None => bad.push(format!("{} @{scale}: no longer rendered", f[0])),
            Some(x) => {
                if x.2 != w || x.3 != h {
                    bad.push(format!("{} @{scale}: size {}x{} (was {w}x{h})", f[0], x.2, x.3));
                }
                // 0.5 % of the area: font hinting and anti-aliasing differences, not layout.
                if x.4.abs_diff(ink) > 5 {
                    bad.push(format!("{} @{scale}: ink {} per thousand (was {ink})", f[0], x.4));
                }
            }
        }
    }
    assert_eq!(old.lines().filter(|l| !l.trim().is_empty()).count(), lines.len(), "the number of pictures changed (run with WARAQ_UPDATE_GOLDEN=1)");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_same_case_gives_the_same_picture_twice() {
    let c: Case = all_cases()[0];
    assert_eq!(c.svg(), c.svg());
}
