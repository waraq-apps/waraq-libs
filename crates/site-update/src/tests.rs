#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{
    io::{Read, Write},
    net::TcpListener,
};

use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};

use super::*;

/// The site's real answer for PDF on 16 Dec 2026: it pins the key, the signed text and the encodings.
const REAL_SHA: &str = "c119a5e7b5cddd339abebe50c1a5bb93a1c028ecb71635ff902e40da6c98e1aa";
const REAL_SIG: &str = "ENKUbWdtEdxmWwHlg8Pma1tNbYhHwV4tzZj_i2TKoLMARg43LU-g_uSdWO8qZXNO6h0slm__E7mEeT_I2dgBTQ";

#[test]
fn the_sites_real_signature_verifies_with_the_update_key() {
    verify_signature("pdf", "3.47", REAL_SHA, REAL_SIG, UPDATE_KEY).unwrap();
    assert!(verify_signature("photo", "3.47", REAL_SHA, REAL_SIG, UPDATE_KEY).is_err(), "another product");
    assert!(verify_signature("pdf", "3.48", REAL_SHA, REAL_SIG, UPDATE_KEY).is_err(), "another version");
    assert!(verify_signature("pdf", "3.47", &"0".repeat(64), REAL_SIG, UPDATE_KEY).is_err(), "another file");
    assert!(verify_signature("pdf", "3.47", REAL_SHA, "", UPDATE_KEY).is_err(), "no signature");
}

struct TestKey {
    signing: SigningKey,
    public: String,
}

fn test_key() -> TestKey {
    let signing = SigningKey::from_slice(&[7u8; 32]).unwrap();
    let point = signing.verifying_key().to_encoded_point(false);
    let public = base64::engine::general_purpose::STANDARD.encode(&point.as_bytes()[1..]);
    TestKey { signing, public }
}

fn sha_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn signed(key: &TestKey, product: &str, version: &str, data: &[u8], url: &str) -> SiteUpdate {
    let sha256 = sha_hex(data);
    let sig: Signature = key.signing.sign(format!("waraq-update|{product}|{version}|{sha256}").as_bytes());
    let sig = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sig.to_bytes());
    SiteUpdate { version: version.to_string(), url: url.to_string(), sha256, sig, notes: String::new() }
}

/// A site on this computer that answers every request with `body`.
fn serve(body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    base
}

fn config(dir: &Path, base: &str) -> Config {
    let mut cfg = Config::new("photo", "0.19.0-waraq.6");
    cfg.current = "0.19.0-waraq.6".to_string();
    cfg.api_base = base.to_string();
    cfg.data_dir = dir.join("data");
    cfg.programs_dir = Some(dir.join("programs"));
    cfg
}

#[test]
fn a_waraq_step_is_newer() {
    assert!(is_newer("0.19.0-waraq.7", "0.19.0-waraq.6"));
    assert!(is_newer("0.19.1-waraq.1", "0.19.0-waraq.9"));
    assert!(is_newer("3.47", "3.9"));
    assert!(!is_newer("0.19.0-waraq.6", "0.19.0-waraq.6"));
    assert!(!is_newer("0.19.0-waraq.5", "0.19.0-waraq.6"));
    assert!(!is_newer("", "1.0"));
}

