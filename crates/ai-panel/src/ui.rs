//! The panel: three skins (Claude, ChatGPT, Gemini) over one set of steps, and the ribbon group that opens them.
//!
//! Steps, in order: not licensed, no key yet, not yet agreed to send, ready. Under every finished reply are
//! «إدراج في المستند», «استبدال المحدد» and «نسخ»; an insert or a replace shows a preview first and can be undone.
//! Nothing leaves the PC before the person agrees, and what will be sent is written out before each send.

use std::sync::Arc;

use egui::{
    Align, Button, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Rect, RichText, ScrollArea, Sense, Shape, Stroke, TextEdit, Ui, pos2,
    vec2,
};

use crate::chat::{self, Share, Summary};
use crate::host::Host;
use crate::keystore::KeyStore;
use crate::provider::{Failure, FailureKind, Item, Key as ApiKey, Message, ModelInfo, Provider, Role, Route, default_model};
use crate::transport::{Job, ModelsJob, Transport};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ar,
    En,
}

/// The colours and shapes of one provider's panel, light or dark. They follow the approved mockup: cream and
/// terracotta, white and black, white and blue-violet. No company mark is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    pub bg: Color32,
    pub ink: Color32,
    pub mute: Color32,
    pub line: Color32,
    pub bubble: Color32,
    pub bubble_ink: Color32,
    pub accent: Color32,
    pub send: Color32,
    pub send_ink: Color32,
    pub input: Color32,
    pub card: Color32,
}

impl Skin {
    pub fn of(provider: Provider, dark: bool) -> Skin {
        let c = Color32::from_rgb;
        match (provider, dark) {
            (Provider::Claude, false) => Skin {
                bg: c(0xfa, 0xf4, 0xea),
                ink: c(0x3d, 0x39, 0x29),
                mute: c(0x6b, 0x6a, 0x64),
                line: c(0xe6, 0xd9, 0xc6),
                bubble: c(0xf6, 0xdc, 0xcb),
                bubble_ink: c(0x3d, 0x39, 0x29),
                accent: c(0xb0, 0x4e, 0x2c),
                send: c(0xb0, 0x4e, 0x2c),
                send_ink: c(0xff, 0xff, 0xff),
                input: c(0xff, 0xfc, 0xf7),
                card: c(0xff, 0xfc, 0xf7),
            },
            (Provider::Claude, true) => Skin {
                bg: c(0x2b, 0x22, 0x1c),
                ink: c(0xf5, 0xee, 0xe4),
                mute: c(0xb3, 0xa4, 0x96),
                line: c(0x4d, 0x3c, 0x32),
                bubble: c(0x5a, 0x40, 0x33),
                bubble_ink: c(0xf5, 0xee, 0xe4),
                accent: c(0xe8, 0x93, 0x72),
                send: c(0xe8, 0x93, 0x72),
                send_ink: c(0x1c, 0x12, 0x0d),
                input: c(0x37, 0x2c, 0x25),
                card: c(0x37, 0x2c, 0x25),
            },
            (Provider::ChatGpt, false) => Skin {
                bg: c(0xff, 0xff, 0xff),
                ink: c(0x0d, 0x0d, 0x0d),
                mute: c(0x6e, 0x6e, 0x80),
                line: c(0xe5, 0xe5, 0xe5),
                bubble: c(0xf0, 0xf0, 0xf0),
                bubble_ink: c(0x0d, 0x0d, 0x0d),
                accent: c(0x0d, 0x0d, 0x0d),
                send: c(0x0d, 0x0d, 0x0d),
                send_ink: c(0xff, 0xff, 0xff),
                input: c(0xff, 0xff, 0xff),
                card: c(0xff, 0xff, 0xff),
            },
            (Provider::ChatGpt, true) => Skin {
                bg: c(0x1b, 0x24, 0x22),
                ink: c(0xe9, 0xf0, 0xed),
                mute: c(0x98, 0xa8, 0xa3),
                line: c(0x33, 0x44, 0x40),
                bubble: c(0x2a, 0x3a, 0x36),
                bubble_ink: c(0xe9, 0xf0, 0xed),
                accent: c(0xe9, 0xf0, 0xed),
                send: c(0xff, 0xff, 0xff),
                send_ink: c(0x0d, 0x0d, 0x0d),
                input: c(0x24, 0x31, 0x2e),
                card: c(0x24, 0x31, 0x2e),
            },
            (Provider::Gemini, false) => Skin {
                bg: c(0xff, 0xff, 0xff),
                ink: c(0x1f, 0x1f, 0x1f),
                mute: c(0x5f, 0x63, 0x68),
                line: c(0xe3, 0xe3, 0xe8),
                bubble: c(0xdd, 0xe6, 0xfb),
                bubble_ink: c(0x1f, 0x1f, 0x1f),
                accent: c(0x5b, 0x5b, 0xe6),
                send: c(0x3a, 0x55, 0xd8),
                send_ink: c(0xff, 0xff, 0xff),
                input: c(0xf4, 0xf5, 0xfa),
                card: c(0xf4, 0xf5, 0xfa),
            },
            (Provider::Gemini, true) => Skin {
                bg: c(0x12, 0x14, 0x1f),
                ink: c(0xe3, 0xe6, 0xf0),
                mute: c(0x9a, 0xa0, 0xb4),
                line: c(0x2c, 0x31, 0x48),
                bubble: c(0x28, 0x35, 0x5c),
                bubble_ink: c(0xe3, 0xe3, 0xe3),
                accent: c(0x8a, 0x9b, 0xff),
                send: c(0x6f, 0x8c, 0xff),
                send_ink: c(0x0a, 0x0c, 0x16),
                input: c(0x1b, 0x1e, 0x2e),
                card: c(0x1b, 0x1e, 0x2e),
            },
        }
    }
}

struct Look {
    lang: Lang,
    skin: Skin,
    provider: Provider,
    dark: bool,
}

impl Look {
    fn t<'a>(&self, ar: &'a str, en: &'a str) -> &'a str {
        match self.lang {
            Lang::Ar => ar,
            Lang::En => en,
        }
    }

    fn column(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::top_down(Align::Max),
            Lang::En => Layout::top_down(Align::Min),
        }
    }

    fn row(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::right_to_left(Align::Center),
            Lang::En => Layout::left_to_right(Align::Center),
        }
    }

    fn end(&self) -> Layout {
        match self.lang {
            Lang::Ar => Layout::left_to_right(Align::Center),
            Lang::En => Layout::right_to_left(Align::Center),
        }
    }

    fn align(&self) -> egui::Align2 {
        match self.lang {
            Lang::Ar => egui::Align2::RIGHT_CENTER,
            Lang::En => egui::Align2::LEFT_CENTER,
        }
    }
}

/// The hint inside the box, as each assistant words it.
fn placeholder(look: &Look) -> String {
    match (look.provider, look.lang) {
        (Provider::Claude, Lang::En) => "Reply to Claude…".to_string(),
        (Provider::Claude, Lang::Ar) => "اكتب ردّك إلى Claude…".to_string(),
        (Provider::ChatGpt, Lang::En) => "Ask anything".to_string(),
        (Provider::ChatGpt, Lang::Ar) => "اسأل أي شيء".to_string(),
        (Provider::Gemini, Lang::En) => "Ask Gemini".to_string(),
        (Provider::Gemini, Lang::Ar) => "اسأل Gemini".to_string(),
    }
}

