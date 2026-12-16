//! Arabic render check: lays text out with the app's own egui and checks where the glyphs and the
//! caret end up. It draws no window. The font is a system font with Arabic letters (`ARABIC_FONT`,
//! default Arial on Windows).

use std::sync::Arc;

use egui::epaint::text::cursor::CCursor;
use egui::text::LayoutJob;
use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Galley, RawInput, Vec2};

fn layout(text: &str) -> Arc<Galley> {
    let path = std::env::var("ARABIC_FONT").unwrap_or_else(|_| "C:/Windows/Fonts/arial.ttf".to_owned());
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read the Arabic font {path}: {e}"));
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("arabic".to_owned(), Arc::new(FontData::from_owned(bytes)));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "arabic".to_owned());
    let ctx = Context::default();
    ctx.set_fonts(fonts);
    ctx.begin_pass(RawInput::default());
    let job = LayoutJob::simple(text.to_owned(), FontId::proportional(20.0), Color32::WHITE, 600.0);
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    ctx.end_pass().textures_delta.clear();
    galley
}

/// The characters of row `row` from left to right on screen.
fn on_screen(galley: &Galley, row: usize) -> String {
    let mut glyphs: Vec<(f32, char)> = galley.rows[row].glyphs.iter().map(|g| (g.pos.x, g.chr)).collect();
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    glyphs.into_iter().map(|(_, c)| c).collect()
}

fn rev(s: &str) -> String {
    s.chars().rev().collect()
}

/// Left and right edge of a row, in galley coordinates.
fn edges(galley: &Galley, row: usize) -> (f32, f32) {
    let rect = galley.rows[row].rect();
    (rect.left(), rect.right())
}

fn caret_x(galley: &Galley, index: usize) -> f32 {
    let mut cursor = CCursor::new(index);
    cursor.prefer_next_row = index == 0;
    galley.pos_from_cursor(cursor).left()
}

#[test]
fn latin_text_is_unchanged() {
    let g = layout("Open file 123");
    assert_eq!(on_screen(&g, 0), "Open file 123");
    assert!(caret_x(&g, 0) < caret_x(&g, 13));
}

#[test]
fn arabic_letters_are_joined() {
    let joined = layout("ببب").size().x;
    let single = layout("ب").size().x;
    assert!(joined < single * 3.0 * 0.95, "letters not joined: {joined} vs 3 x {single}");
}

#[test]
fn arabic_word_inside_latin_text() {
    let g = layout("abc مرحبا xyz");
    assert_eq!(on_screen(&g, 0), format!("abc {} xyz", rev("مرحبا")));
}

#[test]
fn latin_word_inside_arabic_text() {
    let g = layout("افتح ملف PDF اليوم");
    assert_eq!(on_screen(&g, 0), format!("{} PDF {} {}", rev("اليوم"), rev("ملف"), rev("افتح")));
}

#[test]
fn arabic_indic_digits_keep_their_order() {
    // Not "ريال": Arial draws that word as one ligature (the rial sign).
    let g = layout("السعر ١٢٣ دينار");
    assert_eq!(on_screen(&g, 0), format!("{} ١٢٣ {}", rev("دينار"), rev("السعر")));
    let g = layout("Total: ١٢٣");
    assert_eq!(on_screen(&g, 0), "Total: ١٢٣");
}

#[test]
fn right_to_left_paragraphs_align_right() {
    let g = layout("مرحبا بكم يا أصدقاء في التطبيق\nمرحبا");
    assert_eq!(g.rows.len(), 2);
    let (long_left, long_right) = edges(&g, 0);
    let (short_left, short_right) = edges(&g, 1);
    assert!((long_right - short_right).abs() < 1.5, "right edges differ: {long_right} vs {short_right}");
    assert!(short_left > long_left + 20.0, "the short line is not pushed to the right: {short_left} vs {long_left}");
}

#[test]
fn caret_starts_at_the_right_in_arabic() {
    let text = "مرحبا";
    let g = layout(text);
    let (left, right) = edges(&g, 0);
    let (start, end) = (caret_x(&g, 0), caret_x(&g, text.chars().count()));
    assert!((start - right).abs() < 2.0, "caret before the text is at {start}, row is {left}..{right}");
    assert!((end - left).abs() < 2.0, "caret after the text is at {end}, row is {left}..{right}");
    let clicked = g.cursor_from_pos(Vec2::new(right - 0.5, g.size().y / 2.0));
    assert_eq!(clicked.index.0, 0, "a click at the right edge does not land at the start");
}

#[test]
fn caret_starts_at_the_left_in_latin_text_with_arabic() {
    let g = layout("abc مرحبا");
    let (left, _) = edges(&g, 0);
    assert!((caret_x(&g, 0) - left).abs() < 2.0);
}
