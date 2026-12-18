//! A terminal joining a holder: what it types and each size it takes go to
//! the holder, framed, and the program's output comes back as it came.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::Path;

use rustix::termios::{self, OptionalActions, Termios};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;

use super::{Said, Size, viewers};
use crate::hosted_attach::viewer;
use crate::record::Window;

/// The size a terminal that won't say its own is taken to have.
pub(crate) const SIZE_UNSAID: Size = Size { rows: 24, cols: 80 };

/// What a terminal says to its holder first on joining.
struct Opening {
    /// The names of what its viewer draws, said only where it names
    /// some and its holder reads them.
    viewers: Vec<String>,
    /// Its size.
    size: Size,
    /// The window it is, if it can say.
    window: Option<Window>,
}

impl Opening {
    /// What a terminal whose viewer names nothing says first.
    fn unnamed(size: Size, window: Option<Window>) -> Self {
        Self {
            viewers: Vec::new(),
            size,
            window,
        }
    }
}

/// The list a join from this process names its viewer by
/// ([`join_here`]): what its variable has ([`viewer::VARIABLE`]) where
/// the join is its login's `own`, and none where a machine's key asked
/// it, since the variable there is the login's on the machine that
/// holds the session and no word of the viewer that asked.
#[must_use]
pub fn viewer_here(own: bool) -> Option<OsString> {
    own.then(|| std::env::var_os(viewer::VARIABLE)).flatten()
}

/// Joins the holder serving `socket` from this process's own terminal,
/// raw while joined, telling the holder what its viewer draws, the
/// window it is and each size it takes, until the program ends. Its
/// viewer's list is `named` ([`viewer_here`]), or none.
///
/// # Errors
///
/// When its viewer's list breaks its shape ([`viewer::REFUSED`]), before
/// the terminal is made raw or the holder dialled; or as the join fails.
pub async fn join_here(socket: &Path, named: Option<&OsStr>) -> io::Result<()> {
    let viewers = said_to(socket, viewer::named(named)?);
    let window = window_of(|name| std::env::var(name).ok());
    let joined = |sizes| {
        let size = size_here().unwrap_or(SIZE_UNSAID);
        let opening = Opening {
            viewers,
            size,
            window,
        };
        join_as(
            socket,
            opening,
            tokio::io::stdin(),
            tokio::io::stdout(),
            sizes,
        )
    };
    at_this_terminal(joined).await
}

/// Joins a holder elsewhere through `stream` from this terminal until
/// the holder lets go, as [`join_here`] joins one here: the terminal
/// raw, its size said first and again as it changes, and the window
/// it runs in ([`join_through`]). It says no viewer's names, which
/// name files of this machine.
///
/// # Errors
///
/// As [`join_here`] fails once its viewer's list is read.
pub async fn join_through_here(stream: UnixStream) -> io::Result<()> {
    let window = window_of(|name| std::env::var(name).ok());
    let joined = |sizes| {
        let size = size_here().unwrap_or(SIZE_UNSAID);
        let (input, output) = (tokio::io::stdin(), tokio::io::stdout());
        join_through(stream.into_split(), size, window, input, output, sizes)
    };
    at_this_terminal(joined).await
}

/// Runs `joined`, a join given the sizes this terminal comes to have,
/// with the terminal raw from before it starts until it ends.
async fn at_this_terminal<Joined: Future<Output = io::Result<()>>>(
    joined: impl FnOnce(mpsc::UnboundedReceiver<Size>) -> Joined,
) -> io::Result<()> {
    let _raw = Raw::enter()?;
    let (tell, sizes) = mpsc::unbounded_channel();
    let mut changes = signal(SignalKind::window_change())?;
    let watching = async move {
        while changes.recv().await.is_some() {
            if let Some(size) = size_here()
                && tell.send(size).is_err()
            {
                return;
            }
        }
    };
    tokio::select! {
        joined = joined(sizes) => joined,
        () = watching => Ok(()),
    }
}

/// The names of `named` a terminal says to the holder serving `socket`:
/// all of them where the record beside it says its holder reads such
/// names ([`viewers::kept`]), and none where it says no such thing or
/// can't be read, since a holder that doesn't know their frame stops
/// reading the terminal that sent it.
fn said_to(socket: &Path, named: Vec<String>) -> Vec<String> {
    if named.is_empty() {
        return named;
    }
    match viewers::kept(&socket.with_extension("json")) {
        Some(viewers::Kept::Names(_)) => named,
        Some(viewers::Kept::Unsaid) | None => Vec::new(),
    }
}

/// The window a terminal is, from the variables `named` gives, as the
/// harness names it: a kitty window by its id within kitty's socket, and
/// the app id it was opened with where its opener said, in
/// `MYCELIUM_APP_ID`. Other terminals don't say yet.
pub fn window_of(named: impl Fn(&str) -> Option<String>) -> Option<Window> {
    let id = named("KITTY_WINDOW_ID").filter(|id| !id.is_empty())?;
    Some(Window {
        terminal: "kitty".to_owned(),
        id,
        within: named("KITTY_LISTEN_ON").filter(|within| !within.is_empty()),
        app_id: named("MYCELIUM_APP_ID").filter(|app_id| !app_id.is_empty()),
        joined_at: None,
    })
}

