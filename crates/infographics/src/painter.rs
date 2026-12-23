//! Draws a [`Scene`] with egui (feature `egui`).
//!
//! The scene is in points; `scale` turns them into egui points (screen zoom, tile size). Text
//! uses the proportional family of the app (the design-system fonts), one galley per layout
//! line, so the lines break exactly where the layout broke them.

use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape as EShape, Stroke, StrokeKind, pos2, vec2};

use crate::geometry;
use crate::palette::Rgb;
use crate::scene::{HAlign, Scene, Shape, Stroke as SStroke, TextShape};

fn color(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

fn stroke(s: Option<SStroke>, k: f32) -> Stroke {
    match s {
        Some(s) => Stroke::new((s.width * k).max(0.5), color(s.color)),
        None => Stroke::NONE,
    }
}

fn p(o: Pos2, k: f32, x: f32, y: f32) -> Pos2 {
    pos2(o.x + x * k, o.y + y * k)
}

fn dashed(painter: &Painter, a: Pos2, b: Pos2, st: Stroke, dash: f32) {
    let d = b - a;
    let len = d.length();
    if len <= 0.01 || dash <= 0.01 {
        painter.line_segment([a, b], st);
        return;
    }
    let dir = d / len;
    let (on, off) = (dash * 4.0, dash * 3.0);
    let mut t = 0.0f32;
    while t < len {
        let e = (t + on).min(len);
        painter.line_segment([a + dir * t, a + dir * e], st);
        t += on + off;
    }
}

fn text(painter: &Painter, o: Pos2, k: f32, t: &TextShape) {
    let font = FontId::proportional((t.size * k).max(1.0));
    let (x, align) = match t.halign {
        HAlign::Left => (t.rect.x, Align2::LEFT_CENTER),
        HAlign::Center => (t.rect.x + t.rect.w / 2.0, Align2::CENTER_CENTER),
        HAlign::Right => (t.rect.right(), Align2::RIGHT_CENTER),
    };
    for (i, line) in t.lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cy = t.rect.y + (i as f32 + 0.5) * t.line_height;
        // egui does no bidi: the isolates that keep signs with their digits are dropped here.
        let shown = crate::text::strip_isolates(line);
        painter.text(p(o, k, x, cy), align, shown, font.clone(), color(t.color));
    }
}

fn polygon(painter: &Painter, pts: &[Pos2], raw: &[(f32, f32)], fill: Color32) {
    if pts.len() < 3 {
        return;
    }
    if geometry::is_convex(raw) {
        painter.add(EShape::convex_polygon(pts.to_vec(), fill, Stroke::NONE));
        return;
    }
    for tri in geometry::triangulate(raw) {
        let ps: Vec<Pos2> = tri
            .iter()
            .map(|q| {
                // Find the screen point that belongs to this scene point.
                let i = raw.iter().position(|r| r.0 == q.0 && r.1 == q.1).unwrap_or(0);
                pts[i]
            })
            .collect();
        painter.add(EShape::convex_polygon(ps, fill, Stroke::NONE));
    }
}

fn shape(painter: &Painter, o: Pos2, k: f32, s: &Shape) {
    match s {
        Shape::Rect { r, radius, fill, stroke: st } => {
            let rect = Rect::from_min_size(p(o, k, r.x, r.y), vec2(r.w * k, r.h * k));
            let rad = (radius * k).round().clamp(0.0, 255.0) as u8;
            let f = fill.map_or(Color32::TRANSPARENT, color);
            if let Some(sd) = st.filter(|x| x.dash) {
                painter.rect(rect, CornerRadius::same(rad), f, Stroke::NONE, StrokeKind::Inside);
                let ss = stroke(Some(sd), k);
                let c = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
                for i in 0..4 {
                    dashed(painter, c[i], c[(i + 1) % 4], ss, sd.width.max(1.0) * k);
                }
            } else {
                painter.rect(rect, CornerRadius::same(rad), f, stroke(*st, k), StrokeKind::Inside);
            }
        }
        Shape::Ellipse { r, fill, stroke: st } => {
            let f = fill.map_or(Color32::TRANSPARENT, color);
            let c = p(o, k, r.x + r.w / 2.0, r.y + r.h / 2.0);
            let ss = stroke(*st, k);
            let dash = st.filter(|x| x.dash);
            if (r.w - r.h).abs() < 0.01 && dash.is_none() {
                painter.circle(c, r.w * k / 2.0, f, ss);
            } else {
                let (rx, ry) = (r.w * k / 2.0, r.h * k / 2.0);
                let n = 64;
                let pts: Vec<Pos2> = (0..n)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / n as f32;
                        pos2(c.x + rx * a.cos(), c.y + ry * a.sin())
                    })
                    .collect();
                if f.a() > 0 {
                    painter.add(EShape::convex_polygon(pts.clone(), f, Stroke::NONE));
                }
                if dash.is_some() {
                    for i in (0..n).step_by(2) {
                        painter.line_segment([pts[i], pts[(i + 1) % n]], ss);
                    }
                } else if ss.width > 0.0 {
                    painter.add(EShape::closed_line(pts, ss));
                }
            }
        }
        Shape::Line { a, b, stroke: st } => {
            let (pa, pb) = (p(o, k, a.0, a.1), p(o, k, b.0, b.1));
            let ss = stroke(Some(*st), k);
            if st.dash {
                dashed(painter, pa, pb, ss, st.width.max(1.0) * k);
            } else {
                painter.line_segment([pa, pb], ss);
            }
        }
        Shape::Poly { pts, closed, fill, stroke: st, .. } => {
            let ps: Vec<Pos2> = pts.iter().map(|q| p(o, k, q.0, q.1)).collect();
            if *closed {
                if let Some(f) = fill {
                    polygon(painter, &ps, pts, color(*f));
                }
                if st.is_some() {
                    painter.add(EShape::closed_line(ps, stroke(*st, k)));
                }
            } else if let Some(sd) = st {
                painter.add(EShape::line(ps, stroke(Some(*sd), k)));
            }
        }
        Shape::Text(t) => text(painter, o, k, t),
        Shape::Group { children, .. } => {
            for c in children {
                shape(painter, o, k, c);
            }
        }
    }
}

/// Paints the scene with its top-left corner at `origin`; `scale` is egui points per scene
/// point.
pub fn paint(painter: &Painter, origin: Pos2, scale: f32, scene: &Scene) {
    for s in &scene.shapes {
        shape(painter, origin, scale, s);
    }
}

/// The size the scene takes at a scale.
pub fn size(scene: &Scene, scale: f32) -> egui::Vec2 {
    vec2(scene.width * scale, scene.height * scale)
}
