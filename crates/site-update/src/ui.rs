//! The update bar and its one object, [`Updater`].
//!
//! ```ignore
//! // once, when the window is made:
//! let mut updates = Updater::start(Config::new("photo", env!("CARGO_PKG_VERSION")), &cc.egui_ctx);
//! // every frame, before the central panel:
//! if updates.show(ui, lang) == Action::Restart {
//!     // save the open work first; if the person cancels, do nothing
//!     if updates.restart() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
//! }
//! // Help ▸ Check for Updates:
//! updates.check_now();
//! // when the program is closing (eframe's on_exit):
//! updates.closing();
//! ```

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use egui::{Align, Button, Color32, Context, Frame, Margin, RichText, Stroke, Ui, Vec2};
pub use waraq_egui_kit::Lang;
use waraq_egui_kit::Tokens;

use crate::{Config, SiteUpdate, UPDATE_KEY};

/// What the bar asks of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// «أعد التشغيل الآن»: save the open work, then call [`Updater::restart`] and close when it returns `true`.
    Restart,
}

/// A downloaded file and the answer it was checked against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub path: PathBuf,
    pub update: SiteUpdate,
}

/// Where the update stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    /// Only after [`Updater::check_now`].
    UpToDate,
    /// The site has a newer version (no Hub).
    Available(SiteUpdate),
    Downloading { version: String, bytes: u64 },
    /// Staged by the Hub (`package` is `None`), or downloaded and verified: a restart installs it.
    Ready { version: String, package: Option<Package> },
    Failed(String),
}

/// The bar's words: message, first button (none while there is nothing to press), «لاحقاً» or «إغلاق».
pub fn words(lang: Lang, status: &Status) -> Option<(String, Option<&'static str>, &'static str)> {
    let ar = matches!(lang, Lang::Ar);
    let pick = |a: &'static str, e: &'static str| if ar { a } else { e };
    let later = pick("لاحقاً", "Later");
    let close = pick("إغلاق", "Close");
    Some(match status {
        Status::Idle => return None,
        Status::Checking => (pick("جارٍ البحث عن تحديث…", "Checking for updates…").to_string(), None, close),
        Status::UpToDate => (pick("لديك أحدث إصدار", "You have the latest version").to_string(), None, close),
        Status::Available(u) => (
            if ar { format!("يتوفر إصدار جديد {}", u.version) } else { format!("A new version {} is available", u.version) },
            Some(pick("حدّث الآن", "Update now")),
            later,
        ),
        Status::Downloading { bytes, .. } => {
            let mb = bytes / (1024 * 1024);
            let text = if ar { format!("جارٍ تنزيل التحديث… {mb} م.ب") } else { format!("Downloading the update… {mb} MB") };
            (text, None, close)
        }
        Status::Ready { .. } => (
            pick("التحديث جاهز — أعد تشغيل البرنامج لتثبيته", "The update is ready — restart the program to install it").to_string(),
            Some(pick("أعد التشغيل الآن", "Restart now")),
            later,
        ),
        Status::Failed(_) => (pick("تعذّر التحديث. حاول لاحقاً.", "The update did not succeed. Try again later.").to_string(), None, close),
    })
}

/// The updates of one program window.
pub struct Updater {
    cfg: Config,
    status: Arc<Mutex<Status>>,
    ctx: Context,
    hidden: bool,
}

fn set(slot: &Mutex<Status>, ctx: &Context, status: Status) {
    if let Ok(mut s) = slot.lock() {
        *s = status;
    }
    ctx.request_repaint();
}

/// The background look at start: the site without the Hub, the Hub's staging folder with it.
fn look(cfg: &Config, slot: &Mutex<Status>, ctx: &Context) {
    // Nothing competes with the start of the program.
    std::thread::sleep(Duration::from_secs(3));
    if !cfg.hub_installed() {
        if let Ok(Some(update)) = crate::check_site(cfg)
            && !crate::dismissed(cfg, &update.version)
        {
            set(slot, ctx, Status::Available(update));
        }
        return;
    }
    // With the Hub nothing goes on the network: look for what it has staged, now and every few minutes.
    loop {
        if let Some(version) = crate::staged_version(cfg)
            && !crate::dismissed(cfg, &version)
        {
            set(slot, ctx, Status::Ready { version, package: None });
            return;
        }
        std::thread::sleep(Duration::from_secs(5 * 60));
    }
}