/// This process's terminal's size, if it has one that says.
pub(crate) fn size_here() -> Option<Size> {
    let size = termios::tcgetwinsize(io::stdout()).ok()?;
    (size.ws_row > 0 && size.ws_col > 0).then_some(Size {
        rows: size.ws_row,
        cols: size.ws_col,
    })
}

/// This process's terminal in raw mode, so every key goes to the program
/// as typed, back as it was when dropped. Input that isn't a terminal is
/// left as it is.
pub(crate) struct Raw(Option<Termios>);

impl Raw {
    pub(crate) fn enter() -> io::Result<Self> {
        let input = io::stdin();
        if !termios::isatty(&input) {
            return Ok(Self(None));
        }
        let was = termios::tcgetattr(&input)?;
        let mut raw = was.clone();
        raw.make_raw();
        termios::tcsetattr(&input, OptionalActions::Now, &raw)?;
        Ok(Self(Some(was)))
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        if let Some(was) = &self.0 {
            // A terminal gone by now has nothing to give back.
            let _ = termios::tcsetattr(io::stdin(), OptionalActions::Now, was);
        }
    }
}

/// Joins the holder serving `socket` at `size`, as `window` if it is one
/// that says, and as a terminal whose viewer names nothing: what `input`
/// gives is typed into the program, each size from `sizes` is the
/// terminal's new one, and the program's output goes to `output`. It
/// answers once the holder lets it go, which it does when the program
/// ends. Once `input` ends, nothing more is typed, but the program's
/// output still comes. A holder from before holders counted the
/// terminals joined to them has this join marked beside its record
/// for as long as it lasts ([`super::joins`]).
pub async fn join(
    socket: &Path,
    size: Size,
    window: Option<Window>,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
    sizes: mpsc::UnboundedReceiver<Size>,
) -> io::Result<()> {
    join_as(socket, Opening::unnamed(size, window), input, output, sizes).await
}

/// Joins a holder elsewhere through `stream`, what is read of it and
/// what is written to it, as [`join`] joins one here: the stream's far
/// end is piped to the holder ([`super::piped`]), which hears each
/// frame as this says it. The join is marked where the holder is.
///
/// # Errors
///
/// As [`join`] fails.
pub async fn join_through(
    stream: (impl AsyncRead + Unpin, impl AsyncWrite + Unpin),
    size: Size,
    window: Option<Window>,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
    sizes: mpsc::UnboundedReceiver<Size>,
) -> io::Result<()> {
    let opening = Opening::unnamed(size, window);
    said_over(stream, opening, input, output, sizes).await
}

/// Joins the holder serving `socket` as [`join`] does, saying `opening`
/// first: the names its viewer draws ahead of its size, where it says
/// any, since its holder counts a terminal at its first size by the
/// names said until then and passes over any said after.
async fn join_as(
    socket: &Path,
    opening: Opening,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
    sizes: mpsc::UnboundedReceiver<Size>,
) -> io::Result<()> {
    let stream = UnixStream::connect(socket).await?;
    // Kept for as long as this join lives, and let go by the kernel
    // the moment it doesn't, where its holder counts no joins itself.
    let _mark = super::joins::mark(socket);
    said_over(stream.into_split(), opening, input, output, sizes).await
}

/// Says a join to the holder at the far end of `from` and `to`:
/// `opening` first, then what `input` gives and each size from
/// `sizes`, while what the holder shows goes to `output`, until the
/// holder lets go.
async fn said_over(
    (mut from, mut to): (impl AsyncRead + Unpin, impl AsyncWrite + Unpin),
    opening: Opening,
    input: impl AsyncRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    sizes: mpsc::UnboundedReceiver<Size>,
) -> io::Result<()> {
    if !opening.viewers.is_empty() {
        to.write_all(&Said::Viewers(opening.viewers).encode())
            .await?;
    }
    to.write_all(&Said::Size(opening.size).encode()).await?;
    if let Some(window) = opening.window {
        to.write_all(&Said::Window(window).encode()).await?;
    }
    let showing = async {
        match tokio::io::copy(&mut from, &mut output).await {
            // A holder that ends before reading all the terminal said, as
            // a program ending at once leaves it, resets the connection
            // after all it showed, so it has let go all the same.
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
            Err(error) => return Err(error),
        }
        output.flush().await
    };
    tokio::pin!(showing);
    tokio::select! {
        shown = &mut showing => shown,
        // Typing fails only once the holder has gone, and what it showed
        // last may not all be shown yet, so that comes first.
        Err(_) = type_into(&mut to, input, sizes) => showing.await,
    }
}

