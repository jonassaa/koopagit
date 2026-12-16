//! The channel between Log launches (#177): while a Log window is open, its
//! process listens for the current user, and a later `koopagit log` hands
//! its repository to that window instead of opening a second one.
//!
//! Linux and macOS use a Unix socket beside the settings file; Windows a
//! named pipe named after the settings file's path. Each settings file has
//! its own channel, so tests and separate profiles stay apart.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as sys;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as sys;

/// The first line of every request.
const MAGIC: &[u8] = b"koopagit-log 1\n";
/// The largest request accepted.
pub const MAX_REQUEST: usize = 1 << 20;
/// How long a launch waits for the open window's answer.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
const ACCEPTED: u8 = b'1';
const REFUSED: u8 = b'0';

/// What a launch hands to the open Log window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The repository root.
    pub root: PathBuf,
    /// The launch's command line, with absolute paths and without `/wait`.
    pub args: Vec<OsString>,
}

/// The bytes of one string, when it can travel: on Windows, valid Unicode.
fn os_bytes(s: &std::ffi::OsStr) -> Option<Vec<u8>> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(s.as_bytes().to_vec())
    }
    #[cfg(not(unix))]
    {
        s.to_str().map(|s| s.as_bytes().to_vec())
    }
}

fn os_string(bytes: &[u8]) -> Option<OsString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(std::ffi::OsStr::from_bytes(bytes).to_owned())
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(bytes).ok().map(OsString::from)
    }
}

impl Request {
    /// The request's bytes: the first line, then the root and each argument,
    /// each ended by a NUL, then one more NUL. `None` when a string holds a
    /// NUL or cannot travel, or the request is too large.
    pub fn encode(&self) -> Option<Vec<u8>> {
        let mut out = MAGIC.to_vec();
        for s in
            std::iter::once(self.root.as_os_str()).chain(self.args.iter().map(|a| a.as_os_str()))
        {
            let b = os_bytes(s)?;
            if b.is_empty() || b.contains(&0) {
                return None;
            }
            out.extend_from_slice(&b);
            out.push(0);
        }
        out.push(0);
        (out.len() <= MAX_REQUEST).then_some(out)
    }

    /// Reads a whole request; `None` for anything else.
    pub fn decode(bytes: &[u8]) -> Option<Request> {
        if bytes.len() > MAX_REQUEST {
            return None;
        }
        let body = bytes.strip_prefix(MAGIC)?;
        let body = body.strip_suffix(&[0, 0])?;
        let mut parts = body.split(|&b| b == 0);
        let root = PathBuf::from(os_string(parts.next().filter(|r| !r.is_empty())?)?);
        let args = parts
            .map(|a| (!a.is_empty()).then(|| os_string(a)).flatten())
            .collect::<Option<Vec<_>>>()?;
        Some(Request { root, args })
    }
}

/// Whether `buf` holds a whole request: the bytes after the first line end
/// with an empty string.
fn complete(buf: &[u8]) -> bool {
    match buf.strip_prefix(MAGIC) {
        Some(body) => body.ends_with(&[0, 0]) || body == [0],
        None => false,
    }
}

/// The open window's answer to a launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    /// The window opened the tab; the launch is done.
    Accepted,
    /// The window refused, did not answer in time, or the request could
    /// not be sent.
    Refused,
    /// No Log window is open.
    NoWindow,
}

/// A connection, either side.
trait Stream: Read + Write + Send {}
impl<T: Read + Write + Send> Stream for T {}

/// Hands `req` to the open Log window of the user's settings.
pub fn send(req: &Request) -> Sent {
    match koopagit_core::settings::Settings::default_path() {
        Some(settings) => send_to(&settings, req),
        None => Sent::NoWindow,
    }
}

/// [`send`] for the window of the settings file `settings`.
pub fn send_to(settings: &Path, req: &Request) -> Sent {
    let Some(bytes) = req.encode() else {
        return Sent::Refused;
    };
    let Some(name) = sys::endpoint(settings) else {
        return Sent::NoWindow;
    };
    sys::allow_foreground();
    let mut stream = match sys::connect(&name) {
        Ok(s) => s,
        Err(_) => return Sent::NoWindow,
    };
    // The exchange runs on its own thread, so a window that never answers
    // costs the launch at most `ANSWER_TIMEOUT`.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut answer = [0u8];
        let ok = stream.write_all(&bytes).is_ok()
            && stream.flush().is_ok()
            && stream.read_exact(&mut answer).is_ok()
            && answer[0] == ACCEPTED;
        let _ = tx.send(ok);
    });
    match rx.recv_timeout(ANSWER_TIMEOUT) {
        Ok(true) => Sent::Accepted,
        _ => Sent::Refused,
    }
}

/// Why listening failed.
#[derive(Debug)]
pub enum ListenError {
    /// Another window listens already (it got there first).
    Taken,
    /// There is no channel: no settings path, a path too long for a
    /// socket, or the system refused.
    Unavailable,
}

/// Stops listening when dropped.
pub struct Listener {
    inner: sys::Server,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.inner.stop();
    }
}

/// Listens for launches on the channel of the user's settings. Each
/// request is passed to `on_request` on a thread of the channel, and its
/// answer (true: accepted) goes back to the launch.
pub fn listen(
    on_request: impl Fn(Request) -> bool + Send + Sync + 'static,
) -> Result<Listener, ListenError> {
    let settings =
        koopagit_core::settings::Settings::default_path().ok_or(ListenError::Unavailable)?;
    listen_at(&settings, on_request)
}

