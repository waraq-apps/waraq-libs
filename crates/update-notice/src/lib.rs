//! In-app update notice of the Waraq programs.
//!
//! At start-up a program calls [`ui::UpdateBar::start`] once. In the background, at most once a day, it asks
//! `<site>/api/update?product=<id>&platform=windows&version=<current>`, the same question the Waraq Hub asks.
//! Two cases:
//! - **The Waraq Hub is installed** (`%LOCALAPPDATA%\Programs\Waraq\Hub\Waraq Hub.exe`): the site is not asked.
//!   The bar shows only once the Hub has staged a newer version (`Staged\<id>\stage.json`, see [`staged_update`]):
//!   «التحديث جاهز — أعد تشغيل البرنامج لتثبيته» · «أعد التشغيل الآن». The program saves its open work, calls
//!   [`hand_to_hub`] (`Waraq Hub.exe --background --restart <id>`, Hub 0.1.28+) and exits; the Hub installs the
//!   update and opens the program again. At start, before the window, [`restart_into_staged_update`] does the same
//!   when an update is already staged. Never a web page, never the Hub's window.
//! - **No Hub:** the site is asked (below) and the bar says «يتوفر إصدار جديد X» · «حدّث الآن», which opens
//!   [`download_page`] (`<site>/hub`, where the Hub and the programs are downloaded).
//!
//! «لاحقاً» hides the bar until the next version. The program never downloads or installs anything itself.
//!
//! Silent by design: offline, a timeout, a bad answer, an unknown product or `update: null` all mean
//! "no bar", never an error on screen and never a panic.
//!
//! Signed-in accounts: products published to the owner only (and, later, to licensed users only) answer
//! `null` to an anonymous call. Like the Hub (`HubAccount.AuthToken`), the check sends the account's token
//! from the shared data folder (`%APPDATA%\Waraq`) in `Authorization`, to the site's own host only. The
//! token is passed through as it is: never logged, never shown, never written anywhere.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

#[cfg(feature = "ui")]
pub mod ui;

/// The live site. `WARAQ_API_BASE` or `base` in `<data>\config.json` overrides it, as in the other programs.
pub const DEFAULT_BASE: &str = "https://waraqapps.com";
/// One check a day.
pub const DEFAULT_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// A check gives up after this long.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
/// The Hub's exe, in `%LOCALAPPDATA%\Programs\Waraq\Hub`.
pub const HUB_EXE: &str = "Waraq Hub.exe";
/// The Hub's hand-off (Hub 0.1.28+): `Waraq Hub.exe --background --restart <id>`. The Hub waits for the program's
/// exe in `Apps\<id>` to exit (checks every 5 s, valid 10 minutes), verifies and installs the staged update (or
/// just restarts when nothing is staged) and opens the program again. Older Hubs ignore `--restart`: they still
/// install a staged update once the program is closed, but do not reopen it.
pub const HUB_RESTART_ARGS: [&str; 2] = ["--background", "--restart"];
/// Help ▸ Check for Updates with the Hub (Hub 0.1.29+): `Waraq Hub.exe --background --check <id>`. The Hub asks the
/// site now, stages a newer version, and writes `Staged\<id>\check.json` with the result.
pub const HUB_CHECK_ARGS: [&str; 2] = ["--background", "--check"];
/// The first Hub with `--check`.
pub const HUB_CHECK_SINCE: &str = "0.1.29";
/// How long a Help check waits for the Hub's answer.
pub const HUB_CHECK_TIMEOUT: Duration = Duration::from_secs(3 * 60);
/// After a hand-off at start, the same staged version is not handed off again for this long (a failed install
/// reopens the old version; this keeps that from becoming a loop).
pub const START_HANDOFF_GUARD: Duration = Duration::from_secs(30 * 60);

/// What a check needs. [`Config::new`] fills it the way the other Waraq programs do.
#[derive(Clone, Debug)]
pub struct Config {
    /// The site's product id: `write`, `sheets`, `slides`, `pdf` …
    pub product: String,
    /// The version running now.
    pub current: String,
    /// `https://waraqapps.com`, without the trailing slash.
    pub api_base: String,
    /// The shared Waraq data folder: `account.json`, `licence-<id>.json`, and this crate's
    /// `update-notice-<id>.json` (when it last asked, the newest version, the version set aside with «لاحقاً»).
    pub data_dir: PathBuf,
    /// `%LOCALAPPDATA%\Programs\Waraq`: where the Hub is installed (`Hub\Waraq Hub.exe`).
    pub programs_dir: Option<PathBuf>,
    pub interval: Duration,
    pub timeout: Duration,
}

