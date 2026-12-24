//! The Scene: what a layout produces. Vector shapes in points, top-left origin, y down.
//!
//! A layout always draws left-to-right in *logical* coordinates; [`Scene::mirrored`] flips
//! the whole scene for right-to-left languages.

use crate::palette::{Rgb, Theme};

/// A point.
pub type Pt = (f32, f32);

/// A rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    /// The smallest rectangle holding both.
    pub fn union(&self, o: &Rect) -> Rect {
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        let r = self.right().max(o.right());
        let b = self.bottom().max(o.bottom());
        Rect { x, y, w: r - x, h: b - y }
    }
}

/// An outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub color: Rgb,
    pub width: f32,
    pub dash: bool,
}

impl Stroke {
    pub const fn new(color: Rgb, width: f32) -> Stroke {
        Stroke { color, width, dash: false }
    }
    pub const fn dashed(color: Rgb, width: f32) -> Stroke {
        Stroke { color, width, dash: true }
    }
}

/// Horizontal alignment of text. While a layout runs, `Left` means "start of the line" and
/// `Right` "end of the line"; mirroring turns them into physical sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HAlign {
    Left,
    Center,
    Right,
}

/// Vertical alignment of a text block in its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

/// A block of text lines (already broken by the layout).
#[derive(Clone, Debug, PartialEq)]
pub struct TextShape {
    pub rect: Rect,
    /// The text as one string, for writers that let the receiving program wrap (DrawingML).
    pub text: String,
    /// The same text broken into lines by the layout (SVG, egui, PDF).
    pub lines: Vec<String>,
    pub size: f32,
    pub line_height: f32,
    pub bold: bool,
    pub italic: bool,
    pub color: Rgb,
    pub halign: HAlign,
    pub valign: VAlign,
    /// Right-to-left base direction.
    pub rtl: bool,
}

/// One drawing primitive or a named group of them.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Rect {
        r: Rect,
        radius: f32,
        fill: Option<Rgb>,
        stroke: Option<Stroke>,
    },
    Ellipse {
        r: Rect,
        fill: Option<Rgb>,
        stroke: Option<Stroke>,
    },
    Line {
        a: Pt,
        b: Pt,
        stroke: Stroke,
    },
    /// A polygon (closed) or polyline (open). `keep` = move with the mirror but do not flip
    /// (tick marks, signs).
    Poly {
        pts: Vec<Pt>,
        closed: bool,
        fill: Option<Rgb>,
        stroke: Option<Stroke>,
        keep: bool,
    },
    Text(TextShape),
    Group {
        name: String,
        children: Vec<Shape>,
    },
}

impl Shape {
    /// The bounding box of the shape (strokes not included).
    pub fn bbox(&self) -> Rect {
        match self {
            Shape::Rect { r, .. } | Shape::Ellipse { r, .. } => *r,
            Shape::Line { a, b, .. } => {
                let x = a.0.min(b.0);
                let y = a.1.min(b.1);
                Rect::new(x, y, (a.0 - b.0).abs(), (a.1 - b.1).abs())
            }
            Shape::Poly { pts, .. } => {
                let mut minx = f32::MAX;
                let mut miny = f32::MAX;
                let mut maxx = f32::MIN;
                let mut maxy = f32::MIN;
                for p in pts {
                    minx = minx.min(p.0);
                    miny = miny.min(p.1);
                    maxx = maxx.max(p.0);
                    maxy = maxy.max(p.1);
                }
                if pts.is_empty() { Rect::new(0.0, 0.0, 0.0, 0.0) } else { Rect::new(minx, miny, maxx - minx, maxy - miny) }
            }
            Shape::Text(t) => t.rect,
            Shape::Group { children, .. } => {
                let mut it = children.iter().map(Shape::bbox);
                match it.next() {
                    None => Rect::new(0.0, 0.0, 0.0, 0.0),
                    Some(first) => it.fold(first, |acc, r| acc.union(&r)),
                }
            }
        }
    }

    /// Moves the shape.
    pub fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Shape::Rect { r, .. } | Shape::Ellipse { r, .. } => {
                r.x += dx;
                r.y += dy;
            }
            Shape::Line { a, b, .. } => {
                a.0 += dx;
                a.1 += dy;
                b.0 += dx;
                b.1 += dy;
            }
            Shape::Poly { pts, .. } => {
                for p in pts.iter_mut() {
                    p.0 += dx;
                    p.1 += dy;
                }
            }
            Shape::Text(t) => {
                t.rect.x += dx;
                t.rect.y += dy;
            }
            Shape::Group { children, .. } => {
                for c in children.iter_mut() {
                    c.translate(dx, dy);
                }
            }
        }
    }

    /// Flips the shape in a frame of width `w` (`x' = w - x`).
    pub fn mirror(&mut self, w: f32) {
        match self {
            Shape::Rect { r, .. } | Shape::Ellipse { r, .. } => {
                r.x = w - r.x - r.w;
            }
            Shape::Line { a, b, .. } => {
                a.0 = w - a.0;
                b.0 = w - b.0;
            }
            Shape::Poly { pts, keep, .. } => {
                if *keep {
                    // Move the centre of the box, keep the orientation.
                    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                    for p in pts.iter() {
                        lo = lo.min(p.0);
                        hi = hi.max(p.0);
                    }
                    let old_c = (lo + hi) / 2.0;
                    let dx = (w - old_c) - old_c;
                    for p in pts.iter_mut() {
                        p.0 += dx;
                    }
                } else {
                    for p in pts.iter_mut() {
                        p.0 = w - p.0;
                    }
                }
            }
            Shape::Text(t) => {
                t.rect.x = w - t.rect.x - t.rect.w;
                t.halign = match t.halign {
                    HAlign::Left => HAlign::Right,
                    HAlign::Right => HAlign::Left,
                    HAlign::Center => HAlign::Center,
                };
                t.rtl = true;
            }
            Shape::Group { children, .. } => {
                for c in children.iter_mut() {
                    c.mirror(w);
                }
            }
        }
    }

    /// Calls `f` on every non-group shape, depth first.
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Shape)) {
        match self {
            Shape::Group { children, .. } => {
                for c in children {
                    c.walk(f);
                }
            }
            other => f(other),
        }
    }
}

/// A problem the layout met and worked around.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    /// `too_many`, `text_cut`, `empty`, `total_zero`, `over_target`, `value_negative`, `labels_mismatch`.
    pub code: &'static str,
    pub detail: String,
}

/// A laid-out infographic.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub theme: Theme,
    pub rtl: bool,
    /// Group name (`Waraq infographic: <id>`).
    pub name: String,
    /// Text alternative, in the document language.
    pub alt: String,
    pub shapes: Vec<Shape>,
    pub warnings: Vec<Warning>,
}

impl Scene {
    /// All non-group shapes, depth first.
    pub fn flat(&self) -> Vec<&Shape> {
        let mut out: Vec<&Shape> = Vec::new();
        for s in &self.shapes {
            s.walk(&mut |x| out.push(x));
        }
        out
    }

    /// The scene flipped left-right (frame width kept).
    pub fn mirrored(&self) -> Scene {
        let mut s = self.clone();
        for sh in s.shapes.iter_mut() {
            sh.mirror(self.width);
        }
        s.rtl = !self.rtl;
        s
    }
}
