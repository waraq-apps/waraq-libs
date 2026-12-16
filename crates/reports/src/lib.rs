//! «البلاغات والإصلاحات» (owner request, 16 December 2026): one panel in every Waraq program, with
//! a visible button, to send a report, follow your reports and see what was fixed.
//!
//! ```ignore
//! // kept in the app's state:
//! reports: waraq_reports::Reports,
//! // once: Reports::new(Config::new("write", env!("CARGO_PKG_VERSION")), &cc.egui_ctx)
//! // on the toolbar or the status bar, always visible:
//! self.reports.button(ui, lang);
//! // in the Help menu:
//! self.reports.menu_item(ui, lang);
//! // every frame, last:
//! self.reports.show(ui.ctx(), lang);
//! ```
//!
//! The site: `GET /api/feedback/mine`, `GET /api/fixes` and `POST /api/feedback`. The last answer of
//! each list is kept in the Waraq data folder and shown, with a note, when the site cannot be reached.

mod ui;

use std::{fs, path::PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
pub use ui::{Reports, Tab, words};
pub use waraq_egui_kit::Lang;
pub use waraq_update_notice::Config;
use waraq_update_notice::{auth_token, base_allowed};

/// What the reporter says it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Bug,
    Idea,
    Liked,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Bug, Self::Idea, Self::Liked];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::Idea => "idea",
            Self::Liked => "liked",
        }
    }

    fn of(id: &str) -> Self {
        Self::ALL.into_iter().find(|kind| kind.id() == id).unwrap_or(Self::Idea)
    }
}

/// Where a report stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    New,
    Planned,
    Done,
    WontFix,
}

impl Status {
    fn of(id: &str) -> Self {
        match id {
            "planned" => Self::Planned,
            "done" => Self::Done,
            "wontfix" => Self::WontFix,
            _ => Self::New,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub id: u64,
    pub date: String,
    pub kind: Kind,
    pub text: String,
    pub version: String,
    pub status: Status,
    /// The version it was done in; empty when unknown.
    pub fixed_in: String,
    /// The owner's reply; empty when there is none.
    pub reply: String,
    /// The sender, on the owner's account only.
    pub from: String,
}

/// The reports of one program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mine {
    /// The owner's view: everyone's reports.
    pub all: bool,
    pub items: Vec<Report>,
}

/// One released version and what it fixed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub notes: String,
    pub fixed: u64,
    pub fixes: Vec<(Kind, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Not signed in, or the site no longer takes the token.
    SignIn,
    /// Too many requests this hour.
    TooMany,
    /// The site could not be reached, or gave no whole answer.
    Offline,
    /// The site said no.
    Refused(String),
}

fn text_of(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn number_of(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value.get(key).and_then(Value::as_array).into_iter().flatten()
}

fn ok_body(body: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(body).ok()?;
    (value.get("ok").and_then(Value::as_bool) == Some(true)).then_some(value)
}

/// The answer of `/api/feedback/mine`.
pub fn parse_mine(body: &str) -> Option<Mine> {
    let value = ok_body(body)?;
    let items = list(&value, "items")
        .map(|item| Report {
            id: number_of(item, "id"),
            date: text_of(item, "date"),
            kind: Kind::of(&text_of(item, "type")),
            text: text_of(item, "text"),
            version: text_of(item, "version"),
            status: Status::of(&text_of(item, "status")),
            fixed_in: text_of(item, "fixedIn"),
            reply: text_of(item, "reply"),
            from: text_of(item, "from"),
        })
        .collect();
    Some(Mine { all: value.get("all").and_then(Value::as_bool) == Some(true), items })
}

/// The answer of `/api/fixes`.
pub fn parse_fixes(body: &str) -> Option<Vec<Release>> {
    let value = ok_body(body)?;
    Some(
        list(&value, "versions")
            .map(|release| Release {
                version: text_of(release, "version"),
                date: text_of(release, "date"),
                notes: text_of(release, "notes"),
                fixed: number_of(release, "fixedCount"),
                fixes: list(release, "fixes").map(|fix| (Kind::of(&text_of(fix, "type")), text_of(fix, "text"))).collect(),
            })
            .collect(),
    )
}

/// Whose token it is (the `sub` of its payload): a kept copy is shown to that account only.
fn account(token: &str) -> Option<String> {
    let body = token.split('.').next()?.trim_end_matches('=');
    let payload: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body).ok()?).ok()?;
    payload.get("sub").and_then(Value::as_str).map(str::to_string)
}

