//! Shared helpers of the integration tests: the case list and the SVG rasteriser.

#![allow(dead_code)]

use waraq_infographics::{ALL, Kind, Options, Scene, Theme, export_svg, layout};
use waraq_svg::tree::draw::{resvg, tiny_skia};
use waraq_svg::tree::usvg;

/// One picture: a type in a language and a theme.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub kind: Kind,
    pub rtl: bool,
    pub theme: Theme,
}

impl Case {
    /// `kpi_cards_ar_dark`.
    pub fn name(&self) -> String {
        format!("{}_{}_{}", self.kind.id(), if self.rtl { "ar" } else { "en" }, self.theme.id())
    }

    pub fn options(&self) -> Options {
        Options { width: self.kind.default_width(), theme: self.theme, rtl: self.rtl, background: false, arabic_digits: false }
    }

    pub fn scene(&self) -> Scene {
        layout(&self.kind.sample(self.rtl), &self.options())
    }

    pub fn svg(&self) -> String {
        export_svg::to_svg(&self.scene(), 1.0)
    }
}

/// Every type, in both languages and both themes.
pub fn all_cases() -> Vec<Case> {
    let mut v = Vec::new();
    for kind in ALL {
        for rtl in [false, true] {
            for theme in [Theme::Light, Theme::Dark] {
                v.push(Case { kind, rtl, theme });
            }
        }
    }
    v
}

fn options() -> usvg::Options<'static> {
    let mut opt = usvg::Options::default();
    {
        let db = opt.fontdb_mut();
        db.load_font_data(include_bytes!("../fonts/Inter-Regular.ttf").to_vec());
        db.load_font_data(include_bytes!("../fonts/Inter-Bold.ttf").to_vec());
        db.load_font_data(include_bytes!("../fonts/IBMPlexSansArabic-400.ttf").to_vec());
        db.load_font_data(include_bytes!("../fonts/IBMPlexSansArabic-700.ttf").to_vec());
    }
    opt
}

/// A rendered picture: RGBA, 8 bit, opaque.
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// Pixels that differ from the background, in parts per thousand.
    pub ink_permille: u32,
}

/// Draws a scene with the shared SVG engine at `scale` (1.0 = 100 %, 1.5 = 150 %) on its paper
/// colour.
pub fn render(scene: &Scene, scale: f32) -> Raster {
    let svg = export_svg::to_svg(scene, scale);
    let tree = usvg::Tree::from_str(&svg, &options()).expect("the SVG parses");
    let size = tree.size().to_int_size();
    let (w, h) = (size.width(), size.height());
    let mut pm = tiny_skia::Pixmap::new(w, h).expect("a pixmap");
    let pal = waraq_infographics::Palette::of(scene.theme);
    pm.fill(tiny_skia::Color::from_rgba8(pal.paper.0, pal.paper.1, pal.paper.2, 255));
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pm.as_mut());
    let data = pm.data().to_vec();
    let mut ink = 0usize;
    for px in data.chunks_exact(4) {
        let d = (i32::from(px[0]) - i32::from(pal.paper.0)).abs()
            + (i32::from(px[1]) - i32::from(pal.paper.1)).abs()
            + (i32::from(px[2]) - i32::from(pal.paper.2)).abs();
        if d > 24 {
            ink += 1;
        }
    }
    let total = (w as usize * h as usize).max(1);
    Raster { width: w, height: h, rgba: data, ink_permille: (ink * 1000 / total) as u32 }
}

/// A PNG of a raster.
pub fn png(r: &Raster) -> Vec<u8> {
    let mut out = Vec::new();
    waraq_png::write_8bit(&mut out, r.width, r.height, waraq_png::Layout::Rgba, &r.rgba).expect("PNG encodes");
    out
}
