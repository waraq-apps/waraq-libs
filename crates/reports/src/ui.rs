//! The button, the panel and its three tabs.

use std::sync::{Arc, Mutex, PoisonError};

use egui::{
    Align, Align2, Area, Color32, ColorImage, Context, CornerRadius, Frame, Id, Layout, Margin, Order, Rect, Response, ScrollArea,
    Sense, Stroke, TextEdit, TextureHandle, Ui, Vec2,
};
use waraq_egui_kit::{
    Tokens,
    fonts::{Weight, rich},
    widgets,
};

use crate::{Config, Error, Kind, Lang, Mine, Release, Report, Status, already_sent, png_of};

/// The page that takes a message without an account.
const CONTACT: &str = "https://waraqapps.com/contact";
/// The site keeps this many characters.
const LONGEST: usize = 4000;
/// Frames waited for the panel to leave the window before the picture is taken, and for the picture.
const HIDE_FRAMES: u32 = 3;
const GIVE_UP: u32 = 240;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Send,
    Mine,
    Fixes,
}

/// The fixed words, for menus and tests.
pub struct Words {
    pub entry: &'static str,
    pub tabs: [&'static str; 3],
    pub kinds: [&'static str; 3],
    pub hint: &'static str,
    pub attach: &'static str,
    pub remove: &'static str,
    pub shows: &'static str,
    pub send: &'static str,
    pub sending: &'static str,
    pub close: &'static str,
    pub offline_copy: &'static str,
    pub loading: &'static str,
    pub none_mine: &'static str,
    pub none_fixes: &'static str,
    pub sign_in: &'static str,
    pub without_account: &'static str,
    pub too_many: &'static str,
    pub offline: &'static str,
    pub refused: &'static str,
    pub no_picture: &'static str,
    pub reply: &'static str,
}

pub fn words(lang: Lang) -> Words {
    let w = |en, ar| lang.pick(en, ar);
    Words {
        entry: w("Reports and fixes", "البلاغات والإصلاحات"),
        tabs: [w("Report a problem / suggest", "أبلغ عن مشكلة / اقترح"), w("My reports", "بلاغاتي"), w("What was fixed", "ما أُصلح")],
        kinds: [w("A problem", "مشكلة"), w("A suggestion", "اقتراح"), w("Something I liked", "أعجبني")],
        hint: w("What happened, or what would you like?", "ماذا حدث؟ أو ماذا تقترح؟"),
        attach: w("Attach a picture of the program", "أرفق صورة للبرنامج"),
        remove: w("Remove the picture", "احذف الصورة"),
        shows: w("The picture shows what is on screen, your document included.", "تُظهر الصورة ما على الشاشة، ومنه مستندك."),
        send: w("Send", "أرسل"),
        sending: w("Sending…", "جارٍ الإرسال…"),
        close: w("Close", "إغلاق"),
        offline_copy: w("Offline: this is the last saved copy.", "غير متصل: هذه آخر نسخة محفوظة."),
        loading: w("Loading…", "جارٍ التحميل…"),
        none_mine: w("No reports yet.", "لا توجد بلاغات بعد."),
        none_fixes: w("No releases yet.", "لا توجد إصدارات بعد."),
        sign_in: w("Sign in to your Waraq account to report from here and follow your reports.", "سجّل الدخول بحساب ورق لترسل البلاغ من هنا وتتابع بلاغاتك."),
        without_account: w("Send without an account on the site", "أرسل من الموقع بلا حساب"),
        too_many: w("Too many requests. Try again in an hour.", "طلبات كثيرة. حاول بعد ساعة."),
        offline: w("No connection to the site. Your text is kept; try again.", "تعذّر الاتصال بالموقع. نصك محفوظ، حاول مرة أخرى."),
        refused: w("The site did not take the request.", "لم يقبل الموقع الطلب."),
        no_picture: w("The picture could not be taken.", "تعذّر أخذ الصورة."),
        reply: w("Reply", "الرد"),
    }
}

/// A number or a version inside an Arabic line, kept in its own left-to-right order.
fn ltr(text: &str) -> String {
    format!("\u{2066}{text}\u{2069}")
}

fn sent_line(lang: Lang, id: u64) -> String {
    let number = ltr(&format!("#{id}"));
    match lang {
        Lang::Ar => format!("وصل بلاغك رقم {number}"),
        Lang::En => format!("Your report {number} has arrived"),
    }
}

fn status_line(lang: Lang, report: &Report) -> String {
    let ar = matches!(lang, Lang::Ar);
    let pick = |a: &str, e: &str| if ar { a.to_string() } else { e.to_string() };
    match report.status {
        Status::New => pick("جديد", "New"),
        Status::Planned => pick("مخطط", "Planned"),
        Status::Done if report.fixed_in.is_empty() => pick("تم", "Done"),
        Status::Done if ar => format!("تم في الإصدار {}", ltr(&report.fixed_in)),
        Status::Done => format!("Done in {}", report.fixed_in),
        Status::WontFix => pick("لن يُنفَّذ", "Won't do"),
    }
}

/// One list from the site.
#[derive(Clone, Debug)]
struct Load<T> {
    value: Option<T>,
    loading: bool,
    error: Option<Error>,
}

impl<T> Default for Load<T> {
    fn default() -> Self {
        Load { value: None, loading: false, error: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Sending {
    #[default]
    Idle,
    Busy,
    Sent(u64),
    Failed(Error),
}

#[derive(Debug, Default)]
struct Shared {
    sending: Sending,
    /// An earlier send lost its answer: ask the site before sending again.
    unsure: bool,
    mine: Load<Mine>,
    fixes: Load<Vec<Release>>,
    picture: Option<Arc<ColorImage>>,
}

struct Shot {
    png: Vec<u8>,
    texture: TextureHandle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Capture {
    No,
    /// The panel is off the screen for this many more frames.
    Hiding(u32),
    Waiting(u32),
    Failed,
}

/// The panel of one program window.
pub struct Reports {
    cfg: Config,
    ctx: Context,
    open: bool,
    tab: Tab,
    kind: Kind,
    text: String,
    shot: Option<Shot>,
    capture: Capture,
    asks_site: bool,
    shared: Arc<Mutex<Shared>>,
}

fn lock(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn background(name: &str, work: impl FnOnce() + Send + 'static) -> bool {
    std::thread::Builder::new().name(name.into()).spawn(work).is_ok()
}

impl Reports {
    pub fn new(cfg: Config, ctx: &Context) -> Self {
        Reports {
            cfg,
            ctx: ctx.clone(),
            open: false,
            tab: Tab::Send,
            kind: Kind::Bug,
            text: String::new(),
            shot: None,
            capture: Capture::No,
            asks_site: true,
            shared: Arc::default(),
        }
    }

    /// A panel that shows these lists and never asks the site (tests and pictures).
    pub fn with_lists(cfg: Config, ctx: &Context, mine: Mine, fixes: Vec<Release>, offline: bool) -> Self {
        let panel = Reports { asks_site: false, ..Reports::new(cfg, ctx) };
        {
            let mut shared = lock(&panel.shared);
            let error = offline.then_some(Error::Offline);
            shared.mine = Load { value: Some(mine), loading: false, error: error.clone() };
            shared.fixes = Load { value: Some(fixes), loading: false, error };
        }
        panel
    }

    /// Shows «وصل بلاغك رقم #id» (tests and pictures).
    pub fn show_sent(&mut self, id: u64) {
        lock(&self.shared).sending = Sending::Sent(id);
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    /// Opens the panel on `tab` and asks the site for both lists again.
    pub fn open_at(&mut self, tab: Tab) {
        self.open = true;
        self.tab = tab;
        self.refresh();
    }

    pub fn open(&mut self) {
        self.open_at(Tab::Send);
    }

    /// Closes the panel. A report already sent is cleared; one not sent yet stays typed.
    pub fn close(&mut self) {
        self.open = false;
        let mut shared = lock(&self.shared);
        if matches!(shared.sending, Sending::Sent(_)) {
            shared.sending = Sending::Idle;
            self.text.clear();
            self.shot = None;
        }
    }

    /// The always-visible button for the toolbar or the status bar. Draw it on every frame.
    pub fn button(&mut self, ui: &mut Ui, lang: Lang) -> Response {
        let t = Tokens::of(ui);
        let response = ui.add(
            egui::Button::new(rich(words(lang).entry, 12.0, Weight::SemiBold, t.color.blue))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, t.color.blue))
                .corner_radius(t.corner("r-sm")),
        );
        if response.clicked() {
            self.open();
        }
        response
    }

    /// The same entry for the Help menu.
    pub fn menu_item(&mut self, ui: &mut Ui, lang: Lang) -> Response {
        let response = ui.button(words(lang).entry);
        if response.clicked() {
            self.open();
            ui.close();
        }
        response
    }

    fn refresh(&self) {
        if !self.asks_site {
            return;
        }
        {
            let mut shared = lock(&self.shared);
            if !shared.mine.loading {
                shared.mine = Load { value: shared.mine.value.take(), loading: true, error: None };
                let (cfg, slot, ctx) = (self.cfg.clone(), self.shared.clone(), self.ctx.clone());
                let started = background("waraq-reports-mine", move || {
                    let answer = crate::mine(&cfg);
                    let kept = if answer.is_err() { crate::kept_mine(&cfg) } else { None };
                    let mut shared = lock(&slot);
                    shared.mine = match answer {
                        Ok(mine) => Load { value: Some(mine), loading: false, error: None },
                        // Signed out or refused: what was shown before is not theirs to see any more.
                        Err(e @ Error::SignIn) => Load { value: None, loading: false, error: Some(e) },
                        Err(e) => Load { value: kept, loading: false, error: Some(e) },
                    };
                    drop(shared);
                    ctx.request_repaint();
                });
                shared.mine.loading = started;
            }
        }
        let mut shared = lock(&self.shared);
        if shared.fixes.loading {
            return;
        }
        shared.fixes = Load { value: shared.fixes.value.take(), loading: true, error: None };
        let (cfg, slot, ctx) = (self.cfg.clone(), self.shared.clone(), self.ctx.clone());
        let started = background("waraq-reports-fixes", move || {
            let answer = crate::fixes(&cfg);
            let kept = if answer.is_err() { crate::kept_fixes(&cfg) } else { None };
            let mut shared = lock(&slot);
            shared.fixes = match answer {
                Ok(list) => Load { value: Some(list), loading: false, error: None },
                Err(e) => Load { value: kept, loading: false, error: Some(e) },
            };
            drop(shared);
            ctx.request_repaint();
        });
        shared.fixes.loading = started;
    }

    /// Sends the typed report once: while one is on its way, or after it arrived, nothing is sent.
    fn send(&mut self) {
        let text = self.text.trim().to_string();
        let unsure = {
            let mut shared = lock(&self.shared);
            if matches!(shared.sending, Sending::Busy | Sending::Sent(_)) || text.chars().count() < 3 || !self.asks_site {
                return;
            }
            shared.sending = Sending::Busy;
            shared.unsure
        };
        let shot = self.shot.as_ref().map(|shot| shot.png.clone());
        let (cfg, slot, ctx, kind) = (self.cfg.clone(), self.shared.clone(), self.ctx.clone(), self.kind);
        let started = background("waraq-reports-send", move || {
            let answer = deliver(&cfg, kind, &text, shot.as_deref(), unsure);
            let mut shared = lock(&slot);
            match answer {
                Ok(id) => {
                    shared.sending = Sending::Sent(id);
                    shared.unsure = false;
                }
                Err(e) => {
                    shared.unsure |= e == Error::Offline;
                    shared.sending = Sending::Failed(e);
                }
            }
            drop(shared);
            ctx.request_repaint();
        });
        if !started {
            lock(&self.shared).sending = Sending::Failed(Error::Offline);
        }
    }

    /// Takes the panel off the screen, asks for a picture of the window and puts the panel back.
    fn take_picture(&mut self, ctx: &Context) {
        match self.capture {
            Capture::No | Capture::Failed => {}
            Capture::Hiding(0) => {
                let (slot, again) = (self.shared.clone(), ctx.clone());
                lock(&slot).picture = None;
                ctx.request_screenshot(move |image| {
                    lock(&slot).picture = Some(image);
                    again.request_repaint();
                });
                self.capture = Capture::Waiting(GIVE_UP);
                ctx.request_repaint();
            }
            Capture::Hiding(left) => {
                self.capture = Capture::Hiding(left - 1);
                ctx.request_repaint();
            }
            Capture::Waiting(left) => {
                let image = lock(&self.shared).picture.take();
                match image {
                    Some(image) => {
                        self.attach(ctx, &image);
                    }
                    None if left == 0 => self.capture = Capture::Failed,
                    None => {
                        self.capture = Capture::Waiting(left - 1);
                        ctx.request_repaint();
                    }
                }
            }
        }
    }

    /// Attaches a picture of the window to the report.
    pub fn attach(&mut self, ctx: &Context, image: &ColorImage) {
        let [width, height] = image.size;
        let rgba: Vec<u8> = image.pixels.iter().flat_map(|pixel| pixel.to_array()).collect();
        self.shot = png_of(width, height, &rgba)
            .map(|png| Shot { png, texture: ctx.load_texture("waraq-reports-shot", image.clone(), egui::TextureOptions::LINEAR) });
        self.capture = if self.shot.is_some() { Capture::No } else { Capture::Failed };
    }

    /// Draws the panel over the window while it is open. Escape closes it.
    pub fn show(&mut self, ctx: &Context, lang: Lang) {
        if !self.open {
            return;
        }
        self.take_picture(ctx);
        if matches!(self.capture, Capture::Hiding(_) | Capture::Waiting(_)) {
            return;
        }
        let t = Tokens::get(ctx.global_style().visuals.dark_mode);
        let screen: Rect = ctx.content_rect();
        Area::new(Id::new("waraq-reports-scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, t.color.scrim);
            ui.allocate_rect(screen, Sense::click());
        });
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        Area::new(Id::new("waraq-reports")).order(Order::Tooltip).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            Frame::new()
                .fill(t.color.panel)
                .stroke(Stroke::new(1.0, t.color.line))
                .corner_radius(t.corner("r-lg"))
                .inner_margin(Margin::same(16))
                .shadow(ui.style().visuals.window_shadow)
                .show(ui, |ui| {
                    ui.set_width(f32::min(520.0, screen.width() - 64.0));
                    waraq_egui_kit::lang::root(ui, lang, |ui| close |= self.panel(ui, lang));
                });
        });
        if close {
            self.close();
        }
    }

    /// The panel's content; `true` to close it.
    fn panel(&mut self, ui: &mut Ui, lang: Lang) -> bool {
        let t = Tokens::of(ui);
        let w = words(lang);
        let mut close = false;
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(rich(w.entry, 16.0, Weight::SemiBold, t.color.ink));
        });
        row(ui, lang, |ui| {
            for (tab, name) in [Tab::Send, Tab::Mine, Tab::Fixes].into_iter().zip(w.tabs) {
                let ink = if self.tab == tab { t.color.blue } else { t.color.mute };
                if ui.selectable_label(self.tab == tab, rich(name, 13.0, Weight::SemiBold, ink)).clicked() {
                    self.tab = tab;
                }
            }
        });
        ui.separator();
        let height = (ui.ctx().content_rect().height() - 220.0).clamp(160.0, 420.0);
        ScrollArea::vertical().id_salt(("waraq-reports", self.tab as u8)).max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            match self.tab {
                Tab::Send => self.send_tab(ui, lang),
                Tab::Mine => self.mine_tab(ui, lang),
                Tab::Fixes => self.fixes_tab(ui, lang),
            }
        });
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            if widgets::quiet_button(ui, w.close).clicked() {
                close = true;
            }
        });
        close
    }

    fn send_tab(&mut self, ui: &mut Ui, lang: Lang) {
        let t = Tokens::of(ui);
        let w = words(lang);
        let sending = lock(&self.shared).sending.clone();
        if let Sending::Sent(id) = sending {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add_space(24.0);
                ui.label(rich(sent_line(lang, id), 16.0, Weight::SemiBold, t.color.ink));
                ui.add_space(24.0);
            });
            return;
        }
        if waraq_update_notice::auth_token(&self.cfg.data_dir).is_none() && self.asks_site {
            sign_in(ui, lang);
            return;
        }
        let busy = sending == Sending::Busy;
        ui.add_enabled_ui(!busy, |ui| {
            row(ui, lang, |ui| {
                for (kind, name) in Kind::ALL.into_iter().zip(w.kinds) {
                    ui.radio_value(&mut self.kind, kind, name);
                }
            });
            ui.add(TextEdit::multiline(&mut self.text).hint_text(w.hint).desired_rows(6).desired_width(f32::INFINITY).char_limit(LONGEST));
            row(ui, lang, |ui| match &self.shot {
                None => {
                    if widgets::quiet_button(ui, w.attach).clicked() {
                        self.capture = Capture::Hiding(HIDE_FRAMES);
                        ui.ctx().request_repaint();
                    }
                }
                Some(_) => {
                    if widgets::quiet_button(ui, w.remove).clicked() {
                        self.shot = None;
                    }
                }
            });
            if let Some(shot) = &self.shot {
                ui.add(egui::Image::new(&shot.texture).max_size(Vec2::new(240.0, 150.0)));
                ui.label(rich(w.shows, 12.0, Weight::Regular, t.color.mute));
            }
        });
        let problem = match &sending {
            Sending::Failed(e) => Some(message(lang, e)),
            _ if self.capture == Capture::Failed => Some(w.no_picture),
            _ => None,
        };
        if let Some(problem) = problem {
            ui.label(rich(problem, 13.0, Weight::Regular, t.color.blue));
        }
        let ready = !busy && self.text.trim().chars().count() >= 3;
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.add_enabled_ui(ready, |ui| {
                if widgets::primary_button(ui, if busy { w.sending } else { w.send }).clicked() {
                    self.send();
                }
            });
        });
    }

    fn mine_tab(&mut self, ui: &mut Ui, lang: Lang) {
        let w = words(lang);
        let load = lock(&self.shared).mine.clone();
        if load.error == Some(Error::SignIn) {
            sign_in(ui, lang);
            return;
        }
        let Some(mine) = &load.value else {
            waiting(ui, lang, load.loading, load.error.as_ref());
            return;
        };
        offline_note(ui, lang, load.error.as_ref());
        if mine.items.is_empty() {
            note(ui, w.none_mine);
        }
        for report in &mine.items {
            card(ui, |ui| {
                let t = Tokens::of(ui);
                row(ui, lang, |ui| {
                    chip(ui, &status_line(lang, report), report.status);
                    let kind = w.kinds[Kind::ALL.iter().position(|k| *k == report.kind).unwrap_or(1)];
                    let line = format!("{} · {kind} · {}", ltr(&format!("#{}", report.id)), ltr(&report.date));
                    ui.label(rich(line, 12.0, Weight::Regular, t.color.mute));
                });
                if !report.from.is_empty() {
                    ui.label(rich(&report.from, 12.0, Weight::SemiBold, t.color.mute));
                }
                ui.add(egui::Label::new(rich(&report.text, 13.0, Weight::Regular, t.color.ink)).wrap());
                if !report.reply.is_empty() {
                    let reply = format!("{}: {}", w.reply, report.reply);
                    ui.add(egui::Label::new(rich(reply, 13.0, Weight::SemiBold, t.color.blue)).wrap());
                }
            });
        }
    }

    fn fixes_tab(&mut self, ui: &mut Ui, lang: Lang) {
        let w = words(lang);
        let load = lock(&self.shared).fixes.clone();
        let Some(releases) = &load.value else {
            waiting(ui, lang, load.loading, load.error.as_ref());
            return;
        };
        offline_note(ui, lang, load.error.as_ref());
        if releases.is_empty() {
            note(ui, w.none_fixes);
        }
        for release in releases {
            card(ui, |ui| {
                let t = Tokens::of(ui);
                let word = lang.pick("Version", "الإصدار");
                let mut head = format!("{word} {}", ltr(&release.version));
                if !release.date.is_empty() {
                    head = format!("{head} · {}", ltr(&release.date));
                }
                ui.label(rich(head, 14.0, Weight::SemiBold, t.color.ink));
                if !release.notes.is_empty() {
                    ui.add(egui::Label::new(rich(&release.notes, 13.0, Weight::Regular, t.color.ink)).wrap());
                }
                if release.fixed > 0 {
                    let count = ltr(&release.fixed.to_string());
                    let line = match lang {
                        Lang::Ar => format!("بلاغات أُنجزت في هذا الإصدار: {count}"),
                        Lang::En => format!("Reports done in this version: {count}"),
                    };
                    ui.label(rich(line, 12.0, Weight::Regular, t.color.mute));
                }
                for (_, fix) in &release.fixes {
                    ui.add(egui::Label::new(rich(format!("• {fix}"), 13.0, Weight::Regular, t.color.ink)).wrap());
                }
            });
        }
    }
}