impl Config {
    /// The normal set-up. `version` is the program's own version (`env!("CARGO_PKG_VERSION")`); a
    /// `waraq-package.json` beside the exe (written into every published zip, and read by the Hub too) wins
    /// over it, so the program compares the same number the site and the Hub know.
    pub fn new(product: &str, version: &str) -> Config {
        let data_dir = default_data_dir();
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        let current = exe_dir.as_deref().and_then(package_version).unwrap_or_else(|| version.trim().to_string());
        Config {
            product: product.to_string(),
            current,
            api_base: api_base_for(&data_dir),
            data_dir,
            programs_dir: default_programs_dir(),
            interval: DEFAULT_INTERVAL,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    fn state_path(&self) -> PathBuf {
        self.data_dir.join(format!("update-notice-{}.json", self.product))
    }

    /// `%LOCALAPPDATA%\Programs\Waraq\Hub\Waraq Hub.exe`, when it is there.
    pub fn hub_exe(&self) -> Option<PathBuf> {
        let exe = self.programs_dir.as_ref()?.join("Hub").join(HUB_EXE);
        exe.is_file().then_some(exe)
    }

    /// True when the Waraq Hub is installed for this user (its exe is there; nothing else is required).
    pub fn hub_installed(&self) -> bool {
        self.hub_exe().is_some()
    }
}

/// A newer version the site offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub version: String,
}

/// `%APPDATA%\Waraq` (the folder of `WaraqLic.DataDir` and waraq-licence).
pub fn default_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(a) = std::env::var_os("APPDATA").filter(|a| !a.is_empty()) {
            return PathBuf::from(a).join("Waraq");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join("Library").join("Application Support").join("Waraq");
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
            return PathBuf::from(x).join("Waraq");
        }
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join(".config").join("Waraq");
        }
    }
    std::env::temp_dir().join("Waraq")
}

/// `%LOCALAPPDATA%\Programs\Waraq` on Windows; none elsewhere.
pub fn default_programs_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA").filter(|a| !a.is_empty()).map(|a| PathBuf::from(a).join("Programs").join("Waraq"))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Only https, or a test server on this computer.
pub fn base_allowed(b: &str) -> bool {
    let b = b.to_ascii_lowercase();
    b.starts_with("https://") || b.starts_with("http://127.0.0.1") || b.starts_with("http://localhost")
}

fn api_base_for(dir: &Path) -> String {
    let mut b = std::env::var("WARAQ_API_BASE").unwrap_or_default();
    if b.is_empty()
        && let Some(v) = read_json(&dir.join("config.json"))
    {
        b = v.get("base").and_then(Value::as_str).unwrap_or("").to_string();
    }
    if b.is_empty() || !base_allowed(&b) {
        b = DEFAULT_BASE.to_string();
    }
    b.trim_end_matches('/').to_string()
}

/// `version` from `waraq-package.json` in `dir`, when it is a version.
pub fn package_version(dir: &Path) -> Option<String> {
    let v = read_json(&dir.join("waraq-package.json"))?;
    let s = v.get("version")?.as_str()?.trim().to_string();
    parse_version(&s).map(|_| s)
}

fn read_json(path: &Path) -> Option<Value> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 256 * 1024 {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')).ok()
}

// ---------- versions ----------

/// `3.44`, `0.20.4`, `v0.20.4-waraq.1` → the numbers before any `-` or `+`. None for anything else.
pub fn parse_version(v: &str) -> Option<Vec<u64>> {
    let v = v.trim();
    let v = v.strip_prefix(['v', 'V']).unwrap_or(v);
    let core = v.split(['-', '+']).next()?;
    if core.is_empty() || core.len() > 40 {
        return None;
    }
    core.split('.').map(|p| if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) { None } else { p.parse::<u64>().ok() }).collect()
}

