//! Version order, the token choice, and the check against a mock site on 127.0.0.1: an update, `null`,
//! an owner-only product, offline, a timeout, a bad answer, the daily limit and «لاحقاً».

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use super::*;

fn b64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::new();
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..=c.len() {
            s.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    s
}

/// A token as the site makes it (payload.signature); the signature is not looked at by this crate.
fn token(products: Value, iat: i64) -> String {
    format!("{}.c2lnbmF0dXJl", b64url(json!({ "v": 1, "products": products, "iat": iat }).to_string().as_bytes()))
}

fn owner_token() -> String {
    token(json!({ "pdf": { "plan": "owner", "end": null }, "write": { "plan": "owner", "end": null } }), 100)
}

fn user_token(iat: i64) -> String {
    token(json!({ "pdf": { "plan": "1y", "end": "2027-12-01" } }), iat)
}

fn temp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("waraq-update-notice-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, v: Value) {
    fs::write(dir.join(name), v.to_string()).unwrap();
}

fn cfg(dir: &Path, base: &str, product: &str, current: &str) -> Config {
    Config {
        product: product.into(),
        current: current.into(),
        api_base: base.into(),
        data_dir: dir.to_path_buf(),
        programs_dir: None,
        interval: DEFAULT_INTERVAL,
        timeout: Duration::from_millis(1500),
    }
}

/// What the mock site saw: the request line and the Authorization header.
#[derive(Clone, Debug, Default)]
struct Seen {
    path: String,
    auth: Option<String>,
}

/// A mock `/api/update`: `owner_only` products answer only to the owner token; `hang` never answers.
struct Site {
    base: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

fn site(answers: Vec<(&'static str, Value)>, owner_only: &'static [&'static str], hang: bool) -> Site {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let seen: Arc<Mutex<Vec<Seen>>> = Arc::default();
    let s2 = seen.clone();
    let owner = owner_token();
    thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(mut c) = conn else { continue };
            let (answers, s2, owner) = (answers.clone(), s2.clone(), owner.clone());
            thread::spawn(move || serve(&mut c, &answers, owner_only, hang, &s2, &owner));
        }
    });
    Site { base, seen }
}

fn serve(c: &mut TcpStream, answers: &[(&str, Value)], owner_only: &[&str], hang: bool, seen: &Mutex<Vec<Seen>>, owner: &str) {
    let mut r = BufReader::new(c.try_clone().unwrap());
    let mut first = String::new();
    let _ = r.read_line(&mut first);
    let mut auth = None;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).unwrap_or(0) == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':')
            && k.eq_ignore_ascii_case("authorization")
        {
            auth = Some(v.trim().to_string());
        }
    }
    let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
    seen.lock().unwrap().push(Seen { path: path.clone(), auth: auth.clone() });
    if hang {
        thread::sleep(Duration::from_secs(10));
        return;
    }
    let product = path.split("product=").nth(1).and_then(|s| s.split('&').next()).unwrap_or("");
    let allowed = !owner_only.contains(&product) || auth.as_deref() == Some(owner);
    let update = answers.iter().find(|(p, _)| *p == product && allowed).map(|(_, v)| v.clone()).unwrap_or(Value::Null);
    let body = if product == "broken" { "<html>not json</html>".to_string() } else { json!({ "ok": true, "update": update }).to_string() };
    let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
}

fn upd(v: &str) -> Value {
    json!({ "version": v, "notes": "", "url": "/download/1", "sha256": "00", "sig": "x", "size": 1, "mandatory": false })
}

// ---------- versions ----------

