//! Galleys and layout jobs.

use egui::epaint::text::FontsView;
use egui::text::LayoutJob;
use egui::{Context, Galley};
use std::sync::Arc;

/// Lays `job` out with the context's fonts. A section with no line height gets its face's row height rounded up to a
/// whole number of points: egui rounds a row to whole physical pixels, so a fractional height would give rows of
/// different logical heights at different interface scales (14.5 at scale 2, 15 at scale 1), and a wrapped text would
/// change height with the scale.
pub(crate) fn layout(ctx: &Context, job: LayoutJob) -> Arc<Galley> {
    #[cfg(feature = "testing")]
    crate::runtime::measure::count_text_layout(ctx);
    ctx.fonts_mut(|fonts| layout_with(fonts, job))
}

/// [`layout`] over fonts the caller already holds.
pub(crate) fn layout_with(fonts: &mut FontsView<'_>, mut job: LayoutJob) -> Arc<Galley> {
    for section in &mut job.sections {
        if section.format.line_height.is_none() {
            section.format.line_height = Some(fonts.row_height(&section.format.font_id).ceil());
        }
    }
    let may_hang = job.text.chars().any(hangs_below);
    let mut galley = fonts.layout_job(job);
    if may_hang {
        leave_tail_room(&mut galley);
    }
    galley
}

/// The room, in ems, kept under a line whose leading face is shallower than the face that draws some of its letters.
const TAIL_ROOM: f32 = 0.25;

/// A face deeper than the line it draws in is a fallback under a shallower leading face: the tails and dots of its
/// letters fall below the row. Rows above the last have the next row's space for them; under the last one the galley
/// is made taller, so whatever is sized or cut to the text's box keeps them. No glyph moves.
fn leave_tail_room(galley: &mut Arc<Galley>) {
    let shallow = galley.rows.last().is_some_and(|row| {
        row.glyphs.iter().any(|glyph| hangs_below(glyph.chr) && glyph.font_face_height > glyph.line_height + 0.5)
    });
    if shallow {
        let size = galley.job.sections.iter().map(|section| section.format.font_id.size).fold(0.0, f32::max);
        Arc::make_mut(galley).rect.max.y += (TAIL_ROOM * size).ceil();
    }
}

/// Whether `chr` is of a script whose letters and marks reach further below the baseline than Latin ones: Hebrew,
/// Arabic and the scripts of south and south-east Asia.
fn hangs_below(chr: char) -> bool {
    matches!(chr, '\u{0590}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}
