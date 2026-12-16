//! Installing a verified package over the program's own folder.
//!
//! Windows lets a running exe or DLL be renamed but not overwritten, so every file the package brings is put in
//! place by renaming the old one to `*.waraq-old` first; any failure renames them all back. The old files are
//! removed by [`cleanup`] at the next start.

use std::{
    fs,
    io::{Read as _, Seek as _},
    path::{Path, PathBuf},
};

const OLD: &str = ".waraq-old";
const NEW: &str = ".waraq-new";
const MAX_UNPACKED: u64 = 4 * 1024 * 1024 * 1024;

/// What [`install`] did.
#[derive(Debug)]
pub struct Installed {
    /// The program's exe, now the new version.
    pub exe: PathBuf,
}

/// Installs `package` (a portable zip, or the program's exe itself) over the program whose exe is `exe`.
/// Only files the package brings are touched. When the package brings no `waraq-package.json`, `version` is
/// written to the one beside the exe (made if missing), so the installed version is not offered again.
pub fn install(package: &Path, exe: &Path, version: &str) -> Result<Installed, String> {
    let dir = exe.parent().ok_or("the program's folder is unknown")?;
    let name = exe.file_name().and_then(|n| n.to_str()).ok_or("the program's name is unknown")?;
    let staging = dir.join(format!("waraq-update{NEW}"));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| format!("the program's folder cannot be written: {e}"))?;
    let result = stage(package, &staging, name).and_then(|files| {
        if !files.iter().any(|f| f.to_str().is_some_and(|f| f.eq_ignore_ascii_case(name))) {
            return Err(format!("the package does not contain {name}"));
        }
        swap(&staging, dir, &files)?;
        if !files.iter().any(|f| f == Path::new("waraq-package.json")) {
            set_package_version(dir, version);
        }
        Ok(Installed { exe: exe.to_path_buf() })
    });
    let _ = fs::remove_dir_all(&staging);
    result
}

/// Puts the package's files into `staging` and lists them.
fn stage(package: &Path, staging: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let mut file = fs::File::open(package).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic).map_err(|e| e.to_string())?;
    file.rewind().map_err(|e| e.to_string())?;
    match &magic {
        b"PK" => unpack(file, staging),
        b"MZ" => {
            fs::copy(package, staging.join(name)).map_err(|e| e.to_string())?;
            Ok(vec![PathBuf::from(name)])
        }
        _ => Err("the package is neither a zip nor a program".to_string()),
    }
}

/// A zip entry's path inside the program's folder, or an error for an absolute or `..` path.
fn safe_path(rel: &str) -> Result<PathBuf, String> {
    if rel.is_empty() || rel.starts_with('/') || rel.contains(':') || rel.split('/').any(|p| p == ".." || p.is_empty()) {
        return Err("the package holds an unsafe path".to_string());
    }
    Ok(rel.split('/').collect())
}

/// Unpacks a zip as the Hub does: a single top folder is stripped.
fn unpack(package: fs::File, to: &Path) -> Result<Vec<PathBuf>, String> {
    let mut zip = zip::ZipArchive::new(package).map_err(|e| e.to_string())?;
    let mut names = Vec::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if !entry.is_dir() {
            let name = entry.name().map_err(|e| e.to_string())?.replace('\\', "/");
            names.push((i, name));
        }
    }
    let top = names
        .first()
        .and_then(|(_, n)| n.split_once('/'))
        .map(|(t, _)| format!("{t}/"))
        .filter(|t| names.iter().all(|(_, n)| n.starts_with(t.as_str())))
        .unwrap_or_default();
    let mut files = Vec::new();
    let mut total = 0u64;
    for (i, name) in names {
        let rel = safe_path(name.get(top.len()..).unwrap_or_default())?;
        let dest = to.join(&rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let size = entry.size();
        total = total.saturating_add(size);
        if total > MAX_UNPACKED {
            return Err("the package is too large".to_string());
        }
        let mut out = fs::File::create(&dest).map_err(|e| e.to_string())?;
        let written = std::io::copy(&mut entry.take(size.saturating_add(1)), &mut out).map_err(|e| e.to_string())?;
        if written != size {
            return Err("the package is damaged".to_string());
        }
        files.push(rel);
    }
    Ok(files)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Sets the old file aside and moves the new one in. `done` records what to undo.
fn replace(new: &Path, target: PathBuf, done: &mut Vec<(PathBuf, bool)>) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let had = target.is_file();
    if had {
        let old = with_suffix(&target, OLD);
        let _ = fs::remove_file(&old);
        fs::rename(&target, &old)?;
    }
    done.push((target.clone(), had));
    fs::rename(new, target)
}

/// Moves `files` from `from` into `dir`, all or nothing.
fn swap(from: &Path, dir: &Path, files: &[PathBuf]) -> Result<(), String> {
    // (target, whether an old file was set aside)
    let mut done: Vec<(PathBuf, bool)> = Vec::new();
    let result = files.iter().try_for_each(|rel| replace(&from.join(rel), dir.join(rel), &mut done));
    let Err(e) = result else { return Ok(()) };
    for (target, had) in done.iter().rev() {
        let _ = fs::remove_file(target);
        if *had {
            let _ = fs::rename(with_suffix(target, OLD), target);
        }
    }
    Err(format!("the update could not be put in place: {e}"))
}

fn set_package_version(dir: &Path, version: &str) {
    let path = dir.join("waraq-package.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_string());
    let Ok(mut v) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) else { return };
    if let Some(o) = v.as_object_mut() {
        o.insert("version".to_string(), version.into());
        let _ = fs::write(path, v.to_string());
    }
}

fn walk(dir: &Path, depth: u32) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if kind.is_file() && name.ends_with(OLD) {
            let _ = fs::remove_file(path);
        } else if kind.is_dir() && name.ends_with(NEW) {
            let _ = fs::remove_dir_all(path);
        } else if kind.is_dir() && depth < 6 {
            walk(&path, depth + 1);
        }
    }
}

/// Removes what an earlier update set aside. Call at program start.
pub fn cleanup(dir: &Path) {
    walk(dir, 0);
}