fn fetch(cfg: &Config, update: SiteUpdate, slot: &Mutex<Status>, ctx: &Context) {
    let dir = cfg.data_dir.join("updates");
    let version = update.version.clone();
    let mut shown = 0u64;
    let result = crate::download(cfg, &update, &dir, UPDATE_KEY, &mut |bytes| {
        if bytes.saturating_sub(shown) >= 1024 * 1024 {
            shown = bytes;
            set(slot, ctx, Status::Downloading { version: version.clone(), bytes });
        }
    });
    let status = match result {
        Ok(path) => Status::Ready { version: update.version.clone(), package: Some(Package { path, update }) },
        Err(why) => Status::Failed(why),
    };
    set(slot, ctx, status);
}

/// Verifies the downloaded file once more (it has been on disk since), installs it and starts the new version.
fn install_and_start(cfg: &Config, package: &Package) -> Result<(), String> {
    let u = &package.update;
    crate::verify(&package.path, &cfg.product, &u.version, &u.sha256, &u.sig, UPDATE_KEY)?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let installed = crate::install(&package.path, &exe, &u.version)?;
    let _ = std::fs::remove_file(&package.path);
    let mut cmd = std::process::Command::new(&installed.exe);
    crate::detach(&mut cmd);
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

impl Updater {
    /// Removes what an earlier update set aside and starts looking in the background.
    pub fn start(cfg: Config, ctx: &Context) -> Updater {
        if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
            crate::cleanup(&dir);
        }
        let updater = Updater::with_status(cfg, ctx, Status::Idle);
        // Programs are published for Windows; elsewhere nothing is asked.
        if cfg!(windows) {
            let (cfg, slot, ctx) = (updater.cfg.clone(), updater.status.clone(), updater.ctx.clone());
            let _ = std::thread::Builder::new().name("waraq-site-update".into()).spawn(move || look(&cfg, &slot, &ctx));
        }
        updater
    }

    /// An updater in a given state, with nothing asked (tests and pictures).
    pub fn with_status(cfg: Config, ctx: &Context, status: Status) -> Updater {
        Updater { cfg, status: Arc::new(Mutex::new(status)), ctx: ctx.clone(), hidden: false }
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /// Help ▸ Check for Updates: asks now and shows the answer in the bar. With the Hub, the Hub does the asking
    /// (Hub 0.1.29, `--check`) and its answer is read from `Staged\<id>\check.json`.
    pub fn check_now(&mut self) {
        self.hidden = false;
        if matches!(self.status(), Status::Checking | Status::Downloading { .. } | Status::Ready { .. }) {
            return;
        }
        set(&self.status, &self.ctx, Status::Checking);
        let (cfg, slot, ctx) = (self.cfg.clone(), self.status.clone(), self.ctx.clone());
        let _ = std::thread::Builder::new().name("waraq-site-update-check".into()).spawn(move || {
            let status = if cfg.hub_installed() {
                ask_hub(&cfg)
            } else {
                match crate::check_site(&cfg) {
                    Ok(Some(update)) => Status::Available(update),
                    Ok(None) => Status::UpToDate,
                    Err(why) => Status::Failed(why),
                }
            };
            set(&slot, &ctx, status);
        });
    }

    fn start_download(&self, update: SiteUpdate) {
        set(&self.status, &self.ctx, Status::Downloading { version: update.version.clone(), bytes: 0 });
        let (cfg, slot, ctx) = (self.cfg.clone(), self.status.clone(), self.ctx.clone());
        let _ = std::thread::Builder::new().name("waraq-site-update-download".into()).spawn(move || fetch(&cfg, update, &slot, &ctx));
    }

    /// After the program has saved its work: hands over to the Hub, or installs the downloaded package and starts
    /// the new version. `true`: close the program now. `false`: it stays open (the bar says why).
    pub fn restart(&mut self) -> bool {
        let Status::Ready { package, .. } = self.status() else { return false };
        let Some(package) = package else {
            return crate::hand_to_hub(&self.cfg);
        };
        match install_and_start(&self.cfg, &package) {
            Ok(()) => true,
            Err(why) => {
                set(&self.status, &self.ctx, Status::Failed(why));
                false
            }
        }
    }

    /// Call when the program is closing: see [`crate::on_exit`].
    pub fn closing(&self) -> bool {
        crate::on_exit(&self.cfg)
    }

    fn later(&mut self, status: &Status) {
        match status {
            Status::Available(u) => crate::dismiss(&self.cfg, &u.version),
            Status::Ready { version, .. } => crate::dismiss(&self.cfg, version),
            _ => {}
        }
        self.hidden = true;
    }

    /// Draws the bar as a thin panel at the top of `ui`, when there is something to say.
    pub fn show(&mut self, ui: &mut Ui, lang: Lang) -> Action {
        if self.hidden {
            return Action::None;
        }
        let status = self.status();
        let Some((label, first, second)) = words(lang, &status) else { return Action::None };
        let fill = Tokens::of(ui).color.info_bg;
        let (mut pressed, mut later) = (false, false);
        egui::Panel::top("waraq-site-update").frame(Frame::new().fill(fill).inner_margin(Margin::symmetric(12, 6))).show(ui, |ui| {
            let t = Tokens::of(ui);
            ui.with_layout(lang.row_layout(Align::Center), |ui| {
                ui.label(RichText::new(label).color(t.color.ink));
                ui.add_space(4.0);
                if let Some(first) = first {
                    pressed = button(ui, first, t.color.blue, t.color.blue_ink).clicked();
                }
                later = button(ui, second, Color32::TRANSPARENT, t.color.ink).clicked();
            });
        });
        if later {
            self.later(&status);
        }
        if !pressed {
            return Action::None;
        }
        match status {
            Status::Available(update) => self.start_download(update),
            Status::Ready { .. } => return Action::Restart,
            _ => {}
        }
        Action::None
    }
}

/// `--check <id>`: the Hub asks the site, downloads and stages, then writes `check.json`.
fn ask_hub(cfg: &Config) -> Status {
    let asked = crate::unix_now();
    if !crate::start_hub(cfg, &["--background", "--check", &cfg.product]) {
        return Status::Failed("the Waraq Hub did not start".to_string());
    }
    let Some(file) = crate::staged_dir(cfg).map(|d| d.join("check.json")) else { return Status::Failed("no Hub folder".to_string()) };
    for _ in 0..600 {
        std::thread::sleep(Duration::from_secs(1));
        let finished = |a: &serde_json::Value| a.get("finished").and_then(serde_json::Value::as_i64).unwrap_or(0) >= asked;
        if let Some(answer) = crate::read_json(&file).filter(finished) {
            return hub_answer(cfg, &answer);
        }
    }
    Status::Failed("the Waraq Hub gave no answer".to_string())
}

fn hub_answer(cfg: &Config, answer: &serde_json::Value) -> Status {
    match answer.get("result").and_then(serde_json::Value::as_str) {
        Some("current") => Status::UpToDate,
        Some("staged") => crate::staged_version(cfg).map_or(Status::UpToDate, |version| Status::Ready { version, package: None }),
        _ => Status::Failed(answer.get("message").and_then(serde_json::Value::as_str).unwrap_or("the Hub gave no answer").to_string()),
    }
}

/// A Waraq button in the program's own text font (a program may install its own fonts).
fn button(ui: &mut Ui, s: &str, fill: Color32, ink: Color32) -> egui::Response {
    let t = Tokens::of(ui);
    let size = t.data.text_style.get("Button").map_or(14.0, |x| x.size);
    ui.add(
        Button::new(RichText::new(s).size(size).color(ink))
            .fill(fill)
            .stroke(Stroke::new(1.0, fill))
            .corner_radius(t.corner("r-sm"))
            .min_size(Vec2::new(0.0, t.data.button.height)),
    )
}
