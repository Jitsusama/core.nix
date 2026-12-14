//! A connection to what listens at a socket whose connect is itself
//! bounded: for an asker that nothing listening there may hold.

use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::net::sockopt::{Timeout, set_socket_timeout};
use rustix::net::{AddressFamily, SocketAddrUnix, SocketType};

/// Connects to what listens at `socket`, giving up once `within`
/// has passed. A listener whose queue is full, as a node's is that
/// stands and takes no connection, holds a connect on Linux for as
/// long as it stays so, and Linux waits there no longer than the
/// socket waits on a send: so that wait is set to what is left of
/// `within` before each try, and stands once connected only until
/// the first write, which sets its own as each write of a bounded
/// asker does. A connect that was interrupted is made again for
/// what is left, never for longer. Elsewhere a full queue refuses a
/// connect at once, and the wait changes nothing.
///
/// # Errors
///
/// As a connect fails, and as timed out
/// ([`io::ErrorKind::TimedOut`]) where `within` ran out first, each
/// said as no node answering at `socket`.
pub(super) fn connected_within(socket: &Path, within: Duration) -> io::Result<UnixStream> {
    connected_by(socket, Instant::now() + within).map_err(|error| {
        let said = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), said)
    })
}

/// As [`connected_within`], giving up at `until`, with the error as
/// the system or the wait gave it.
fn connected_by(socket: &Path, until: Instant) -> io::Result<UnixStream> {
    let end = unconnected()?;
    let listening = SocketAddrUnix::new(socket)?;
    tried_until(
        until,
        |left| Ok(set_socket_timeout(&end, Timeout::Send, Some(left))?),
        || rustix::net::connect(&end, &listening),
    )?;
    Ok(UnixStream::from(end))
}

/// Makes `connect` until it is taken or fails, giving up at `until`:
/// before each try `waits` is told how long is left, which is the
/// longest that try may wait, and a try that was interrupted is
/// made again for what is left then. The one place a connect is
/// bounded and made again.
pub(super) fn tried_until(
    until: Instant,
    waits: impl Fn(Duration) -> io::Result<()>,
    mut connect: impl FnMut() -> Result<(), Errno>,
) -> io::Result<()> {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        waits(left)?;
        match connect() {
            Ok(()) => return Ok(()),
            Err(Errno::INTR) => {}
            Err(Errno::AGAIN) => return Err(io::ErrorKind::TimedOut.into()),
            Err(error) => return Err(error.into()),
        }
    }
}

/// A socket of the kind a node listens on, connected to nothing,
/// that no program this one starts is handed.
#[cfg(target_os = "linux")]
fn unconnected() -> io::Result<OwnedFd> {
    use rustix::net::{SocketFlags, socket_with};

    let kept = SocketFlags::CLOEXEC;
    Ok(socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        kept,
        None,
    )?)
}

/// A socket of the kind a node listens on, connected to nothing,
/// that no program this one starts is handed: marked so once made,
/// where the system takes no such mark as it makes one.
#[cfg(not(target_os = "linux"))]
fn unconnected() -> io::Result<OwnedFd> {
    use rustix::io::{FdFlags, fcntl_setfd};

    let end = rustix::net::socket(AddressFamily::UNIX, SocketType::STREAM, None)?;
    fcntl_setfd(&end, FdFlags::CLOEXEC)?;
    Ok(end)
}
