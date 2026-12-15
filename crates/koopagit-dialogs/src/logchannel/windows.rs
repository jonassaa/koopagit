//! The Log channel on Windows: a named pipe named after the settings file,
//! which only its first creator owns and which refuses remote clients.

use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{FromRawHandle, RawHandle};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GetLastError, HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};

use super::{ListenError, Stream};

/// `\\.\pipe\koopagit-log-window-<id>`: `<id>` is the first 16 hex digits
/// of the SHA-256 of the settings file's path.
pub(super) fn endpoint(settings: &Path) -> Option<PathBuf> {
    let digest = Sha256::digest(settings.as_os_str().as_encoded_bytes());
    let id: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    Some(PathBuf::from(format!(r"\\.\pipe\koopagit-log-window-{id}")))
}

pub(super) fn connect(name: &Path) -> std::io::Result<File> {
    let deadline = std::time::Instant::now() + super::ANSWER_TIMEOUT;
    loop {
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
        {
            // Every instance is busy: the window makes the next one soon.
            Err(e)
                if e.raw_os_error() == Some(ERROR_PIPE_BUSY as i32)
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            r => return r,
        }
    }
}

/// Lets the open window take the foreground when it gets the tab.
pub(super) fn allow_foreground() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    // SAFETY: no pointers; the call only grants a right.
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
    }
}

/// One pipe instance; `first` claims the name.
fn instance(name: &[u16], first: bool) -> Result<HANDLE, ListenError> {
    let flags = PIPE_ACCESS_DUPLEX
        | if first {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            0
        };
    // SAFETY: `name` is NUL-ended; a null security pointer is the default
    // security (the creating user, administrators and the system).
    let h = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            flags,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            4096,
            4096,
            0,
            std::ptr::null(),
        )
    };
    if h == INVALID_HANDLE_VALUE {
        // SAFETY: reads the calling thread's last error.
        let err = unsafe { GetLastError() };
        return Err(if err == ERROR_ACCESS_DENIED {
            ListenError::Taken
        } else {
            ListenError::Unavailable
        });
    }
    Ok(h)
}

pub(super) struct Server {
    name: PathBuf,
    stop: Arc<AtomicBool>,
}

impl Server {
    pub(super) fn start(
        name: &Path,
        serve: Arc<dyn Fn(Box<dyn Stream>) + Send + Sync>,
    ) -> Result<Server, ListenError> {
        let wide: Vec<u16> = name.as_os_str().encode_wide().chain([0]).collect();
        let first = instance(&wide, true)? as usize;
        let stop = Arc::new(AtomicBool::new(false));
        {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let mut next = first as HANDLE;
                loop {
                    let h = next;
                    // SAFETY: `h` is a pipe instance this loop owns.
                    let connected = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) } != 0
                        // SAFETY: reads the calling thread's last error.
                        || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
                    if stop.load(Ordering::SeqCst) {
                        // SAFETY: `h` is owned here and not used again.
                        unsafe { CloseHandle(h) };
                        break;
                    }
                    // The next client gets a new instance while this one is
                    // answered.
                    next = match instance(&wide, false) {
                        Ok(n) => n,
                        Err(_) => {
                            // SAFETY: `h` is owned here and not used again.
                            unsafe { CloseHandle(h) };
                            break;
                        }
                    };
                    if !connected {
                        // SAFETY: `h` is owned here and not used again.
                        unsafe { CloseHandle(h) };
                        continue;
                    }
                    // SAFETY: the handle is owned by the `File` from here on.
                    let file = unsafe { File::from_raw_handle(h as RawHandle) };
                    let serve = serve.clone();
                    std::thread::spawn(move || serve(Box::new(file)));
                }
            });
        }
        Ok(Server {
            name: name.to_owned(),
            stop,
        })
    }

    /// Stops accepting; the pipe goes once its last instance is closed.
    pub(super) fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wakes the accept loop, which then ends.
        let _ = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.name);
    }
}
