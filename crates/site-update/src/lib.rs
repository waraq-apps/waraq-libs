//! Updates of a Waraq program.
//!
//! - **The Waraq Hub is installed:** the Hub downloads, verifies and installs. The program only shows the bar once
//!   the Hub has staged a newer version, hands itself to the Hub when the person presses «أعد التشغيل الآن», and
//!   when it is closed without that press makes sure the Hub runs so it installs the staged version ([`on_exit`]).
//! - **No Hub:** the program asks `<site>/api/update`, downloads on «حدّث الآن», checks the SHA-256 and the release
//!   signature ([`verify`]) and only then installs ([`install`]).
//!
//! A program needs only [`ui::Updater`]. Silent by design: offline or a bad answer means no bar.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod install;
#[cfg(feature = "ui")]
pub mod ui;

use std::{
    fs,
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    time::Duration,
};

use base64::Engine as _;
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier as _};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};
pub use waraq_update_notice::{Config, hand_to_hub, unix_now};

pub use install::{Installed, cleanup, install};

/// The public half of the release (UPDATE) key, as in the Hub's `WaraqKeys.Update`: base64 of the raw X||Y point.
/// The private half never leaves the owner's computer.
pub const UPDATE_KEY: &str = "KDg5ksPdslvMSzzt1s1iJWex6fK0cy91qpwZ3Ktr3+qA6UvXjZt6HJGjQe4Ad0FQyu0cIcEk8EXPVepbLUiK0w==";

/// The largest download accepted.
const MAX_PACKAGE: u64 = 1024 * 1024 * 1024;
/// After a hand-off at start, the same staged version is not handed off again for this long.
const START_GUARD: i64 = 30 * 60;

/// A newer version the site offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteUpdate {
    pub version: String,
    /// As the site writes it: a path on the site (`/download/53`) or an https address.
    pub url: String,
    pub sha256: String,
    pub sig: String,
    pub notes: String,
}

// ---------- versions ----------

/// The numbers of a version, compared as the Hub compares them: split on `.`, `-` and `+`, words dropped, so
/// `0.19.0-waraq.7` is newer than `0.19.0-waraq.6`.
fn version_parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .filter_map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok())
        .collect()
}

/// True when `candidate` is a higher version than `current`.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (a, b) = (version_parts(candidate), version_parts(current));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let n = a.len().max(b.len());
    (0..n).map(|i| a.get(i).copied().unwrap_or(0)).gt((0..n).map(|i| b.get(i).copied().unwrap_or(0)))
}

fn url_safe(s: &str) -> bool {
    !s.is_empty() && s.len() <= 40 && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'+' | b'_'))
}

// ---------- the site ----------

fn agent(timeout: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(timeout)
        .timeout_connect(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build()
        .into()
}

fn get(cfg: &Config, agent: &ureq::Agent, url: &str) -> Result<ureq::http::Response<ureq::Body>, String> {
    let mut q = agent.get(url).header("User-Agent", &format!("Waraq/{} {}", cfg.product, cfg.current));
    // The account token goes to the site's own host only; ureq drops it when a redirect leaves that host.
    if url.starts_with(&format!("{}/", cfg.api_base))
        && let Some(token) = waraq_update_notice::auth_token(&cfg.data_dir)
    {
        q = q.header("Authorization", &token);
    }
    let r = q.call().map_err(|e| e.to_string())?;
    if r.status().as_u16() != 200 {
        return Err(format!("the site answered {}", r.status().as_u16()));
    }
    Ok(r)
}

/// Asks the site now. `Ok(Some)` only for a version newer than the running one.
pub fn check_site(cfg: &Config) -> Result<Option<SiteUpdate>, String> {
    if !waraq_update_notice::base_allowed(&cfg.api_base) || !url_safe(&cfg.product) {
        return Err("bad settings".to_string());
    }
    let platform = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let mut url = format!("{}/api/update?product={}&platform={platform}", cfg.api_base, cfg.product);
    if url_safe(&cfg.current) {
        url.push_str("&version=");
        url.push_str(&cfg.current);
    }
    let mut r = get(cfg, &agent(Some(cfg.timeout)), &url)?;
    let text = r.body_mut().with_config().limit(64 * 1024).read_to_string().map_err(|e| e.to_string())?;
    parse_answer(&text, &cfg.current)
}

fn parse_answer(text: &str, current: &str) -> Result<Option<SiteUpdate>, String> {
    let bad = || "the site's answer was not understood".to_string();
    let v: Map<String, Value> = serde_json::from_str(text).map_err(|_| bad())?;
    if v.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(bad());
    }
    let u = match v.get("update") {
        None | Some(Value::Null) => return Ok(None),
        Some(u) => u,
    };
    let s = |k: &str| u.get(k).and_then(Value::as_str).map(str::trim).unwrap_or("").to_string();
    let found = SiteUpdate { version: s("version"), url: s("url"), sha256: s("sha256"), sig: s("sig"), notes: s("notes") };
    if !url_safe(&found.version) || found.url.is_empty() {
        return Err(bad());
    }
    Ok(Some(found).filter(|f| is_newer(&f.version, current)))
}