/// Says what `input` gives and each size from `sizes` to the holder, for
/// as long as the connection lasts. A new size known as keys wait is
/// said first, so a program that reads its size at a key typed after
/// the terminal changed reads the new one.
async fn type_into(
    to: &mut (impl AsyncWrite + Unpin),
    mut input: impl AsyncRead + Unpin,
    mut sizes: mpsc::UnboundedReceiver<Size>,
) -> io::Result<()> {
    let mut buffer = vec![0u8; 4096];
    let mut typed = true;
    let mut resized = true;
    loop {
        tokio::select! {
            // In this order, not one left to chance: sizes are few, so
            // keys never wait long behind them.
            biased;
            size = sizes.recv(), if resized => match size {
                Some(size) => to.write_all(&Said::Size(size).encode()).await?,
                None => resized = false,
            },
            read = input.read(&mut buffer), if typed => match read {
                Ok(0) | Err(_) => typed = false,
                Ok(read) => to.write_all(&Said::Typed(buffer[..read].to_vec()).encode()).await?,
            },
            // Nothing more will be said, and the holder would take a
            // closed connection as leaving, so the connection stays.
            else => std::future::pending::<()>().await,
        }
    }
}

/// Whether joining a hold failed as `error` says because it ended between
/// its socket being found and joined: its socket gone, or no longer
/// answered.
pub fn gone_before_joining(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

/// What attach says once the session held as `id` has ended, with how,
/// where its holder `kept` it.
pub fn ended_line(id: &str, kept: io::Result<Option<super::outcome::Outcome>>) -> String {
    match kept {
        Ok(Some(ended)) => format!(
            "mycelium: the session held as {id} has ended: it {}",
            ended.how()
        ),
        _ => format!("mycelium: the session held as {id} has ended"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kitty_window_says_which_it_is() {
        let kitty = |name: &str| match name {
            "KITTY_WINDOW_ID" => Some("13".to_owned()),
            "KITTY_LISTEN_ON" => Some("unix:@kitty-6753".to_owned()),
            _ => None,
        };
        assert_eq!(
            window_of(kitty),
            Some(Window {
                terminal: "kitty".to_owned(),
                id: "13".to_owned(),
                within: Some("unix:@kitty-6753".to_owned()),
                app_id: None,
                joined_at: None,
            }),
            "its id within kitty's socket, as the harness names it"
        );
        let opened = |name: &str| match name {
            "MYCELIUM_APP_ID" => Some("pi-session.4".to_owned()),
            _ => kitty(name),
        };
        assert_eq!(
            window_of(opened)
                .and_then(|window| window.app_id)
                .as_deref(),
            Some("pi-session.4"),
            "the app id its opener gave its window, so the compositor's list names it"
        );
        assert_eq!(window_of(|_| None), None, "another terminal says nothing");
    }

    #[tokio::test]
    async fn a_holder_ending_before_it_reads_what_was_said_lets_go_all_the_same() {
        let dir = tempfile::tempdir().expect("a folder");
        let socket = dir.path().join("held");
        let listener = tokio::net::UnixListener::bind(&socket).expect("listening");
        let holding = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("joined");
            // Waits for the size the terminal says first, unread, so the
            // connection closes with it unread, as a program ending just
            // as a key is pressed leaves it.
            stream.readable().await.expect("said");
            stream.write_all(b"bye").await.expect("shown");
        });
        let (_tell, sizes) = mpsc::unbounded_channel();
        let mut shown = Vec::new();
        let joined = join(
            &socket,
            SIZE_UNSAID,
            None,
            tokio::io::empty(),
            &mut shown,
            sizes,
        )
        .await;
        holding.await.expect("the holder ran");
        assert!(
            joined.is_ok(),
            "a holder gone is one that let go, not a failure: {joined:?}"
        );
        assert_eq!(shown, b"bye", "what it showed before it went");
    }

    #[tokio::test]
    async fn a_new_size_known_as_a_key_waits_is_said_before_the_key() {
        let dir = tempfile::tempdir().expect("a folder");
        let socket = dir.path().join("held");
        let listener = tokio::net::UnixListener::bind(&socket).expect("listening");
        let wider = Size {
            rows: 40,
            cols: 120,
        };
        // Each join begins with a new size and a key both waiting. An
        // order left to chance says the key first in about half of
        // them, and a program that reads its size at that key reads
        // the one it had.
        for join_number in 1..=32 {
            let (tell, sizes) = mpsc::unbounded_channel();
            tell.send(wider).expect("a new size is told");
            let key = &b"k"[..];
            let joining = join(&socket, SIZE_UNSAID, None, key, tokio::io::sink(), sizes);
            let holding = async {
                let (mut stream, _) = listener.accept().await.expect("joined");
                let mut said = Vec::new();
                while said.len() < 3 {
                    let frame = Said::read(&mut stream).await.expect("a frame is read");
                    said.push(frame.expect("three frames are said"));
                }
                said
            };
            let both = async { tokio::join!(joining, holding) };
            let (joined, said) = tokio::time::timeout(std::time::Duration::from_secs(60), both)
                .await
                .expect("the join says its three frames and is let go");

            assert!(joined.is_ok(), "the holder let it go: {joined:?}");
            assert_eq!(
                said,
                [
                    Said::Size(SIZE_UNSAID),
                    Said::Size(wider),
                    Said::Typed(b"k".to_vec())
                ],
                "join {join_number} said its new size before the key typed"
            );
        }
    }
}