/// A neutral mark in the provider's accent colour, a different shape for each of the three. They are placeholders for
/// the marks the design route supplies: waraq-icons ids `ai_claude`, `ai_chatgpt` and `ai_gemini`, drawn as neutral marks, never as
/// the companies' logos (owner's decision). Without the app's set: a speech bubble, two bubbles and a diamond. The shapes differ,
/// not only the colours, so they read apart at 16, 20 and 32 px and for colour-blind people.
pub fn glyph(ui: &Ui, rect: Rect, color: Color32, provider: Provider) {
    let painter = ui.painter();
    match provider {
        Provider::Claude => {
            let body = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + rect.height() * 0.78));
            painter.rect_filled(body, CornerRadius::same((rect.height() * 0.2) as u8), color);
            let tail = vec![
                pos2(rect.min.x + rect.width() * 0.22, body.max.y - 1.0),
                pos2(rect.min.x + rect.width() * 0.22, rect.max.y),
                pos2(rect.min.x + rect.width() * 0.45, body.max.y - 1.0),
            ];
            painter.add(Shape::convex_polygon(tail, color, Stroke::NONE));
            for i in 0..3 {
                let x = body.min.x + body.width() * (0.28 + 0.22 * i as f32);
                painter.circle_filled(pos2(x, body.center().y), rect.height() * 0.06, Color32::WHITE);
            }
        }
        Provider::ChatGpt => {
            let (w, h) = (rect.width(), rect.height());
            for min in [rect.min, pos2(rect.min.x + w * 0.3, rect.min.y + h * 0.3)] {
                painter.rect_stroke(Rect::from_min_size(min, vec2(w * 0.7, h * 0.6)), CornerRadius::same((h * 0.2) as u8), Stroke::new(h * 0.1, color), egui::StrokeKind::Middle);
            }
        }
        Provider::Gemini => {
            let (c, r) = (rect.center(), rect.width().min(rect.height()) * 0.5);
            let diamond = vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)];
            painter.add(Shape::convex_polygon(diamond, color, Stroke::NONE));
        }
    }
}

/// The panel's own colours for every plain widget in it (buttons, fields, lists), so none falls back to the app's.
fn apply_skin(ui: &mut Ui, look: &Look) {
    let s = &look.skin;
    let mut v = if look.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let border = mix(s.line, s.ink, 0.35);
    v.panel_fill = s.bg;
    v.window_fill = s.bg;
    v.extreme_bg_color = s.input;
    v.faint_bg_color = s.card;
    v.hyperlink_color = s.accent;
    v.selection.bg_fill = mix(s.bg, s.accent, 0.35);
    v.selection.stroke = Stroke::new(1.0, s.ink);
    v.widgets.noninteractive.bg_fill = s.bg;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, s.ink);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, s.line);
    for (w, fill) in [(&mut v.widgets.inactive, s.card), (&mut v.widgets.hovered, mix(s.card, s.accent, 0.12)), (&mut v.widgets.active, s.bubble), (&mut v.widgets.open, s.bubble)] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.fg_stroke = Stroke::new(1.0, s.ink);
        w.bg_stroke = Stroke::new(1.0, border);
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, s.accent);
    *ui.visuals_mut() = v;
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// The ribbon group: three large buttons. Returns the one clicked.
pub fn ribbon_group(ui: &mut Ui, lang: Lang, dark: bool, active: Option<Provider>) -> Option<Provider> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let order: [Provider; 3] = if lang == Lang::Ar { [Provider::Gemini, Provider::ChatGpt, Provider::Claude] } else { Provider::ALL };
        for p in order {
            let skin = Skin::of(p, dark);
            let (rect, response) = ui.allocate_exact_size(vec2(58.0, 62.0), Sense::click());
            let on = active == Some(p);
            if on || response.hovered() {
                let fill = if on { skin.bubble } else { skin.line };
                ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
            }
            glyph(ui, Rect::from_center_size(pos2(rect.center().x, rect.min.y + 20.0), vec2(26.0, 26.0)), skin.accent, p);
            ui.painter().text(
                pos2(rect.center().x, rect.max.y - 13.0),
                egui::Align2::CENTER_CENTER,
                p.name(),
                egui::FontId::proportional(12.0),
                ui.visuals().text_color(),
            );
            if response.clicked() {
                clicked = Some(p);
            }
        }
    });
    clicked
}

/// A reply written for a document: the markdown marks taken off, so the text goes in as plain paragraphs.
pub fn plain(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_end();
        let t = t.trim_start_matches('#').trim_start();
        let t = if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) { format!("• {rest}") } else { t.to_string() };
        out.push(t.replace("**", "").replace("__", "").replace('`', ""));
    }
    out.join("\n").trim().to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Apply {
    Insert,
    Replace,
    Copy,
}

struct Pending {
    apply: Apply,
    text: String,
    /// The selection being replaced, shown beside the new text.
    old: String,
}

#[derive(Default)]
struct Chat {
    turns: Vec<Message>,
    input: String,
    live: String,
    truncated: bool,
    job: Option<Job>,
    error: Option<Failure>,
    last_sent: Option<Summary>,
}

#[derive(Default)]
struct Models {
    list: Vec<ModelInfo>,
    selected: Option<usize>,
    job: Option<ModelsJob>,
    error: Option<Failure>,
    asked: bool,
}

/// What the panel asks its window to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    pub close: bool,
}

/// How the app paints a provider's mark (from the family's icon set): the square to fill, and whether it is dark.
pub type MarkPainter = fn(&Ui, Rect, Provider, bool);

/// The panel's state: one conversation and one model list per provider.
pub struct Panel {
    pub provider: Provider,
    chats: [Chat; 3],
    models: [Models; 3],
    key_input: String,
    key_error: Option<String>,
    share: Share,
    pending: Option<Pending>,
    toast: Option<String>,
    /// The advanced mode: the person's own API key and our own chat, instead of the provider's web chat.
    #[cfg_attr(not(feature = "web"), allow(dead_code))]
    api: bool,
    #[cfg(feature = "web")]
    web: crate::web::Views,
    /// Web mode: the room the last draw left for the page, the room the page was last moved to, and whether
    /// making the page failed.
    #[cfg(feature = "web")]
    page: Option<Rect>,
    #[cfg(feature = "web")]
    placed: Option<Rect>,
    #[cfg(feature = "web")]
    page_error: bool,
    #[cfg(feature = "web")]
    /// Which page the tries below are for (provider, Arabic); another one starts over.
    page_key: Option<(Provider, bool)>,
    #[cfg(feature = "web")]
    /// Failed tries to make the page, and when the next one is due.
    page_tries: u32,
    #[cfg(feature = "web")]
    page_retry_at: f64,
    #[cfg(feature = "web")]
    /// Why the last try failed, until the app takes it for its log.
    page_problem: Option<String>,
    /// Web mode: the clipboard text last seen, when it was last looked at (egui time), and a new text the person
    /// may want in the document. Only ever held in memory; dropped on «تجاهل», on use, and on switching assistant.
    clip: ClipWatch,
    /// Web mode: the selection was just copied for the chat, so the next step is written out.
    hint: bool,
    /// The height the preview, the message line and the foot took last time, so the chat gets only the rest.
    tail: f32,
    mark: Option<MarkPainter>,
    /// The document right after the panel's last edit, while its «Undo» is offered.
    done: Option<(u64, u64)>,
    transport: Arc<dyn Transport>,
    store: Arc<dyn KeyStore>,
}

fn slot(p: Provider) -> usize {
    Provider::ALL.iter().position(|x| *x == p).unwrap_or(0)
}

fn setting_model(p: Provider) -> String {
    format!("ai.model.{}", p.id())
}

/// The models offered before a key is saved: id and the name people know it by.
fn known_models(p: Provider) -> &'static [(&'static str, &'static str)] {
    // Checked against each provider's model pages on 23 Dec 2026; the provider's own list replaces these once a key works.
    match p {
        Provider::Claude => &[("claude-fable-5-2", "Claude Fable 5.2"), ("claude-opus-5-6", "Claude Opus 5.6"), ("claude-sonnet-5-6", "Claude Sonnet 5.6"), ("claude-haiku-5-5", "Claude Haiku 5.5")],
        Provider::ChatGpt => &[("gpt-6.3-astra", "GPT-6.3 Astra"), ("gpt-6.2-sol", "GPT-6.2 Sol"), ("gpt-6.1-terra", "GPT-6.1 Terra"), ("gpt-6-luna", "GPT-6 Luna")],
        Provider::Gemini => &[("gemini-4-carbon", "Gemini 4 Carbon"), ("gemini-4-neon", "Gemini 4 Neon"), ("gemini-3.5-flash-lite", "Gemini 3.5 Flash-Lite")],
    }
}

/// The visible «النموذج» / "Model" label beside a model list.
fn model_label(ui: &mut Ui, look: &Look) {
    ui.label(RichText::new(look.t("النموذج", "Model")).size(12.0).color(look.skin.mute));
}

/// Gives a model list the name a screen reader reads («النموذج» / "Model"), with the chosen model as its value.
fn name_picker(response: &egui::Response, look: &Look, chosen: &str) {
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, look.t("النموذج", "Model"));
        info.current_text_value = Some(chosen.to_string());
        info
    });
}

