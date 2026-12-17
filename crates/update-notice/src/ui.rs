//! The bar inside the program, in the Waraq look (waraq-egui-kit tokens and buttons, like the licence
//! banner of waraq-licence): never a native dialog, never in the way.
//!
//! ```ignore
//! // once, when the window is made:
//! let bar = UpdateBar::start(Config::new("write", env!("CARGO_PKG_VERSION")), &cc.egui_ctx);
//! // every frame, before the central panel:
//! bar.show(ui, if arabic { Lang::Ar } else { Lang::En });
//! ```

use std::sync::{Arc, Mutex};

use egui::{Align, Button, Color32, Frame, Margin, RichText, Stroke, Ui, Vec2};
pub use waraq_egui_kit::Lang;
use waraq_egui_kit::Tokens;

use crate::{Config, Notice};

/// What the person did this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarAction {
    None,
    /// «حدّث الآن» (no Hub): the download page (`<site>/hub`) was opened.
    UpdateNow,
    /// «أعد التشغيل الآن» (the Hub is installed). Nothing has happened yet: the PROGRAM now saves its open work,
    /// then calls [`crate::hand_to_hub`] and, when that returns `true`, closes its window. If the person cancels
    /// the save, the program does nothing and the bar stays.
    Restart,
    /// «لاحقاً»: hidden until a later version.
    Later,
    /// «حسناً» under a Help-check message («لديك أحدث نسخة» …): the message goes.
    Dismiss,
}

/// Where a Help ▸ Check for Updates through the Hub stands ([`UpdateBar::check_now`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckStatus {
    /// No message.
    Idle,
    /// «جارٍ البحث عن تحديث…»
    Checking,
    /// «لديك أحدث نسخة»
    UpToDate,
    /// «تعذّر البحث عن تحديث الآن»
    Failed,
    /// «حدّث مركز ورق ليبحث عن التحديثات» (a Hub older than 0.1.29)
    OldHub,
}

/// The words of a Help-check message, and its «حسناً» (none while it is searching).
pub fn status_words(lang: Lang, status: &CheckStatus) -> Option<(&'static str, Option<&'static str>)> {
    let ok = Some(lang.pick("OK", "حسناً"));
    match status {
        CheckStatus::Idle => None,
        CheckStatus::Checking => Some((lang.pick("Checking for an update…", "جارٍ البحث عن تحديث…"), None)),
        CheckStatus::UpToDate => Some((lang.pick("You have the latest version", "لديك أحدث نسخة"), ok)),
        CheckStatus::Failed => Some((lang.pick("Could not check for an update now", "تعذّر البحث عن تحديث الآن"), ok)),
        CheckStatus::OldHub => Some((lang.pick("Update Waraq Hub to check for updates", "حدّث مركز ورق ليبحث عن التحديثات"), ok)),
    }
}

/// The bar's words without the Hub: the message, «حدّث الآن», «لاحقاً».
pub fn text(lang: Lang, version: &str) -> (String, &'static str, &'static str) {
    words(lang, version, false)
}

/// The bar's words: with the Hub (`hub`), «التحديث جاهز — أعد تشغيل البرنامج لتثبيته» · «أعد التشغيل الآن»;
/// without it, «يتوفر إصدار جديد X» · «حدّث الآن». The third is «لاحقاً».
pub fn words(lang: Lang, version: &str, hub: bool) -> (String, &'static str, &'static str) {
    match (lang, hub) {
        (Lang::Ar, true) => ("التحديث جاهز — أعد تشغيل البرنامج لتثبيته".to_string(), "أعد التشغيل الآن", "لاحقاً"),
        (Lang::En, true) => ("The update is ready — restart the program to install it".to_string(), "Restart now", "Later"),
        (Lang::Ar, false) => (format!("يتوفر إصدار جديد {version}"), "حدّث الآن", "لاحقاً"),
        (Lang::En, false) => (format!("A new version {version} is available"), "Update now", "Later"),
    }
}

/// The update notice of one program window.
pub struct UpdateBar {
    cfg: Config,
    slot: Arc<Mutex<Option<Notice>>>,
    hidden: bool,
    hub: bool,
    open: fn(&Config),
    status: Arc<Mutex<CheckStatus>>,
}