#[test]
fn versions_compare_as_numbers() {
    assert!(is_newer("0.20.4", "0.20.3"));
    assert!(is_newer("3.44", "3.5"));
    assert!(is_newer("0.20.10", "0.20.9"));
    assert!(is_newer("1.0", "0.99.99"));
    assert!(is_newer("0.20.4", "v0.20.3-waraq.1"));
    assert!(!is_newer("0.20.4", "0.20.4"));
    assert!(!is_newer("1.2", "1.2.0"));
    assert!(!is_newer("0.20.3", "0.20.4"));
    assert!(!is_newer("abc", "0.1"));
    assert!(!is_newer("0.2", ""));
    assert!(!is_newer("1..2", "0.1"));
    assert_eq!(parse_version("v0.20.4-waraq.1"), Some(vec![0, 20, 4]));
    assert_eq!(parse_version("3.44"), Some(vec![3, 44]));
    assert_eq!(parse_version("3.x"), None);
}

#[test]
fn package_file_beats_the_built_in_version() {
    let d = temp_dir("pkg");
    assert_eq!(package_version(&d), None);
    write(&d, "waraq-package.json", json!({ "id": "write", "version": "0.20.4", "exe": "Waraq Write.exe" }));
    assert_eq!(package_version(&d).as_deref(), Some("0.20.4"));
    write(&d, "waraq-package.json", json!({ "version": "soon" }));
    assert_eq!(package_version(&d), None);
}

// ---------- the token ----------

#[test]
fn signed_out_sends_nothing() {
    let d = temp_dir("signedout");
    write(&d, "licence-write.json", json!({ "token": user_token(5) }));
    assert_eq!(auth_token(&d), None, "no account.json = signed out, like the Hub");
}

#[test]
fn newest_user_token_wins() {
    let d = temp_dir("newest");
    write(&d, "account.json", json!({ "v": 1, "token": user_token(10) }));
    write(&d, "licence-pdf.json", json!({ "token": user_token(30) }));
    write(&d, "licence-write.json", json!({ "token": user_token(20) }));
    write(&d, "licence-sheets.json", json!({ "token": "garbage" }));
    assert_eq!(auth_token(&d), Some(user_token(30)));
}

#[test]
fn owner_marker_sends_the_owner_token() {
    let d = temp_dir("owner");
    write(&d, "account.json", json!({ "v": 1, "token": null, "owner": true }));
    write(&d, "licence-pdf.json", json!({ "token": user_token(999) }));
    write(&d, "licence-write.json", json!({ "token": owner_token() }));
    assert_eq!(auth_token(&d), Some(owner_token()));
}

#[test]
fn an_owner_copy_after_a_different_sign_in_is_used_last() {
    let d = temp_dir("ownercopy");
    write(&d, "account.json", json!({ "v": 1, "token": user_token(50) }));
    write(&d, "licence-write.json", json!({ "token": owner_token() }));
    assert_eq!(auth_token(&d), Some(user_token(50)));
}

// ---------- the check ----------

#[test]
fn newer_version_gives_a_notice_and_sends_the_version() {
    let d = temp_dir("newer");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    let c = cfg(&d, &s.base, "write", "0.20.3");
    assert_eq!(check_at(&c, 1_000), Some(Notice { version: "0.20.4".into() }));
    let seen = s.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].path, "/api/update?product=write&platform=".to_string() + platform() + "&version=0.20.3");
    assert_eq!(seen[0].auth, None, "signed out: no Authorization");
}

#[test]
fn a_check_the_user_asks_for_asks_now_and_feeds_the_bar() {
    let d = temp_dir("ask-now");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    let c = cfg(&d, &s.base, "write", "0.20.3");
    // Asked twice in a row: the daily rule does not hold back a check the user asked for.
    assert_eq!(ask_now(&c).unwrap().map(|u| u.version), Some("0.20.4".into()));
    assert_eq!(ask_now(&c).unwrap().map(|u| u.version), Some("0.20.4".into()));
    assert_eq!(s.seen.lock().unwrap().len(), 2);
    // The bar now knows the answer without asking again.
    assert_eq!(check_at(&c, unix_now()), Some(Notice { version: "0.20.4".into() }));
    assert_eq!(s.seen.lock().unwrap().len(), 2);
    // Up to date: no update; offline: a reason.
    assert_eq!(ask_now(&cfg(&d, &s.base, "write", "0.20.4")).unwrap(), None);
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert!(ask_now(&cfg(&temp_dir("ask-now-off"), &format!("http://127.0.0.1:{port}"), "write", "0.20.3")).is_err());
}