/// True when `candidate` is a higher version than `current`, part by part as numbers (`3.44` > `3.5`,
/// `0.20.10` > `0.20.9`, `1.2` = `1.2.0`). False when either is not a version.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (Some(a), Some(b)) = (parse_version(candidate), parse_version(current)) else { return false };
    let n = a.len().max(b.len());
    for i in 0..n {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

fn valid_product(id: &str) -> bool {
    let b = id.as_bytes();
    (2..=16).contains(&b.len()) && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn url_safe(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'+' | b'_'))
}

// ---------- the account token (the Hub's `AuthToken`, read-only) ----------

fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// What this crate reads from a token's payload: when it was issued and whether it carries an owner plan
/// (`plan: "owner"` with no end). The signature is not checked here; the site checks the whole token.
struct Peek {
    iat: i64,
    owner: bool,
}

fn peek(raw: &str) -> Option<Peek> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 8000 {
        return None;
    }
    let (body, sig) = raw.split_once('.')?;
    if sig.is_empty() || sig.contains('.') {
        return None;
    }
    let d: Value = serde_json::from_slice(&b64url_decode(body)?).ok()?;
    let products = d.get("products")?.as_object()?;
    let owner = products.values().any(|p| p.get("plan").and_then(Value::as_str) == Some("owner") && p.get("end").is_none_or(Value::is_null));
    let iat = match d.get("iat") {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        _ => 0,
    };
    Some(Peek { iat, owner })
}

/// The token to send, chosen like the Hub's `HubAccount.AuthToken`:
/// - no `account.json`: signed out, nothing is sent;
/// - `account.json` marks the owner (`owner: true`): the owner token held in a program's licence file;
/// - otherwise the newest token (by `iat`) in `account.json` and the `licence-<id>.json` files, an owner copy last.
pub fn auth_token(data_dir: &Path) -> Option<String> {
    let account = data_dir.join("account.json");
    let acc = read_json(&account)?;
    let owner_marked = acc.get("owner").and_then(Value::as_bool) == Some(true);
    let mut files = vec![account];
    if let Ok(rd) = fs::read_dir(data_dir) {
        let mut lic: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("licence-") && n.ends_with(".json")))
            .collect();
        lic.sort();
        files.extend(lic);
    }
    let (mut best, mut best_iat, mut owner): (Option<String>, i64, Option<String>) = (None, i64::MIN, None);
    for f in &files {
        let Some(tk) = read_json(f).and_then(|d| d.get("token").and_then(Value::as_str).map(str::to_string)) else { continue };
        let Some(p) = peek(&tk) else { continue };
        if p.owner {
            if owner.is_none() {
                owner = Some(tk);
            }
            continue;
        }
        if p.iat >= best_iat {
            best_iat = p.iat;
            best = Some(tk);
        }
    }
    if owner_marked && owner.is_some() {
        return owner;
    }
    best.or(owner)
}

// ---------- the remembered state ----------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct State {
    checked: i64,
    latest: Option<String>,
    dismissed: Option<String>,
    handed: Option<String>,
    handed_at: i64,
}

fn load_state(cfg: &Config) -> State {
    let Some(v) = read_json(&cfg.state_path()) else { return State::default() };
    let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| parse_version(s).is_some()).map(str::to_string);
    State {
        checked: v.get("checked").and_then(Value::as_i64).unwrap_or(0),
        latest: s("latest"),
        dismissed: s("dismissed"),
        handed: s("handed"),
        handed_at: v.get("handed_at").and_then(Value::as_i64).unwrap_or(0),
    }
}

fn save_state(cfg: &Config, s: &State) {
    let v = json!({ "v": 1, "checked": s.checked, "latest": s.latest, "dismissed": s.dismissed, "handed": s.handed, "handed_at": s.handed_at });
    if fs::create_dir_all(&cfg.data_dir).is_err() {
        return;
    }
    let path = cfg.state_path();
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    if fs::write(&tmp, v.to_string()).is_ok() && fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
    }
}

pub fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

// ---------- the check ----------

