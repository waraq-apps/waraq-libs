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
    if !job.text.chars().any(hangs_below) {
        return fonts.layout_job(job);
    }
    let galley = fonts.layout_job(job.clone());
    // A face deeper than the line it draws in is a fallback under a shallower leading face: its tails and dots would
    // fall below the row, where whatever is cut to the text's box loses them.
    let shallow = galley
        .rows
        .iter()
        .flat_map(|row| &row.glyphs)
        .any(|glyph| hangs_below(glyph.chr) && glyph.font_face_height > glyph.line_height + 0.5);
    if !shallow {
        return galley;
    }
    for section in &mut job.sections {
        let format = &mut section.format;
        format.line_height = format.line_height.map(|height| height + (TAIL_ROOM * format.font_id.size).ceil());
        // The room goes under the glyphs, so the baseline keeps its distance from the row's top.
        format.valign = egui::Align::TOP;
    }
    fonts.layout_job(job)
}

/// The room, in ems, a line gets under a leading face that is shallower than the face of a script with low tails.
const TAIL_ROOM: f32 = 0.25;

/// Whether `chr` is of a script whose letters and marks reach further below the baseline than Latin ones: Hebrew,
/// Arabic and the scripts of south and south-east Asia.
fn hangs_below(chr: char) -> bool {
    matches!(chr, '\u{0590}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}