#[test]
fn the_update_page_opens_through_open_update_only() {
    let c = cfg(&temp_dir("page"), DEFAULT_BASE, "write", "0.20.3");
    assert_eq!(update_page(&c), format!("{DEFAULT_BASE}/"));
    assert!(!open_update(&c, "https://example.com/"), "any other link is the app's to open");
}

/// The program's start comes first: the bar asks the site only after the window drew its first frame.
#[cfg(feature = "ui")]
#[test]
fn the_bar_asks_nothing_before_the_first_frame() {
    let d = temp_dir("first-frame");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    let ctx = egui::Context::default();
    let bar = crate::ui::UpdateBar::start(cfg(&d, &s.base, "write", "0.20.3"), &ctx);
    thread::sleep(crate::ui::AFTER_FIRST_FRAME + Duration::from_millis(1000));
    assert!(s.seen.lock().unwrap().is_empty(), "no request before the first frame");
    assert_eq!(bar.notice(), None);
    ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
    let t0 = std::time::Instant::now();
    while bar.notice().is_none() && t0.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(50));
    }
    assert!(t0.elapsed() >= crate::ui::AFTER_FIRST_FRAME, "it waits after the first frame too");
    assert_eq!(bar.notice(), Some(Notice { version: "0.20.4".into() }));
    assert_eq!(s.seen.lock().unwrap().len(), 1);
}

#[test]
fn same_version_gives_nothing() {
    let d = temp_dir("same");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    assert_eq!(check_at(&cfg(&d, &s.base, "write", "0.20.4"), 1_000), None);
}

#[test]
fn null_update_gives_nothing() {
    let d = temp_dir("null");
    let s = site(vec![], &[], false);
    assert_eq!(check_at(&cfg(&d, &s.base, "sheets", "0.20.1"), 1_000), None);
    assert_eq!(s.seen.lock().unwrap().len(), 1);
}

#[test]
fn owner_only_product_answers_the_owner_only() {
    let s = site(vec![("slides", upd("0.20.2"))], &["slides"], false);
    // Signed out: the site answers null.
    let d = temp_dir("oo-out");
    assert_eq!(check_at(&cfg(&d, &s.base, "slides", "0.20.1"), 1_000), None);
    // A reader: still null.
    let d = temp_dir("oo-user");
    write(&d, "account.json", json!({ "v": 1, "token": user_token(7) }));
    assert_eq!(check_at(&cfg(&d, &s.base, "slides", "0.20.1"), 1_000), None);
    // The owner: the update, and the owner token went in Authorization.
    let d = temp_dir("oo-owner");
    write(&d, "account.json", json!({ "v": 1, "token": null, "owner": true }));
    write(&d, "licence-slides.json", json!({ "token": owner_token() }));
    assert_eq!(check_at(&cfg(&d, &s.base, "slides", "0.20.1"), 1_000), Some(Notice { version: "0.20.2".into() }));
    let seen = s.seen.lock().unwrap().clone();
    assert_eq!(seen.last().unwrap().auth.as_deref(), Some(owner_token().as_str()));
}

#[test]
fn offline_is_silent() {
    let d = temp_dir("offline");
    // A port nobody listens on.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let c = cfg(&d, &format!("http://127.0.0.1:{port}"), "write", "0.20.3");
    assert_eq!(check_at(&c, 1_000), None);
    assert!(!c.state_path().exists(), "a failed check is not remembered as a check");
}

#[test]
fn timeout_is_silent_and_quick() {
    let d = temp_dir("timeout");
    let s = site(vec![("write", upd("0.20.4"))], &[], true);
    let mut c = cfg(&d, &s.base, "write", "0.20.3");
    c.timeout = Duration::from_millis(400);
    let t = Instant::now();
    assert_eq!(check_at(&c, 1_000), None);
    assert!(t.elapsed() < Duration::from_secs(5), "gave up after {:?}", t.elapsed());
}