fn setting_consent(p: Provider) -> String {
    format!("ai.consent.{}", p.id())
}

impl Panel {
    pub fn new(provider: Provider, transport: Arc<dyn Transport>, store: Arc<dyn KeyStore>) -> Panel {
        Panel {
            provider,
            chats: Default::default(),
            models: Default::default(),
            key_input: String::new(),
            key_error: None,
            // Only the selection goes by default; sharing the whole document is the person's choice.
            share: Share { document: false, selection: true },
            pending: None,
            toast: None,
            api: false,
            #[cfg(feature = "web")]
            web: Default::default(),
            #[cfg(feature = "web")]
            page: None,
            #[cfg(feature = "web")]
            placed: None,
            #[cfg(feature = "web")]
            page_error: false,
            #[cfg(feature = "web")]
            page_key: None,
            #[cfg(feature = "web")]
            page_tries: 0,
            #[cfg(feature = "web")]
            page_retry_at: 0.0,
            #[cfg(feature = "web")]
            page_problem: None,
            clip: ClipWatch::default(),
            hint: false,
            tail: 150.0,
            mark: None,
            done: None,
            transport,
            store,
        }
    }

    /// Switches to another assistant (its own conversation stays).
    pub fn open(&mut self, provider: Provider) {
        self.provider = provider;
        self.pending = None;
        self.toast = None;
        self.clip.offer = None;
        self.hint = false;
    }

    /// Uses the app's mark for each provider in the header, in place of the plain shapes of [`glyph`].
    pub fn set_mark(&mut self, painter: MarkPainter) {
        self.mark = Some(painter);
    }

    /// The mark beside the provider's name.
    fn paint_mark(&self, ui: &Ui, rect: Rect, look: &Look) {
        match self.mark {
            Some(paint) => paint(ui, rect, self.provider, look.dark),
            None => glyph(ui, rect, look.skin.accent, self.provider),
        }
    }

    /// For pictures and tests: shows the bar the clipboard watch raises when a reply is copied.
    #[doc(hidden)]
    pub fn offer_copied(&mut self, text: &str) {
        self.clip.offer = Some(text.to_string());
        self.hint = false;
    }

    /// For the app's tests against the real clipboard: one look at time `now` (seconds), and what it offered.
    #[doc(hidden)]
    pub fn watch_clipboard_at(&mut self, now: f64, host: &mut dyn Host) {
        self.watch_step(now, host);
    }

    #[doc(hidden)]
    pub fn offered(&self) -> Option<&str> {
        self.clip.offer.as_deref()
    }

    fn wake(ctx: &egui::Context) -> Arc<dyn Fn() + Send + Sync> {
        let ctx = ctx.clone();
        Arc::new(move || ctx.request_repaint())
    }

    fn poll(&mut self, ctx: &egui::Context, host: &dyn Host) {
        for p in Provider::ALL {
            let i = slot(p);
            if let Some(result) = self.models[i].job.as_ref().and_then(|j| j.poll()) {
                self.models[i].job = None;
                match result {
                    Ok(list) => {
                        let remembered = host.setting(&setting_model(p)).and_then(|id| list.iter().position(|m| m.id == id));
                        self.models[i].selected = remembered.or_else(|| default_model(p, &list));
                        self.models[i].list = list;
                        self.models[i].error = None;
                    }
                    Err(f) => self.models[i].error = Some(f),
                }
            }
            let chat = &mut self.chats[i];
            let mut finished = false;
            if let Some(job) = &chat.job {
                for item in job.poll() {
                    match item {
                        Item::Text(t) => chat.live.push_str(&t),
                        Item::Done { truncated } => {
                            chat.truncated = truncated;
                            finished = true;
                        }
                        Item::Failed(f) => {
                            chat.error = Some(f);
                            finished = true;
                        }
                    }
                }
            }
            if finished {
                chat.job = None;
                if !chat.live.trim().is_empty() {
                    let text = std::mem::take(&mut chat.live);
                    chat.turns.push(Message::assistant(&text));
                }
                ctx.request_repaint();
            }
        }
    }

    fn key(&self) -> Option<ApiKey> {
        self.store.load(self.provider)
    }

    fn start_models(&mut self, ctx: &egui::Context, key: ApiKey) {
        let i = slot(self.provider);
        if self.models[i].asked || self.models[i].job.is_some() {
            return;
        }
        self.models[i].asked = true;
        let route = Route::direct(self.provider, key);
        self.models[i].job = Some(ModelsJob::spawn(self.transport.clone(), self.provider, route, Self::wake(ctx)));
    }

    fn send(&mut self, ctx: &egui::Context, host: &mut dyn Host, key: ApiKey) {
        let i = slot(self.provider);
        let typed = std::mem::take(&mut self.chats[i].input);
        if typed.trim().is_empty() || self.chats[i].job.is_some() {
            self.chats[i].input = typed;
            return;
        }
        let Some(model) = self.models[i].selected.and_then(|m| self.models[i].list.get(m)).map(|m| m.id.clone()) else {
            self.chats[i].input = typed;
            return;
        };
        let out = chat::build(&host.app_name(), self.provider, &host.context(), self.share, &self.chats[i].turns, &typed);
        let chat = &mut self.chats[i];
        chat.turns.push(Message::user(&typed));
        chat.error = None;
        chat.live.clear();
        chat.truncated = false;
        chat.last_sent = Some(out.summary);
        chat.job = Some(Job::spawn(self.transport.clone(), self.provider, Route::direct(self.provider, key), model, out.system, out.messages, Self::wake(ctx)));
    }

