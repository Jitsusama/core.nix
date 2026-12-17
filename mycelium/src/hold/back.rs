//! The window's end of a join dialled back. A window on a machine
//! whose link another machine dialled can dial nothing itself, so it
//! waits: it binds a socket of its own under a token nobody else
//! knows, has its node ask the link's dialler to join it back, and
//! takes the one connection that comes to that socket as its stream
//! to the holder ([`super::attach::join_through`]).
//!
//! What the dialler runs here, by its link key, is the other half:
//! `mycelium attach --back TOKEN`, which carries its input to that
//! socket and what the window says back out, reading neither.
//!
//! A token is of one use and dies with its socket: the socket is gone
//! from the folder the moment a connection is taken, or the wait ends
//! with none, so a token said twice, or after its window went, reaches
//! nothing. The socket is the account's alone (mode 0600).

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{UnixListener, UnixStream};

/// Whether `word` is shaped as a token a window waits by: sixteen
/// digits of lower-case hex, so it names nothing outside the folder
/// and reads as one plain word wherever it is said.
#[must_use]
pub fn is_a_token(word: &str) -> bool {
    let _ = word;
    false
}

/// The socket a window waits at by `token` in `dir`.
#[must_use]
pub fn socket(dir: &Path, token: &str) -> PathBuf {
    dir.join(format!("{token}.back"))
}

/// A window waiting to be joined back, for as long as this is kept.
pub struct Awaited {
    /// What names it to whoever joins it back.
    token: String,
    /// Its socket, gone once this is.
    at: PathBuf,
    /// Where the one connection comes.
    listener: UnixListener,
}

impl Awaited {
    /// Waits in `dir`, made if it isn't there, under a token made new.
    ///
    /// # Errors
    ///
    /// When the folder or the socket can't be made, or the machine
    /// gives nothing to make a token of.
    pub fn bound(dir: &Path) -> io::Result<Self> {
        let _ = dir;
        Err(io::Error::other("a window's wait isn't written yet"))
    }

    /// The token it waits by.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The one connection that joins it back, if it comes `within`
    /// the bound. Its socket is gone either way.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::TimedOut`] when none came, or as the socket
    /// fails.
    pub async fn joined(self, within: Duration) -> io::Result<UnixStream> {
        let _ = (within, &self.listener, &self.at);
        Err(io::Error::other("a window's wait isn't written yet"))
    }
}

/// Joins back the window that waits by `token` in `dir`: every byte
/// `input` gives goes to it and every byte it says goes to `output`,
/// until either side is over.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] for a word shaped as no token,
/// [`io::ErrorKind::NotFound`] where no window waits by it, or when
/// `output` takes no more.
pub async fn back(
    dir: &Path,
    token: &str,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let _ = (dir, token, input, output);
    Err(io::Error::other("a join dialled back isn't written yet"))
}