#[test]
fn bad_answers_are_silent() {
    let d = temp_dir("bad");
    let s = site(vec![], &[], false);
    assert_eq!(check_at(&cfg(&d, &s.base, "broken", "0.1"), 1_000), None);
    // Refused before asking: a bad product id or a plain-http remote base.
    assert_eq!(check_at(&cfg(&d, &s.base, "../x", "0.1"), 1_000), None);
    assert_eq!(check_at(&cfg(&d, "http://example.com", "write", "0.1"), 1_000), None);
    assert_eq!(s.seen.lock().unwrap().len(), 1);
}

#[test]
fn once_a_day_then_from_memory() {
    let d = temp_dir("daily");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    let c = cfg(&d, &s.base, "write", "0.20.3");
    assert!(check_at(&c, 10_000).is_some());
    // Later the same day: no request, the remembered answer still shows the bar.
    assert!(check_at(&c, 10_000 + 3_600).is_some());
    assert_eq!(s.seen.lock().unwrap().len(), 1);
    // A day later: asked again.
    assert!(check_at(&c, 10_000 + 86_400).is_some());
    assert_eq!(s.seen.lock().unwrap().len(), 2);
    // The program was updated meanwhile: no bar from the remembered answer.
    let c2 = cfg(&d, &s.base, "write", "0.20.4");
    assert_eq!(check_at(&c2, 10_000 + 86_400 + 60), None);
}

#[test]
fn later_hides_until_the_next_version() {
    let d = temp_dir("later");
    let s = site(vec![("write", upd("0.20.4"))], &[], false);
    let c = cfg(&d, &s.base, "write", "0.20.3");
    assert!(check_at(&c, 1_000).is_some());
    dismiss(&c, "0.20.4");
    assert_eq!(check_at(&c, 2_000), None);
    // The site publishes 0.20.5: the bar comes back.
    let s2 = site(vec![("write", upd("0.20.5"))], &[], false);
    let c2 = cfg(&d, &s2.base, "write", "0.20.3");
    assert_eq!(check_at(&c2, 1_000 + 86_400), Some(Notice { version: "0.20.5".into() }));
}

#[test]
fn base_rules() {
    assert!(base_allowed("https://waraqapps.com"));
    assert!(base_allowed("http://127.0.0.1:8787"));
    assert!(!base_allowed("http://waraqapps.com"));
    assert!(!base_allowed("file:///c:/x"));
}

/// A Hub folder in `d`: its exe (empty), and the program installed at `installed`.
fn hub_setup(d: &Path, product: &str, installed: &str) -> PathBuf {
    let programs = d.join("Programs");
    fs::create_dir_all(programs.join("Hub")).unwrap();
    fs::write(programs.join("Hub").join(HUB_EXE), b"").unwrap();
    let app = programs.join("Apps").join(product);
    fs::create_dir_all(&app).unwrap();
    write(&app, "waraq-package.json", json!({ "version": installed }));
    programs
}

fn stage(programs: &Path, product: &str, version: &str) {
    let dir = programs.join("Staged").join(product);
    fs::create_dir_all(&dir).unwrap();
    write(&dir, "stage.json", json!({ "product": product, "version": version, "zip": format!("{product}-{version}.zip"), "sha256": "00", "sig": "00" }));
}

/// The Hub counts as installed when its exe is there; the hand-off is `--background --restart <id>`; without the
/// Hub the page is `<site>/hub`.
#[test]
fn the_hub_is_found_by_its_exe_and_gets_the_restart_switch() {
    let d = temp_dir("hub-exe");
    let mut c = cfg(&d, DEFAULT_BASE, "sheets", "0.20.5");
    assert!(!c.hub_installed(), "no programs folder");
    c.programs_dir = Some(d.join("Programs"));
    assert!(!c.hub_installed(), "no exe yet");
    hub_setup(&d, "sheets", "0.20.5");
    assert!(c.hub_installed());
    assert_eq!(c.hub_exe(), Some(d.join("Programs").join("Hub").join("Waraq Hub.exe")));
    assert_eq!(hub_args(&c), vec!["--background".to_string(), "--restart".to_string(), "sheets".to_string()]);
    assert_eq!(download_page(&c), format!("{DEFAULT_BASE}/hub"));
}