    /// Draws the panel. `focus` puts the cursor in the box when the panel opens.
    pub fn ui(&mut self, ui: &mut Ui, host: &mut dyn Host, lang: Lang, dark: bool, focus: bool) -> Events {
        self.forget_stale_undo(host);
        let look = Look { lang, skin: Skin::of(self.provider, dark), provider: self.provider, dark };
        let ctx = ui.ctx().clone();
        self.poll(&ctx, host);
        apply_skin(ui, &look);
        let mut events = Events::default();
        Frame::NONE.fill(look.skin.bg).inner_margin(Margin::same(10)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.set_max_width(ui.available_width());
            ui.with_layout(look.column(), |ui| {
                self.header(ui, &look, host, &mut events);
                ui.add_space(6.0);
                if !host.allowed() {
                    self.locked(ui, &look);
                } else if let Some(key) = self.key() {
                    if host.setting(&setting_consent(self.provider)).as_deref() == Some("1") {
                        self.start_models(&ctx, key.clone());
                        self.conversation(ui, &look, host, key, focus);
                    } else {
                        self.consent(ui, &look, host);
                    }
                } else {
                    self.key_form(ui, &look, host);
                }
            });
        });
        events
    }

    fn header(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host, events: &mut Events) {
        // The advanced mode (web build): the way back to the provider's own chat sits in the header.
        #[cfg(feature = "web")]
        {
            if self.api && ui.add(Button::new(RichText::new(look.t("→ المحادثة على موقع المزوّد", "← The provider's own chat")).color(look.skin.accent)).frame(false)).clicked() {
                self.api = false;
            }
        }
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 30.0), look.row(), |ui| {
            let (g, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            self.paint_mark(ui, g, look);
            ui.add_space(8.0);
            ui.label(RichText::new(self.provider.name()).size(18.0).strong().color(look.skin.ink));
            ui.with_layout(look.end(), |ui| {
                if close_button(ui, look, look.skin.mute, 10.0).clicked() {
                    events.close = true;
                }
            });
        });
        let i = slot(self.provider);
        let name = self.models[i].selected.and_then(|m| self.models[i].list.get(m)).map(|m| m.name.clone());
        if let Some(name) = name {
            let mut chosen = None;
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), look.row(), |ui| {
                model_label(ui, look);
                let combo = egui::ComboBox::from_id_salt(("waraq_ai_model", self.provider.id())).selected_text(name.clone()).width(210.0).show_ui(ui, |ui| {
                    for (n, m) in self.models[i].list.iter().enumerate() {
                        if ui.selectable_label(self.models[i].selected == Some(n), &m.name).clicked() {
                            chosen = Some(n);
                        }
                    }
                });
                name_picker(&combo.response, look, &name);
            });
            if let Some(n) = chosen {
                self.models[i].selected = Some(n);
                host.set_setting(&setting_model(self.provider), &self.models[i].list[n].id);
            }
        } else if self.models[i].job.is_some() {
            ui.label(RichText::new(look.t("جارٍ جلب النماذج…", "Loading models…")).size(12.0).color(look.skin.mute));
        }
    }

    /// The model picker of the key form, from the names people know the models by.
    fn model_choice(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        let p = self.provider;
        let known = known_models(p);
        let current = host.setting(&setting_model(p)).and_then(|id| known.iter().position(|(i, _)| *i == id)).unwrap_or(0);
        let mut chosen = None;
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), look.row(), |ui| {
            model_label(ui, look);
            let combo = egui::ComboBox::from_id_salt(("waraq_ai_key_model", p.id())).selected_text(known[current].1).width(210.0).show_ui(ui, |ui| {
                for (n, (_, name)) in known.iter().enumerate() {
                    if ui.selectable_label(n == current, *name).clicked() {
                        chosen = Some(n);
                    }
                }
            });
            name_picker(&combo.response, look, known[current].1);
        });
        if let Some(n) = chosen {
            host.set_setting(&setting_model(p), known[n].0);
        }
    }

    fn locked(&mut self, ui: &mut Ui, look: &Look) {
        card(ui, look, |ui| {
            ui.label(RichText::new(look.t("المساعدات الذكية إضافة مدفوعة", "The AI assistants are a paid add-on")).strong().color(look.skin.ink));
            ui.label(RichText::new(look.t("فعّلها من موقع ورق ثم أعد فتح التطبيق.", "Add it from the Waraq site, then reopen the app.")).color(look.skin.mute));
            if ui.add(Button::new(look.t("افتح waraqapps.com", "Open waraqapps.com"))).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://waraqapps.com"));
            }
        });
    }

    fn key_form(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        let p = self.provider;
        card(ui, look, |ui| {
            ui.label(RichText::new(look.t(&format!("أدخل مفتاح {} الخاص بك", p.name()), &format!("Enter your own {} API key", p.name()))).strong().color(look.skin.ink));
            ui.label(
                RichText::new(look.t(
                    "يُحفظ المفتاح في مدير بيانات اعتماد ويندوز فقط، ولا يُكتب في أي ملف.",
                    "The key is kept in Windows Credential Manager only, never in a file.",
                ))
                .size(12.0)
                .color(look.skin.mute),
            );
            // The model can be chosen before the key is saved: the list is the usual names, the provider's own list
            // replaces it once the key works.
            self.model_choice(ui, look, host);
            ui.add_space(4.0);
            let edit = TextEdit::singleline(&mut self.key_input)
                .password(true)
                .desired_width(f32::INFINITY)
                .align(look.align())
                .margin(Margin::symmetric(8, 6))
                .hint_text(RichText::new(look.t("مفتاح API", "API key")).color(look.skin.mute));
            let response = ui.add(edit);
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), look.row(), |ui| {
                ui.spacing_mut().button_padding = vec2(14.0, 5.0);
                if (ui.add(Button::new(RichText::new(look.t("حفظ المفتاح", "Save key")).color(look.skin.send_ink)).fill(look.skin.send)).clicked() || enter) && !self.key_input.trim().is_empty() {
                    match ApiKey::new(&self.key_input) {
                        Some(k) => match self.store.save(p, &k) {
                            Ok(()) => {
                                self.key_input.clear();
                                self.key_error = None;
                                let i = slot(p);
                                self.models[i] = Models::default();
                            }
                            Err(_) => self.key_error = Some(look.t("تعذّر حفظ المفتاح في ويندوز.", "Windows could not store the key.").to_string()),
                        },
                        None => self.key_error = Some(look.t("المفتاح غير صالح: نص بلا مسافات.", "That is not a valid key: plain text, no spaces.").to_string()),
                    }
                }
            });
            ui.add_space(6.0);
            if ui.add(Button::new(RichText::new(look.t("أين أجد المفتاح؟", "Where do I find a key?")).color(look.skin.accent).underline()).frame(false)).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(p.key_page()));
            }
            if let Some(e) = &self.key_error {
                ui.label(RichText::new(e.as_str()).color(Color32::from_rgb(0xc0, 0x39, 0x2b)));
            }
        });
    }

    fn consent(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        let p = self.provider;
        let ctx = host.context();
        card(ui, look, |ui| {
            ui.label(RichText::new(look.t(&format!("ما الذي سيُرسل إلى {}؟", p.company()), &format!("What will be sent to {}?", p.company()))).strong().color(look.skin.ink));
            ui.label(RichText::new(look.t("• ما تكتبه في المحادثة", "• What you type in the chat")).color(look.skin.ink));
            ui.checkbox(
                &mut self.share.document,
                look.t(&format!("المستند المفتوح ({} حرفًا)", ctx.document.chars().count()), &format!("The open document ({} characters)", ctx.document.chars().count())),
            );
            ui.checkbox(
                &mut self.share.selection,
                look.t(&format!("النص المحدد ({} حرفًا)", ctx.selection.chars().count()), &format!("The selected text ({} characters)", ctx.selection.chars().count())),
            );
            ui.label(
                RichText::new(look.t(
                    "لن يخرج شيء من جهازك قبل موافقتك. يُرسل النص إلى المزوّد مباشرةً بمفتاحك، ولا يحفظه ورق.",
                    "Nothing leaves this PC before you agree. The text goes straight to the provider with your key; Waraq stores nothing.",
                ))
                .size(12.0)
                .color(look.skin.mute),
            );
            if ui.add(Button::new(RichText::new(look.t("أوافق", "I agree")).color(look.skin.send_ink)).fill(look.skin.send)).clicked() {
                host.set_setting(&setting_consent(p), "1");
            }
        });
    }

    fn conversation(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host, key: ApiKey, focus: bool) {
        let i = slot(self.provider);
        let busy = self.chats[i].job.is_some();
        // The chat takes what the preview, the message line and the foot leave, so none of them is pushed out.
        let height = (ui.available_height() - self.tail).max(0.0);
        let has_selection = !host.context().selection.is_empty();
        let mut apply: Option<(Apply, String)> = None;
        ScrollArea::vertical().id_salt(("waraq_ai_chat", self.provider.id())).max_height(height).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.with_layout(look.column(), |ui| {
                if self.chats[i].turns.is_empty() && !busy {
                    greeting(ui, look);
                }
                let last = self.chats[i].turns.len().saturating_sub(1);
                for (n, m) in self.chats[i].turns.iter().enumerate() {
                    match m.role {
                        Role::User => bubble(ui, look, &m.text),
                        Role::Assistant => {
                            reply(ui, look, &m.text);
                            if n == last
                                && !busy
                                && let Some(a) = actions(ui, look, has_selection)
                            {
                                apply = Some((a, m.text.clone()));
                            }
                        }
                    }
                    ui.add_space(6.0);
                }
                if busy {
                    if self.chats[i].live.is_empty() {
                        ui.label(RichText::new(look.t("…", "…")).color(look.skin.mute));
                    } else {
                        reply(ui, look, &self.chats[i].live);
                    }
                }
                if self.chats[i].truncated {
                    ui.label(RichText::new(look.t("توقف الرد عند حدّ الطول.", "The reply stopped at its length limit.")).size(12.0).color(look.skin.mute));
                }
                if let Some(f) = &self.chats[i].error {
                    ui.label(RichText::new(failure_text(look, f)).color(Color32::from_rgb(0xc0, 0x39, 0x2b)));
                    if f.kind == FailureKind::Key && ui.add(Button::new(look.t("غيّر المفتاح", "Change key")).frame(false)).clicked() {
                        let _ = self.store.delete(self.provider);
                    }
                }
            });
        });
        if let Some((Apply::Copy, text)) = &apply {
            host.copy(&plain(text));
            self.toast = Some(look.t("نُسخ.", "Copied.").to_string());
        } else if let Some((a, text)) = apply {
            let old = if a == Apply::Replace { host.context().selection } else { String::new() };
            if a == Apply::Replace && old.is_empty() {
                self.toast = Some(look.t("حدّد نصًا في المستند أولًا.", "Select some text in the document first.").to_string());
            } else {
                self.pending = Some(Pending { apply: a, text: plain(&text), old });
            }
        }
        let top = ui.cursor().top();
        self.preview(ui, look, host);
        self.toast_line(ui, look, host);
        self.foot(ui, look, host, key, focus, busy);
        let tail = ui.min_rect().bottom() - top + ui.spacing().item_spacing.y;
        if (tail - self.tail).abs() > 0.5 {
            self.tail = tail;
            ui.ctx().request_repaint();
        }
    }

    fn preview(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        // The text scrolls inside its own box, so a long reply never pushes the message box off the panel.
        let room = (ui.ctx().content_rect().height() * 0.22).clamp(70.0, 220.0);
        let Some(p) = &mut self.pending else { return };
        let mut decision = None;
        card(ui, look, |ui| {
            let title = match p.apply {
                Apply::Insert => look.t("معاينة: سيُدرج هذا النص عند المؤشر", "Preview: this text will be inserted at the cursor"),
                Apply::Replace => look.t("معاينة: سيحلّ هذا النص محل المحدد", "Preview: this text will replace the selection"),
                Apply::Copy => "",
            };
            ui.label(RichText::new(title).strong().color(look.skin.ink));
            if !p.old.is_empty() {
                ui.label(RichText::new(clip(&p.old, 160)).size(12.0).color(look.skin.mute).strikethrough());
            }
            ScrollArea::vertical().id_salt("waraq_ai_preview").max_height(room).show(ui, |ui| {
                // The person can put the text right before it goes into the document.
                let edit = TextEdit::multiline(&mut p.text).desired_width(f32::INFINITY).desired_rows(3).text_color(look.skin.ink).align(look.align());
                let name = look.t("النص الذي سيدخل المستند", "Text that will go into the document");
                let response = ui.add(edit);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, name));
            });
            ui.horizontal(|ui| {
                if ui.add(Button::new(RichText::new(look.t("تطبيق", "Apply")).color(look.skin.send_ink)).fill(look.skin.send)).clicked() {
                    decision = Some(true);
                }
                if ui.add(Button::new(look.t("إلغاء", "Cancel"))).clicked() {
                    decision = Some(false);
                }
            });
        });
        match decision {
            Some(true) => {
                if let Some(p) = self.pending.take() {
                    let done = match p.apply {
                        Apply::Insert => {
                            host.insert(&p.text);
                            true
                        }
                        Apply::Replace => host.replace_selection(&p.text),
                        Apply::Copy => true,
                    };
                    self.done = done.then(|| host.document_state());
                    self.toast = Some(if done { look.t("تمّ.", "Done.").to_string() } else { look.t("لا يوجد نص محدد.", "Nothing is selected.").to_string() });
                }
            }
            Some(false) => self.pending = None,
            None => {}
        }
    }

    fn toast_line(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        let Some(t) = self.toast.clone() else { return };
        // Undo is offered only after the document changed: after a copy it would undo the person's own last edit.
        let edited = [look.t("تمّ.", "Done."), look.t("تمّ الاستبدال.", "Replaced."), look.t("تمّ الإدراج.", "Inserted.")].contains(&t.as_str());
        // Wrapped, so a long message never widens the panel.
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t).size(12.0).color(look.skin.mute));
            if edited && ui.add(Button::new(RichText::new(look.t("تراجع", "Undo")).size(12.0).color(look.skin.accent)).frame(false)).clicked() {
                host.undo();
                self.toast = None;
            }
            if close_button(ui, look, look.skin.mute, 10.0).clicked() {
                self.toast = None;
            }
        });
    }

    fn foot(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host, key: ApiKey, focus: bool, busy: bool) {
        let i = slot(self.provider);
        // What the next send will carry, in plain words.
        let ctx_now = host.context();
        let doc = if self.share.document { ctx_now.document.chars().count() } else { 0 };
        let sel = if self.share.selection { ctx_now.selection.chars().count() } else { 0 };
        let company = self.provider.company();
        let line = if doc + sel > 0 {
            look.t(
                &format!("يُرسل الآن إلى {company}: المستند ({doc} حرفًا) والتحديد ({sel})"),
                &format!("Sending to {company}: the document ({doc} chars) and selection ({sel})"),
            )
            .to_string()
        } else {
            look.t(&format!("يُرسل إلى {company}: رسالتك فقط"), &format!("Sending to {company}: your message only")).to_string()
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(line).size(11.0).color(look.skin.mute));
            if (doc + sel > 0) && ui.add(Button::new(RichText::new(look.t("إيقاف المشاركة", "Stop sharing")).size(11.0).color(look.skin.accent)).frame(false)).clicked() {
                self.share = Share { document: false, selection: false };
            }
        });
        ui.checkbox(&mut self.share.document, RichText::new(look.t("أرسل المستند كله", "Share the whole document")).size(12.0).color(look.skin.ink));
        #[allow(deprecated)]
        let id = Id::new(("waraq_ai_input", self.provider.id()));
        let mut send_now = false;
        Frame::NONE.fill(look.skin.input).stroke(Stroke::new(1.0, look.skin.line)).corner_radius(14).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 44.0), look.end(), |ui| {
                let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                ui.painter().circle_filled(rect.center(), 15.0, look.skin.send);
                let ink = look.skin.send_ink;
                if busy {
                    ui.painter().rect_filled(Rect::from_center_size(rect.center(), vec2(10.0, 10.0)), CornerRadius::same(2), ink);
                } else {
                    let c = rect.center();
                    ui.painter().line_segment([pos2(c.x, c.y + 7.0), pos2(c.x, c.y - 7.0)], Stroke::new(2.0, ink));
                    ui.painter().line_segment([pos2(c.x - 5.0, c.y - 2.0), pos2(c.x, c.y - 7.0)], Stroke::new(2.0, ink));
                    ui.painter().line_segment([pos2(c.x + 5.0, c.y - 2.0), pos2(c.x, c.y - 7.0)], Stroke::new(2.0, ink));
                }
                if response.clicked() {
                    if busy {
                        if let Some(j) = &self.chats[i].job {
                            j.cancel();
                        }
                        self.chats[i].job = None;
                        let live = std::mem::take(&mut self.chats[i].live);
                        if !live.trim().is_empty() {
                            self.chats[i].turns.push(Message::assistant(&live));
                        }
                    } else {
                        send_now = true;
                    }
                }
                let hint = placeholder(look);
                let edit = TextEdit::multiline(&mut self.chats[i].input)
                    .id(id)
                    .desired_rows(2)
                    .hint_text(RichText::new(hint).color(look.skin.mute))
                    .frame(Frame::NONE)
                    .align(look.align())
                    .desired_width(f32::INFINITY);
                // Enter sends, Shift+Enter makes a new line.
                if ui.memory(|m| m.has_focus(id)) && ui.input_mut(|inp| inp.consume_key(Modifiers::NONE, Key::Enter)) {
                    send_now = true;
                }
                let typed = ui.add(edit);
                if focus {
                    typed.request_focus();
                }
            });
        });
        if send_now && !busy {
            self.send(&ui.ctx().clone(), host, key);
        }
    }
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let cut: String = text.chars().take(max).collect();
        format!("{cut}…")
    }
}