/// One send; after a lost answer the site is asked first, so a report arrives once.
fn deliver(cfg: &Config, kind: Kind, text: &str, shot: Option<&[u8]>, unsure: bool) -> Result<u64, Error> {
    if unsure && let Some(id) = already_sent(&crate::mine(cfg)?, kind, text, &cfg.current) {
        return Ok(id);
    }
    crate::send(cfg, kind, text, shot)
}

fn message(lang: Lang, error: &Error) -> &'static str {
    let w = words(lang);
    match error {
        Error::SignIn => w.sign_in,
        Error::TooMany => w.too_many,
        Error::Offline => w.offline,
        Error::Refused(_) => w.refused,
    }
}

/// One line in the reading direction, as tall as its content. (`with_layout` with a centred row takes all the
/// height there is.)
fn row(ui: &mut Ui, lang: Lang, add: impl FnOnce(&mut Ui)) {
    let size = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, lang.row_layout(Align::Center), add);
}

fn note(ui: &mut Ui, text: &str) {
    let t = Tokens::of(ui);
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.label(rich(text, 13.0, Weight::Regular, t.color.mute));
    });
}

fn sign_in(ui: &mut Ui, lang: Lang) {
    let t = Tokens::of(ui);
    let w = words(lang);
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.add(egui::Label::new(rich(w.sign_in, 13.0, Weight::Regular, t.color.ink)).wrap());
        ui.hyperlink_to(rich(w.without_account, 13.0, Weight::Regular, t.color.blue), CONTACT);
    });
}

fn waiting(ui: &mut Ui, lang: Lang, loading: bool, error: Option<&Error>) {
    let w = words(lang);
    match error {
        Some(error) if !loading => note(ui, message(lang, error)),
        _ => note(ui, w.loading),
    }
}

fn offline_note(ui: &mut Ui, lang: Lang, error: Option<&Error>) {
    if error.is_some() {
        note(ui, words(lang).offline_copy);
    }
}

fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let t = Tokens::of(ui);
    Frame::new().stroke(Stroke::new(1.0, t.color.line)).corner_radius(t.corner("r-sm")).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

fn chip(ui: &mut Ui, label: &str, status: Status) {
    let t = Tokens::of(ui);
    let (fill, ink) = match status {
        Status::New => (t.color.info_bg, t.color.ink),
        Status::Planned => (t.color.hover, t.color.blue),
        Status::Done => (t.color.blue, t.color.blue_ink),
        Status::WontFix => (t.color.hover, t.color.mute),
    };
    Frame::new().fill(fill).corner_radius(CornerRadius::same(9)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
        ui.label(rich(label, 12.0, Weight::SemiBold, ink));
    });
}
