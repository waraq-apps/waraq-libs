//! Text width estimation and line breaking.
//!
//! The layout needs line breaks that every writer shares (SVG, egui, PDF), so it measures
//! text itself with per-character widths for Inter and IBM Plex Sans Arabic. The estimate is
//! deliberately a little generous: boxes get 4% slack, and DrawingML boxes 8%.

fn is_arabic(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06ff | 0x0750..=0x077f | 0x08a0..=0x08ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff)
}

fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0610..=0x061a | 0x064b..=0x065f | 0x0670 | 0x06d6..=0x06dc | 0x06df..=0x06e4 | 0x200b..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069)
}

/// Advance of one character in em.
pub fn char_em(c: char) -> f32 {
    if is_mark(c) {
        return 0.0;
    }
    if is_arabic(c) {
        // Arabic-Indic digits are the same width as the Latin ones.
        if matches!(c as u32, 0x0660..=0x0669 | 0x06f0..=0x06f9) {
            return 0.58;
        }
        return 0.50;
    }
    match c {
        ' ' | '\u{a0}' => 0.27,
        '0'..='9' => 0.60,
        'i' | 'j' | 'l' | '|' | '!' | '\'' | '.' | ',' | ':' | ';' => 0.28,
        'f' | 't' | 'r' | 'I' | '(' | ')' | '[' | ']' | '/' | '-' => 0.36,
        'm' | 'w' | 'M' | 'W' | '%' | '@' => 0.86,
        'A'..='Z' => 0.68,
        'a'..='z' => 0.55,
        _ => 0.60,
    }
}

/// Estimated width of `s` in points at `size`.
pub fn width(s: &str, size: f32, bold: bool) -> f32 {
    let em: f32 = s.chars().map(char_em).sum();
    em * size * if bold { 1.06 } else { 1.0 }
}

/// Splits `s` into lines no wider than `max_w`. Returns the lines and whether text had to be
/// cut (the last line then ends with an ellipsis). A word wider than a line is broken between
/// characters. `max_lines` 0 means no limit.
pub fn wrap(s: &str, size: f32, bold: bool, max_w: f32, max_lines: usize) -> (Vec<String>, bool) {
    let limit = (max_w * 0.96).max(size);
    let mut lines: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        let mut cur_w = 0.0f32;
        let space_w = width(" ", size, bold);
        for word in para.split_whitespace() {
            let ww = width(word, size, bold);
            if ww > limit {
                // Break the long word between characters.
                if !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                    cur_w = 0.0;
                }
                for ch in word.chars() {
                    let cw = width(ch.encode_utf8(&mut [0u8; 4]), size, bold);
                    if cur_w + cw > limit && !cur.is_empty() {
                        lines.push(std::mem::take(&mut cur));
                        cur_w = 0.0;
                    }
                    cur.push(ch);
                    cur_w += cw;
                }
                continue;
            }
            if cur.is_empty() {
                cur.push_str(word);
                cur_w = ww;
            } else if cur_w + space_w + ww <= limit {
                cur.push(' ');
                cur.push_str(word);
                cur_w += space_w + ww;
            } else {
                lines.push(std::mem::take(&mut cur));
                cur.push_str(word);
                cur_w = ww;
            }
        }
        lines.push(cur);
    }
    // A fully empty text is one empty line.
    if lines.is_empty() {
        lines.push(String::new());
    }
    let mut cut = false;
    if max_lines > 0 && lines.len() > max_lines {
        lines.truncate(max_lines);
        cut = true;
        if let Some(last) = lines.last_mut() {
            ellipsize(last, size, bold, limit);
        }
    }
    (lines, cut)
}

/// Shortens `line` so that it and an ellipsis fit in `limit`, then appends the ellipsis.
pub fn ellipsize(line: &mut String, size: f32, bold: bool, limit: f32) {
    let dots = width("\u{2026}", size, bold);
    while !line.is_empty() && width(line, size, bold) + dots > limit {
        line.pop();
    }
    while line.ends_with(' ') {
        line.pop();
    }
    line.push('\u{2026}');
}

/// Replaces Western digits by Arabic-Indic ones.
pub fn arabic_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap_or(c),
            '%' => '\u{066a}',
            '.' => '\u{066b}',
            other => other,
        })
        .collect()
}

