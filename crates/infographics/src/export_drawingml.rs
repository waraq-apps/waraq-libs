//! DrawingML export: the scene as one **grouped, editable** drawing.
//!
//! * PowerPoint: a `p:grpSp` for the slide's shape tree.
//! * Word: a `w:drawing` with an inline `wpg:wgp` group.
//!
//! Every shape is a real shape (rectangles, ellipses, lines, freeform polygons) and every text
//! is a real text box, so the user can recolour and retype in the host program. The rows that
//! made the picture ride along in an extension (see [`crate::payload`]) so the object can be
//! reopened in the gallery editor.

use std::fmt::Write as _;

use crate::export_svg::esc;
use crate::palette::Rgb;
use crate::scene::{HAlign, Rect, Scene, Shape, Stroke, TextShape};
use crate::text;

/// English points per EMU unit: 1 pt = 12 700 EMU.
const EMU: f32 = 12700.0;

/// Where the drawing goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    /// A group for a slide (`p:grpSp`).
    Pptx,
    /// An inline group for a page (`w:drawing`).
    Docx,
}

/// Which typefaces the text boxes ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontPolicy {
    /// Fonts every Office install has (Segoe UI), so the file looks right anywhere.
    Compatible,
    /// The design-system fonts (Inter, IBM Plex Sans Arabic); needs them installed.
    Waraq,
}

/// Settings for the writers.
#[derive(Clone, Debug)]
pub struct DmlOptions {
    pub flavor: Flavor,
    pub fonts: FontPolicy,
    /// Position of the group on the slide, in points (PowerPoint only).
    pub x: f32,
    pub y: f32,
    /// The first shape id to use (PowerPoint needs ids unique on the slide).
    pub id_start: u32,
    /// The payload JSON to embed, if any.
    pub payload: Option<String>,
}

impl Default for DmlOptions {
    fn default() -> DmlOptions {
        DmlOptions { flavor: Flavor::Pptx, fonts: FontPolicy::Compatible, x: 0.0, y: 0.0, id_start: 100, payload: None }
    }
}

fn emu(v: f32) -> i64 {
    (v * EMU).round() as i64
}

fn emu1(v: f32) -> i64 {
    emu(v).max(1)
}

fn hex(c: Rgb) -> String {
    c.to_hex().to_uppercase()
}

struct W {
    out: String,
    id: u32,
    fl: Flavor,
    fonts: FontPolicy,
    rtl: bool,
}

impl W {
    fn next_id(&mut self) -> u32 {
        let v = self.id;
        self.id += 1;
        v
    }

    fn xfrm(&mut self, r: &Rect, flip_h: bool, flip_v: bool) {
        let mut attrs = String::new();
        if flip_h {
            attrs.push_str(" flipH=\"1\"");
        }
        if flip_v {
            attrs.push_str(" flipV=\"1\"");
        }
        let _ = write!(
            self.out,
            "<a:xfrm{attrs}><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>",
            emu(r.x),
            emu(r.y),
            emu1(r.w),
            emu1(r.h)
        );
    }

    fn paint(&mut self, fill: Option<Rgb>, stroke: Option<Stroke>) {
        match fill {
            Some(c) => {
                let _ = write!(self.out, "<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", hex(c));
            }
            None => self.out.push_str("<a:noFill/>"),
        }
        match stroke {
            Some(s) => {
                let _ =
                    write!(self.out, "<a:ln w=\"{}\" cap=\"rnd\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", emu1(s.width), hex(s.color));
                if s.dash {
                    self.out.push_str("<a:prstDash val=\"dash\"/>");
                }
                self.out.push_str("<a:round/></a:ln>");
            }
            None => self.out.push_str("<a:ln><a:noFill/></a:ln>"),
        }
    }

    /// Opens a shape (`p:sp` or `wps:wsp`) up to and including its `spPr` start.
    fn sp_open(&mut self, name: &str, tx_box: bool, connector: bool) {
        match self.fl {
            Flavor::Pptx => {
                let id = self.next_id();
                if connector {
                    let _ = write!(
                        self.out,
                        "<p:cxnSp><p:nvCxnSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr>",
                        esc(name)
                    );
                } else {
                    let tb = if tx_box { " txBox=\"1\"" } else { "" };
                    let _ =
                        write!(self.out, "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr{tb}/><p:nvPr/></p:nvSpPr><p:spPr>", esc(name));
                }
            }
            Flavor::Docx => {
                if connector {
                    self.out.push_str("<wps:wsp><wps:cNvCnPr/><wps:spPr>");
                } else {
                    let tb = if tx_box { " txBox=\"1\"" } else { "" };
                    let _ = write!(self.out, "<wps:wsp><wps:cNvSpPr{tb}/><wps:spPr>");
                }
            }
        }
    }