/// With the Hub, how often the bar looks for a newly staged update while the program is open.
pub const HUB_STAGE_POLL: std::time::Duration = std::time::Duration::from_secs(5 * 60);

/// How long the check waits after the window's first frame before it asks the site.
pub const AFTER_FIRST_FRAME: std::time::Duration = std::time::Duration::from_millis(1500);

/// Waits (on the check's thread) until the window has drawn its first frame. `false` when it never does
/// within an hour (a program started without a window): then nothing is asked.
fn wait_for_first_frame(ctx: &egui::Context) -> bool {
    let step = std::time::Duration::from_millis(100);
    for _ in 0..36_000 {
        if ctx.cumulative_frame_nr_for(egui::ViewportId::ROOT) >= 1 {
            return true;
        }
        std::thread::sleep(step);
    }
    false
}

impl UpdateBar {
    /// Starts the check in the background (it never blocks the window) and returns the bar to draw.
    /// The check waits for the window's first frame, then [`AFTER_FIRST_FRAME`] more, so nothing on the
    /// network competes with the start of the program. The window repaints when the answer arrives.
    pub fn start(cfg: Config, ctx: &egui::Context) -> UpdateBar {
        let slot = Arc::new(Mutex::new(None));
        let (c, s, ctx) = (cfg.clone(), slot.clone(), ctx.clone());
        let _ = std::thread::Builder::new().name("waraq-update-notice".into()).spawn(move || {
            if !wait_for_first_frame(&ctx) {
                return;
            }
            std::thread::sleep(AFTER_FIRST_FRAME);
            loop {
                if let Some(n) = crate::check(&c) {
                    if let Ok(mut g) = s.lock() {
                        *g = Some(n);
                    }
                    ctx.request_repaint();
                    return;
                }
                // With the Hub nothing goes on the network: the bar waits for the Hub to stage the update while
                // the program is open, looking at Staged\<id>\stage.json every few minutes.
                if !c.hub_installed() {
                    return;
                }
                std::thread::sleep(HUB_STAGE_POLL);
            }
        });
        let hub = cfg.hub_installed();
        UpdateBar { cfg, slot, hidden: false, hub, open: crate::open_hub, status: Arc::new(Mutex::new(CheckStatus::Idle)) }
    }

    /// [`UpdateBar::start`] with [`Config::new`].
    pub fn for_program(product: &str, version: &str, ctx: &egui::Context) -> UpdateBar {
        UpdateBar::start(Config::new(product, version), ctx)
    }

    /// A bar that already knows the answer (pictures and tests); nothing is asked.
    pub fn with_notice(cfg: Config, notice: Option<Notice>) -> UpdateBar {
        let hub = cfg.hub_installed();
        UpdateBar { cfg, slot: Arc::new(Mutex::new(notice)), hidden: false, hub, open: crate::open_hub, status: Arc::new(Mutex::new(CheckStatus::Idle)) }
    }

    /// Sets whether the bar offers the Hub's restart (pictures and tests; [`UpdateBar::start`] looks for the Hub).
    #[must_use]
    pub fn with_hub(mut self, hub: bool) -> UpdateBar {
        self.hub = hub;
        self
    }

    /// True when the bar offers «أعد التشغيل الآن» (the Hub is installed).
    pub fn hub(&self) -> bool {
        self.hub
    }

    /// The bar's words now ([`words`]), for a program that draws it with its own widgets; the first button gives
    /// [`UpdateBar::primary_action`].
    pub fn words(&self, lang: Lang, n: &Notice) -> (String, &'static str, &'static str) {
        words(lang, &n.version, self.hub)
    }

    /// What the first button means: [`BarAction::Restart`] with the Hub, [`BarAction::UpdateNow`] without it.
    pub fn primary_action(&self) -> BarAction {
        if self.hub { BarAction::Restart } else { BarAction::UpdateNow }
    }