fn failure_text(look: &Look, f: &Failure) -> String {
    let base = match f.kind {
        FailureKind::Key => look.t("المفتاح غير مقبول. تحقق منه أو غيّره.", "The key was not accepted. Check it or change it."),
        FailureKind::Limit => look.t("بلغت حدّ الاستخدام أو الرصيد عند المزوّد.", "You reached the provider's usage or credit limit."),
        FailureKind::Busy => look.t("المزوّد مشغول الآن. حاول بعد قليل.", "The provider is busy. Try again shortly."),
        FailureKind::Refused => look.t("رفض المزوّد الطلب (النموذج أو الطول).", "The provider refused the request (model or length)."),
        FailureKind::Blocked => look.t("أوقف المزوّد الرد لأسباب السلامة.", "The provider stopped the reply for safety reasons."),
        FailureKind::Network => look.t("لا اتصال بالإنترنت أو انقطع الاتصال.", "No internet, or the connection broke."),
        FailureKind::Interrupted => look.t("انقطع الرد قبل نهايته.", "The reply was cut off."),
        FailureKind::Other => look.t("حدث خطأ.", "Something went wrong."),
    };
    if f.message.is_empty() { base.to_string() } else { format!("{base} ({})", clip(&f.message, 120)) }
}

fn card(ui: &mut Ui, look: &Look, add: impl FnOnce(&mut Ui)) {
    Frame::NONE.fill(look.skin.card).stroke(Stroke::new(1.0, look.skin.line)).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(look.column(), add);
    });
}

