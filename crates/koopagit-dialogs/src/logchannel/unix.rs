//! The Log channel on Linux and macOS: a Unix socket `log-window.sock` in
//! the settings file's folder, readable by its owner only.

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{ListenError, Stream};

/// `sun_path`'s size: 108 bytes on Linux, 104 on macOS and the BSDs, with
/// room for the ending NUL.
#[cfg(target_os = "linux")]
const SUN_PATH: usize = 108;
#[cfg(not(target_os = "linux"))]
const SUN_PATH: usize = 104;

/// The socket beside `settings`; `None` when its path is too long.
pub(super) fn endpoint(settings: &Path) -> Option<PathBuf> {
    let path = settings.parent()?.join("log-window.sock");
    (path.as_os_str().len() < SUN_PATH).then_some(path)
}

pub(super) fn connect(path: &Path) -> std::io::Result<UnixStream> {
    UnixStream::connect(path)
}

/// Only Windows needs a permission for the window to come forward.
pub(super) fn allow_foreground() {}

pub(super) struct Server {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    /// The socket file's device and inode, so stopping removes only this
    /// server's file and not one a later window made in its place.
    file: (u64, u64),
}

/// The device and inode of the file at `path`.
fn file_id(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(path)
        .ok()
        .map(|m| (m.dev(), m.ino()))
}

impl Server {
    pub(super) fn start(
        path: &Path,
        serve: Arc<dyn Fn(Box<dyn Stream>) + Send + Sync>,
    ) -> Result<Server, ListenError> {
        if path.exists() {
            // A socket that answers belongs to a window that is open; one
            // that does not was left by a window that ended.
            if UnixStream::connect(path).is_ok() {
                return Err(ListenError::Taken);
            }
            let _ = std::fs::remove_file(path);
        }
        let listener = UnixListener::bind(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::AddrInUse => ListenError::Taken,
            _ => ListenError::Unavailable,
        })?;
        if std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).is_err() {
            let _ = std::fs::remove_file(path);
            return Err(ListenError::Unavailable);
        }
        let Some(file) = file_id(path) else {
            return Err(ListenError::Unavailable);
        };
        let stop = Arc::new(AtomicBool::new(false));
        {
            let stop = stop.clone();
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let _ = stream.set_read_timeout(Some(super::ANSWER_TIMEOUT));
                    let serve = serve.clone();
                    std::thread::spawn(move || serve(Box::new(stream)));
                }
            });
        }
        Ok(Server {
            path: path.to_owned(),
            stop,
            file,
        })
    }

    /// Stops accepting and removes the socket file.
    pub(super) fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wakes the accept loop, which then ends.
        if file_id(&self.path) == Some(self.file) {
            let _ = UnixStream::connect(&self.path);
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