    /// Closes a shape that has no text.
    fn sp_close_plain(&mut self, connector: bool) {
        match self.fl {
            Flavor::Pptx => {
                self.out.push_str(if connector { "</p:spPr></p:cxnSp>" } else { "</p:spPr></p:sp>" });
            }
            Flavor::Docx => self.out.push_str("</wps:spPr><wps:bodyPr/></wps:wsp>"),
        }
    }

    fn typeface(&self, arabic: bool) -> &'static str {
        match (self.fonts, arabic) {
            (FontPolicy::Compatible, _) => "Segoe UI",
            (FontPolicy::Waraq, true) => "IBM Plex Sans Arabic",
            (FontPolicy::Waraq, false) => "Inter",
        }
    }

    fn rect(&mut self, r: &Rect, radius: f32, fill: Option<Rgb>, stroke: Option<Stroke>, name: &str) {
        self.sp_open(name, false, false);
        self.xfrm(r, false, false);
        let rad = radius.min(r.w / 2.0).min(r.h / 2.0);
        if rad > 0.01 && r.w > 0.0 && r.h > 0.0 {
            let adj = ((rad / r.w.min(r.h)) * 100_000.0).round().clamp(0.0, 50_000.0) as i64;
            let _ = write!(self.out, "<a:prstGeom prst=\"roundRect\"><a:avLst><a:gd name=\"adj\" fmla=\"val {adj}\"/></a:avLst></a:prstGeom>");
        } else {
            self.out.push_str("<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>");
        }
        self.paint(fill, stroke);
        self.sp_close_plain(false);
    }

    fn ellipse(&mut self, r: &Rect, fill: Option<Rgb>, stroke: Option<Stroke>) {
        self.sp_open("Ellipse", false, false);
        self.xfrm(r, false, false);
        self.out.push_str("<a:prstGeom prst=\"ellipse\"><a:avLst/></a:prstGeom>");
        self.paint(fill, stroke);
        self.sp_close_plain(false);
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), stroke: Stroke) {
        self.sp_open("Line", false, true);
        let r = Rect::new(a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
        self.xfrm(&r, b.0 < a.0, b.1 < a.1);
        self.out.push_str("<a:prstGeom prst=\"line\"><a:avLst/></a:prstGeom>");
        self.paint(None, Some(stroke));
        self.sp_close_plain(true);
    }

    fn poly(&mut self, pts: &[(f32, f32)], closed: bool, fill: Option<Rgb>, stroke: Option<Stroke>) {
        if pts.len() < 2 {
            return;
        }
        let bb = Shape::Poly { pts: pts.to_vec(), closed, fill, stroke, keep: false }.bbox();
        let (pw, ph) = (emu1(bb.w), emu1(bb.h));
        self.sp_open(if closed { "Shape" } else { "Path" }, false, false);
        self.xfrm(&bb, false, false);
        let _ = write!(self.out, "<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l=\"0\" t=\"0\" r=\"r\" b=\"b\"/><a:pathLst>");
        if closed {
            let _ = write!(self.out, "<a:path w=\"{pw}\" h=\"{ph}\">");
        } else {
            let _ = write!(self.out, "<a:path w=\"{pw}\" h=\"{ph}\" fill=\"none\">");
        }
        for (i, p) in pts.iter().enumerate() {
            let (x, y) = (emu(p.0 - bb.x), emu(p.1 - bb.y));
            let tag = if i == 0 { "moveTo" } else { "lnTo" };
            let _ = write!(self.out, "<a:{tag}><a:pt x=\"{x}\" y=\"{y}\"/></a:{tag}>");
        }
        if closed {
            self.out.push_str("<a:close/>");
        }
        self.out.push_str("</a:path></a:pathLst></a:custGeom>");
        self.paint(if closed { fill } else { None }, stroke);
        self.sp_close_plain(false);
    }

    fn text(&mut self, t: &TextShape) {
        if t.text.trim().is_empty() {
            return;
        }
        let arabic = text::has_arabic(&t.text);
        let slack = (t.rect.w * 0.08).max(4.0);
        let (x, w) = match t.halign {
            HAlign::Left => (t.rect.x, t.rect.w + slack),
            HAlign::Right => (t.rect.x - slack, t.rect.w + slack),
            HAlign::Center => (t.rect.x - slack / 2.0, t.rect.w + slack),
        };
        let r = Rect::new(x, t.rect.y, w, t.rect.h.max(t.line_height));
        self.sp_open("Text", true, false);
        self.xfrm(&r, false, false);
        self.out.push_str("<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/><a:ln><a:noFill/></a:ln>");
        let face = self.typeface(arabic);
        let rtl = self.rtl;
        match self.fl {
            Flavor::Pptx => {
                self.out.push_str("</p:spPr><p:txBody><a:bodyPr wrap=\"square\" lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\" rtlCol=\"0\" anchor=\"t\"><a:noAutofit/></a:bodyPr><a:lstStyle/>");
                let algn = match t.halign {
                    HAlign::Left => "l",
                    HAlign::Center => "ctr",
                    HAlign::Right => "r",
                };
                let rtl_attr = if rtl { " rtl=\"1\"" } else { "" };
                let _ = write!(self.out, "<a:p><a:pPr algn=\"{algn}\"{rtl_attr}/><a:r>");
                let lang = if arabic { "ar-SA" } else { "en-US" };
                let sz = (t.size * 100.0).round() as i64;
                let b = if t.bold { " b=\"1\"" } else { "" };
                let i = if t.italic { " i=\"1\"" } else { "" };
                let _ = write!(
                    self.out,
                    "<a:rPr lang=\"{lang}\" sz=\"{sz}\"{b}{i} dirty=\"0\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill><a:latin typeface=\"{face}\"/><a:cs typeface=\"{face}\"/></a:rPr><a:t>{}</a:t></a:r></a:p></p:txBody></p:sp>",
                    hex(t.color),
                    esc(&t.text)
                );
            }
            Flavor::Docx => {
                self.out.push_str("</wps:spPr><wps:txbx><w:txbxContent><w:p><w:pPr>");
                // Word swaps left and right inside a right-to-left paragraph.
                let jc = match (t.halign, rtl) {
                    (HAlign::Center, _) => "center",
                    (HAlign::Left, false) | (HAlign::Right, true) => "left",
                    (HAlign::Right, false) | (HAlign::Left, true) => "right",
                };
                if rtl {
                    self.out.push_str("<w:bidi/>");
                }
                let _ = write!(
                    self.out,
                    "<w:spacing w:before=\"0\" w:after=\"0\"/><w:jc w:val=\"{jc}\"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii=\"{face}\" w:hAnsi=\"{face}\" w:cs=\"{face}\"/>"
                );
                if t.bold {
                    self.out.push_str("<w:b/><w:bCs/>");
                }
                if t.italic {
                    self.out.push_str("<w:i/><w:iCs/>");
                }
                let hs = (t.size * 2.0).round() as i64;
                let _ = write!(self.out, "<w:color w:val=\"{}\"/><w:sz w:val=\"{hs}\"/><w:szCs w:val=\"{hs}\"/>", hex(t.color));
                if arabic {
                    self.out.push_str("<w:rtl/>");
                }
                let lang = if arabic { "<w:lang w:bidi=\"ar-SA\"/>" } else { "<w:lang w:val=\"en-US\"/>" };
                let _ = write!(self.out, "{lang}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:txbxContent></wps:txbx>", esc(&t.text));
                self.out.push_str("<wps:bodyPr wrap=\"square\" lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\" rtlCol=\"0\" anchor=\"t\"><a:noAutofit/></wps:bodyPr></wps:wsp>");
            }
        }
    }

    fn group_open(&mut self, name: &str, bb: &Rect, top: Option<(f32, f32)>) {
        let (ox, oy) = top.unwrap_or((bb.x, bb.y));
        let (cx, cy) = (emu1(bb.w), emu1(bb.h));
        match self.fl {
            Flavor::Pptx => {
                let id = self.next_id();
                let _ = write!(
                    self.out,
                    "<p:grpSp><p:nvGrpSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>",
                    esc(name)
                );
                let _ = write!(
                    self.out,
                    "<a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/><a:chOff x=\"{}\" y=\"{}\"/><a:chExt cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm></p:grpSpPr>",
                    emu(ox),
                    emu(oy),
                    emu(bb.x),
                    emu(bb.y)
                );
            }
            Flavor::Docx => {
                let id = self.next_id();
                let _ = write!(self.out, "<wpg:grpSp><wpg:cNvPr id=\"{id}\" name=\"{}\"/><wpg:cNvGrpSpPr/><wpg:grpSpPr>", esc(name));
                let _ = write!(
                    self.out,
                    "<a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/><a:chOff x=\"{}\" y=\"{}\"/><a:chExt cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm></wpg:grpSpPr>",
                    emu(ox),
                    emu(oy),
                    emu(bb.x),
                    emu(bb.y)
                );
            }
        }
    }

    fn group_close(&mut self) {
        self.out.push_str(match self.fl {
            Flavor::Pptx => "</p:grpSp>",
            Flavor::Docx => "</wpg:grpSp>",
        });
    }

    fn shape(&mut self, s: &Shape) {
        match s {
            Shape::Rect { r, radius, fill, stroke } => self.rect(r, *radius, *fill, *stroke, "Rectangle"),
            Shape::Ellipse { r, fill, stroke } => self.ellipse(r, *fill, *stroke),
            Shape::Line { a, b, stroke } => self.line(*a, *b, *stroke),
            Shape::Poly { pts, closed, fill, stroke, .. } => self.poly(pts, *closed, *fill, *stroke),
            Shape::Text(t) => self.text(t),
            Shape::Group { name, children } => {
                if children.is_empty() {
                    return;
                }
                let bb = s.bbox();
                self.group_open(name, &bb, None);
                for c in children {
                    self.shape(c);
                }
                self.group_close();
            }
        }
    }
}