fn platform() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// The site's answer for this program: `Ok(Some(update))`, `Ok(None)` for `update: null`, `Err` for
/// anything that is not an answer (offline, timeout, HTTP error, not JSON, `ok` not true).
fn ask_site(cfg: &Config) -> Result<Option<SiteUpdate>, ()> {
    if !valid_product(&cfg.product) || !base_allowed(&cfg.api_base) {
        return Err(());
    }
    let mut url = format!("{}/api/update?product={}&platform={}", cfg.api_base, cfg.product, platform());
    if url_safe(&cfg.current) {
        url.push_str("&version=");
        url.push_str(&cfg.current);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(cfg.timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into();
    let mut q = agent.get(&url).header("User-Agent", &format!("Waraq/{} {}", cfg.product, cfg.current)).header("Accept", "application/json");
    // The base is the site itself (checked above), so the token goes to the site's own host only.
    if let Some(tk) = auth_token(&cfg.data_dir) {
        q = q.header("Authorization", &tk);
    }
    let mut r = q.call().map_err(|_| ())?;
    if r.status().as_u16() != 200 {
        return Err(());
    }
    let text = r.body_mut().with_config().limit(64 * 1024).read_to_string().map_err(|_| ())?;
    let v: Map<String, Value> = serde_json::from_str(&text).map_err(|_| ())?;
    if v.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(());
    }
    match v.get("update") {
        None | Some(Value::Null) => Ok(None),
        Some(u) => {
            let version = u.get("version").and_then(Value::as_str).map(str::trim).filter(|s| parse_version(s).is_some()).ok_or(())?;
            let notes: String = u.get("notes").and_then(Value::as_str).unwrap_or("").chars().take(4000).collect();
            Ok(Some(SiteUpdate { version: version.to_string(), notes }))
        }
    }
}

/// A newer version the site offers, for a check the user asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteUpdate {
    /// The version, as the site writes it (`0.20.4`).
    pub version: String,
    /// The release notes the site gave, capped; may be empty.
    pub notes: String,
}

/// A check the user asked for (Help ▸ Check for Updates): asks the site now, whatever the daily rule says,
/// and remembers the answer for the bar. `Ok(Some)` only for a version newer than the running one; `Err`
/// with an English reason when the site gave no answer.
pub fn ask_now(cfg: &Config) -> Result<Option<SiteUpdate>, String> {
    let found = ask_site(cfg).map_err(|()| "waraqapps.com could not be reached".to_string())?;
    let mut s = load_state(cfg);
    s.latest = found.as_ref().map(|u| u.version.clone());
    s.checked = unix_now();
    save_state(cfg, &s);
    Ok(found.filter(|u| is_newer(&u.version, &cfg.current)))
}

/// The page a found update points to (the site's home). An app hands it to [`open_update`] rather than to the
/// browser, so the Hub opens when it is installed.
pub fn update_page(cfg: &Config) -> String {
    format!("{}/", cfg.api_base)
}

/// Opens `url` the way an update should: [`open_hub`] for [`update_page`], else nothing (`false`), so the
/// app opens any other link itself.
pub fn open_update(cfg: &Config, url: &str) -> bool {
    if url != update_page(cfg) {
        return false;
    }
    open_hub(cfg);
    true
}

/// Where a program without the Hub is downloaded: `<site>/hub` (the Hub installs and updates the programs).
pub fn download_page(cfg: &Config) -> String {
    format!("{}/hub", cfg.api_base)
}

/// The arguments [`hand_to_hub`] gives the Hub: `--background --restart <id>`.
pub fn hub_args(cfg: &Config) -> Vec<String> {
    let mut a: Vec<String> = HUB_RESTART_ARGS.iter().map(|s| s.to_string()).collect();
    a.push(cfg.product.clone());
    a
}

/// `Programs\Waraq\Apps\<id>`, where the Hub installs the program.
pub fn hub_app_dir(cfg: &Config) -> Option<PathBuf> {
    Some(cfg.programs_dir.as_ref()?.join("Apps").join(&cfg.product))
}

/// The version the Hub has staged (downloaded and checked) for this program, when it is newer than the installed
/// one: `version` in `Programs\Waraq\Staged\<id>\stage.json` (written last, so it is complete when it is there)
/// against `version` in `Apps\<id>\waraq-package.json` (or the running version when that file is missing).
pub fn staged_update(cfg: &Config) -> Option<String> {
    let programs = cfg.programs_dir.as_ref()?;
    let stage = read_json(&programs.join("Staged").join(&cfg.product).join("stage.json"))?;
    if let Some(p) = stage.get("product").and_then(Value::as_str)
        && p != cfg.product
    {
        return None;
    }
    let staged = stage.get("version")?.as_str()?.trim().to_string();
    parse_version(&staged)?;
    let installed = hub_app_dir(cfg).as_deref().and_then(package_version).unwrap_or_else(|| cfg.current.clone());
    (is_newer(&staged, &installed) && is_newer(&staged, &cfg.current)).then_some(staged)
}

