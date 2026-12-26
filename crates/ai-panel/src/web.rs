//! Mode A: the provider's own web chat inside the panel. The person signs in there with their own plan.
//! We never read cookies or the page, never script it and never read its replies: the document goes out
//! on the clipboard when the person asks, and what comes back is what the person copies from the chat.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_WEB_ERROR_STATUS, COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT, COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET, COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED, COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
    COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE, COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT, ICoreWebView2Environment5,
};
use webview2_com::{BrowserProcessExitedEventHandler, FocusChangedEventHandler, NavigationCompletedEventHandler};
use windows_core::Interface;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::raw_window_handle::HasWindowHandle;
use wry::{Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

use crate::chat::{Context, MAX_DOCUMENT_CHARS, cut};
use crate::provider::Provider;

/// Where one provider's sign-in and cache live: `%LOCALAPPDATA%\Waraq\ai\<provider>`.
pub fn profile_dir(provider: Provider) -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Waraq").join("ai").join(provider.id()))
}

/// What goes on the clipboard for «نسخ المحدد»: the selection and nothing else, no instruction the person can't
/// see. Returns the text and how many characters it has; an empty text when nothing is selected.
pub fn outgoing(ctx: &Context) -> (String, usize) {
    if ctx.selection.trim().is_empty() {
        return (String::new(), 0);
    }
    let (body, _) = cut(&ctx.selection, MAX_DOCUMENT_CHARS);
    let n = body.chars().count();
    (body.to_string(), n)
}

/// The app window the pages sit in, kept as its raw handle. The window outlives the call that uses it (the app
/// hands it over while drawing that window), so the handle is valid for every call made with it.
#[derive(Clone, Copy)]
pub struct Parent(wry::raw_window_handle::RawWindowHandle);

impl Parent {
    pub fn new(handle: wry::raw_window_handle::RawWindowHandle) -> Parent {
        Parent(handle)
    }

