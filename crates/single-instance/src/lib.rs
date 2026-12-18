//! One running instance per program. Opening a file while the program runs hands the path to the running instance,
//! which focuses the window that already shows it, or opens it; the second process exits.
//!
//! ```ignore
//! let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
//! let instance = match waraq_single_instance::claim("writewaraq", &files) {
//!     Launch::Forwarded => return,                 // the running window has the files
//!     Launch::Primary(instance) => Some(instance), // the first one: serve later launches
//!     Launch::Alone => None,                       // the first one does not answer: open normally
//! };
//! // at start, with the egui context:    instance.set_waker(move || ctx.request_repaint());
//! // every frame:
//! for files in instance.poll() {
//!     for file in files {
//!         match waraq_single_instance::position_of(open_paths.iter(), &file) {
//!             Some(at) => focus_document(at),
//!             None => open(file),
//!         }
//!     }
//!     waraq_single_instance::bring_to_front(hwnd); // restores a minimised window
//! }
//! ```
//!
//! The lock and the address live under the user's own local data folder, so each user and terminal session has its
//! own instance. The address is a loopback port guarded by a token written in that folder.

use std::collections::hash_map::RandomState;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
mod win;

/// How long a launch looks for the first instance's address.
const FIND: Duration = Duration::from_secs(2);
/// How long a running first instance has to take a request before the launch opens the file itself.
const TAKE: Duration = Duration::from_millis(1800);
/// The same while the first instance is still starting and has not polled yet.
const TAKE_STARTING: Duration = Duration::from_secs(30);

/// What this launch is.
#[derive(Debug)]
pub enum Launch {
    /// The first instance: open the files and serve later launches with [`Instance::poll`].
    Primary(Instance),
    /// The running instance took the files: exit.
    Forwarded,
    /// The running instance did not answer: open the files as if there were no other.
    Alone,
}

struct Request {
    id: u64,
    files: Vec<PathBuf>,
    taken: Sender<()>,
}

#[derive(Default)]
struct Shared {
    queue: Vec<Request>,
    next: u64,
    polled: bool,
    waker: Option<Box<dyn Fn() + Send>>,
}

/// The first instance. Keep it for the life of the program.
pub struct Instance {
    shared: Arc<Mutex<Shared>>,
    _lock: File,
}

impl std::fmt::Debug for Instance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Instance")
    }
}

fn locked(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Instance {
    /// The files later launches asked for, oldest first, one list per launch (empty for a launch without files).
    pub fn poll(&self) -> Vec<Vec<PathBuf>> {
        let requests = {
            let mut shared = locked(&self.shared);
            shared.polled = true;
            std::mem::take(&mut shared.queue)
        };
        requests
            .into_iter()
            .map(|request| {
                let _ = request.taken.send(());
                request.files
            })
            .collect()
    }

    /// `wake` is called from another thread when a request arrives, so an idle program polls.
    pub fn set_waker(&self, wake: impl Fn() + Send + 'static) {
        let mut shared = locked(&self.shared);
        if !shared.queue.is_empty() {
            wake();
        }
        shared.waker = Some(Box::new(wake));
    }
}

/// Makes this launch the first instance of `app`, or hands `files` to the one running.
pub fn claim(app: &str, files: &[PathBuf]) -> Launch {
    let Some(dir) = folder() else { return Launch::Alone };
    let lock_path = dir.join(format!("{app}.lock"));
    let address = dir.join(format!("{app}.address"));
    let files: Vec<PathBuf> = files.iter().map(|file| normalize(file)).collect();
    let deadline = Instant::now() + FIND;
    loop {
        let Ok(lock) = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&lock_path) else { return Launch::Alone };
        if lock.try_lock().is_ok() {
            return match serve(lock, &address) {
                Some(instance) => Launch::Primary(instance),
                None => Launch::Alone,
            };
        }
        match forward(&address, &files) {
            Some(true) => return Launch::Forwarded,
            Some(false) => return Launch::Alone,
            // Not listening yet (launched together), or a stale address: look again.
            None if Instant::now() < deadline => thread::sleep(Duration::from_millis(40)),
            None => return Launch::Alone,
        }
    }
}

fn folder() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_RUNTIME_DIR"))
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)?;
    let session: String = std::env::var("SESSIONNAME").unwrap_or_default().chars().filter(char::is_ascii_alphanumeric).collect();
    let dir = base.join("Waraq").join("instances").join(if session.is_empty() { "session".to_owned() } else { session });
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn serve(lock: File, address: &Path) -> Option<Instance> {
    let _ = fs::remove_file(address);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let token = format!("{:016x}{:016x}", RandomState::new().build_hasher().finish(), RandomState::new().build_hasher().finish());
    let shared = Arc::new(Mutex::new(Shared::default()));
    let theirs = shared.clone();
    let expected = token.clone();
    thread::Builder::new()
        .name("waraq-single-instance".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, expected) = (theirs.clone(), expected.clone());
                thread::spawn(move || answer(stream, &shared, &expected));
            }
        })
        .ok()?;
    let temporary = address.with_extension("tmp");
    fs::write(&temporary, format!("{port}\n{token}\n{}\n", std::process::id())).ok()?;
    fs::rename(&temporary, address).ok()?;
    Some(Instance { shared, _lock: lock })
}

