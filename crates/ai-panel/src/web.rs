//! Mode A: the provider's own web chat inside the panel. The person signs in there with their own plan.
//! We never read cookies or the page, never script it and never read its replies: the document goes out
//! on the clipboard when the person asks, and what comes back is what the person copies from the chat.

use std::path::PathBuf;

use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::raw_window_handle::HasWindowHandle;
use wry::{Rect, WebContext, WebView, WebViewBuilder};

use crate::chat::{Context, MAX_DOCUMENT_CHARS, cut};
use crate::provider::Provider;

/// Where one provider's sign-in and cache live: `%LOCALAPPDATA%\Waraq\ai\<provider>`.
pub fn profile_dir(provider: Provider) -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Waraq").join("ai").join(provider.id()))
}

/// What goes on the clipboard for «إرسال المحدد»: a short instruction, then the selection, or the document when
/// nothing is selected. Returns the text and how many characters of the document or selection it carries.
pub fn outgoing(app: &str, arabic: bool, ctx: &Context) -> (String, usize) {
    let (body, what) = if ctx.selection.trim().is_empty() { (ctx.document.as_str(), "document") } else { (ctx.selection.as_str(), "selection") };
    let (body, _) = cut(body, MAX_DOCUMENT_CHARS);
    // The whole instruction travels with the text, so the person only pastes and sends.
    let lead = match (arabic, what) {
        (true, "selection") => format!("حسّن صياغة هذا النص المحدد من {app} مع إبقاء المعنى واللغة. أجب بالنص المعدَّل فقط، دون شرح ودون مقدمة:"),
        (true, _) => format!("حسّن صياغة نص هذا المستند المفتوح في {app} مع إبقاء المعنى واللغة. أجب بالنص المعدَّل فقط، دون شرح ودون مقدمة:"),
        (false, "selection") => format!(
            "Improve the wording of this selection from {app}, keeping its meaning and language. Reply with the revised text only, no explanation and no introduction:"
        ),
        (false, _) => format!(
            "Improve the wording of this document open in {app}, keeping its meaning and language. Reply with the revised text only, no explanation and no introduction:"
        ),
    };
    let n = body.chars().count();
    (format!("{lead}\n\n{body}"), n)
}

/// The app window the pages sit in, kept as its raw handle. The window outlives the panel (the panel is
/// drawn inside it), so the handle stays valid for every call made while the panel is drawn.
#[derive(Clone, Copy)]
pub struct Parent(wry::raw_window_handle::RawWindowHandle);

impl Parent {
    pub fn new(handle: wry::raw_window_handle::RawWindowHandle) -> Parent {
        Parent(handle)
    }
}

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<wry::raw_window_handle::WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        #[allow(unsafe_code)]
        // SAFETY: the handle came from the live window that is drawing the panel, and is only used during that draw.
        Ok(unsafe { wry::raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

/// The embedded pages, one per provider, created when first shown.
#[derive(Default)]
pub struct Views {
    views: [Option<(Box<WebContext>, WebView)>; 3],
    shown: Option<usize>,
}

fn slot(p: Provider) -> usize {
    Provider::ALL.iter().position(|x| *x == p).unwrap_or(0)
}

impl Views {
    /// Shows `provider`'s page in `rect` (physical pixels, parent client area) and hides the others.
    pub fn show<W: HasWindowHandle>(&mut self, parent: &W, provider: Provider, rect: [i32; 4]) -> Result<(), String> {
        let i = slot(provider);
        let bounds = Rect {
            position: PhysicalPosition::new(rect[0], rect[1]).into(),
            size: PhysicalSize::new(rect[2].max(1) as u32, rect[3].max(1) as u32).into(),
        };
        if self.views[i].is_none() {
            let mut context = Box::new(WebContext::new(profile_dir(provider)));
            let view = WebViewBuilder::new_with_web_context(&mut context)
                .with_url(provider.home_url())
                .with_bounds(bounds)
                .build_as_child(parent)
                .map_err(|e| e.to_string())?;
            self.views[i] = Some((context, view));
        }
        for (n, v) in self.views.iter().enumerate() {
            if let Some((_, view)) = v {
                if n == i {
                    let _ = view.set_visible(true);
                    let _ = view.set_bounds(bounds);
                } else {
                    let _ = view.set_visible(false);
                }
            }
        }
        self.shown = Some(i);
        Ok(())
    }

    /// Gives the keyboard to `provider`'s page (the window's own call, nothing is run in the page), so the next
    /// Ctrl+V lands where the page last had the cursor, normally its message box.
    pub fn focus(&self, provider: Provider) {
        if let Some((_, view)) = &self.views[slot(provider)] {
            let _ = view.focus();
        }
    }

    /// Hides every page (when the panel is closed or another screen covers it).
    pub fn hide(&mut self) {
        for (_, view) in self.views.iter().flatten() {
            let _ = view.set_visible(false);
        }
        self.shown = None;
    }

    /// Opens the provider's page again from the start (after a sign-in problem).
    pub fn reload(&self, provider: Provider) {
        if let Some((_, view)) = &self.views[slot(provider)] {
            let _ = view.load_url(provider.home_url());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selection_goes_when_there_is_one_and_the_document_when_there_is_not() {
        let c = Context { document: "كل المستند".into(), selection: "الجزء".into() };
        let (t, n) = outgoing("WriteWaraq", true, &c);
        assert!(t.ends_with("الجزء") && !t.contains("كل المستند") && n == 5);
        let c = Context { document: "Whole text".into(), selection: "  ".into() };
        let (t, n) = outgoing("WriteWaraq", false, &c);
        assert!(t.ends_with("Whole text") && t.contains("document") && t.contains("revised text only") && n == 10);
    }

    /// The page is never read or scripted: no script call, no init script, no cookie access in this crate's source.
    #[test]
    fn the_pages_are_never_scripted_and_no_cookie_is_read() {
        let banned = [
            ["evaluate", "_script"].concat(),
            ["with_initialization", "_script"].concat(),
            ["add_init", "ialization_script"].concat(),
            ["cook", "ies"].concat(),
            ["with_ipc", "_handler"].concat(),
            ["with_navigation", "_handler"].concat(),
        ];
        for (name, text) in [
            ("web", include_str!("web.rs").split("#[cfg(test)]").next().unwrap_or("")),
            ("ui", include_str!("ui.rs")),
            ("provider", include_str!("provider.rs")),
            ("transport", include_str!("transport.rs")),
            ("chat", include_str!("chat.rs")),
        ] {
            let code: String = text.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
            for word in &banned {
                assert!(!code.contains(word.as_str()), "{name} uses {word}");
            }
        }
    }

    #[test]
    fn each_provider_keeps_its_own_profile_folder() {
        let a = profile_dir(Provider::Claude);
        let b = profile_dir(Provider::Gemini);
        if let (Some(a), Some(b)) = (a, b) {
            assert_ne!(a, b);
            assert!(a.ends_with("ai/claude") || a.ends_with("ai\\claude"));
        }
    }
}