#[test]
fn the_sites_answer_is_read() {
    assert_eq!(parse_answer(r#"{"ok":true,"update":null}"#, "1.0").unwrap(), None);
    let text = r#"{"ok":true,"update":{"version":"2.0","url":"/download/5","sha256":"ab","sig":"cd","size":3,"mandatory":false}}"#;
    let found = parse_answer(text, "1.0").unwrap().unwrap();
    assert_eq!((found.version.as_str(), found.url.as_str()), ("2.0", "/download/5"));
    assert_eq!(parse_answer(text, "2.0").unwrap(), None, "not newer");
    assert!(parse_answer(r#"{"ok":false}"#, "1.0").is_err());
    assert!(parse_answer("<html>", "1.0").is_err());
}

#[test]
fn downloads_only_from_the_site_or_https() {
    let cfg = config(Path::new("x"), "https://waraqapps.com");
    assert_eq!(package_url(&cfg, "/download/5").unwrap(), "https://waraqapps.com/download/5");
    assert!(package_url(&cfg, "https://files.example.org/a.zip").is_ok());
    assert!(package_url(&cfg, "http://example.org/a.zip").is_err());
    assert!(package_url(&cfg, "//example.org/a.zip").is_err());
    assert!(package_url(&cfg, "file:///c:/a.zip").is_err());
}

#[test]
fn a_verified_download_is_kept_and_a_wrong_one_is_not() {
    let tmp = tempfile::tempdir().unwrap();
    let key = test_key();
    let data = b"PK the new version".to_vec();
    let cfg = config(tmp.path(), &serve(data.clone()));
    let dir = tmp.path().join("updates");

    let good = signed(&key, "photo", "0.19.0-waraq.7", &data, "/download/1");
    let path = download(&cfg, &good, &dir, &key.public, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&path).unwrap(), data);
    fs::remove_file(&path).unwrap();

    // Signed for other bytes than the site sends.
    let other = signed(&key, "photo", "0.19.0-waraq.7", b"something else", "/download/1");
    assert!(download(&cfg, &other, &dir, &key.public, &mut |_| {}).is_err());
    // The site's own hash with a signature that does not cover it.
    let mut forged = good.clone();
    forged.sha256 = sha_hex(b"attacker");
    assert!(download(&cfg, &forged, &dir, &key.public, &mut |_| {}).is_err());
    // Signed with a key that is not the release key.
    assert!(download(&cfg, &good, &dir, UPDATE_KEY, &mut |_| {}).is_err());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "nothing is left behind");
}

#[test]
fn the_site_is_asked_and_answers() {
    let tmp = tempfile::tempdir().unwrap();
    let answer = r#"{"ok":true,"update":{"version":"0.19.0-waraq.7","url":"/download/1","sha256":"ab","sig":"cd"}}"#;
    let cfg = config(tmp.path(), &serve(answer.as_bytes().to_vec()));
    assert_eq!(check_site(&cfg).unwrap().unwrap().version, "0.19.0-waraq.7");
}

fn zip_of(path: &Path, files: &[(&str, &str)]) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    for (name, content) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_zip_replaces_only_what_it_brings() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path().join("app");
    fs::create_dir_all(&app).unwrap();
    fs::write(app.join("PhotoWaraq.exe"), "old").unwrap();
    fs::write(app.join("mine.txt"), "the person's own").unwrap();
    fs::write(app.join("waraq-package.json"), r#"{"id":"photo","version":"1.0"}"#).unwrap();
    let package = tmp.path().join("new.zip");
    zip_of(&package, &[("PhotoWaraq/PhotoWaraq.exe", "new"), ("PhotoWaraq/lang/ar.txt", "نص")]);

    install(&package, &app.join("PhotoWaraq.exe"), "2.0").unwrap();
    assert_eq!(fs::read_to_string(app.join("PhotoWaraq.exe")).unwrap(), "new");
    assert_eq!(fs::read_to_string(app.join("lang/ar.txt")).unwrap(), "نص");
    assert_eq!(fs::read_to_string(app.join("mine.txt")).unwrap(), "the person's own");
    assert!(fs::read_to_string(app.join("waraq-package.json")).unwrap().contains(r#""version":"2.0""#));
    fs::remove_file(app.join("waraq-package.json")).unwrap();
    install(&package, &app.join("PhotoWaraq.exe"), "2.1").unwrap();
    assert!(fs::read_to_string(app.join("waraq-package.json")).unwrap().contains(r#""version":"2.1""#), "made when missing");
    cleanup(&app);
    assert!(!app.join("PhotoWaraq.exe.waraq-old").exists());
    assert!(!app.join("waraq-update.waraq-new").exists());
}

#[test]
fn a_bad_package_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path().join("app");
    fs::create_dir_all(&app).unwrap();
    fs::write(app.join("PhotoWaraq.exe"), "old").unwrap();
    let package = tmp.path().join("bad.zip");
    for files in [&[("Other.exe", "new")][..], &[("PhotoWaraq.exe", "new"), ("../out.txt", "x")][..]] {
        zip_of(&package, files);
        assert!(install(&package, &app.join("PhotoWaraq.exe"), "2.0").is_err());
        assert_eq!(fs::read_to_string(app.join("PhotoWaraq.exe")).unwrap(), "old");
    }
    assert!(!tmp.path().join("out.txt").exists());
    fs::write(&package, "not a package").unwrap();
    assert!(install(&package, &app.join("PhotoWaraq.exe"), "2.0").is_err());
}

#[test]
fn a_staged_version_is_seen_and_later_is_remembered() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = config(tmp.path(), "https://waraqapps.com");
    assert_eq!(staged_version(&cfg), None);
    assert!(!on_exit(&cfg), "nothing staged");
    let staged = tmp.path().join("programs/Staged/photo");
    fs::create_dir_all(&staged).unwrap();
    fs::write(staged.join("stage.json"), r#"{"product":"photo","version":"0.19.0-waraq.7"}"#).unwrap();
    assert_eq!(staged_version(&cfg).as_deref(), Some("0.19.0-waraq.7"));
    assert!(!on_exit(&cfg), "no Hub to start");
    assert!(!dismissed(&cfg, "0.19.0-waraq.7"));
    dismiss(&cfg, "0.19.0-waraq.7");
    assert!(dismissed(&cfg, "0.19.0-waraq.7"));
    assert!(!dismissed(&cfg, "0.19.0-waraq.8"));
}

#[cfg(feature = "ui")]
#[test]
fn the_bar_offers_the_right_button() {
    use crate::ui::{Lang, Status, words};
    assert!(words(Lang::Ar, &Status::Idle).is_none());
    let ready = Status::Ready { version: "2.0".into(), package: None };
    assert_eq!(words(Lang::Ar, &ready).unwrap().1, Some("أعد التشغيل الآن"));
    assert_eq!(words(Lang::En, &Status::Checking).unwrap().1, None);
}
