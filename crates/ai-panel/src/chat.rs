//! What goes out with a request, and the plain account of it the person reads before agreeing.
//!
//! The document is sent only when the person has agreed for that provider and the "include the document"
//! switch is on. [`Outgoing::summary`] describes exactly what [`Outgoing`] holds, so the consent line can
//! never say less than what is sent.

use crate::provider::{Message, Provider};

/// The most document text one request carries. A longer document is cut at a paragraph or line end and the
/// person is told.
pub const MAX_DOCUMENT_CHARS: usize = 100_000;

/// What an app can read from the open document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// The whole document as plain text.
    pub document: String,
    /// The selected text, when there is a selection.
    pub selection: String,
}

/// What the person allows to leave the PC with this request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    pub document: bool,
    pub selection: bool,
}

impl Default for Share {
    fn default() -> Self {
        Share { document: true, selection: true }
    }
}

/// What a request carries, in numbers the panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub provider: Provider,
    pub document_chars: usize,
    pub document_cut: bool,
    pub selection_chars: usize,
    pub typed_chars: usize,
    pub earlier_turns: usize,
}

impl Summary {
    /// Whether any of the document leaves the PC.
    pub fn sends_document(&self) -> bool {
        self.document_chars > 0 || self.selection_chars > 0
    }
}

/// A request ready to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    pub system: String,
    pub messages: Vec<Message>,
    pub summary: Summary,
}

/// The instructions every request starts with. They name no provider and no person.
fn instructions(app: &str) -> String {
    format!(
        "You are an assistant built into {app}, a desktop app. Answer in the language of the user's message. \
         When the user asks to write, rewrite, translate or shorten text, reply with the text itself only: no lead-in such as \
         \"Here is the text\", no closing remark, no quotation marks around it. \
         The open document and the user's selection, when given, are in the tags below."
    )
}

/// Cuts at the last paragraph or line end before `limit` chars (or at `limit`), returns the text and whether it was cut.
pub(crate) fn cut(text: &str, limit: usize) -> (String, bool) {
    if text.chars().count() <= limit {
        return (text.to_string(), false);
    }
    let end = text.char_indices().nth(limit).map(|(i, _)| i).unwrap_or(text.len());
    let head = &text[..end];
    let at = head.rfind("\n\n").or_else(|| head.rfind('\n')).filter(|&i| i > end / 2).unwrap_or(end);
    (head[..at].to_string(), true)
}

/// Builds the request for `typed`, after `history`. Nothing of the document is added unless `share` allows it.
pub fn build(app: &str, provider: Provider, ctx: &Context, share: Share, history: &[Message], typed: &str) -> Outgoing {
    let mut system = instructions(app);
    let mut document_chars = 0;
    let mut document_cut = false;
    let mut selection_chars = 0;
    if share.document && !ctx.document.trim().is_empty() {
        let (text, was_cut) = cut(&ctx.document, MAX_DOCUMENT_CHARS);
        document_chars = text.chars().count();
        document_cut = was_cut;
        system.push_str("\n\n<document>\n");
        system.push_str(&text);
        system.push_str("\n</document>");
    }
    if share.selection && !ctx.selection.trim().is_empty() {
        let (text, _) = cut(&ctx.selection, MAX_DOCUMENT_CHARS);
        selection_chars = text.chars().count();
        system.push_str("\n\n<selection>\n");
        system.push_str(&text);
        system.push_str("\n</selection>");
    }
    let mut messages: Vec<Message> = history.to_vec();
    messages.push(Message::user(typed));
    Outgoing {
        system,
        messages,
        summary: Summary {
            provider,
            document_chars,
            document_cut,
            selection_chars,
            typed_chars: typed.chars().count(),
            earlier_turns: history.len(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Context {
        Context { document: "Quarterly report.\n\nRevenue rose 12%.".into(), selection: "Revenue rose 12%.".into() }
    }

    #[test]
    fn the_document_is_sent_only_when_shared() {
        let on = build("WriteWaraq", Provider::Claude, &ctx(), Share::default(), &[], "Summarise");
        assert!(on.system.contains("Quarterly report."));
        assert!(on.system.contains("<selection>"));
        assert!(on.summary.sends_document());
        assert_eq!(on.summary.document_chars, ctx().document.chars().count());

        let off = build("WriteWaraq", Provider::Claude, &ctx(), Share { document: false, selection: false }, &[], "Summarise");
        assert!(!off.system.contains("Quarterly"), "nothing of the document may go out");
        assert!(!off.system.contains("Revenue"));
        assert!(!off.summary.sends_document());
        assert_eq!(off.messages, vec![Message::user("Summarise")]);
    }

    #[test]
    fn the_selection_can_go_without_the_whole_document() {
        let o = build("A", Provider::Gemini, &ctx(), Share { document: false, selection: true }, &[], "x");
        assert!(o.system.contains("<selection>") && !o.system.contains("<document>"));
        assert_eq!(o.summary.document_chars, 0);
        assert_eq!(o.summary.selection_chars, "Revenue rose 12%.".chars().count());
    }

    #[test]
    fn history_comes_before_the_new_message() {
        let h = [Message::user("a"), Message::assistant("b")];
        let o = build("A", Provider::ChatGpt, &Context::default(), Share::default(), &h, "c");
        assert_eq!(o.messages.len(), 3);
        assert_eq!(o.messages[2], Message::user("c"));
        assert_eq!(o.summary.earlier_turns, 2);
    }

    #[test]
    fn a_long_document_is_cut_at_a_paragraph_and_flagged() {
        let para = "word ".repeat(200);
        let doc = std::iter::repeat_n(para.trim_end().to_string(), 200).collect::<Vec<_>>().join("\n\n");
        assert!(doc.chars().count() > MAX_DOCUMENT_CHARS);
        let o = build("A", Provider::Claude, &Context { document: doc, selection: String::new() }, Share::default(), &[], "x");
        assert!(o.summary.document_cut);
        assert!(o.summary.document_chars <= MAX_DOCUMENT_CHARS);
        assert!(o.system.contains("</document>"));
    }

    #[test]
    fn arabic_text_is_cut_on_character_boundaries() {
        let doc = "كلمة ".repeat(MAX_DOCUMENT_CHARS);
        let o = build("A", Provider::Claude, &Context { document: doc, selection: String::new() }, Share::default(), &[], "x");
        assert!(o.summary.document_cut);
    }

    #[test]
    fn the_instructions_name_no_provider() {
        let o = build("WriteWaraq", Provider::Claude, &Context::default(), Share::default(), &[], "x");
        for p in Provider::ALL {
            assert!(!o.system.to_lowercase().contains(&p.name().to_lowercase()));
        }
    }
}