    /// Help ▸ Check for Updates. With the Hub: returns `true`, asks the Hub to check now (in the background, never
    /// blocking the window) and shows «جارٍ البحث عن تحديث…», then the «التحديث جاهز» bar or «لديك أحدث نسخة».
    /// Without the Hub: returns `false` and does nothing; the app runs its own check ([`crate::ask_now`]).
    pub fn check_now(&mut self, ctx: &egui::Context) -> bool {
        if !self.hub {
            return false;
        }
        if self.status() == CheckStatus::Checking {
            return true;
        }
        self.set_status(CheckStatus::Checking);
        self.hidden = false;
        let (c, slot, status, ctx) = (self.cfg.clone(), self.slot.clone(), self.status.clone(), ctx.clone());
        let _ = std::thread::Builder::new().name("waraq-update-hub-check".into()).spawn(move || {
            let found = crate::check_with_hub(&c, crate::HUB_CHECK_TIMEOUT);
            let next = match found {
                crate::HubCheck::Staged(version) => {
                    if let Ok(mut g) = slot.lock() {
                        *g = Some(Notice { version });
                    }
                    CheckStatus::Idle
                }
                crate::HubCheck::Current => CheckStatus::UpToDate,
                crate::HubCheck::OldHub => CheckStatus::OldHub,
                crate::HubCheck::Failed | crate::HubCheck::NoHub => CheckStatus::Failed,
            };
            if let Ok(mut g) = status.lock() {
                *g = next;
            }
            ctx.request_repaint();
        });
        true
    }

    /// Where a Help check stands.
    pub fn status(&self) -> CheckStatus {
        self.status.lock().map(|g| g.clone()).unwrap_or(CheckStatus::Idle)
    }

    /// Sets the Help-check message (pictures and tests).
    pub fn set_status(&mut self, s: CheckStatus) {
        if let Ok(mut g) = self.status.lock() {
            *g = s;
        }
    }

    /// Hides the bar for this run (after a restart was handed to the Hub, for instance).
    pub fn hide(&mut self) {
        self.hidden = true;
    }

    /// Replaces what «حدّث الآن» does (tests).
    #[must_use]
    pub fn with_opener(mut self, open: fn(&Config)) -> UpdateBar {
        self.open = open;
        self
    }

    /// The settings the bar checks with: the same ones serve [`crate::ask_now`] and [`crate::open_update`].
    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /// The newer version, while the bar is to be shown.
    pub fn notice(&self) -> Option<Notice> {
        if self.hidden {
            return None;
        }
        self.slot.lock().ok().and_then(|g| g.clone())
    }

    /// Draws the bar as a thin panel at the top of `ui`, when there is a newer version. Call it before the
    /// central panel.
    pub fn show(&mut self, ui: &mut Ui, lang: Lang) -> BarAction {
        if !self.visible() {
            return BarAction::None;
        }
        let fill = Tokens::of(ui).color.info_bg;
        let mut act = BarAction::None;
        egui::Panel::top("waraq-update-notice")
            .frame(Frame::new().fill(fill).inner_margin(Margin::symmetric(16, 8)))
            .show(ui, |ui| act = self.body(ui, lang));
        act
    }

    /// True when the bar has something to show (a newer version, or a Help-check message).
    pub fn visible(&self) -> bool {
        self.notice().is_some() || self.status() != CheckStatus::Idle
    }

    fn body(&mut self, ui: &mut Ui, lang: Lang) -> BarAction {
        if let Some(n) = self.notice() {
            return self.row(ui, lang, &n);
        }
        let status = self.status();
        let Some((label, ok)) = status_words(lang, &status) else { return BarAction::None };
        let t = Tokens::of(ui);
        let mut act = BarAction::None;
        let measuring = ui.is_sizing_pass();
        ui.push_id(("waraq-update-notice-status", measuring), |ui| {
            ui.with_layout(lang.row_layout(Align::Center), |ui| {
                bar_label(ui, &label, ok.as_slice());
                if let Some(ok) = ok {
                    ui.add_space(4.0);
                    if button(ui, ok, Color32::TRANSPARENT, t.color.ink).clicked() && !measuring {
                        act = BarAction::Dismiss;
                    }
                }
            });
        });
        self.act(act);
        act
    }