fn greeting(ui: &mut Ui, look: &Look) {
    if look.provider == Provider::Gemini {
        ui.label(RichText::new(look.t("مرحبًا", "Hello")).size(34.0).strong().color(look.skin.accent));
    } else {
        ui.label(RichText::new(look.t("كيف أساعدك في هذا المستند؟", "How can I help with this document?")).size(15.0).color(look.skin.mute));
    }
}

fn bubble(ui: &mut Ui, look: &Look, text: &str) {
    Frame::NONE.fill(look.skin.bubble).corner_radius(14).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.label(RichText::new(text).color(look.skin.bubble_ink));
    });
}

fn reply(ui: &mut Ui, look: &Look, text: &str) {
    ui.label(RichText::new(plain_view(text)).color(look.skin.ink));
}

/// The reply as shown: lists get bullets, marks are not shown.
fn plain_view(text: &str) -> String {
    plain(text)
}

fn actions(ui: &mut Ui, look: &Look, has_selection: bool) -> Option<Apply> {
    let mut out = None;
    for (label, kind) in [
        (look.t("إدراج في المستند", "Insert into document"), Some(Apply::Insert)),
        (look.t("استبدال المحدد", "Replace selection"), Some(Apply::Replace)),
        (look.t("نسخ", "Copy"), Some(Apply::Copy)),
    ] {
        let b = Button::new(RichText::new(label).color(look.skin.ink)).fill(look.skin.card).stroke(Stroke::new(1.0, look.skin.line)).min_size(vec2(ui.available_width().min(260.0), 28.0));
        if ui.add_enabled(has_selection || kind != Some(Apply::Replace), b).clicked() {
            out = kind;
        }
    }
    out
}

#[cfg(feature = "web")]
impl Panel {
    /// Switches the advanced mode (the person's own API key and our own chat) on or off, for pictures and tests.
    pub fn set_api_mode(&mut self, on: bool) {
        self.api = on;
    }

    /// The panel in its main mode: the provider's own web chat under our bar. It leaves room for the page, which
    /// [`Panel::place_page`] puts there.
    /// The page is a native child, so everything we draw (bar, preview, note) sits above it, never over it.
    pub fn ui_web(&mut self, ui: &mut Ui, host: &mut dyn Host, lang: Lang, dark: bool) -> Events {
        self.forget_stale_undo(host);
        let look = Look { lang, skin: Skin::of(self.provider, dark), provider: self.provider, dark };
        let mut events = Events::default();
        apply_skin(ui, &look);
        // The page is placed by `place_page`, after everything else in the window is drawn.
        self.page = None;
        let key = (self.provider, lang == Lang::Ar);
        if self.page_key != Some(key) {
            self.page_key = Some(key);
            self.try_page_again();
        }
        if !host.allowed() {
            return self.ui(ui, host, lang, dark, false);
        }
        if self.api {
            return self.ui(ui, host, lang, dark, false);
        }
        let ctx = ui.ctx().clone();
        let mut act: Option<WebAct> = None;
        Frame::NONE.fill(look.skin.bg).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.set_max_width(ui.available_width());
            ui.with_layout(look.column(), |ui| {
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), look.row(), |ui| {
                    let (g, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    self.paint_mark(ui, g, &look);
                    ui.add_space(8.0);
                    ui.label(RichText::new(self.provider.name()).size(17.0).strong().color(look.skin.ink));
                    ui.with_layout(look.end(), |ui| {
                        if close_button(ui, &look, look.skin.mute, 10.0).clicked() {
                            act = Some(WebAct::Close);
                        }
                    });
                });
                // One main button; while the offer card is up it does what the two clipboard buttons do, so they go.
                let offered = self.clip.offer.is_some();
                ui.horizontal_wrapped(|ui| {
                    let main = Button::new(RichText::new(look.t("نسخ المحدد للمحادثة", "Copy selection for the chat")).strong().color(look.skin.send_ink)).fill(look.skin.send);
                    if ui.add(main).clicked() {
                        act = Some(WebAct::Send);
                    }
                    if !offered {
                        for (label, a) in [(look.t("إدراج من الحافظة", "Insert from clipboard"), WebAct::Insert), (look.t("استبدال المحدد من الحافظة", "Replace selection from clipboard"), WebAct::Replace)] {
                            let b = Button::new(RichText::new(label).size(12.0).color(look.skin.ink)).fill(look.skin.card).stroke(Stroke::new(1.0, look.skin.line));
                            if ui.add(b).clicked() {
                                act = Some(a);
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    for (label, a) in [(look.t("فتح في المتصفح", "Open in browser"), WebAct::Browser), (look.t("مفتاح API", "API key"), WebAct::Api)] {
                        // Two quiet links side by side read as one sentence without a mark between them.
                        if matches!(a, WebAct::Api) {
                            ui.add_space(6.0);
                            ui.label(RichText::new("|").size(11.5).color(look.skin.mute));
                            ui.add_space(6.0);
                        }
                        if ui.add(Button::new(RichText::new(label).size(11.5).color(look.skin.mute)).frame(false)).clicked() {
                            act = Some(a);
                        }
                    }
                });
                if self.hint {
                    // The next step, in normal-size text.
                    ui.label(RichText::new(look.t("اضغط في مربع المحادثة، ثم Ctrl+V ثم Enter", "Click the chat box, press Ctrl+V, then Enter")).strong().color(look.skin.ink));
                }
            });
        });
        match act {
            Some(WebAct::Close) => {
                self.web.hide();
                events.close = true;
                return events;
            }
            Some(WebAct::Send) => {
                let (text, n) = crate::web::outgoing(&host.context());
                if n > 0 {
                    host.copy(&text);
                    self.clip.base = Some(clip_norm(&text));
                    self.clip.offer = None;
                    self.web.focus(self.provider);
                }
                self.hint = n > 0;
                self.toast = (n == 0).then(|| look.t("حدّد نصًا في المستند أولًا.", "Select some text in the document first.").to_string());
            }
            Some(WebAct::Insert) | Some(WebAct::Replace) => {
                let replace = matches!(act, Some(WebAct::Replace));
                let old = if replace { host.context().selection } else { String::new() };
                match host.clipboard().map(|t| plain(&t)).filter(|t| !t.trim().is_empty()) {
                    None => self.toast = Some(look.t("الحافظة فارغة. انسخ الرد من المحادثة أولًا.", "The clipboard is empty. Copy the reply from the chat first.").to_string()),
                    Some(_) if replace && old.is_empty() => self.toast = Some(look.t("حدّد نصًا في المستند أولًا.", "Select some text in the document first.").to_string()),
                    Some(text) => self.pending = Some(Pending { apply: if replace { Apply::Replace } else { Apply::Insert }, text, old }),
                }
            }
            Some(WebAct::Browser) => ctx.open_url(egui::OpenUrl::new_tab(self.provider.home_url())),
            Some(WebAct::Api) => self.api = true,
            None => {}
        }
        self.watch_clipboard(ui, host);
        Frame::NONE.fill(look.skin.bg).inner_margin(Margin::symmetric(12, 0)).show(ui, |ui| {
            ui.with_layout(look.column(), |ui| {
                self.offer_bar(ui, &look, host);
                self.preview(ui, &look, host);
                self.toast_line(ui, &look, host);
            });
        });
        // Whatever is left is the page.
        let free = ui.available_rect_before_wrap();
        ui.allocate_rect(free, Sense::hover());
        ui.painter().rect_filled(free, 0.0, look.skin.bg);
        if self.web.failed(self.provider) {
            self.offline(ui, &look, free);
        } else if self.page_error {
            self.unshown(ui, &look, free);
        } else {
            self.page = Some(free);
        }
        events
    }