    /// The window as a number, to tell one window from another.
    fn key(&self) -> isize {
        match self.0 {
            wry::raw_window_handle::RawWindowHandle::Win32(h) => h.hwnd.get(),
            _ => 0,
        }
    }
}

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<wry::raw_window_handle::WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        #[allow(unsafe_code)]
        // SAFETY: the handle came from the live window that is drawing the panel, and is only used during that draw.
        Ok(unsafe { wry::raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

/// Called when a page's load state changes, so the app draws again.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

struct Page {
    view: WebView,
    /// Set when the site could not be reached: the app then shows its own words in place of the browser's page.
    failed: Arc<AtomicBool>,
    /// Whether the keyboard is in the page now, as the engine reports it.
    keyboard: Arc<AtomicBool>,
    /// The keyboard was in the page when it was hidden, so it goes back there when the page does.
    give_back: bool,
    /// Where the page shows now; `None` while it is hidden. The window is only touched when this changes.
    at: Option<[i32; 4]>,
    // Kept alive as long as its view, and dropped after it.
    _context: Box<WebContext>,
}

impl Page {
    fn hide(&mut self) {
        if self.at.take().is_none() {
            return;
        }
        if self.keyboard.load(Ordering::SeqCst) {
            self.give_back = true;
            let _ = self.view.focus_parent();
        }
        let _ = self.view.set_visible(false);
    }

    fn show(&mut self, rect: [i32; 4]) {
        if self.at == Some(rect) {
            return;
        }
        let hidden = self.at.is_none();
        self.at = Some(rect);
        let _ = self.view.set_bounds(bounds(rect));
        if hidden {
            let _ = self.view.set_visible(true);
            if std::mem::take(&mut self.give_back) {
                let _ = self.view.focus();
            }
        }
    }
}

fn bounds(rect: [i32; 4]) -> Rect {
    Rect { position: PhysicalPosition::new(rect[0], rect[1]).into(), size: PhysicalSize::new(rect[2].max(1) as u32, rect[3].max(1) as u32).into() }
}

/// Follows whether the keyboard is in the page: the engine's own two focus events, nothing of the page.
#[allow(unsafe_code)]
fn watch_focus(view: &WebView, keyboard: Arc<AtomicBool>) {
    let set = |value: bool| {
        let keyboard = keyboard.clone();
        FocusChangedEventHandler::create(Box::new(move |_, _| {
            keyboard.store(value, Ordering::SeqCst);
            Ok(())
        }))
    };
    let (got, lost) = (set(true), set(false));
    let controller = view.controller();
    let mut token = 0;
    // SAFETY: registers two event handlers on the view's own controller, on the thread that made it.
    let registered = unsafe { controller.add_GotFocus(&got, &mut token).and_then(|()| controller.add_LostFocus(&lost, &mut token)) };
    let _ = registered;
}

/// Takes the keyboard back as a mouse button goes down on the app window, before the next key is read: a letter
/// typed straight after the click must not reach the page, however long the next frame takes. A click on the page
/// itself goes to the page's own window and never arrives here.
#[allow(unsafe_code)]
unsafe extern "system" fn keyboard_on_press(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM, id: usize, _data: usize) -> LRESULT {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
    use windows_sys::Win32::UI::WindowsAndMessaging::{WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_NCDESTROY, WM_RBUTTONDOWN};
    // SAFETY: the system calls this for `window`, on the thread that owns it, with that window's own message.
    unsafe {
        match message {
            WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN if GetFocus() != window => {
                SetFocus(window);
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(window, Some(keyboard_on_press), id);
            }
            _ => {}
        }
        DefSubclassProc(window, message, wparam, lparam)
    }
}

/// Puts [`keyboard_on_press`] on the window the pages sit in; doing it again changes nothing.
#[allow(unsafe_code)]
fn watch_presses(window: isize) {
    // SAFETY: the handle is the live window that is drawing the panel, and this is its thread.
    unsafe { SetWindowSubclass(window as HWND, Some(keyboard_on_press), 0x5751, 0) };
}

/// Counts the browser process of `view` once it has exited. Returns the environment that reports it, which has to be
/// kept until then; `None` when the engine can't report it.
#[allow(unsafe_code)]
fn watch_exit(view: &WebView, exited: Arc<AtomicUsize>) -> Option<ICoreWebView2Environment5> {
    let environment: ICoreWebView2Environment5 = view.environment().cast().ok()?;
    let handler = BrowserProcessExitedEventHandler::create(Box::new(move |_, _| {
        exited.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: registers an event handler on the view's own environment, on the thread that made it.
    unsafe { environment.add_BrowserProcessExited(&handler, &mut token) }.ok()?;
    Some(environment)
}

/// Delivers what waits in this thread's message queue: the engine's events arrive through it.
#[allow(unsafe_code)]
fn pump() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage};
    // SAFETY: a zeroed MSG is a valid one to be written into, and each call gets that same local.
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// The embedded pages, one per provider, created when first shown.
#[derive(Default)]
pub struct Views {
    views: [Option<Page>; 3],
    /// The window the pages are children of.
    parent: isize,
    /// The interface language the pages were made with.
    arabic: bool,
}

fn slot(p: Provider) -> usize {
    Provider::ALL.iter().position(|x| *x == p).unwrap_or(0)
}

/// The browser switches. The library's own default also turns SmartScreen protection off; ours leaves it on. The
/// language is the interface's, so the browser's own words match the app's.
pub(crate) fn browser_args(arabic: bool) -> String {
    format!("--disable-features=msWebOOUI,msPdfOOUI --lang={}", if arabic { "ar" } else { "en-US" })
}

/// Reports a load that failed for want of a connection. Only the engine's success flag and error kind are read,
/// nothing of the page.
#[allow(unsafe_code)]
fn watch_load(view: &WebView, failed: Arc<AtomicBool>, wake: Wake) {
    let handler = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let mut ok = Default::default();
        let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
        // SAFETY: both are plain out-parameters of the event's own arguments, valid for this call.
        unsafe {
            args.IsSuccess(&mut ok)?;
            args.WebErrorStatus(&mut status)?;
        }
        // An answer from the site, even a refusal, is the site's to show; only no connection is ours.
        let unreachable = !ok.as_bool()
            && [
                COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE,
                COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
                COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED,
                COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET,
                COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
                COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
                COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
            ]
            .contains(&status);
        if unreachable {
            failed.store(true, Ordering::SeqCst);
            wake();
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: registers an event handler on the view's own engine object, on the thread that made it.
    let registered = unsafe { view.webview().add_NavigationCompleted(&handler, &mut token) };
    let _ = registered;
}

impl Views {
    /// Shows `provider`'s page in `rect` (physical pixels, parent client area) and hides the others. A page made in
    /// another window moves to this one; one that can't move (its window is gone) is made again.
    ///
    /// `join` makes a new page with the other language's switches. A browser already running on the same profile
    /// (another copy of the program in the other language) refuses any other, and the sign-in lives in that profile.
    pub fn show(&mut self, parent: &Parent, provider: Provider, rect: [i32; 4], arabic: bool, join: bool, wake: Wake) -> Result<(), String> {
        if self.arabic != arabic {
            self.drop_all();
            self.arabic = arabic;
        }
        if self.parent != parent.key() {
            for page in &mut self.views {
                if page.as_ref().is_some_and(|p| p.view.reparent(parent.key()).is_err()) {
                    *page = None;
                }
                if let Some(page) = page {
                    // Its place is in another window's measure now.
                    page.hide();
                }
            }
            self.parent = parent.key();
            watch_presses(self.parent);
        }
        let i = slot(provider);
        if self.views[i].is_none() {
            let mut context = Box::new(WebContext::new(profile_dir(provider)));
            let view = WebViewBuilder::new_with_web_context(&mut context)
                .with_url(provider.home_url())
                .with_bounds(bounds(rect))
                // The keyboard stays where the person had it until they click into the page.
                .with_focused(false)
                .with_visible(false)
                .with_additional_browser_args(browser_args(arabic != join))
                .build_as_child(parent)
                .map_err(|e| e.to_string())?;
            let failed = Arc::new(AtomicBool::new(false));
            watch_load(&view, failed.clone(), wake);
            let keyboard = Arc::new(AtomicBool::new(false));
            watch_focus(&view, keyboard.clone());
            self.views[i] = Some(Page { view, failed, keyboard, give_back: false, at: None, _context: context });
        }
        for (n, page) in self.views.iter_mut().enumerate() {
            if let Some(page) = page {
                if n == i && !page.failed.load(Ordering::SeqCst) {
                    page.show(rect);
                } else {
                    page.hide();
                }
            }
        }
        Ok(())
    }

    /// Whether `provider`'s site could not be reached.
    pub fn failed(&self, provider: Provider) -> bool {
        self.views[slot(provider)].as_ref().is_some_and(|p| p.failed.load(Ordering::SeqCst))
    }

    /// Gives the keyboard to `provider`'s page (the window's own call, nothing is run in the page), so the next
    /// Ctrl+V lands where the page last had the cursor, normally its message box.
    pub fn focus(&self, provider: Provider) {
        if let Some(page) = &self.views[slot(provider)] {
            let _ = page.view.focus();
        }
    }

    /// The person clicked in the app: the keyboard comes back from a page that has it. A click on the page itself
    /// never reaches the app, so any click the app sees is outside it.
    pub fn release_keyboard(&self) {
        for page in self.views.iter().flatten() {
            if page.keyboard.load(Ordering::SeqCst) {
                let _ = page.view.focus_parent();
            }
        }
    }

    /// Hides every page and keeps it, so its conversation is there when it is shown again.
    pub fn hide(&mut self) {
        for page in self.views.iter_mut().flatten() {
            page.hide();
        }
    }

    /// Lets every page go (its window closed). The sign-in stays in the profile folder.
    pub fn drop_all(&mut self) {
        self.views = Default::default();
    }

    /// Lets every page go and waits, up to `limit`, for each one's browser process to exit: by then what the page
    /// keeps (the sign-in) is on disk. For the end of the app, on the thread the pages were made on. `false` when the
    /// limit ran out, or a browser is shared with another copy of the program and so stays.
    pub fn close(&mut self, limit: Duration) -> bool {
        let exited = Arc::new(AtomicUsize::new(0));
        let waiting: Vec<_> = self.views.iter().flatten().filter_map(|page| watch_exit(&page.view, exited.clone())).collect();
        self.drop_all();
        let deadline = Instant::now() + limit;
        while exited.load(Ordering::SeqCst) < waiting.len() {
            if Instant::now() >= deadline {
                return false;
            }
            pump();
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    /// Opens the provider's page again from the start.
    pub fn reload(&self, provider: Provider) {
        if let Some(page) = &self.views[slot(provider)] {
            page.failed.store(false, Ordering::SeqCst);
            let _ = page.view.load_url(provider.home_url());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_selection_is_copied_and_nothing_is_added_to_it() {
        let c = Context { document: "كل المستند".into(), selection: "الجزء".into() };
        assert_eq!(outgoing(&c), ("الجزء".to_string(), 5));
        let c = Context { document: "Whole text".into(), selection: "  ".into() };
        assert_eq!(outgoing(&c), (String::new(), 0));
    }

    #[test]
    fn smartscreen_is_left_on_and_the_language_is_the_interfaces() {
        for arabic in [true, false] {
            assert!(!browser_args(arabic).contains("SmartScreen"));
        }
        assert!(browser_args(true).ends_with("--lang=ar") && browser_args(false).ends_with("--lang=en-US"));
    }

    /// The page is never read or scripted: no script call, no init script, no cookie access in this crate's source.
    #[test]
    fn the_pages_are_never_scripted_and_no_cookie_is_read() {
        let banned = [["evaluate", "_script"].concat(), ["with_initialization", "_script"].concat(), ["add_init", "ialization_script"].concat(), ["cook", "ies"].concat(), ["with_ipc", "_handler"].concat(), ["with_navigation", "_handler"].concat()];
        for (name, text) in [("web", include_str!("web.rs").split("#[cfg(test)]").next().unwrap_or("")), ("ui", include_str!("ui.rs")), ("provider", include_str!("provider.rs")), ("transport", include_str!("transport.rs")), ("chat", include_str!("chat.rs"))] {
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