const PLATFORM: &str = if cfg!(target_os = "macos") { "mac" } else { "windows" };

fn call(cfg: &Config, path: &str, token: Option<&str>, body: Option<&Value>) -> Result<String, Error> {
    if !base_allowed(&cfg.api_base) {
        return Err(Error::Offline);
    }
    let timeout = if body.is_some() { std::time::Duration::from_secs(60) } else { std::time::Duration::from_secs(10) };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into();
    let url = format!("{}{path}", cfg.api_base);
    let agent_name = format!("Waraq/{} {}", cfg.product, cfg.current);
    let auth = token.map(|token| format!("Bearer {token}"));
    let response = match body {
        None => {
            let mut request = agent.get(&url).header("User-Agent", &agent_name);
            if let Some(auth) = &auth {
                request = request.header("Authorization", auth);
            }
            request.call()
        }
        Some(body) => {
            let mut request = agent.post(&url).header("User-Agent", &agent_name).header("Content-Type", "application/json");
            if let Some(auth) = &auth {
                request = request.header("Authorization", auth);
            }
            request.send(body.to_string())
        }
    };
    let mut response = response.map_err(|_| Error::Offline)?;
    let status = response.status().as_u16();
    let text = response.body_mut().with_config().limit(4 * 1024 * 1024).read_to_string().map_err(|_| Error::Offline)?;
    match status {
        200 if ok_body(&text).is_some() => Ok(text),
        401 => Err(Error::SignIn),
        429 => Err(Error::TooMany),
        500..=599 => Err(Error::Offline),
        _ => {
            let why = serde_json::from_str::<Value>(&text).ok().map(|v| text_of(&v, "error")).unwrap_or_default();
            Err(Error::Refused(why))
        }
    }
}

fn cache_path(cfg: &Config, what: &str) -> PathBuf {
    cfg.data_dir.join(format!("reports-{}-{what}.json", cfg.product))
}

fn keep(cfg: &Config, what: &str, owner: &str, body: &str) {
    let kept = json!({"account": owner, "body": body}).to_string();
    let _ = fs::create_dir_all(&cfg.data_dir).and_then(|()| fs::write(cache_path(cfg, what), kept));
}

fn kept(cfg: &Config, what: &str, owner: &str) -> Option<String> {
    let value: Value = serde_json::from_slice(&fs::read(cache_path(cfg, what)).ok()?).ok()?;
    (text_of(&value, "account") == owner).then(|| text_of(&value, "body"))
}

/// The reports of this program, from the site; the answer is kept for offline use.
///
/// # Errors
/// [`Error::SignIn`] without an account, and whatever the site or the network says.
pub fn mine(cfg: &Config) -> Result<Mine, Error> {
    let token = auth_token(&cfg.data_dir).ok_or(Error::SignIn)?;
    let body = call(cfg, &format!("/api/feedback/mine?product={}", cfg.product), Some(&token), None)?;
    let mine = parse_mine(&body).ok_or_else(|| Error::Refused(String::new()))?;
    keep(cfg, "mine", &account(&token).unwrap_or_default(), &body);
    Ok(mine)
}

/// The last answer kept for the account that is signed in now.
pub fn kept_mine(cfg: &Config) -> Option<Mine> {
    let token = auth_token(&cfg.data_dir)?;
    parse_mine(&kept(cfg, "mine", &account(&token)?)?)
}

/// What each release fixed. No account is needed; an owner-only program answers to its token.
///
/// # Errors
/// Whatever the site or the network says.
pub fn fixes(cfg: &Config) -> Result<Vec<Release>, Error> {
    let token = auth_token(&cfg.data_dir);
    let body = call(cfg, &format!("/api/fixes?product={}&platform={PLATFORM}", cfg.product), token.as_deref(), None)?;
    let releases = parse_fixes(&body).ok_or_else(|| Error::Refused(String::new()))?;
    keep(cfg, "fixes", "", &body);
    Ok(releases)
}