/// «التحديث جاهز» only once the Hub has staged a newer version than the installed one; the site is never asked.
#[test]
fn with_the_hub_the_notice_is_the_staged_update_only() {
    let site = site(vec![("sheets", upd("0.20.9"))], &[], false);
    let d = temp_dir("hub-staged");
    let mut c = cfg(&d, &site.base, "sheets", "0.20.5");
    c.programs_dir = Some(hub_setup(&d, "sheets", "0.20.5"));
    assert_eq!(check(&c), None, "nothing staged: no bar, though the site has 0.20.9");
    stage(c.programs_dir.as_ref().unwrap(), "sheets", "0.20.5");
    assert_eq!(check(&c), None, "staged = installed");
    stage(c.programs_dir.as_ref().unwrap(), "sheets", "0.20.7");
    assert_eq!(check(&c), Some(Notice { version: "0.20.7".into() }));
    assert!(site.seen.lock().unwrap().is_empty(), "the site is not asked while the Hub is installed");
    dismiss(&c, "0.20.7");
    assert_eq!(check(&c), None, "«لاحقاً»");
    stage(c.programs_dir.as_ref().unwrap(), "sheets", "0.20.8");
    assert_eq!(check(&c), Some(Notice { version: "0.20.8".into() }));
    // Another program's stage file in this folder does not count.
    let dir = c.programs_dir.as_ref().unwrap().join("Staged").join("sheets");
    write(&dir, "stage.json", json!({ "product": "write", "version": "0.30.0" }));
    assert_eq!(staged_update(&c), None);
}

static STARTS: Mutex<u32> = Mutex::new(0);
fn fake_start(_: &Config) -> bool {
    *STARTS.lock().unwrap() += 1;
    true
}

/// At start, with an update staged: hand off to the Hub and exit; the same version not again within the guard.
#[test]
fn at_start_a_staged_update_is_handed_to_the_hub_once() {
    let d = temp_dir("hub-start");
    let mut c = cfg(&d, DEFAULT_BASE, "slides", "0.20.2");
    assert!(!restart_into_staged_update_at(&c, 1_000, fake_start), "no Hub");
    let programs = hub_setup(&d, "slides", "0.20.2");
    c.programs_dir = Some(programs.clone());
    let before = *STARTS.lock().unwrap();
    assert!(!restart_into_staged_update_at(&c, 1_000, fake_start), "nothing staged");
    stage(&programs, "slides", "0.20.3");
    assert!(restart_into_staged_update_at(&c, 1_000, fake_start), "staged: hand off and exit");
    assert!(!restart_into_staged_update_at(&c, 1_100, fake_start), "the old version reopened: no loop");
    assert!(restart_into_staged_update_at(&c, 1_000 + START_HANDOFF_GUARD.as_secs() as i64 + 1, fake_start), "after the guard");
    stage(&programs, "slides", "0.20.4");
    assert!(restart_into_staged_update_at(&c, 1_200, fake_start), "a newer staged version");
    assert_eq!(*STARTS.lock().unwrap() - before, 3);
}

