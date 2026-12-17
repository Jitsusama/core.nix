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

use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{UnixListener, UnixStream};

/// Whether `word` is shaped as a token a window waits by: sixteen
/// digits of lower-case hex, so it names nothing outside the folder
/// and reads as one plain word wherever it is said.
#[must_use]
pub fn is_a_token(word: &str) -> bool {
    word.len() == TOKEN_DIGITS
        && word
            .bytes()
            .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
}

/// How many digits a token has.
const TOKEN_DIGITS: usize = 16;

/// What a token no window waits by is refused with.
const NO_WINDOW: &str =
    "no window waits by that token: join by the token of a window that waits now";

/// A token made new, of what the machine gives that nobody can guess.
fn new_token() -> io::Result<String> {
    let mut seed = [0; 32];
    fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
    Ok(blake3::hash(&seed).to_hex()[..TOKEN_DIGITS].to_owned())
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
    /// Its socket is the account's alone before the token is told to
    /// anyone.
    ///
    /// # Errors
    ///
    /// When the folder or the socket can't be made, or the machine
    /// gives nothing to make a token of.
    pub fn bound(dir: &Path) -> io::Result<Self> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        let token = new_token()?;
        let at = socket(dir, &token);
        let listener = UnixListener::bind(&at)?;
        let waiting = Self {
            token,
            at,
            listener,
        };
        fs::set_permissions(&waiting.at, fs::Permissions::from_mode(0o600))?;
        Ok(waiting)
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
        match tokio::time::timeout(within, self.listener.accept()).await {
            Ok(joined) => joined.map(|(stream, _)| stream),
            Err(_) => Err(io::ErrorKind::TimedOut.into()),
        }
    }
}

impl Drop for Awaited {
    fn drop(&mut self) {
        // Gone with the wait, so its token reaches nothing after.
        let _ = fs::remove_file(&self.at);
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
    if !is_a_token(token) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{token:?} is shaped as no window's token"),
        ));
    }
    let stream = match UnixStream::connect(socket(dir, token)).await {
        Ok(stream) => stream,
        // A socket left by a window that died is as one never bound.
        Err(error) if super::attach::gone_before_joining(&error) => {
            return Err(io::Error::new(io::ErrorKind::NotFound, NO_WINDOW));
        }
        Err(error) => return Err(error),
    };
    super::piped::between(stream, input, output).await
}