/// The absolute address of a download: the site's own path, or an https address.
fn package_url(cfg: &Config, url: &str) -> Result<String, String> {
    if url.starts_with('/') && !url.starts_with("//") {
        return Ok(format!("{}{url}", cfg.api_base));
    }
    if url.starts_with("https://") || url.starts_with(&format!("{}/", cfg.api_base)) {
        return Ok(url.to_string());
    }
    Err("the download address is not https".to_string())
}

// ---------- verification ----------

/// The signature part of [`verify`]: over `waraq-update|<product>|<version>|<sha256>` (ECDSA P-256 / SHA-256,
/// base64url of r||s), with the public key `key` ([`UPDATE_KEY`]).
pub fn verify_signature(product: &str, version: &str, sha256: &str, sig: &str, key: &str) -> Result<(), String> {
    let bad = || "the release signature is not valid".to_string();
    let raw = base64::engine::general_purpose::STANDARD.decode(key).map_err(|_| bad())?;
    let mut point = vec![0x04];
    point.extend_from_slice(&raw);
    let key = VerifyingKey::from_sec1_bytes(&point).map_err(|_| bad())?;
    let sig = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(sig.trim_end_matches('=')).map_err(|_| bad())?;
    let sig = Signature::from_slice(&sig).map_err(|_| bad())?;
    let text = format!("waraq-update|{product}|{version}|{}", sha256.to_ascii_lowercase());
    key.verify(text.as_bytes(), &sig).map_err(|_| bad())
}

/// Checks `file` against the release signature and the signed `sha256`. The site's hash is never trusted
/// without the signature.
pub fn verify(file: &Path, product: &str, version: &str, sha256: &str, sig: &str, key: &str) -> Result<(), String> {
    verify_signature(product, version, sha256, sig, key)?;
    let mut hash = Sha256::new();
    let mut f = fs::File::open(file).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 128 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(buf.get(..n).unwrap_or_default());
    }
    let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if !actual.eq_ignore_ascii_case(sha256) {
        return Err("the file does not match its checksum".to_string());
    }
    Ok(())
}

fn fetch_to(cfg: &Config, url: &str, part: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), String> {
    let agent = agent(None);
    let mut r = get(cfg, &agent, url)?;
    let mut body = r.body_mut().with_config().limit(MAX_PACKAGE).reader();
    let mut out = fs::File::create(part).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 128 * 1024];
    let mut total = 0u64;
    loop {
        let n = body.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        out.write_all(buf.get(..n).unwrap_or_default()).map_err(|e| e.to_string())?;
        total += n as u64;
        progress(total);
    }
}

/// Downloads `update` into `dir` and verifies it. Nothing is left behind when it does not verify.
/// `progress` gets the bytes received so far.
pub fn download(cfg: &Config, update: &SiteUpdate, dir: &Path, key: &str, progress: &mut dyn FnMut(u64)) -> Result<PathBuf, String> {
    // An unsigned or forged answer is refused before anything is fetched.
    verify_signature(&cfg.product, &update.version, &update.sha256, &update.sig, key)?;
    let url = package_url(cfg, &update.url)?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = dir.join(format!("{}-{}.part", cfg.product, update.version));
    let done = dir.join(format!("{}-{}.pkg", cfg.product, update.version));
    let result = fetch_to(cfg, &url, &part, progress)
        .and_then(|()| verify(&part, &cfg.product, &update.version, &update.sha256, &update.sig, key))
        .and_then(|()| {
            let _ = fs::remove_file(&done);
            fs::rename(&part, &done).map_err(|e| e.to_string())
        });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result.map(|()| done)
}

