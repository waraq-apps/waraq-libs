//! SVG export: one `<svg>` per scene, shapes as plain elements, text as real `<text>` lines.
//!
//! Used for the golden tests, the contact sheet, the Note object's cached picture and
//! anywhere a vector picture is wanted.

use std::fmt::Write as _;

use crate::palette::Rgb;
use crate::scene::{HAlign, Scene, Shape, Stroke, TextShape};
use crate::text;

/// Latin font of the design system.
pub const FONT_LATIN: &str = "Inter";
/// Arabic font of the design system.
pub const FONT_ARABIC: &str = "IBM Plex Sans Arabic";

/// In a right-to-left `<text>` the SVG `start` anchor is the *right* edge in some renderers.
/// The shared SVG engine (resvg) anchors physically (`start` = left edge, `end` = right edge)
/// whatever the direction, which the first CI render showed, so this is off.
pub const RTL_ANCHOR_FOLLOWS_DIRECTION: bool = false;

fn n(v: f32) -> String {
    let r = (v * 100.0).round() / 100.0;
    let mut s = format!("{r:.2}");
    while s.contains('.') && (s.ends_with('0') || s.ends_with('.')) {
        s.pop();
    }
    if s == "-0" { "0".to_string() } else { s }
}

/// Escapes text for XML content and attribute values.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => o.push(c),
        }
    }
    o
}

fn col(c: Rgb) -> String {
    format!("#{}", c.to_hex())
}

fn fill_attr(f: Option<Rgb>) -> String {
    match f {
        Some(c) => format!(" fill=\"{}\"", col(c)),
        None => " fill=\"none\"".to_string(),
    }
}

fn stroke_attr(s: Option<Stroke>) -> String {
    match s {
        Some(st) => {
            let mut o = format!(" stroke=\"{}\" stroke-width=\"{}\"", col(st.color), n(st.width));
            if st.dash {
                let d = st.width.max(1.0);
                let _ = write!(o, " stroke-dasharray=\"{} {}\"", n(4.0 * d), n(3.0 * d));
            }
            o
        }
        None => String::new(),
    }
}

fn text_el(out: &mut String, t: &TextShape, rtl_scene: bool) {
    let font = if t.lines.iter().any(|l| text::has_arabic(l)) {
        format!("{FONT_ARABIC}, {FONT_LATIN}, sans-serif")
    } else {
        format!("{FONT_LATIN}, {FONT_ARABIC}, sans-serif")
    };
    let rtl = t.rtl || rtl_scene;
    let (x, anchor) = match t.halign {
        HAlign::Center => (t.rect.x + t.rect.w / 2.0, "middle"),
        HAlign::Left => {
            if rtl && RTL_ANCHOR_FOLLOWS_DIRECTION {
                (t.rect.x, "end")
            } else {
                (t.rect.x, "start")
            }
        }
        HAlign::Right => {
            if rtl && RTL_ANCHOR_FOLLOWS_DIRECTION {
                (t.rect.right(), "start")
            } else {
                (t.rect.right(), "end")
            }
        }
    };
    for (i, line) in t.lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let top = t.rect.y + i as f32 * t.line_height;
        let base = top + t.line_height / 2.0 + t.size * 0.35;
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" fill=\"{}\" text-anchor=\"{}\"",
            n(x),
            n(base),
            font,
            n(t.size),
            col(t.color),
            anchor
        );
        if t.bold {
            out.push_str(" font-weight=\"700\"");
        }
        if t.italic {
            out.push_str(" font-style=\"italic\"");
        }
        if rtl {
            out.push_str(" direction=\"rtl\"");
        }
        let shown = if rtl { text::with_rtl_base(line) } else { line.clone() };
        let _ = writeln!(out, ">{}</text>", esc(&shown));
    }
}

fn shape(out: &mut String, s: &Shape, rtl_scene: bool) {
    match s {
        Shape::Rect { r, radius, fill, stroke } => {
            let rx = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
            let _ = write!(out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"", n(r.x), n(r.y), n(r.w), n(r.h));
            if rx > 0.0 {
                let _ = write!(out, " rx=\"{}\"", n(rx));
            }
            let _ = writeln!(out, "{}{}/>", fill_attr(*fill), stroke_attr(*stroke));
        }
        Shape::Ellipse { r, fill, stroke } => {
            let _ = writeln!(
                out,
                "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"{}{}/>",
                n(r.x + r.w / 2.0),
                n(r.y + r.h / 2.0),
                n(r.w / 2.0),
                n(r.h / 2.0),
                fill_attr(*fill),
                stroke_attr(*stroke)
            );
        }
        Shape::Line { a, b, stroke } => {
            let _ = writeln!(out, "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"{}/>", n(a.0), n(a.1), n(b.0), n(b.1), stroke_attr(Some(*stroke)));
        }
        Shape::Poly { pts, closed, fill, stroke, .. } => {
            let list: Vec<String> = pts.iter().map(|p| format!("{},{}", n(p.0), n(p.1))).collect();
            let tag = if *closed { "polygon" } else { "polyline" };
            let _ = write!(out, "<{tag} points=\"{}\"{}{}", list.join(" "), fill_attr(*fill), stroke_attr(*stroke));
            if !*closed {
                out.push_str(" stroke-linecap=\"round\" stroke-linejoin=\"round\"");
            }
            out.push_str("/>\n");
        }
        Shape::Text(t) => text_el(out, t, rtl_scene),
        Shape::Group { name, children } => {
            let _ = writeln!(out, "<g data-name=\"{}\">", esc(name));
            for c in children {
                shape(out, c, rtl_scene);
            }
            out.push_str("</g>\n");
        }
    }
}

/// The scene as an SVG document. `scale` multiplies the pixel size (1.0 = 1 pt per px; the
/// `viewBox` stays in points, so the picture is identical at any scale).
pub fn to_svg(scene: &Scene, scale: f32) -> String {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let mut out = String::with_capacity(8 * 1024);
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\">",
        n(scene.width * scale),
        n(scene.height * scale),
        n(scene.width),
        n(scene.height)
    );
    let _ = writeln!(out, "<title>{}</title>", esc(&scene.name));
    let _ = writeln!(out, "<desc>{}</desc>", esc(&scene.alt));
    for s in &scene.shapes {
        shape(&mut out, s, scene.rtl);
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        assert_eq!(n(1.0), "1");
        assert_eq!(n(1.5), "1.5");
        assert_eq!(n(0.126), "0.13");
        assert_eq!(n(-0.001), "0");
    }

    #[test]
    fn escapes() {
        assert_eq!(esc("a<b&c\"d"), "a&lt;b&amp;c&quot;d");
    }
}