/// [`listen`] on the channel of the settings file `settings`.
pub fn listen_at(
    settings: &Path,
    on_request: impl Fn(Request) -> bool + Send + Sync + 'static,
) -> Result<Listener, ListenError> {
    let name = sys::endpoint(settings).ok_or(ListenError::Unavailable)?;
    let handler: Arc<dyn Fn(Request) -> bool + Send + Sync> = Arc::new(on_request);
    let inner = sys::Server::start(&name, Arc::new(move |s| serve(s, &*handler)))?;
    Ok(Listener { inner })
}

/// Answers one connection: reads a request, asks `handler`, writes the
/// answer.
fn serve(mut stream: Box<dyn Stream>, handler: &(dyn Fn(Request) -> bool + Send + Sync)) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    while !complete(&buf) && buf.len() <= MAX_REQUEST {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let ok = complete(&buf) && Request::decode(&buf).is_some_and(handler);
    let _ = stream.write_all(&[if ok { ACCEPTED } else { REFUSED }]);
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn request() -> Request {
        Request {
            root: PathBuf::from("/src/koopagit"),
            args: vec!["/command:log".into(), "/path:/src/koopagit/a b".into()],
        }
    }

    #[test]
    fn a_request_round_trips() {
        let bytes = request().encode().unwrap();
        assert!(bytes.starts_with(b"koopagit-log 1\n/src/koopagit\0/command:log\0"));
        assert!(complete(&bytes));
        assert_eq!(Request::decode(&bytes), Some(request()));
        let bare = Request {
            root: "/r".into(),
            args: Vec::new(),
        };
        assert_eq!(Request::decode(&bare.encode().unwrap()), Some(bare));
    }

    #[test]
    fn anything_else_is_refused() {
        let good = request().encode().unwrap();
        let mut wrong_version = good.clone();
        wrong_version[13] = b'2';
        assert_eq!(Request::decode(&wrong_version), None, "another version");
        assert_eq!(
            Request::decode(&good[..good.len() - 1]),
            None,
            "a missing NUL"
        );
        assert!(!complete(&good[..good.len() - 1]));
        let mut big = request();
        big.args.push("x".repeat(MAX_REQUEST).into());
        assert_eq!(big.encode(), None, "an oversized request");
        let mut oversized = good.clone();
        oversized.splice(MAGIC.len()..MAGIC.len(), vec![b'x'; MAX_REQUEST]);
        assert_eq!(Request::decode(&oversized), None);
        assert_eq!(Request::decode(b"koopagit-log 1\n\0\0"), None, "no root");
    }

    #[test]
    fn a_listener_receives_a_sent_request() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.ini");
        assert_eq!(send_to(&settings, &request()), Sent::NoWindow);
        let got = Arc::new(Mutex::new(Vec::new()));
        let listener = {
            let got = got.clone();
            listen_at(&settings, move |r| {
                let accept = r.args.len() == 2;
                got.lock().unwrap().push(r);
                accept
            })
            .unwrap()
        };
        assert!(
            matches!(listen_at(&settings, |_| true), Err(ListenError::Taken)),
            "a second window does not listen"
        );
        assert_eq!(send_to(&settings, &request()), Sent::Accepted);
        let mut other = request();
        other.args.pop();
        assert_eq!(send_to(&settings, &other), Sent::Refused);
        assert_eq!(*got.lock().unwrap(), [request(), other]);
        drop(listener);
        #[cfg(unix)]
        assert!(
            !dir.path().join("log-window.sock").exists(),
            "a dropped listener removes its socket file"
        );
        assert_eq!(send_to(&settings, &request()), Sent::NoWindow);
    }

    /// Leaves a stale socket file at `path`, as a window that ended without
    /// removing it does. Dropping the listener is not enough: another test may
    /// be starting a process, and the child holds a copy of the socket until it
    /// runs its program. So this waits until the socket stops answering.
    #[cfg(unix)]
    fn make_stale_socket(path: &Path) {
        drop(std::os::unix::net::UnixListener::bind(path).unwrap());
        let start = std::time::Instant::now();
        while std::os::unix::net::UnixStream::connect(path).is_ok() {
            assert!(
                start.elapsed() < ANSWER_TIMEOUT,
                "the stale socket at {path:?} still answers after {ANSWER_TIMEOUT:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_stale_socket_file_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.ini");
        let sock = dir.path().join("log-window.sock");
        // A window that ended without removing its socket.
        make_stale_socket(&sock);
        assert!(sock.exists());
        assert_eq!(send_to(&settings, &request()), Sent::NoWindow);
        let _listener = listen_at(&settings, |_| true).unwrap();
        assert_eq!(send_to(&settings, &request()), Sent::Accepted);
        // A stopped server whose file another window replaced leaves that
        // file alone.
        let other = dir.path().join("other");
        std::fs::create_dir(&other).unwrap();
        let other_settings = other.join("settings.ini");
        let replaced = listen_at(&other_settings, |_| true).unwrap();
        let other_sock = other.join("log-window.sock");
        std::fs::remove_file(&other_sock).unwrap();
        let newer = listen_at(&other_settings, |_| true).unwrap();
        drop(replaced);
        assert!(other_sock.exists(), "the newer window's socket stays");
        assert_eq!(send_to(&other_settings, &request()), Sent::Accepted);
        drop(newer);
        assert!(!other_sock.exists());
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&sock).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