// ---------- with the Hub ----------

fn read_json(path: &Path) -> Option<Value> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 256 * 1024 {
        return None;
    }
    serde_json::from_str(fs::read_to_string(path).ok()?.trim_start_matches('\u{feff}')).ok()
}

fn staged_dir(cfg: &Config) -> Option<PathBuf> {
    Some(cfg.programs_dir.as_ref()?.join("Staged").join(&cfg.product))
}

/// The version the Hub has staged for this program, when it is newer than the running one. A `-waraq.N` step
/// counts, as it does in the Hub.
pub fn staged_version(cfg: &Config) -> Option<String> {
    let stage = read_json(&staged_dir(cfg)?.join("stage.json"))?;
    if let Some(p) = stage.get("product").and_then(Value::as_str)
        && p != cfg.product
    {
        return None;
    }
    let staged = stage.get("version")?.as_str()?.trim().to_string();
    let installed = waraq_update_notice::hub_app_dir(cfg).as_deref().and_then(waraq_update_notice::package_version);
    let installed = installed.unwrap_or_else(|| cfg.current.clone());
    (is_newer(&staged, &installed) && is_newer(&staged, &cfg.current)).then_some(staged)
}

fn detach(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: it outlives the program that started it.
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
}

/// Starts the Hub with `args`, detached. `false` when it is not there or did not start.
fn start_hub(cfg: &Config, args: &[&str]) -> bool {
    let Some(exe) = cfg.hub_exe() else { return false };
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(args);
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    detach(&mut cmd);
    cmd.spawn().is_ok()
}

/// Call once when the program is closing without the person having pressed «أعد التشغيل الآن»: with a version
/// staged, makes sure the Hub is running, so it installs it once the program has gone. The program is not
/// opened again. Returns whether the Hub was started.
pub fn on_exit(cfg: &Config) -> bool {
    staged_version(cfg).is_some() && start_hub(cfg, &["--background"])
}

fn state_path(cfg: &Config) -> PathBuf {
    cfg.data_dir.join(format!("site-update-{}.json", cfg.product))
}

fn state(cfg: &Config) -> Map<String, Value> {
    read_json(&state_path(cfg)).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

fn remember(cfg: &Config, key: &str, value: Value) {
    let mut s = state(cfg);
    s.insert(key.to_string(), value);
    if fs::create_dir_all(&cfg.data_dir).is_ok() {
        let _ = fs::write(state_path(cfg), Value::Object(s).to_string());
    }
}

/// «لاحقاً»: no bar for `version` or anything older again.
pub fn dismiss(cfg: &Config, version: &str) {
    remember(cfg, "dismissed", json!(version));
}

fn dismissed(cfg: &Config, version: &str) -> bool {
    state(cfg).get("dismissed").and_then(Value::as_str).is_some_and(|d| !is_newer(version, d))
}

/// At program start, before the window is made: with a version already staged by the Hub, hands the program to
/// the Hub and returns `true`; the program then exits at once. The same version is handed off at most once per
/// half hour, so a failed install never loops.
pub fn restart_into_staged_update(cfg: &Config) -> bool {
    let Some(staged) = staged_version(cfg).filter(|_| cfg.hub_installed()) else { return false };
    let s = state(cfg);
    let at = s.get("handed_at").and_then(Value::as_i64).unwrap_or(0);
    if s.get("handed").and_then(Value::as_str) == Some(staged.as_str()) && (0..START_GUARD).contains(&(unix_now() - at)) {
        return false;
    }
    if !hand_to_hub(cfg) {
        return false;
    }
    remember(cfg, "handed", json!(staged));
    remember(cfg, "handed_at", json!(unix_now()));
    true
}

#[cfg(test)]
mod tests;