/// Help ▸ Check for Updates through the Hub: its answer is a newer stage.json, or a fresh check.json.
#[test]
fn the_hubs_check_answer_is_read_from_its_files() {
    let d = temp_dir("hub-check");
    let mut c = cfg(&d, DEFAULT_BASE, "write", "0.20.5");
    assert_eq!(start_hub_check(&c), Err(HubCheck::NoHub));
    let programs = hub_setup(&d, "write", "0.20.5");
    c.programs_dir = Some(programs.clone());
    write(&programs.join("Hub"), "waraq-package.json", json!({ "version": "0.1.28" }));
    assert_eq!(hub_version(&c).as_deref(), Some("0.1.28"));
    assert_eq!(start_hub_check(&c), Err(HubCheck::OldHub), "--check arrives in 0.1.29");
    let dir = programs.join("Staged").join("write");
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(hub_check_result(&c, 1_000), None, "no answer yet");
    write(&dir, "check.json", json!({ "product": "write", "requested": 900, "finished": 900, "result": "current", "version": null }));
    assert_eq!(hub_check_result(&c, 1_000), None, "an answer to an earlier check");
    write(&dir, "check.json", json!({ "product": "write", "requested": 1_000, "finished": 1_002, "result": "current", "version": null }));
    assert_eq!(hub_check_result(&c, 1_000), Some(HubCheck::Current));
    write(&dir, "check.json", json!({ "product": "write", "finished": 1_002, "result": "error", "message": "offline" }));
    assert_eq!(hub_check_result(&c, 1_000), Some(HubCheck::Failed));
    write(&dir, "check.json", json!({ "product": "write", "finished": 1_002, "result": "installed", "version": "0.20.6" }));
    assert_eq!(hub_check_result(&c, 1_000), Some(HubCheck::Current));
    write(&dir, "check.json", json!({ "product": "sheets", "finished": 1_002, "result": "current" }));
    assert_eq!(hub_check_result(&c, 1_000), None, "another program's answer");
    stage(&programs, "write", "0.20.6");
    assert_eq!(hub_check_result(&c, 1_000), Some(HubCheck::Staged("0.20.6".into())));
}

/// The hand-off starts the Hub's exe (here a stand-in that exits at once) and reports it, so the program closes.
#[cfg(windows)]
#[test]
fn hand_to_hub_starts_the_hub() {
    let d = temp_dir("hub-hand");
    let mut c = cfg(&d, DEFAULT_BASE, "sheets", "0.20.5");
    let programs = hub_setup(&d, "sheets", "0.20.5");
    let windir = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
    fs::copy(windir.join("System32").join("whoami.exe"), programs.join("Hub").join(HUB_EXE)).unwrap();
    c.programs_dir = Some(programs);
    assert!(hand_to_hub(&c));
}

// ---------- the bar ----------

#[cfg(feature = "ui")]
mod bar {
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;
    use crate::ui::{BarAction, Lang, UpdateBar};

    fn no_open(_: &Config) {}