pub fn kept_fixes(cfg: &Config) -> Option<Vec<Release>> {
    parse_fixes(&kept(cfg, "fixes", "")?)
}

/// Sends a report and returns its number. `shot` is a PNG.
///
/// # Errors
/// [`Error::SignIn`] without an account, and whatever the site or the network says. After
/// [`Error::Offline`] the site may still have it: see [`already_sent`].
pub fn send(cfg: &Config, kind: Kind, text: &str, shot: Option<&[u8]>) -> Result<u64, Error> {
    let token = auth_token(&cfg.data_dir).ok_or(Error::SignIn)?;
    let mut body = json!({"product": cfg.product, "type": kind.id(), "text": text.trim(), "version": cfg.current});
    if let (Some(png), Some(map)) = (shot, body.as_object_mut()) {
        map.insert("shot".into(), Value::String(STANDARD.encode(png)));
    }
    let answer = call(cfg, "/api/feedback", Some(&token), Some(&body))?;
    let value = ok_body(&answer).ok_or_else(|| Error::Refused(String::new()))?;
    Ok(number_of(&value, "id"))
}

/// The number of a report the site already holds with this kind, text and version: asked before a
/// report is sent again after an answer that never arrived.
pub fn already_sent(mine: &Mine, kind: Kind, text: &str, version: &str) -> Option<u64> {
    // The site keeps the first 20 characters of a version.
    let version: String = version.chars().take(20).collect();
    let text = text.trim();
    mine.items.iter().find(|r| r.status == Status::New && r.kind == kind && r.text.trim() == text && r.version == version).map(|r| r.id)
}