/// At program start, before the window is made: when the Hub is installed and has staged a newer version, hands the
/// program to the Hub ([`hand_to_hub`]) and returns `true`: the program then exits at once (it has no work open
/// yet), and the Hub installs the update and opens the new version (about 5 s, Hub 0.1.28+). `false`: start
/// normally. The same staged version is handed off at most once per [`START_HANDOFF_GUARD`], so a failed install
/// (the Hub reopens the old version) never loops.
pub fn restart_into_staged_update(cfg: &Config) -> bool {
    restart_into_staged_update_at(cfg, unix_now(), spawn_hub)
}

/// [`restart_into_staged_update`] at `now`, with the Hub started by `start` (tests).
pub fn restart_into_staged_update_at(cfg: &Config, now: i64, start: fn(&Config) -> bool) -> bool {
    if !cfg.hub_installed() {
        return false;
    }
    let Some(staged) = staged_update(cfg) else { return false };
    let mut s = load_state(cfg);
    if s.handed.as_deref() == Some(staged.as_str()) && (0..START_HANDOFF_GUARD.as_secs() as i64).contains(&(now - s.handed_at)) {
        return false;
    }
    if !start(cfg) {
        return false;
    }
    s.handed = Some(staged);
    s.handed_at = now;
    save_state(cfg, &s);
    true
}

/// «أعد التشغيل الآن», once the program has saved its open work: starts `Waraq Hub.exe --background --restart <id>`
/// (detached, not waited on) and returns `true`; the program then exits at once, and the Hub installs the update
/// and opens the program again. `false` when the Hub is not there or did not start: the program stays open (without
/// the Hub, [`download_page`] has been opened).
pub fn hand_to_hub(cfg: &Config) -> bool {
    if spawn_hub(cfg) {
        return true;
    }
    if !cfg.hub_installed() {
        open_target(&download_page(cfg));
    }
    false
}

/// The Hub's version: `version` in `Hub\waraq-package.json`.
pub fn hub_version(cfg: &Config) -> Option<String> {
    cfg.hub_exe()?.parent().and_then(package_version)
}

/// What the Hub found for a Help check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HubCheck {
    /// A newer version is staged: the «التحديث جاهز» bar.
    Staged(String),
    /// «لديك أحدث نسخة».
    Current,
    /// The Hub could not check (offline, a failed download) or did not answer in time.
    Failed,
    /// The Hub is older than [`HUB_CHECK_SINCE`] and cannot check on request.
    OldHub,
    /// No Hub: the app uses its own check ([`ask_now`]).
    NoHub,
}

/// Help ▸ Check for Updates with the Hub: starts `Waraq Hub.exe --background --check <id>` and returns the time it
/// was started (unix seconds) to hand to [`hub_check_result`]; `Err` with what to say when it cannot start.
pub fn start_hub_check(cfg: &Config) -> Result<i64, HubCheck> {
    if !cfg.hub_installed() {
        return Err(HubCheck::NoHub);
    }
    if hub_version(cfg).is_some_and(|v| is_newer(HUB_CHECK_SINCE, &v)) {
        return Err(HubCheck::OldHub);
    }
    let mut args: Vec<String> = HUB_CHECK_ARGS.iter().map(|s| s.to_string()).collect();
    args.push(cfg.product.clone());
    let now = unix_now();
    if spawn_hub_with(cfg, &args) { Ok(now) } else { Err(HubCheck::Failed) }
}