fn ext_list(payload: &Option<String>) -> String {
    match payload {
        Some(p) => format!(
            "<a:extLst><a:ext uri=\"{}\"><wq:ig xmlns:wq=\"{}\">{}</wq:ig></a:ext></a:extLst>",
            crate::payload::EXT_URI,
            crate::payload::NS,
            esc(p)
        ),
        None => String::new(),
    }
}

/// The scene as a DrawingML group (see the module docs for the two flavours).
pub fn to_drawingml(scene: &Scene, opts: &DmlOptions) -> String {
    let mut w = W { out: String::with_capacity(16 * 1024), id: opts.id_start.max(2), fl: opts.flavor, fonts: opts.fonts, rtl: scene.rtl };
    let frame = Rect::new(0.0, 0.0, scene.width, scene.height);
    let (cx, cy) = (emu1(scene.width), emu1(scene.height));
    let ext = ext_list(&opts.payload);
    match opts.flavor {
        Flavor::Pptx => {
            let id = w.next_id();
            let _ = write!(
                w.out,
                "<p:grpSp xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><p:nvGrpSpPr><p:cNvPr id=\"{id}\" name=\"{}\" descr=\"{}\">{ext}</p:cNvPr><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm></p:grpSpPr>",
                esc(&scene.name),
                esc(&scene.alt),
                emu(opts.x),
                emu(opts.y)
            );
        }
        Flavor::Docx => {
            let id = w.next_id();
            let _ = write!(
                w.out,
                "<w:drawing xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:wpg=\"http://schemas.microsoft.com/office/word/2010/wordprocessingGroup\" xmlns:wps=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr id=\"{id}\" name=\"{}\" descr=\"{}\">{ext}</wp:docPr><wp:cNvGraphicFramePr/><a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/word/2010/wordprocessingGroup\"><wpg:wgp><wpg:cNvGrpSpPr/><wpg:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm></wpg:grpSpPr>",
                esc(&scene.name),
                esc(&scene.alt)
            );
        }
    }
    // An invisible frame keeps the group exactly as large as the scene, whatever the content.
    w.rect(&frame, 0.0, None, None, "Frame");
    for s in &scene.shapes {
        w.shape(s);
    }
    match opts.flavor {
        Flavor::Pptx => w.out.push_str("</p:grpSp>"),
        Flavor::Docx => w.out.push_str("</wpg:wgp></a:graphicData></a:graphic></wp:inline></w:drawing>"),
    }
    w.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emu_rounds() {
        assert_eq!(emu(1.0), 12700);
        assert_eq!(emu1(0.0), 1);
    }
}