    fn harness(bar: UpdateBar, lang: Lang, out: Arc<Mutex<Vec<BarAction>>>) -> Harness<'static> {
        let bar = Mutex::new(bar);
        Harness::builder().with_size(egui::vec2(900.0, 160.0)).with_context_setup(move |ctx| waraq_egui_kit::fonts::install(ctx, lang)).build_ui(move |ui| {
            let a = bar.lock().unwrap().show_inline(ui, lang);
            out.lock().unwrap().push(a);
        })
    }

    /// A program with only its own (here: egui's) fonts: the bar must not need the kit's named font families.
    #[test]
    fn draws_with_the_programs_own_fonts() {
        let d = temp_dir("bar-ownfonts");
        let bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.3"), Some(Notice { version: "0.20.4".into() })).with_opener(no_open);
        let bar = Mutex::new(bar);
        let mut h = Harness::builder().with_size(egui::vec2(900.0, 160.0)).build_ui(move |ui| {
            let _ = bar.lock().unwrap().show_inline(ui, Lang::En);
        });
        h.run();
        assert!(h.query_by_label("Update now").is_some());
    }

    #[test]
    fn nothing_without_a_notice() {
        let d = temp_dir("bar-none");
        let bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.3"), None);
        let out = Arc::default();
        let mut h = harness(bar, Lang::En, out);
        h.run();
        assert!(h.query_by_label("Later").is_none());
    }

    #[test]
    fn later_is_remembered() {
        let d = temp_dir("bar-later");
        let c = cfg(&d, DEFAULT_BASE, "write", "0.20.3");
        let bar = UpdateBar::with_notice(c.clone(), Some(Notice { version: "0.20.4".into() })).with_opener(no_open);
        let out: Arc<Mutex<Vec<BarAction>>> = Arc::default();
        let mut h = harness(bar, Lang::En, out.clone());
        h.run();
        assert!(h.query_by_label("A new version 0.20.4 is available").is_some());
        h.get_by_label("Later").click();
        h.run();
        assert!(out.lock().unwrap().contains(&BarAction::Later));
        assert!(h.query_by_label("Later").is_none(), "the bar is gone");
        assert_eq!(load_state(&c).dismissed.as_deref(), Some("0.20.4"));
    }

    /// WriteWaraq's shell draws a slot twice a frame: once in a sizing pass to measure it, then where it shows. The
    /// two runs must not clash (egui would paint its "🔥" warning, a glyph the program's fonts lack), and only the run
    /// that shows takes the press.
    #[test]
    fn measured_then_drawn_in_one_frame() {
        let d = temp_dir("bar-measured");
        let c = cfg(&d, DEFAULT_BASE, "write", "0.20.3");
        let bar = UpdateBar::with_notice(c.clone(), Some(Notice { version: "0.20.4".into() })).with_opener(no_open);
        let bar = Mutex::new(bar);
        let out: Arc<Mutex<Vec<BarAction>>> = Arc::default();
        let seen = out.clone();
        let lang = Lang::Ar;
        let mut h = Harness::builder()
            .with_size(egui::vec2(900.0, 200.0))
            .with_context_setup(move |ctx| waraq_egui_kit::fonts::install(ctx, lang))
            .build_ui(move |ui| {
                let room = egui::Rect::from_min_size(egui::pos2(0.0, 100.0), egui::vec2(700.0, 80.0));
                let mut measure = ui.new_child(egui::UiBuilder::new().max_rect(room).sizing_pass().invisible());
                let a = bar.lock().unwrap().show_inline(&mut measure, lang);
                assert_eq!(a, BarAction::None, "the measuring run takes no press");
                let a = bar.lock().unwrap().show_inline(ui, lang);
                seen.lock().unwrap().push(a);
            });
        h.run();
        let later = h.query_all_by_label("لاحقاً").last().expect("the bar shows");
        later.click();
        h.run();
        assert!(out.lock().unwrap().contains(&BarAction::Later));
        assert_eq!(load_state(&c).dismissed.as_deref(), Some("0.20.4"));
    }

    /// A program with its own widgets: `act` does what the bar's buttons do.
    #[test]
    fn act_does_what_the_buttons_do() {
        let d = temp_dir("bar-act");
        let c = cfg(&d, DEFAULT_BASE, "write", "0.20.3");
        let mut bar = UpdateBar::with_notice(c.clone(), Some(Notice { version: "0.20.4".into() })).with_opener(no_open);
        bar.act(BarAction::None);
        assert!(bar.notice().is_some());
        bar.act(BarAction::Later);
        assert_eq!(bar.notice(), None);
        assert_eq!(load_state(&c).dismissed.as_deref(), Some("0.20.4"));
    }

    /// With the Hub: the restart words, and the press is the program's to act on (save, hand to the Hub, close).
    #[test]
    fn with_the_hub_the_bar_asks_for_a_restart() {
        static OPENED: Mutex<u32> = Mutex::new(0);
        fn count(_: &Config) {
            *OPENED.lock().unwrap() += 1;
        }
        let d = temp_dir("bar-restart");
        let c = cfg(&d, DEFAULT_BASE, "sheets", "0.20.5");
        let bar = UpdateBar::with_notice(c.clone(), Some(Notice { version: "0.20.7".into() })).with_hub(true).with_opener(count);
        assert_eq!(bar.primary_action(), BarAction::Restart);
        let out: Arc<Mutex<Vec<BarAction>>> = Arc::default();
        let mut h = harness(bar, Lang::Ar, out.clone());
        h.run();
        assert!(h.query_by_label("التحديث جاهز — أعد تشغيل البرنامج لتثبيته").is_some());
        h.get_by_label("أعد التشغيل الآن").click();
        h.run();
        assert!(out.lock().unwrap().contains(&BarAction::Restart));
        assert_eq!(*OPENED.lock().unwrap(), 0, "no web page, no Hub window: the program saves and hands over");
        assert!(h.query_by_label("لاحقاً").is_some(), "the bar stays until the program closes");
        assert_eq!(load_state(&c).dismissed, None);
    }

    /// The Help check's messages: «جارٍ البحث عن تحديث…» has no button; «لديك أحدث نسخة» goes with «حسناً».
    #[test]
    fn help_check_messages_show_and_go() {
        let d = temp_dir("bar-status");
        let mut bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.5"), None).with_hub(true);
        assert!(!bar.visible());
        bar.set_status(crate::ui::CheckStatus::Checking);
        let shared = Arc::new(Mutex::new(bar));
        let b2 = shared.clone();
        let out: Arc<Mutex<Vec<BarAction>>> = Arc::default();
        let o2 = out.clone();
        let mut h = Harness::builder().with_size(egui::vec2(900.0, 160.0)).with_context_setup(|ctx| waraq_egui_kit::fonts::install(ctx, Lang::Ar)).build_ui(move |ui| {
            let a = b2.lock().unwrap().show_inline(ui, Lang::Ar);
            o2.lock().unwrap().push(a);
        });
        h.run();
        assert!(h.query_by_label("جارٍ البحث عن تحديث…").is_some());
        assert!(h.query_by_label("حسناً").is_none());
        shared.lock().unwrap().set_status(crate::ui::CheckStatus::UpToDate);
        h.run();
        assert!(h.query_by_label("لديك أحدث نسخة").is_some());
        h.get_by_label("حسناً").click();
        h.run();
        assert!(out.lock().unwrap().contains(&BarAction::Dismiss));
        assert!(!shared.lock().unwrap().visible());
    }

    /// Without the Hub, Help's check is the app's own.
    #[test]
    fn without_the_hub_check_now_is_the_apps() {
        let d = temp_dir("bar-nohub-check");
        let mut bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.5"), None).with_hub(false);
        assert!(!bar.check_now(&egui::Context::default()));
        assert_eq!(bar.status(), crate::ui::CheckStatus::Idle);
    }

    /// With the Hub, a program that still sends UpdateNow does not open the Hub or the site.
    #[test]
    fn with_the_hub_update_now_opens_nothing() {
        static OPENED: Mutex<u32> = Mutex::new(0);
        fn count(_: &Config) {
            *OPENED.lock().unwrap() += 1;
        }
        let d = temp_dir("bar-hub-nothing");
        let mut bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.5"), Some(Notice { version: "0.20.6".into() })).with_hub(true).with_opener(count);
        bar.act(BarAction::UpdateNow);
        assert_eq!(*OPENED.lock().unwrap(), 0);
        assert!(bar.notice().is_some());
    }

    #[test]
    fn update_now_opens_the_hub_once() {
        static OPENED: Mutex<u32> = Mutex::new(0);
        fn count(_: &Config) {
            *OPENED.lock().unwrap() += 1;
        }
        let d = temp_dir("bar-update");
        let bar = UpdateBar::with_notice(cfg(&d, DEFAULT_BASE, "write", "0.20.3"), Some(Notice { version: "0.20.4".into() })).with_opener(count);
        let out: Arc<Mutex<Vec<BarAction>>> = Arc::default();
        let mut h = harness(bar, Lang::Ar, out.clone());
        h.run();
        h.get_by_label("حدّث الآن").click();
        h.run();
        assert_eq!(*OPENED.lock().unwrap(), 1);
        assert!(out.lock().unwrap().contains(&BarAction::UpdateNow));
        assert!(h.query_by_label("لاحقاً").is_none());
    }
}