/// The Hub's answer to a check started at `since`, once there is one: a newer staged version, or
/// `Staged\<id>\check.json` written at or after `since` (less 5 s of clock slack).
pub fn hub_check_result(cfg: &Config, since: i64) -> Option<HubCheck> {
    if let Some(v) = staged_update(cfg) {
        return Some(HubCheck::Staged(v));
    }
    let dir = cfg.programs_dir.as_ref()?.join("Staged").join(&cfg.product);
    let c = read_json(&dir.join("check.json"))?;
    if c.get("product").and_then(Value::as_str).is_some_and(|p| p != cfg.product) {
        return None;
    }
    if c.get("finished").and_then(Value::as_i64).unwrap_or(0) < since - 5 {
        return None;
    }
    Some(match c.get("result").and_then(Value::as_str) {
        Some("current") => HubCheck::Current,
        // "staged" without a newer stage.json, or "installed" (the program had closed and the Hub installed the
        // update directly): nothing newer to install.
        Some("staged" | "installed") => HubCheck::Current,
        _ => HubCheck::Failed,
    })
}

/// [`start_hub_check`], then waits (on the caller's thread; never the window's) up to `timeout` for
/// [`hub_check_result`], looking every second.
pub fn check_with_hub(cfg: &Config, timeout: Duration) -> HubCheck {
    let since = match start_hub_check(cfg) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let end = std::time::Instant::now() + timeout;
    loop {
        if let Some(r) = hub_check_result(cfg, since) {
            return r;
        }
        if std::time::Instant::now() >= end {
            return HubCheck::Failed;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn spawn_hub(cfg: &Config) -> bool {
    spawn_hub_with(cfg, &hub_args(cfg))
}

fn spawn_hub_with(cfg: &Config, args: &[String]) -> bool {
    let product_ok = !cfg.product.is_empty() && cfg.product.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let started = product_ok
        && cfg.hub_exe().is_some_and(|exe| {
            let mut cmd = std::process::Command::new(&exe);
            cmd.args(args);
            if let Some(dir) = exe.parent() {
                cmd.current_dir(dir);
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: the Hub outlives the program that started it.
                cmd.creation_flags(0x0000_0008 | 0x0000_0200);
            }
            cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            cmd.spawn().is_ok()
        });
    started
}

/// One check, at `now` (unix seconds). Asks the site when the last good answer is older than the interval
/// (or from the future), else uses the remembered one. Never fails: anything wrong means `None`.
pub fn check_at(cfg: &Config, now: i64) -> Option<Notice> {
    if cfg.hub_installed() {
        return staged_notice(cfg);
    }
    let mut s = load_state(cfg);
    let age = now - s.checked;
    if s.checked == 0 || age < 0 || age >= cfg.interval.as_secs() as i64 {
        if let Ok(latest) = ask_site(cfg) {
            s.latest = latest.map(|u| u.version);
            s.checked = now;
            save_state(cfg, &s);
        }
    }
    let latest = s.latest?;
    if !is_newer(&latest, &cfg.current) {
        return None;
    }
    if let Some(d) = &s.dismissed
        && !is_newer(&latest, d)
    {
        return None;
    }
    Some(Notice { version: latest })
}

/// With the Hub: the staged version, unless «لاحقاً» was said to it. No network.
pub fn staged_notice(cfg: &Config) -> Option<Notice> {
    let staged = staged_update(cfg)?;
    if let Some(d) = &load_state(cfg).dismissed
        && !is_newer(&staged, d)
    {
        return None;
    }
    Some(Notice { version: staged })
}

/// [`check_at`] now.
pub fn check(cfg: &Config) -> Option<Notice> {
    check_at(cfg, unix_now())
}

/// «لاحقاً»: no bar for `version` (or anything older) again; a later version shows it again.
pub fn dismiss(cfg: &Config, version: &str) {
    if parse_version(version).is_none() {
        return;
    }
    let mut s = load_state(cfg);
    s.dismissed = Some(version.to_string());
    save_state(cfg, &s);
}

/// «حدّث الآن» without a save-and-close (Help ▸ Check for Updates ▸ Download): with the Hub, opens it
/// (`waraq://hub`); without it, [`download_page`]. The bar itself never calls this while the Hub is installed.
pub fn open_hub(cfg: &Config) {
    if cfg.hub_installed() {
        open_target("waraq://hub");
    } else {
        open_target(&download_page(cfg));
    }
}

fn open_target(target: &str) {
    if !(target == "waraq://hub" || base_allowed(target)) {
        return;
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe").arg(target).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(target).spawn();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    }
}

#[cfg(test)]
mod tests;
