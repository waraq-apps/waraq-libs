//! A small server-sent-events reader. Bytes arrive in any sized pieces; whole events come out.

/// One event: its `event:` name (empty when absent) and its `data:` lines joined with `\n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub name: String,
    pub data: String,
}

/// Feeds on raw bytes and yields complete events. Handles `\n`, `\r\n` and `\r` line ends, comments
/// (lines starting with `:`), multi-line data and a UTF-8 character split between two pieces.
#[derive(Default)]
pub struct Reader {
    pending: Vec<u8>,
    name: String,
    data: Vec<String>,
    has_data: bool,
}

impl Reader {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds bytes; returns the events completed by them.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Event> {
        self.pending.extend_from_slice(bytes);
        let mut out = Vec::new();
        while let Some(end) = self.pending.iter().position(|&b| b == b'\n' || b == b'\r') {
            // A lone `\r` at the very end may be the first half of `\r\n`: wait for the next byte.
            if self.pending[end] == b'\r' && end + 1 == self.pending.len() {
                break;
            }
            let skip = if self.pending[end] == b'\r' && self.pending.get(end + 1) == Some(&b'\n') { 2 } else { 1 };
            let line: Vec<u8> = self.pending.drain(..end + skip).take(end).collect();
            self.line(&String::from_utf8_lossy(&line), &mut out);
        }
        out
    }

    /// The stream ended: a last event without its blank line still counts.
    pub fn finish(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        if !self.pending.is_empty() {
            let line = std::mem::take(&mut self.pending);
            self.line(&String::from_utf8_lossy(&line), &mut out);
        }
        self.dispatch(&mut out);
        out
    }

    fn line(&mut self, line: &str, out: &mut Vec<Event>) {
        if line.is_empty() {
            self.dispatch(out);
        } else if line.starts_with(':') {
            // A comment (keep-alive).
        } else {
            let (field, value) = match line.split_once(':') {
                Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
                None => (line, ""),
            };
            match field {
                "event" => self.name = value.to_string(),
                "data" => {
                    self.data.push(value.to_string());
                    self.has_data = true;
                }
                _ => {}
            }
        }
    }

    fn dispatch(&mut self, out: &mut Vec<Event>) {
        if self.has_data {
            out.push(Event { name: std::mem::take(&mut self.name), data: self.data.join("\n") });
        }
        self.name.clear();
        self.data.clear();
        self.has_data = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(chunks: &[&[u8]]) -> Vec<Event> {
        let mut r = Reader::new();
        let mut v = Vec::new();
        for c in chunks {
            v.extend(r.feed(c));
        }
        v.extend(r.finish());
        v
    }

    #[test]
    fn named_and_unnamed_events() {
        let v = all(&[b"event: a\ndata: {\"x\":1}\n\ndata: two\n\n"]);
        assert_eq!(v, vec![Event { name: "a".into(), data: "{\"x\":1}".into() }, Event { name: String::new(), data: "two".into() }]);
    }

    #[test]
    fn any_split_gives_the_same_events() {
        let text = "event: e\r\ndata: one\r\ndata: two\r\n\r\n: ping\n\ndata: الورق\n\n";
        let whole = all(&[text.as_bytes()]);
        assert_eq!(whole.len(), 2);
        assert_eq!(whole[0].data, "one\ntwo");
        assert_eq!(whole[1].data, "الورق");
        for cut in 1..text.len() {
            let (a, b) = text.as_bytes().split_at(cut);
            assert_eq!(all(&[a, b]), whole, "cut at {cut}");
        }
    }

    #[test]
    fn the_last_event_without_a_blank_line_is_kept() {
        assert_eq!(all(&[b"data: end"]).len(), 1);
    }
}