    /// Draws the bar in place, for a program that lays out its own top area.
    pub fn show_inline(&mut self, ui: &mut Ui, lang: Lang) -> BarAction {
        if !self.visible() {
            return BarAction::None;
        }
        let fill = Tokens::of(ui).color.info_bg;
        let mut act = BarAction::None;
        Frame::new().fill(fill).inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            act = self.body(ui, lang);
        });
        act
    }

    fn row(&mut self, ui: &mut Ui, lang: Lang, n: &Notice) -> BarAction {
        let t = Tokens::of(ui);
        let (label, update, later) = self.words(lang, n);
        let primary = self.primary_action();
        let mut act = BarAction::None;
        // A program may draw the bar twice in one frame: first to measure it (a sizing pass), then to show it. The
        // measuring run gets ids of its own and buttons that take no press, so egui sees no clash between the two.
        let measuring = ui.is_sizing_pass();
        ui.push_id(("waraq-update-notice-row", measuring), |ui| {
            ui.with_layout(lang.row_layout(Align::Center), |ui| {
                bar_label(ui, &label, &[update, later]);
                ui.add_space(4.0);
                if button(ui, update, t.color.blue, t.color.blue_ink).clicked() && !measuring {
                    act = primary;
                }
                if button(ui, later, Color32::TRANSPARENT, t.color.ink).clicked() && !measuring {
                    act = BarAction::Later;
                }
            });
        });
        self.act(act);
        act
    }

    /// Does what a press on the bar does, for a program that draws the bar with its own widgets (its words are
    /// [`UpdateBar::words`]): [`BarAction::UpdateNow`] opens the download page (or the Hub) and hides the bar,
    /// [`BarAction::Later`] remembers «لاحقاً» for this version and hides it. [`BarAction::Restart`] does nothing
    /// here: the program saves, calls [`crate::hand_to_hub`] and closes.
    pub fn act(&mut self, act: BarAction) {
        if act == BarAction::Dismiss {
            self.set_status(CheckStatus::Idle);
            return;
        }
        let Some(n) = self.notice() else { return };
        match act {
            BarAction::UpdateNow => {
                // With the Hub the person is never sent to the Hub or the site: the bar offers the restart instead.
                if !self.hub {
                    (self.open)(&self.cfg);
                    self.hidden = true;
                }
            }
            BarAction::Later => {
                crate::dismiss(&self.cfg, &n.version);
                self.hidden = true;
            }
            BarAction::Restart | BarAction::None | BarAction::Dismiss => {}
        }
    }
}

/// A Waraq button in the program's own text font. The kit's `widgets` buttons use the kit's named font
/// families, which a program that installs its own fonts (WriteWaraq) does not have; like the licence screens,
/// the bar takes the colours and sizes from the kit tokens and the font from the program.
fn button(ui: &mut Ui, s: &str, fill: Color32, ink: Color32) -> egui::Response {
    let t = Tokens::of(ui);
    let size = t.data.text_style.get("Button").map(|x| x.size).unwrap_or(14.0);
    let b = Button::new(RichText::new(s).size(size).color(ink))
        .fill(fill)
        .stroke(Stroke::new(1.0, fill))
        .corner_radius(t.corner("r-sm"))
        .min_size(Vec2::new(0.0, t.data.button.height));
    let b = if ui.is_sizing_pass() { b.sense(egui::Sense::hover()) } else { b };
    ui.add(b)
}

/// The bar's message, given only the room the buttons leave: a long message is cut with an ellipsis (the whole text
/// shows on hover) instead of pushing «لاحقاً» out of the window.
fn bar_label(ui: &mut Ui, text: &str, buttons: &[&str]) {
    let t = Tokens::of(ui);
    let size = t.data.text_style.get("Button").map_or(14.0, |x| x.size);
    let pad = ui.spacing().button_padding.x * 2.0 + ui.spacing().item_spacing.x;
    let reserve: f32 = buttons
        .iter()
        .map(|b| ui.painter().layout_no_wrap((*b).to_string(), egui::FontId::proportional(size), Color32::WHITE).size().x + pad)
        .sum();
    let room = (ui.available_width() - reserve - 8.0).max(40.0);
    ui.scope(|ui| {
        ui.set_max_width(room);
        ui.add(egui::Label::new(RichText::new(text).color(t.color.ink)).truncate()).on_hover_text(text);
    });
}