/// Left-to-right isolate and pop (Unicode bidi controls, zero width).
pub const LRI: char = '\u{2066}';
pub const PDI: char = '\u{2069}';
/// Right-to-left mark: a strong right-to-left character, zero width.
pub const RLM: char = '\u{200f}';

/// A line for a writer that cannot be told the paragraph direction (SVG renderers decide it
/// from the first strong character): it starts and ends with a right-to-left mark, so a line
/// that begins or ends with a number, a full stop, a percent sign or a unit is still ordered
/// right to left, and its punctuation stays at the end of the sentence.
pub fn with_rtl_base(s: &str) -> String {
    format!("{RLM}{s}{RLM}")
}

fn is_digit_any(c: char) -> bool {
    c.is_ascii_digit() || matches!(c as u32, 0x0660..=0x0669 | 0x06f0..=0x06f9)
}

/// Wraps every number (`-2.5`, `+14%`, `95%`, `2026`) in a left-to-right isolate. In a
/// right-to-left line the bidi rules otherwise leave a sign at the wrong end of its digits
/// (`2.5-`) and split a percent sign from its number. Numbers already wrapped, and digits that
/// are part of a word (`A1`), are left as they are.
pub fn isolate_numbers(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == LRI {
            // Already isolated: copy through the matching end untouched.
            let end = chars[i..].iter().position(|x| *x == PDI).map_or(chars.len(), |k| i + k + 1);
            out.extend(chars[i..end].iter());
            i = end;
            continue;
        }
        let signed = matches!(c, '+' | '-' | '\u{2212}') && chars.get(i + 1).is_some_and(|n| is_digit_any(*n));
        let starts_number = (signed || is_digit_any(c)) && (i == 0 || (!chars[i - 1].is_alphanumeric() && chars[i - 1] != LRI));
        if starts_number {
            let mut j = i + 1;
            while j < chars.len() && (is_digit_any(chars[j]) || matches!(chars[j], '.' | ',' | '\u{66b}' | '\u{66c}')) {
                j += 1;
            }
            // A trailing separator belongs to the sentence, not to the number.
            while j > i + 1 && !is_digit_any(chars[j - 1]) {
                j -= 1;
            }
            if j < chars.len() && matches!(chars[j], '%' | '\u{66a}') {
                j += 1;
            }
            out.push(LRI);
            out.extend(chars[i..j].iter());
            out.push(PDI);
            i = j;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Removes the bidi controls (for writers that cannot use them).
pub fn strip_isolates(s: &str) -> String {
    s.chars().filter(|c| !matches!(*c as u32, 0x2066..=0x2069 | 0x200e | 0x200f)).collect()
}

/// A number as text: integers without decimals, others with at most one decimal.
pub fn num(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.1}");
        s
    }
}

/// True if the text holds Arabic letters.
pub fn has_arabic(s: &str) -> bool {
    s.chars().any(is_arabic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_cuts() {
        let (l, cut) = wrap("one two three four five six", 11.0, false, 60.0, 0);
        assert!(l.len() > 1 && !cut);
        let (l, cut) = wrap("one two three four five six seven eight nine ten", 11.0, false, 60.0, 2);
        assert_eq!(l.len(), 2);
        assert!(cut && l[1].ends_with('\u{2026}'));
    }

    #[test]
    fn numbers_are_isolated_once() {
        let once = isolate_numbers("فرق -2.5% و +14 نقطة و 20-30 و 12% وA1");
        assert_eq!(once, "فرق \u{2066}-2.5%\u{2069} و \u{2066}+14\u{2069} نقطة و \u{2066}20\u{2069}-\u{2066}30\u{2069} و \u{2066}12%\u{2069} وA1");
        assert_eq!(isolate_numbers(&once), once);
        assert_eq!(strip_isolates(&once), "فرق -2.5% و +14 نقطة و 20-30 و 12% وA1");
        assert_eq!(isolate_numbers("a - b, -"), "a - b, -");
        assert_eq!(width(&once, 10.0, false), width(&strip_isolates(&once), 10.0, false));
    }

    #[test]
    fn long_word_breaks() {
        let (l, _) = wrap("abcdefghijklmnopqrstuvwxyz", 11.0, false, 40.0, 0);
        assert!(l.len() > 1);
    }

    #[test]
    fn numbers() {
        assert_eq!(num(30.0), "30");
        assert_eq!(num(12.44), "12.4");
        assert_eq!(arabic_digits("12.5%"), "\u{661}\u{662}\u{66b}\u{665}\u{66a}");
    }
}
