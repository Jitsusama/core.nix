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
//! The token alone picks no joiner. Any machine whose link key is
//! pinned here may ask that command, so one that learnt a token would
//! join in the dialler's place and read what is typed at the window.
//! The window keeps the name of the machine it asked to dial back,
//! the command says first the name its key proved, on a line of its
//! own ahead of the stream, and the window takes the stream of that
//! machine alone: another's is let go unanswered, and it waits on.
//!
//! A token is of one use and dies with its socket: the socket is gone
//! from the folder the moment a connection is taken, or the wait ends
//! with none, so a token said twice, or after its window went, reaches
//! nothing. The socket is the account's alone (mode 0600). A window
//! killed outright leaves its socket in the folder, where nobody
//! waits at it: the next window to wait takes each such one away
//! ([`sweep`]).

use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::net::{UnixListener, UnixStream};
use tokio::time::Instant;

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

/// What a window's socket is named by after its token.
const ENDING: &str = ".back";

/// The longest a machine's name is read as, in bytes, where a stream
/// says which machine's key asked it.
const NAME_MOST: usize = 255;

/// How long a stream that came to a window is waited on to say which
/// machine's key asked it, before it is let go.
const NAMED_WITHIN: Duration = Duration::from_secs(5);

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
    dir.join(format!("{token}{ENDING}"))
}

/// How long a socket has stood before it is one a window may have
/// left: a window binds its socket a moment before it listens there,
/// and one found in that moment refuses a connection as a left one
/// does, so none so new is taken away.
const LEFT_FOR: Duration = Duration::from_secs(60);

/// Takes away each window's socket in `dir` that nobody waits at, as
/// a window killed outright leaves its own: one named as a token's
/// socket is ([`socket`]) that has stood for `left_for` and refuses
/// a connection. One that takes a connection is waited at and is
/// left, its window passing over the look as a stream that named no
/// machine; so is any file it can't tell of, and every file named
/// otherwise.
fn sweep(dir: &Path, left_for: Duration) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let token = name.to_str().and_then(|name| name.strip_suffix(ENDING));
        if !token.is_some_and(is_a_token) {
            continue;
        }
        let stood = entry.metadata().and_then(|file| file.modified());
        let old = stood.is_ok_and(|since| since.elapsed().is_ok_and(|age| age >= left_for));
        let at = entry.path();
        let unwaited = || {
            std::os::unix::net::UnixStream::connect(&at)
                .is_err_and(|error| error.kind() == io::ErrorKind::ConnectionRefused)
        };
        if old && unwaited() {
            let _ = fs::remove_file(at);
        }
    }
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
    /// anyone. The sockets there that no window waits at, and that
    /// have stood [`LEFT_FOR`], are taken away first ([`sweep`]).
    ///
    /// # Errors
    ///
    /// When the folder or the socket can't be made, or the machine
    /// gives nothing to make a token of.
    pub fn bound(dir: &Path) -> io::Result<Self> {
        Self::bound_past(dir, LEFT_FOR)
    }

    /// Waits in `dir` as [`Self::bound`] does, taking away first the
    /// sockets nobody waits at that have stood `left_for`.
    pub(super) fn bound_past(dir: &Path, left_for: Duration) -> io::Result<Self> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        sweep(dir, left_for);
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

    /// The one stream that joins it back, if it comes `within` the
    /// bound: the first that says, on its first line, that the key
    /// of `by` asked it, the machine this window asked to dial back.
    /// One that names another machine, or none in time, is let go
    /// unanswered and the wait goes on. Its socket is gone either
    /// way.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::TimedOut`] when none came, or as the socket
    /// fails.
    pub async fn joined(self, within: Duration, by: &str) -> io::Result<UnixStream> {
        let until = Instant::now() + within;
        loop {
            let Ok(came) = tokio::time::timeout_at(until, self.listener.accept()).await else {
                return Err(io::ErrorKind::TimedOut.into());
            };
            let (mut stream, _) = came?;
            let named = tokio::time::timeout(NAMED_WITHIN.min(within), named(&mut stream));
            if named.await.ok().flatten().as_deref() == Some(by) {
                return Ok(stream);
            }
        }
    }
}

/// The machine `stream` says asked it, on its first line, read a
/// byte at a time so nothing of the stream after it is taken: none
/// where it ends first, runs past [`NAME_MOST`] or is no text.
async fn named(stream: &mut UnixStream) -> Option<String> {
    let mut name = Vec::new();
    loop {
        match stream.read_u8().await.ok()? {
            b'\n' => return String::from_utf8(name).ok(),
            _ if name.len() == NAME_MOST => return None,
            byte => name.push(byte),
        }
    }
}

impl Drop for Awaited {
    fn drop(&mut self) {
        // Gone with the wait, so its token reaches nothing after.
        let _ = fs::remove_file(&self.at);
    }
}

/// Joins back the window that waits by `token` in `dir`, for the
/// machine `from`, whose key asked it: every byte `input` gives goes
/// to it and every byte it says goes to `output`, until either side
/// is over. The window is told `from` first, and lets the stream go
/// unanswered where that isn't the machine it asked.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] for a word shaped as no token,
/// [`io::ErrorKind::NotFound`] where no window waits by it, or when
/// `output` takes no more.
pub async fn back(
    dir: &Path,
    token: &str,
    from: &str,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    if !is_a_token(token) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{token:?} is shaped as no window's token"),
        ));
    }
    let mut stream = match UnixStream::connect(socket(dir, token)).await {
        Ok(stream) => stream,
        // A socket left by a window that died is as one never bound.
        Err(error) if super::attach::gone_before_joining(&error) => {
            return Err(io::Error::new(io::ErrorKind::NotFound, NO_WINDOW));
        }
        Err(error) => return Err(error),
    };
    // A window that went meanwhile is found as the stream is carried.
    let _ = stream.write_all(format!("{from}\n").as_bytes()).await;
    super::piped::between(stream, input, output).await
}