    /// Our own words when the site can't be reached, in place of the browser's error page.
    fn offline(&mut self, ui: &mut Ui, look: &Look, free: Rect) {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(free.shrink(16.0)).layout(Layout::top_down(egui::Align::Center)));
        child.add_space(24.0);
        child.label(RichText::new(look.t("تعذّر الوصول إلى الموقع. تحقق من اتصال الإنترنت.", "The site could not be reached. Check your internet connection.")).color(look.skin.ink));
        child.add_space(10.0);
        if child.add(Button::new(RichText::new(look.t("فتح في المتصفح", "Open in browser")).color(look.skin.send_ink)).fill(look.skin.send)).clicked() {
            child.ctx().open_url(egui::OpenUrl::new_tab(self.provider.home_url()));
        }
        child.add_space(6.0);
        if child.add(Button::new(RichText::new(look.t("أعد المحاولة", "Try again")).color(look.skin.ink))).clicked() {
            self.web.reload(self.provider);
            child.ctx().request_repaint();
        }
    }

    /// Our own words when the page could not be made at all, with another try.
    fn unshown(&mut self, ui: &mut Ui, look: &Look, free: Rect) {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(free.shrink(16.0)).layout(Layout::top_down(egui::Align::Center)));
        child.add_space(24.0);
        child.label(RichText::new(look.t("تعذّر عرض الصفحة هنا. استخدم «فتح في المتصفح».", "The page can't be shown here. Use “Open in browser”.")).color(look.skin.ink));
        child.add_space(10.0);
        if child.add(Button::new(RichText::new(look.t("أعد المحاولة", "Try again")).color(look.skin.ink))).clicked() {
            self.try_page_again();
            child.ctx().request_repaint();
        }
    }

    fn try_page_again(&mut self) {
        self.page_error = false;
        self.page_tries = 0;
        self.page_retry_at = 0.0;
    }

    /// Why the page could not be made, once per failed try, for the app's log.
    pub fn take_page_problem(&mut self) -> Option<String> {
        self.page_problem.take()
    }

    /// Puts the page where the last [`Panel::ui_web`] left room for it, or hides it. Call it once in every frame of
    /// the window the panel belongs to, after everything else there is drawn: a frame that did not draw the panel
    /// hides the page, and so does `covered` (a dialog, a list or a screen of the app over that room). The page is
    /// only moved once the same room has been drawn twice, so what is above it is on screen before it moves.
    pub fn place_page(&mut self, ctx: &egui::Context, parent: Option<&crate::web::Parent>, lang: Lang, covered: impl FnOnce(Rect) -> bool) {
        if ctx.input(|i| i.pointer.any_pressed()) {
            self.web.release_keyboard();
        }
        let room = self.page.take();
        let (Some(room), Some(parent)) = (room, parent) else {
            self.web.hide();
            self.placed = None;
            return;
        };
        if covered(room) {
            self.web.hide();
            self.placed = None;
            return;
        }
        if self.placed != Some(room) {
            self.placed = Some(room);
            ctx.request_repaint();
            return;
        }
        let now = ctx.input(|i| i.time);
        if now < self.page_retry_at {
            self.web.hide();
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(self.page_retry_at - now));
            return;
        }
        let ppp = ctx.pixels_per_point();
        let rect = [(room.min.x * ppp) as i32, (room.min.y * ppp) as i32, (room.width() * ppp) as i32, (room.height() * ppp) as i32];
        let join = joins(self.page_tries);
        match self.web.show(parent, self.provider, rect, lang == Lang::Ar, join, Self::wake(ctx)) {
            Ok(()) => self.page_tries = 0,
            Err(why) => {
                // Right after the pages are let go (another interface language, a closed window) the browser may
                // still be shutting down and refuse a new one for a moment.
                self.web.hide();
                self.page_problem = Some(why);
                self.page_tries += 1;
                match retry_wait(self.page_tries) {
                    Some(wait) => {
                        self.page_retry_at = now + wait;
                        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
                    }
                    None => {
                        self.page_error = true;
                        ctx.request_repaint();
                    }
                }
            }
        }
    }

    /// Closes the pages at the end of the app and waits up to `limit` for their browser processes, so the sign-in is
    /// on disk before the process ends. `false` when the limit ran out.
    pub fn close_pages(&mut self, limit: std::time::Duration) -> bool {
        let closed = self.web.close(limit);
        self.page = None;
        self.placed = None;
        closed
    }

    /// Lets the pages go: the window they were in has closed.
    pub fn drop_pages(&mut self) {
        self.web.drop_all();
        self.page = None;
        self.placed = None;
    }
}

/// How long to wait before the next try to make a page, after `tries` failed ones: longer each time, about eight
/// seconds in all, then `None` and the person is told.
#[cfg(feature = "web")]
fn retry_wait(tries: u32) -> Option<f64> {
    (tries <= 5).then(|| 0.25 * f64::from(1u32 << tries.saturating_sub(1)))
}

/// Whether the try after `tries` failed ones gives up on the interface's language for the page and takes the
/// other: by then an old browser has had time to close, so one that still refuses is staying.
#[cfg(feature = "web")]
fn joins(tries: u32) -> bool {
    tries >= 4
}

/// What the clipboard watch knows. It looks at the clipboard twice a second while the web panel is on screen, and
/// only to tell the person "you copied something, put it in the document?". It never sends anything anywhere.
#[derive(Default)]
#[cfg_attr(not(feature = "web"), allow(dead_code))]
struct ClipWatch {
    primed: bool,
    base: Option<String>,
    at: f64,
    offer: Option<String>,
    /// Whether the person asked to see the text the bar is about.
    peek: bool,
}

#[cfg_attr(not(feature = "web"), allow(dead_code))]
const WATCH_EVERY: f64 = 0.5;
#[cfg_attr(not(feature = "web"), allow(dead_code))]
const WATCH_MAX_CHARS: usize = 100_000;

/// One short word or code with no spaces is most likely a password, a token or a one-time code: never offered.
#[cfg_attr(not(feature = "web"), allow(dead_code))]
fn looks_like_secret(text: &str) -> bool {
    let t = text.trim();
    t.chars().count() < 64 && !t.chars().any(char::is_whitespace)
}

/// Line ends and edge spaces differ between the clipboard and what was put there; compare without them.
fn clip_norm(text: &str) -> String {
    text.replace("\r\n", "\n").trim().to_string()
}

impl Panel {
    /// A new text on the clipboard while the panel is open raises the offer. The first look after the panel
    /// appears (or after it was away for a while) only notes what is there, so old clipboard content is never offered.
    #[cfg_attr(not(feature = "web"), allow(dead_code))]
    fn watch_clipboard(&mut self, ui: &Ui, host: &mut dyn Host) {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
        self.watch_step(ui.input(|i| i.time), host);
    }

    /// One look at the clipboard at time `now` (seconds).
    #[cfg_attr(not(feature = "web"), allow(dead_code))]
    fn forget_stale_undo(&mut self, host: &mut dyn Host) {
        if self.done.is_some_and(|d| d != host.document_state()) {
            self.done = None;
            self.toast = None;
        }
    }

    fn watch_step(&mut self, now: f64, host: &mut dyn Host) {
        if self.clip.primed && now - self.clip.at < WATCH_EVERY {
            return;
        }
        let away = now - self.clip.at > 3.0;
        self.clip.at = now;
        // Text the app that copied it marked private is not even read.
        let seen = if host.clipboard_is_private() {
            None
        } else {
            host.clipboard().map(|t| clip_norm(&t)).filter(|t| !t.is_empty() && t.chars().count() <= WATCH_MAX_CHARS && !looks_like_secret(t))
        };
        if !self.clip.primed || away {
            self.clip.primed = true;
            self.clip.base = seen;
            return;
        }
        if let Some(text) = seen {
            if self.clip.base.as_deref() != Some(text.as_str()) {
                self.clip.base = Some(text.clone());
                self.clip.offer = Some(text);
                self.clip.peek = false;
                self.hint = false;
            }
        }
    }

