//! A contact sheet of the newest icons: each id beside the ones it is read against, in both themes, at real size
//! (16 and 24 px) and enlarged (96 px). The picture is written when `WARAQ_SHEET_DIR` is set (the CI run uploads it),
//! so a new icon can be judged without building a program. Without it the test only checks that every shown icon draws.

use std::io::BufWriter;

use resvg::{tiny_skia, usvg};
use waraq_icons::{Theme, svg};

/// The ids on the sheet, one row each; `WARAQ_SHEET_IDS` (comma separated) replaces them. An id the set does not have
/// yet is left out.
const IDS: &[&str] = &[
    "warning",
    "help",
    "close",
    "blocked",
    "pen",
    "pen_nib",
    "highlighter_pen",
    "highlighter_pen_nib",
    "pencil",
    "lasso",
    "select",
    "ai_claude",
    "ai_chatgpt",
    "ai_gemini",
    "dark_mode",
    "light_mode",
    "refresh",
    "settings",
    "align_left",
    "align_right",
];
const SIZES: [u32; 3] = [16, 24, 96];
const PAD: u32 = 10;
const ROW: u32 = 96 + 2 * PAD;

/// The icon drawn at `size` pixels: the set's own drawing up to 48 px, the 48 px one scaled up beyond.
fn draw(id: &str, size: u32, theme: Theme) -> Option<tiny_skia::Pixmap> {
    let (native, scale) = if size > 48 { (48u16, size as f32 / 48.0) } else { (size as u16, 1.0) };
    let text = svg(id, native, theme, false)?;
    let tree = usvg::Tree::from_str(&text, &usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Some(pixmap)
}

fn put(sheet: &mut tiny_skia::Pixmap, picture: &tiny_skia::Pixmap, x: u32, y: u32) {
    sheet.draw_pixmap(x as i32, y as i32, picture.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
}

#[test]
fn the_newest_icons_draw_and_the_sheet_is_written_on_request() {
    let chosen = std::env::var("WARAQ_SHEET_IDS").ok();
    let wanted: Vec<&str> = match &chosen {
        Some(list) => list.split(',').map(str::trim).filter(|id| !id.is_empty()).collect(),
        None => IDS.to_vec(),
    };
    let ids: Vec<&str> = wanted.into_iter().filter(|id| waraq_icons::info(id).is_some()).collect();
    assert!(!ids.is_empty());
    let half = SIZES.iter().map(|size| size + PAD).sum::<u32>() + PAD;
    let (width, height) = (2 * half, ROW * ids.len() as u32);
    let mut sheet = tiny_skia::Pixmap::new(width, height).expect("sheet size");
    for (row, id) in ids.iter().enumerate() {
        let y0 = row as u32 * ROW;
        for (theme, x0, back) in [
            (Theme::Light, 0, tiny_skia::Color::from_rgba8(255, 255, 255, 255)),
            (Theme::Dark, half, tiny_skia::Color::from_rgba8(30, 33, 39, 255)),
        ] {
            let mut panel = tiny_skia::Pixmap::new(half, ROW).expect("panel");
            panel.fill(back);
            put(&mut sheet, &panel, x0, y0);
            let mut x = x0 + PAD;
            for size in SIZES {
                let picture = draw(id, size, theme).unwrap_or_else(|| panic!("{id} at {size} px ({theme:?}) does not draw"));
                put(&mut sheet, &picture, x, y0 + PAD + (96 - size) / 2);
                x += size + PAD;
            }
        }
    }
    if let Some(dir) = std::env::var_os("WARAQ_SHEET_DIR") {
        std::fs::create_dir_all(&dir).expect("the sheet folder");
        let folder = std::path::Path::new(&dir);
        let file = BufWriter::new(std::fs::File::create(folder.join("icons-contact-sheet.png")).expect("the sheet file"));
        let mut encoder = png::Encoder::new(file, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        // The sheet is opaque, so premultiplied and straight pixels are the same.
        writer.write_image_data(sheet.data()).expect("png data");
        std::fs::write(folder.join("icons-contact-sheet.txt"), ids.join("\n")).expect("the id list");
    }
}
