//! niri's socket: finding the one that draws the desktop, and timing how
//! long niri takes to answer on it, which it does from the same loop that
//! reads input and draws.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::env_dir;

/// niri's socket, as niri names it to the session, or the first one in
/// the runtime directory.
pub fn socket() -> Option<PathBuf> {
    if let Some(s) = std::env::var_os("NIRI_SOCKET") {
        return Some(PathBuf::from(s));
    }
    let dir = env_dir("XDG_RUNTIME_DIR", ".cache");
    // No runtime directory to read holds no niri: the window then says
    // niri didn't answer, rather than that it answered fast.
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            n.starts_with("niri.") && p.extension().is_some_and(|e| e == "sock")
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// The pid of the niri a socket belongs to, which niri writes into its
/// name: `niri.<display>.<pid>.sock`.
fn socket_pid(socket: &Path) -> Option<u32> {
    let name = socket.file_name()?.to_str()?;
    let stem = name.strip_prefix("niri.")?.strip_suffix(".sock")?;
    stem.rsplit_once('.')?.1.parse().ok()
}

/// The niri drawing the desktop: the one answering on the session's socket.
pub fn compositor() -> Option<u32> {
    socket().as_deref().and_then(socket_pid)
}

/// Asks niri its version and times the answer, in milliseconds.
pub fn ask(socket: &Path) -> Option<f64> {
    let at = Instant::now();
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(1)))
        .ok()?;
    stream.write_all(b"\"Version\"\n").ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    line.contains("Ok")
        .then(|| at.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compositor_is_the_niri_its_socket_names() {
        assert_eq!(
            socket_pid(Path::new("/run/user/1000/niri.wayland-1.2005.sock")),
            Some(2005),
            "the pid in niri's socket name was misread"
        );
        assert_eq!(
            socket_pid(Path::new("/run/user/1000/niri.sock")),
            None,
            "a socket naming no pid read as one"
        );
        assert_eq!(
            socket_pid(Path::new("/run/user/1000/other")),
            None,
            "a socket not niri's read as niri's"
        );
    }
}