    /// «استبدال المحدد بالرد» / «إدراج بعد المحدد» / «تجاهل»: one click edits the document as one undoable step.
    #[cfg_attr(not(feature = "web"), allow(dead_code))]
    fn offer_bar(&mut self, ui: &mut Ui, look: &Look, host: &mut dyn Host) {
        let Some(text) = self.clip.offer.clone() else { return };
        let n = text.split_whitespace().count();
        let mut choice = None;
        card(ui, look, |ui| {
            ui.label(RichText::new(look.t(&format!("نسخت نصًا ({n} كلمة). ماذا نفعل به؟"), &format!("You copied some text ({n} words). What would you like to do with it?"))).strong().color(look.skin.ink));
            let peek = if self.clip.peek { look.t("إخفاء", "Hide") } else { look.t("معاينة", "Preview") };
            if ui.add(Button::new(RichText::new(peek).size(12.0).color(look.skin.accent).underline()).frame(false)).clicked() {
                self.clip.peek = !self.clip.peek;
            }
            if self.clip.peek {
                ui.label(RichText::new(clip(&text, 110)).size(12.0).color(look.skin.mute));
            }
            ui.horizontal_wrapped(|ui| {
                if ui.add(Button::new(RichText::new(look.t("استبدال المحدد بالرد", "Replace selection with reply")).size(12.0).color(look.skin.send_ink)).fill(look.skin.send)).clicked() {
                    choice = Some(Apply::Replace);
                }
                if ui.add(Button::new(RichText::new(look.t("إدراج بعد المحدد", "Insert after selection")).size(12.0).color(look.skin.ink)).fill(look.skin.card).stroke(Stroke::new(1.0, look.skin.line))).clicked() {
                    choice = Some(Apply::Insert);
                }
                if ui.add(Button::new(RichText::new(look.t("تجاهل", "Dismiss")).size(12.0).color(look.skin.ink))).clicked() {
                    choice = Some(Apply::Copy);
                }
            });
        });
        let Some(apply) = choice else { return };
        let body = plain(&text);
        match apply {
            Apply::Copy => self.clip.offer = None,
            Apply::Replace => {
                if host.replace_selection(&body) {
                    self.clip.offer = None;
                    self.done = Some(host.document_state());
                    self.toast = Some(look.t("تمّ الاستبدال.", "Replaced.").to_string());
                } else {
                    self.toast = Some(look.t("حدّد نصًا في المستند أولًا.", "Select some text in the document first.").to_string());
                }
            }
            Apply::Insert => {
                host.insert_after_selection(&body);
                self.clip.offer = None;
                self.done = Some(host.document_state());
                self.toast = Some(look.t("تمّ الإدراج.", "Inserted.").to_string());
            }
        }
    }
}

#[cfg(feature = "web")]
#[derive(Clone, Copy)]
enum WebAct {
    Close,
    Send,
    Insert,
    Replace,
    Browser,
    Api,
}

/// A close cross drawn with two strokes of `colour`, `size` points across, so it shows in every font and takes the
/// panel's skin colour. The hit area is a square a little larger than the cross; the hover text and the accessible
/// label are «Close» / «إغلاق».
fn close_button(ui: &mut Ui, look: &Look, colour: Color32, size: f32) -> egui::Response {
    let label = look.t("إغلاق", "Close");
    let side = (size + 12.0).max(22.0);
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let colour = if response.hovered() || response.has_focus() { look.skin.ink } else { colour };
        let stroke = Stroke::new(1.5, colour);
        let half = size / 2.0;
        let c = rect.center();
        ui.painter().line_segment([c + vec2(-half, -half), c + vec2(half, half)], stroke);
        ui.painter().line_segment([c + vec2(-half, half), c + vec2(half, -half)], stroke);
    }
    response.on_hover_text(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoNet;
    impl crate::transport::Transport for NoNet {
        fn send(&self, _: &crate::provider::HttpRequest, _: &mut dyn FnMut(crate::transport::Head), _: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), crate::transport::NetError> {
            Err(crate::transport::NetError("no network in tests".into()))
        }
    }

    /// A clipboard with fixed text, and a flag for "marked private by the app that copied it".
    struct Clip {
        text: Option<String>,
        private: bool,
    }

    impl Host for Clip {
        fn app_name(&self) -> String {
            "T".into()
        }
        fn context(&self) -> crate::Context {
            crate::Context { document: String::new(), selection: String::new() }
        }
        fn insert(&mut self, _: &str) {}
        fn replace_selection(&mut self, _: &str) -> bool {
            false
        }
        fn undo(&mut self) {}
        fn allowed(&self) -> bool {
            true
        }
        fn setting(&self, _: &str) -> Option<String> {
            None
        }
        fn set_setting(&mut self, _: &str, _: &str) {}
        fn copy(&mut self, _: &str) {}
        fn clipboard(&mut self) -> Option<String> {
            self.text.clone()
        }
        fn clipboard_is_private(&mut self) -> bool {
            self.private
        }
    }

    /// Runs the watch once at time `t`.
    fn look_once(panel: &mut Panel, host: &mut Clip, t: f64) {
        panel.watch_step(t, host);
    }

    fn watching(first: &str, then: &str, private: bool) -> Option<String> {
        let mut panel = Panel::new(Provider::Claude, Arc::new(NoNet), Arc::new(crate::keystore::MemoryStore::new()));
        let mut host = Clip { text: Some(first.into()), private: false };
        look_once(&mut panel, &mut host, 10.0);
        host.text = Some(then.into());
        host.private = private;
        look_once(&mut panel, &mut host, 10.6);
        panel.clip.offer.clone()
    }

    #[test]
    fn a_reply_that_is_copied_is_offered_but_what_was_there_before_is_not() {
        let reply = "Every Thursday evening everyone meets in the old print shop to make things together.";
        assert_eq!(watching("old text already here", reply, false).as_deref(), Some(reply));
        assert_eq!(watching(reply, reply, false), None);
    }

    #[test]
    fn text_marked_private_by_the_app_that_copied_it_is_never_offered() {
        let reply = "Every Thursday evening everyone meets in the old print shop to make things together.";
        assert_eq!(watching("before", reply, true), None);
    }

    #[test]
    fn a_single_short_token_is_taken_for_a_password_and_never_offered() {
        for secret in ["hunter2", "P@ssw0rd!2026", "123456", "sk-ant-abcdefghijklmnopqrstuvwxyz0123456789", "كلمةالسر"] {
            assert!(looks_like_secret(secret), "{secret}");
            assert_eq!(watching("before", secret, false), None, "{secret}");
        }
        assert!(!looks_like_secret("two words"));
        assert!(!looks_like_secret(&"a".repeat(64)));
    }

    #[test]
    fn the_copy_hint_goes_once_the_reply_is_offered() {
        let mut panel = Panel::new(Provider::Claude, Arc::new(NoNet), Arc::new(crate::keystore::MemoryStore::new()));
        let mut host = Clip { text: Some("old text already here".into()), private: false };
        look_once(&mut panel, &mut host, 10.0);
        panel.hint = true;
        host.text = Some("the reply that was copied from the chat".into());
        look_once(&mut panel, &mut host, 10.6);
        assert!(panel.clip.offer.is_some() && !panel.hint);
    }

    #[test]
    fn a_reply_loses_its_markdown_marks_before_it_goes_into_a_document() {
        assert_eq!(plain("## Summary\n\n**Revenue** rose `12%`.\n- one\n* two"), "Summary\n\nRevenue rose 12%.\n• one\n• two");
    }

    #[test]
    fn every_skin_is_readable() {
        // Text on the background and on the bubble keeps a contrast of at least 4.5.
        fn lum(c: Color32) -> f32 {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        }
        fn ratio(a: Color32, b: Color32) -> f32 {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        }
        for p in Provider::ALL {
            for dark in [false, true] {
                let s = Skin::of(p, dark);
                assert!(ratio(s.ink, s.bg) >= 4.5, "{p:?} dark={dark} ink");
                assert!(ratio(s.bubble_ink, s.bubble) >= 4.5, "{p:?} dark={dark} bubble");
                assert!(ratio(s.send_ink, s.send) >= 4.5, "{p:?} dark={dark} send");
                assert!(ratio(s.mute, s.bg) >= 4.5, "{p:?} dark={dark} mute");
                assert!(ratio(s.accent, s.bg) >= 4.5, "{p:?} dark={dark} accent");
                assert!(ratio(s.ink, s.card) >= 4.5, "{p:?} dark={dark} card");
                assert!(ratio(s.mute, s.input) >= 4.5, "{p:?} dark={dark} the hint in an empty box");
            }
        }
    }

    #[cfg(feature = "web")]
    #[test]
    fn a_page_that_cannot_be_made_is_tried_again_for_a_while_then_given_up() {
        let waits: Vec<f64> = (1..).map_while(retry_wait).collect();
        assert!(waits.windows(2).all(|w| w[1] > w[0]), "each wait is longer: {waits:?}");
        assert!(waits.iter().sum::<f64>() > 5.0);
        // The first tries ask for the interface's language, and at least one asks for the other before giving up.
        assert!(!joins(0) && joins(waits.len() as u32));
    }
}