/// The window as a PNG the site takes: halved until its base64 form is under the site's 8 MB.
pub(crate) fn png_of(width: usize, height: usize, rgba: &[u8]) -> Option<Vec<u8>> {
    const MOST: usize = 5_500_000;
    let (mut width, mut height, mut pixels) = (width, height, rgba.to_vec());
    loop {
        if width == 0 || height == 0 || pixels.len() != width * height * 4 {
            return None;
        }
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, u32::try_from(width).ok()?, u32::try_from(height).ok()?);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(&pixels).ok()?;
        if out.len() <= MOST {
            return Some(out);
        }
        let (w, h) = (width / 2, height / 2);
        let mut half = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let at = (y * 2 * width + x * 2) * 4;
                half.extend_from_slice(pixels.get(at..at + 4)?);
            }
        }
        (width, height, pixels) = (w, h, half);
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    use super::*;

    /// A site that answers one request with `answer` and hands back what it was asked.
    fn site(status: u16, answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut chunk = [0_u8; 4096];
            loop {
                let n = stream.read(&mut chunk).unwrap();
                seen.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&seen).to_string();
                let lower = text.to_ascii_lowercase();
                let want = lower.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
                let body = text.find("\r\n\r\n").map(|at| seen.len() - at - 4);
                if n == 0 || body.is_some_and(|have| have >= want) {
                    let reply = format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
                    stream.write_all(reply.as_bytes()).unwrap();
                    return text;
                }
            }
        });
        (base, asked)
    }

    fn token(sub: &str) -> String {
        let payload = json!({"sub": sub, "iat": 1, "products": {}}).to_string();
        format!("{}.sig", URL_SAFE_NO_PAD.encode(payload))
    }

    fn config(dir: &std::path::Path, base: &str) -> Config {
        let mut cfg = Config::new("write", "0.21.0-waraq.1");
        cfg.data_dir = dir.to_path_buf();
        cfg.api_base = base.to_string();
        cfg.current = "0.21.0-waraq.1".to_string();
        cfg
    }

    fn sign_in(dir: &std::path::Path, sub: &str) {
        fs::write(dir.join("account.json"), json!({"token": token(sub)}).to_string()).unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("waraq-reports-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    const MINE: &str = r#"{"ok":true,"product":"write","all":false,"items":[{"id":12,"date":"2026-12-16","type":"bug","text":"نص","version":"0.21.0-waraq.1","status":"new","statusLabel":{"ar":"جديد","en":"New"},"fixedIn":"","reply":""},{"id":9,"date":"2026-12-10","type":"idea","text":"b","version":"0.20.0","status":"done","fixedIn":"0.21.0","reply":"تم"}]}"#;

    #[test]
    fn the_lists_are_read_and_kept_for_the_same_account_only() {
        let dir = folder("mine");
        sign_in(&dir, "one@example.com");
        let (base, asked) = site(200, MINE);
        let cfg = config(&dir, &base);
        let got = mine(&cfg).unwrap();
        assert_eq!(got.items.len(), 2);
        assert_eq!((got.items[1].status, got.items[1].fixed_in.as_str()), (Status::Done, "0.21.0"));
        let asked = asked.join().unwrap();
        assert!(asked.starts_with("GET /api/feedback/mine?product=write "), "{asked}");
        assert!(asked.to_ascii_lowercase().contains("authorization: bearer "), "{asked}");
        assert_eq!(kept_mine(&cfg), Some(got));
        sign_in(&dir, "two@example.com");
        assert_eq!(kept_mine(&cfg), None, "another account sees nothing of the first");
        fs::remove_file(dir.join("account.json")).unwrap();
        assert_eq!(mine(&cfg), Err(Error::SignIn));
    }

    #[test]
    fn sending_returns_the_number_and_refusals_are_told_apart() {
        let dir = folder("send");
        sign_in(&dir, "one@example.com");
        let (base, asked) = site(200, r#"{"ok":true,"id":41}"#);
        assert_eq!(send(&config(&dir, &base), Kind::Bug, "  لا يفتح الملف  ", Some(b"png")), Ok(41));
        let asked = asked.join().unwrap();
        for part in ["POST /api/feedback ", "\"product\":\"write\"", "\"type\":\"bug\"", "\"text\":\"لا يفتح الملف\"", "\"shot\":\"cG5n\""] {
            assert!(asked.contains(part), "{part} in {asked}");
        }
        for (status, answer, want) in [
            (401, r#"{"ok":false,"error":"invalid_token"}"#, Error::SignIn),
            (429, r#"{"ok":false,"error":"rate_limited"}"#, Error::TooMany),
            (400, r#"{"ok":false,"error":"empty"}"#, Error::Refused("empty".into())),
            (502, "gateway", Error::Offline),
        ] {
            let (base, asked) = site(status, answer);
            assert_eq!(send(&config(&dir, &base), Kind::Idea, "abc", None), Err(want), "{status}");
            asked.join().unwrap();
        }
        assert_eq!(send(&config(&dir, "http://127.0.0.1:9"), Kind::Idea, "abc", None), Err(Error::Offline));
    }

    #[test]
    fn a_report_whose_answer_was_lost_is_found_again() {
        let mine = parse_mine(MINE).unwrap();
        assert_eq!(already_sent(&mine, Kind::Bug, " نص ", "0.21.0-waraq.1"), Some(12));
        assert_eq!(already_sent(&mine, Kind::Idea, "نص", "0.21.0-waraq.1"), None);
        assert_eq!(already_sent(&mine, Kind::Idea, "b", "0.20.0"), None, "a closed report is not the one just sent");
    }

    #[test]
    fn releases_are_read() {
        let releases = parse_fixes(r#"{"ok":true,"versions":[{"version":"1.1.0","date":"2027-01-15","notes":"a\nb","fixedCount":2,"fixes":[{"type":"bug","text":"تم"}]}]}"#).unwrap();
        assert_eq!(releases[0].fixed, 2);
        assert_eq!(releases[0].fixes, [(Kind::Bug, "تم".to_string())]);
        assert_eq!(parse_fixes(r#"{"ok":false}"#), None);
    }

    #[test]
    fn a_large_picture_is_halved() {
        let small = png_of(2, 2, &[255; 16]).unwrap();
        assert!(small.starts_with(b"\x89PNG"));
        // Noise does not compress.
        let (w, h) = (2000, 1600);
        let mut seed = 1_u32;
        let noise: Vec<u8> = (0..w * h * 4)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed.to_le_bytes()[0]
            })
            .collect();
        let png = png_of(w, h, &noise).unwrap();
        assert!(png.len() <= 5_500_000, "{}", png.len());
    }
}
