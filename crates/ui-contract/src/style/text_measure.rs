//! The one resolution of a type role to laid-out text: the font of a span, the paragraph job a run starts from, and
//! the width of a line. `TextRun` lays out through the first two and `StyleCx::text_width` through the third, so the
//! sizes that follow the text agree with the text that is drawn.

use super::Span;
use super::tokens::UiTokens;
use crate::fonts::StackFacts;
use crate::runtime::egui::text_layout;
use egui::epaint::text::TextDirection;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align, Color32, Context};
use waraq_i18n::Direction;
use waraq_theme::TypeRole;

/// The format of `span` in `role`: its font at the role's size (mono, semibold or italic as the span is), with the
/// optical size axis where the face has one and tabular figures (`tnum`) for a tabular span. The span's text and
/// colour flags are not read.
pub(crate) fn span_format(tokens: &UiTokens, fonts: StackFacts, role: TypeRole, span: &Span<'_>, color: Color32, background: Color32) -> TextFormat {
    let (mono, italics) = (span.mono, span.italic);
    let font_id = tokens.font_weighted(fonts, role, mono, span.strong);
    let mut format = TextFormat { font_id, color, italics, background, ..TextFormat::default() };
    if let Some(size) = tokens.optical_size(fonts, role, mono) {
        format.coords.push(*b"opsz", size);
    }
    if span.tabular {
        format.font_features = egui::epaint::text::FontFeatures::new([(*b"tnum", 1)]);
    }
    format
}

/// An empty job for a paragraph of `direction`. Every row stays at the left edge: egui's own alignment trims the first
/// glyph's offset from an aligned row only, so a run would measure differently by direction.
pub(crate) fn paragraph_job(direction: Direction, ltr: bool, wrap: TextWrapping) -> LayoutJob {
    // Text kept left to right (a path, code) says so with `ltr`. In a right-to-left interface every other line is
    // right to left. Elsewhere a line takes the direction of its first strong letter, so an Arabic line with a
    // number or a Latin name reads in order even where the program declares no interface direction.
    let direction = if ltr {
        TextDirection::LeftToRight
    } else if direction == Direction::Rtl {
        TextDirection::RightToLeft
    } else {
        TextDirection::Auto
    };
    LayoutJob {
        direction,
        halign: Align::LEFT,
        halign_min_is_start: false,
        wrap,
        ..LayoutJob::default()
    }
}

/// The width of `text` set on one line in the face of `role`.
pub(crate) fn line_width(ctx: &Context, tokens: &UiTokens, fonts: StackFacts, direction: Direction, role: TypeRole, text: &str) -> f32 {
    let wrap = TextWrapping { max_width: f32::INFINITY, max_rows: usize::MAX, break_anywhere: false, ..TextWrapping::default() };
    let mut job = paragraph_job(direction, false, wrap);
    job.append(text, 0.0, span_format(tokens, fonts, role, &Span::new(""), Color32::PLACEHOLDER, Color32::TRANSPARENT));
    text_layout::layout(ctx, job).size().x
}

#[cfg(test)]
mod direction_tests {
    use super::*;

    /// The x of the first glyph of `wanted` in `text`, laid out as interface text.
    fn x_of(text: &str, direction: Direction, ltr: bool, wanted: char) -> f32 {
        let ctx = Context::default();
        let mut x = None;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut job = paragraph_job(direction, ltr, TextWrapping::default());
            job.append(text, 0.0, TextFormat::default());
            let galley = text_layout::layout(ui.ctx(), job);
            x = galley.rows.iter().flat_map(|row| row.glyphs.iter()).find(|g| g.chr == wanted).map(|g| g.pos.x);
        });
        out.textures_delta.clear();
        x.unwrap_or(f32::NAN)
    }

    #[test]
    fn an_arabic_line_with_a_number_reads_right_to_left_in_any_interface() {
        // "Version 0.25" in Arabic: the word is read first, so it stands to the right of the number.
        let line = "\u{627}\u{644}\u{625}\u{635}\u{62f}\u{627}\u{631} \u{2068}0.25\u{2069}";
        for direction in [Direction::Ltr, Direction::Rtl] {
            assert!(x_of(line, direction, false, '\u{627}') > x_of(line, direction, false, '5'), "{direction:?}");
        }
        assert!(x_of(line, Direction::Ltr, true, '\u{627}') < x_of(line, Direction::Ltr, true, '5'), "ltr runs stay");
        assert!(x_of("Version 0.25", Direction::Ltr, false, 'V') < x_of("Version 0.25", Direction::Ltr, false, '5'));
    }
}