fn answer(mut stream: TcpStream, shared: &Mutex<Shared>, token: &str) {
    let _ = stream.set_read_timeout(Some(FIND));
    let Ok(copy) = stream.try_clone() else { return };
    let mut lines = BufReader::new(copy).lines();
    if lines.next().and_then(Result::ok).as_deref() != Some(token) {
        return;
    }
    let mut files = Vec::new();
    loop {
        match lines.next() {
            Some(Ok(line)) if line.is_empty() => break,
            Some(Ok(line)) => files.push(PathBuf::from(line)),
            _ => return,
        }
    }
    let (taken, wait) = channel();
    let polled = locked(shared).polled;
    if writeln!(stream, "{}", if polled { "running" } else { "starting" }).is_err() {
        return;
    }
    let id;
    {
        let mut shared = locked(shared);
        shared.next += 1;
        id = shared.next;
        shared.queue.push(Request { id, files, taken });
        if let Some(wake) = &shared.waker {
            wake();
        }
    }
    if wait.recv_timeout(if polled { TAKE } else { TAKE_STARTING }).is_err() {
        // Take the request back, unless a poll has it already: exactly one side opens the files.
        let mut shared = locked(shared);
        if let Some(at) = shared.queue.iter().position(|request| request.id == id) {
            shared.queue.remove(at);
            let _ = writeln!(stream, "busy");
            return;
        }
    }
    let _ = writeln!(stream, "ok");
}

/// `Some(true)` when the first instance took `files`, `Some(false)` when it is there and does not, `None` when it
/// cannot be reached yet.
fn forward(address: &Path, files: &[PathBuf]) -> Option<bool> {
    let text = fs::read_to_string(address).ok()?;
    let mut parts = text.lines();
    let port: u16 = parts.next()?.parse().ok()?;
    let token = parts.next()?;
    let pid: u32 = parts.next()?.parse().ok()?;
    let to = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&to, Duration::from_millis(500)).ok()?;
    // This launch was just started by the user, so it may hand its right to take the foreground to the first one.
    allow_foreground(pid);
    let mut message = format!("{token}\n");
    for file in files {
        message.push_str(&file.to_string_lossy());
        message.push('\n');
    }
    message.push('\n');
    stream.write_all(message.as_bytes()).ok()?;
    stream.set_read_timeout(Some(FIND)).ok()?;
    let mut replies = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    replies.read_line(&mut line).ok()?;
    let wait = match line.trim() {
        "running" => TAKE + Duration::from_secs(1),
        "starting" => TAKE_STARTING + Duration::from_secs(1),
        _ => return None,
    };
    stream.set_read_timeout(Some(wait)).ok()?;
    line.clear();
    Some(replies.read_line(&mut line).is_ok() && line.trim() == "ok")
}

fn allow_foreground(pid: u32) {
    #[cfg(windows)]
    win::allow_foreground(pid);
    #[cfg(not(windows))]
    let _ = pid;
}

/// Restores the window `hwnd` if minimised and brings it to the front. Does nothing off Windows.
pub fn bring_to_front(hwnd: isize) {
    #[cfg(windows)]
    win::bring_to_front(hwnd);
    #[cfg(not(windows))]
    let _ = hwnd;
}

/// The full path of `file`, with links and 8.3 names resolved where the file exists.
#[must_use]
pub fn normalize(file: &Path) -> PathBuf {
    let full = fs::canonicalize(file).or_else(|_| std::path::absolute(file)).unwrap_or_else(|_| file.to_path_buf());
    let text = full.to_string_lossy();
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{share}"))
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        PathBuf::from(local)
    } else {
        full
    }
}

/// What two names of one file share: the normalised path, without case on Windows.
#[must_use]
pub fn key(file: &Path) -> String {
    let text = normalize(file).to_string_lossy().into_owned();
    if cfg!(windows) { text.to_lowercase() } else { text }
}

/// Where `file` is among the `open` documents' paths.
pub fn position_of<P: AsRef<Path>>(open: impl IntoIterator<Item = P>, file: &Path) -> Option<usize> {
    let wanted = key(file);
    open.into_iter().position(|path| key(path.as_ref()) == wanted)
}
