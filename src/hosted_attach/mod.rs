//! A terminal joining a conversation a pi host holds among many: what it
//! types and each size it takes go to the host's socket as JSON lines, and
//! the screen's output comes back the same way. The conversation's screen
//! lives in the host, so leaving only detaches this terminal; the host
//! lets it go once the conversation closes. The host may ask it to edit a
//! draft in this terminal's own editor, for pi's Ctrl+G, or to suspend,
//! for pi's Ctrl+Z, after which it joins again once continued. A host about
//! to restart says so first, and the terminal keeps its screen and joins
//! the same conversation again once the host is back.
//!
//! A conversation the host runs in a child process of its own is joined
//! there: the host names the child's socket, and the terminal attaches to
//! it, so the host's restarts and its one thread leave the terminal be.
//! A child that can't be joined is joined through the host, as an older
//! host joins every one, and a child that ends is joined again through
//! the host, which starts or names it again. A viewer that wraps this
//! command names what it can do besides, which each join says after the
//! terminal's own ([`viewer`]).
//!
//! The host's socket is `pi-host/<key>.sock` in the login's runtime
//! folder, its key `<realm>-attended` or `<realm>-background`, its
//! children's `pi-host/<key>.d/<slot>.sock`, and its frames are the
//! harness's host socket's, version 1.

mod here;
pub mod viewer;

use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;

pub use here::{DIRECT, FEATURES, Here, Tty};

use crate::hold::Size;
use crate::hold::attach::{SIZE_UNSAID, size_here};

/// The longest frame either end sends, past which the connection is
/// broken rather than read.
const LONGEST_FRAME: usize = 1024 * 1024;

/// The most rows or columns the host takes.
const LARGEST_SIDE: u16 = 1000;

/// The bits of a folder's mode that let its group or anyone else write
/// in it.
const WRITABLE_BY_OTHERS: u32 = 0o022;

/// What a terminal is given back as it leaves: its keys, pastes, mouse and
/// focus reports as a fresh one has them, its cursor shown and its main
/// screen, whatever the screen it showed asked for.
const LEFT: &str = "\x1b[<u\x1b[?2004l\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1004l\
                    \x1b[?1006l\x1b[?25h\x1b[?1049l";

/// What a terminal shows on its last row while its host restarts, the
/// rest of the screen kept as it was until the host draws it again.
const RESTARTING: &str = "\x1b7\x1b[999;1H\x1b[2K pi is restarting; joining again\x1b8";

/// How long, and how often, a terminal tries to join its conversation
/// again before it leaves as though the host had gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patience {
    /// The wait between one try and the next.
    pub every: Duration,
    /// How long it goes on trying.
    pub within: Duration,
    /// How long a terminal told of a restart keeps what is typed and each
    /// size it takes for the next host, before it takes the host as
    /// staying after all and sends them to it.
    pub hold: Duration,
}

/// How long a host takes to restart with room to spare: it stops once
/// every conversation is idle, and starts again as a service.
pub const RESTART_PATIENCE: Patience = Patience {
    every: Duration::from_millis(500),
    within: Duration::from_secs(120),
    hold: Duration::from_secs(30),
};

/// How long a terminal's first join waits for the host to answer it before
/// leaving unanswered, which exits as a gone host does, so whatever started
/// it looks again. A host that takes the connection and never answers would
/// otherwise hold the window blank for good, as six were for over two hours.
pub const ANSWER_PATIENCE: Duration = Duration::from_secs(20);

/// How long a child the host has named, and just found answering, has to
/// answer a terminal joining it directly before the terminal joins through
/// the host instead, so a child that hangs after the host's look can't use
/// up the whole join's patience.
const CHILD_ANSWER_PATIENCE: Duration = Duration::from_secs(2);

/// What the host says as it lets a viewer go because the conversation went
/// back to plain pi, as a release sends it: its words exactly, as the
/// harness's viewer terminal says them, since nothing else marks a release.
const RELEASED_SAYS: &str = "Conversation released";

/// How a joined terminal stopped showing the conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    /// The host let it go, saying why: the conversation closed, or this
    /// terminal fell too far behind.
    Detached(String),
    /// The host let the conversation go back to plain pi, as a release
    /// does, so this window may carry on as that pi.
    Released,
    /// The host's end of the connection closed without saying.
    Gone,
    /// No host could be reached, or its connection broke: its socket is
    /// missing, nobody accepts on it, or the connection was reset or its
    /// pipe broken, before the join was heard or as the conversation was
    /// shown, as for a host stopping, stopped and not yet back, or dying.
    Unreachable,
    /// The host took a first join's connection but didn't answer it within
    /// this long, so the join let it go.
    Unanswered(Duration),
    /// The host let it go to suspend, as pi's Ctrl+Z asks, to join again
    /// once continued.
    Suspended,
    /// The host said it was restarting, then closed, to be joined again
    /// once it is back.
    Restarting,
}

impl Left {
    /// The code `mycelium attach --host` exits with, having left so:
    /// [`RELEASED`](crate::hold::holder::RELEASED) for a release, so the
    /// window carries on as plain pi, [`GONE`](crate::hold::holder::GONE)
    /// for a host gone past its patience, one that never answered, or one
    /// that couldn't be reached, so the window waits for it, and 0 for any
    /// other leaving, which closes it.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Released => crate::hold::holder::RELEASED,
            Self::Gone | Self::Unanswered(_) | Self::Unreachable => crate::hold::holder::GONE,
            Self::Detached(_) | Self::Suspended | Self::Restarting => 0,
        }
    }
}

/// The socket of the host `key` names in `realm`, in the runtime folder
/// `runtime`, refusing a key of another realm or of no kind a host is.
///
/// # Errors
///
/// When `key` isn't `<realm>-attended` or `<realm>-background`.
pub fn socket(runtime: &Path, realm: &str, key: &str) -> Result<PathBuf, String> {
    host_of(realm, key).map(|()| runtime.join("pi-host").join(format!("{key}.sock")))
}

/// Whether `key` names a host of `realm`, as [`socket`] judges it, so the
/// words asking for one can be refused before anything is reached.
///
/// # Errors
///
/// When `key` isn't `<realm>-attended` or `<realm>-background`.
pub fn host_of(realm: &str, key: &str) -> Result<(), String> {
    let kind = key
        .strip_prefix(realm)
        .and_then(|rest| rest.strip_prefix('-'));
    match kind {
        Some("attended" | "background") => Ok(()),
        _ => Err(format!(
            "{key:?} is no host of realm {realm}, which are {realm}-attended and {realm}-background"
        )),
    }
}

/// The most letters a conversation's id has where another machine
/// says it.
const CONVERSATION_MOST: usize = 128;

/// Whether `id` is shaped as a conversation's id that another machine
/// may say: 1 to [`CONVERSATION_MOST`] ASCII letters, digits, `-`,
/// `_` and `.`, the first a letter or a digit. It is one word of the
/// command that joins the conversation from a machine other than its
/// own ([`attach_here`], run there after that machine's dial), so it
/// is held to one plain word that can be no option of `attach`, as
/// the host beside it is held to the realm's ([`host_of`]). What it
/// gives: a word another machine chose is never read here as an
/// option, and one refused is said, quoted, to whoever asked.
#[must_use]
pub fn shaped_as_a_conversation(id: &str) -> bool {
    id.len() <= CONVERSATION_MOST
        && id.starts_with(|first: char| first.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

/// The words that join the conversation `session` within the pi host
/// `host` of `realm` on this machine, from a terminal here.
#[must_use]
pub fn attach_here(realm: &str, host: &str, session: &str) -> Vec<String> {
    [
        "mycelium",
        "--realm",
        realm,
        "attach",
        "--host",
        host,
        "--session",
        session,
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Joins `session` through the host serving `socket` from this process's
/// own terminal, raw while joined, telling the host each size it takes,
/// until the host lets it go or goes. Suspended, it stops this process,
/// giving the terminal back, and joins again once continued. When the
/// host restarts, it keeps the screen, says so on its last row, and joins
/// again once the host is back. So it never answers [`Left::Suspended`]
/// or [`Left::Restarting`]; a host that isn't back within
/// [`RESTART_PATIENCE`] has gone, one that never answers a first join
/// within [`ANSWER_PATIENCE`] leaves it [`Left::Unanswered`], and one not
/// there to join at all leaves it [`Left::Unreachable`].
///
/// # Errors
///
/// When this terminal can't be taken, its viewer's features break their
/// shape, the host refuses the session, or it breaks its frames.
pub async fn join_here(socket: &Path, session: &str) -> io::Result<Left> {
    let mut here = Tty::enter()?;
    let (tell, mut sizes) = mpsc::unbounded_channel();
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
    tokio::pin!(watching);
    let mut output = tokio::io::stdout();
    // Joining after a restart waits for a host that may be starting, with
    // its last row saying so. Any other join, the first or one after a
    // suspend, with the shell's screen showing, finds the host running,
    // says at once it has gone, or leaves once it has waited
    // ANSWER_PATIENCE for an answer.
    let mut restarted = false;
    // Whether the next join may go straight to a child the host names: not
    // after a direct join ended as a restart, so a child that dies as it
    // is joined is joined through the host once, not again and again.
    let mut direct = true;
    loop {
        // A size from before a suspend is older than the one joined at.
        while sizes.try_recv().is_ok() {}
        let size = size_here().unwrap_or(SIZE_UNSAID);
        let joining = async {
            if restarted {
                let patience = RESTART_PATIENCE;
                join_again_as(
                    socket,
                    session,
                    size,
                    &mut here,
                    &mut output,
                    &mut sizes,
                    patience,
                    direct,
                )
                .await
            } else {
                join_within(
                    socket,
                    session,
                    size,
                    &mut here,
                    &mut output,
                    &mut sizes,
                    ANSWER_PATIENCE,
                    direct,
                )
                .await
            }
        };
        let (left, was_direct) = tokio::select! {
            ended = joining => ended,
            () = &mut watching => (Ok(Left::Gone), false),
        };
        direct = joins_directly_next(&left, was_direct);
        let left = match left {
            // A host stopped and not yet back, or one that broke the join as
            // it stopped before answering, is one to wait for, not a fault;
            // one that broke it after answering has gone already.
            Err(error) if starting(&error) => Ok(Left::Unreachable),
            left => left,
        };
        restarted = left.as_ref().is_ok_and(|left| *left == Left::Restarting);
        if restarted {
            output.write_all(RESTARTING.as_bytes()).await?;
            output.flush().await?;
            continue;
        }
        output.write_all(LEFT.as_bytes()).await?;
        output.flush().await?;
        match left {
            Ok(Left::Suspended) => here.suspend().await?,
            left => return left,
        }
    }
}

/// Joins `session` as [`join`] does, through a host that may be starting:
/// while its socket is missing or refuses the connection, or it closes
/// or drops the try before answering, it tries again every
/// `patience.every`, and once `patience.within` has passed, a try still
/// waiting on its answer included, it answers [`Left::Gone`]. A host
/// that is back and refuses the session ends the wait at once.
///
/// # Errors
///
/// When the host refuses the session, or breaks its frames.
pub async fn join_again(
    socket: &Path,
    session: &str,
    size: Size,
    here: &mut impl Here,
    output: impl AsyncWrite + Unpin,
    sizes: &mut mpsc::UnboundedReceiver<Size>,
    patience: Patience,
) -> io::Result<Left> {
    join_again_as(socket, session, size, here, output, sizes, patience, true)
        .await
        .0
}

/// Joins `session` as [`join_again`] does, straight to a child the host
/// names only when `direct` allows it: what the join left, and whether it
/// was a child's.
#[expect(
    clippy::too_many_arguments,
    reason = "join_again's own, and whether it may join a child directly"
)]
async fn join_again_as(
    socket: &Path,
    session: &str,
    size: Size,
    here: &mut impl Here,
    output: impl AsyncWrite + Unpin,
    sizes: &mut mpsc::UnboundedReceiver<Size>,
    patience: Patience,
    direct: bool,
) -> (io::Result<Left>, bool) {
    let until = tokio::time::Instant::now() + patience.within;
    loop {
        let tried =
            tokio::time::timeout_at(until, connect(socket, session, size, &*here, direct)).await;
        match tried {
            Err(_elapsed) => return (Ok(Left::Gone), false),
            Ok(Ok(Some(joined))) => {
                let direct = joined.direct;
                let left = show(joined, here, output, sizes, patience.hold).await;
                return (again_once_direct(direct, gone_once_broken(left)), direct);
            }
            Ok(Err(error)) if !starting(&error) => return (Err(error), false),
            Ok(Ok(None) | Err(_)) => {}
        }
        if tokio::time::Instant::now() >= until {
            return (Ok(Left::Gone), false);
        }
        tokio::time::sleep(patience.every).await;
    }
}

/// Whether a terminal may join a child directly next, after a join that
/// left `left`, a child's when `was_direct`: not after a direct join that
/// ended as a restart, which the host joins it through once, so a child
/// that keeps dying as it is joined can't send it round for ever.
fn joins_directly_next(left: &io::Result<Left>, was_direct: bool) -> bool {
    !(was_direct && matches!(left, Ok(Left::Restarting)))
}

/// Whether `error` connecting is a host not listening yet, or still
/// stopping: its socket not made again, made with nobody accepting on it,
/// or the stopped host's still listening, as it does while a child forked
/// before it closed holds a copy, which drops the try unread once that
/// copy closes.
fn starting(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound
            | io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::BrokenPipe
    )
}

/// Joins `session` through the host serving `socket` at `size`: what is
/// typed `here` goes to its screen, each size from `sizes` is the
/// terminal's new one, and the screen's output goes to `output`. An edit
/// the host asks for is made in `here`'s editor, and its answer sent back.
/// It answers once the host lets it go, suspends it, or its connection
/// ends, or [`Left::Unanswered`] when the host hasn't answered the join
/// within [`ANSWER_PATIENCE`]. Once `here` has no more keys, nothing more
/// is typed, but the screen's output still comes.
///
/// # Errors
///
/// When the host can't be reached, refuses the session, or breaks its
/// frames.
pub async fn join(
    socket: &Path,
    session: &str,
    size: Size,
    here: &mut impl Here,
    output: impl AsyncWrite + Unpin,
    sizes: &mut mpsc::UnboundedReceiver<Size>,
) -> io::Result<Left> {
    join_within(
        socket,
        session,
        size,
        here,
        output,
        sizes,
        ANSWER_PATIENCE,
        true,
    )
    .await
    .0
}

/// Joins `session` as [`join`] does, letting the connection go and
/// answering [`Left::Unanswered`] when the host hasn't answered within
/// `within`, and straight to a child the host names only when `direct`
/// allows it: what the join left, and whether it was a child's. Only the
/// answer is bounded: once joined, the screen is shown for as long as the
/// host keeps it.
#[expect(
    clippy::too_many_arguments,
    reason = "join's own, its patience, and whether it may join a child directly"
)]
async fn join_within(
    socket: &Path,
    session: &str,
    size: Size,
    here: &mut impl Here,
    output: impl AsyncWrite + Unpin,
    sizes: &mut mpsc::UnboundedReceiver<Size>,
    within: Duration,
    direct: bool,
) -> (io::Result<Left>, bool) {
    let Ok(answered) =
        tokio::time::timeout(within, connect(socket, session, size, &*here, direct)).await
    else {
        return (Ok(Left::Unanswered(within)), false);
    };
    let joined = match answered {
        Ok(Some(joined)) => joined,
        Ok(None) => return (Ok(Left::Gone), false),
        Err(error) => return (Err(error), false),
    };
    let direct = joined.direct;
    let left = show(joined, here, output, sizes, RESTART_PATIENCE.hold).await;
    (again_once_direct(direct, gone_once_broken(left)), direct)
}

/// What a terminal joined straight to a conversation's child left: a
/// child gone without a word has parked, rolled onto new code or died,
/// and the host that named it starts or names one again, so the terminal
/// joins again through the host, as after a restart. Anything else it
/// left is left as it is.
fn again_once_direct(direct: bool, left: io::Result<Left>) -> io::Result<Left> {
    match left {
        Ok(Left::Gone) if direct => Ok(Left::Restarting),
        left => left,
    }
}

/// What a conversation the host answered left: a connection that broke,
/// as one does when the host dies with what was typed still unread, is
/// the host gone, not one never there to join.
fn gone_once_broken(left: io::Result<Left>) -> io::Result<Left> {
    match left {
        Err(error) if starting(&error) => Ok(Left::Gone),
        left => left,
    }
}

/// A connection the host, or a child it named, accepted a terminal on.
struct Joined {
    from: Frames<BufReader<OwnedReadHalf>>,
    to: OwnedWriteHalf,
    /// Whether it is a child's the host named, not the host's own.
    direct: bool,
}

/// Asks the host serving `socket` to join `session` at `size`, answering
/// the connection it accepted, or none when it closed before answering.
/// Unless `direct`, it doesn't say [`DIRECT`], so the host passes the
/// terminal on itself. A host that names its child's socket instead is
/// joined there, when [`own_child_socket`] holds it the host's and the
/// child takes the join; otherwise the host is asked again, without
/// [`DIRECT`], to pass the terminal on itself. Each ask says last what
/// this process's viewer said of itself, and fails before any is made
/// where that breaks its shape ([`viewer::features`]).
async fn connect(
    socket: &Path,
    session: &str,
    size: Size,
    here: &impl Here,
    direct: bool,
) -> io::Result<Option<Joined>> {
    let (features, through_host) = viewer::features(here.features(), direct)?;
    let Some((answer, joined)) = attach(socket, session, size, &features).await? else {
        return Ok(None);
    };
    let Some(named) = answer["result"]["socket"].as_str() else {
        return Ok(Some(joined));
    };
    drop(joined);
    if let Some(child) = own_child_socket(socket, Path::new(named))
        && let Ok(Ok(Some((_, mut joined)))) = tokio::time::timeout(
            CHILD_ANSWER_PATIENCE,
            attach(&child, session, size, &through_host),
        )
        .await
    {
        joined.direct = true;
        return Ok(Some(joined));
    }
    Ok(attach(socket, session, size, &through_host)
        .await?
        .map(|(_, joined)| joined))
}

/// The socket `named` by the host serving `host`, when it is one of that
/// host's children's: a socket straight in the host's own `<key>.d`
/// folder, named as it is with no `.` or `..`, the folder this login's,
/// no link and writable by nobody else, and the socket no link either.
/// Anything else, whatever the host said, is none, and the terminal
/// joins through the host. The folder above, `pi-host/` in the login's
/// own runtime folder, is not checked: only someone who can write there
/// could swap the `.d` folder, so this holds only while that stays the
/// login's alone; never loosen its mode on the strength of this check.
fn own_child_socket(host: &Path, named: &Path) -> Option<PathBuf> {
    let folder = host.with_extension("d");
    // A trailing `.` or `..` has no file name, or is normalised away and
    // then fails the comparison below.
    let name = named.file_name()?;
    let child = folder.join(name);
    if child.as_os_str() != named.as_os_str() {
        return None;
    }
    let held = std::fs::symlink_metadata(&folder).ok()?;
    let own = rustix::process::geteuid().as_raw();
    if !held.is_dir() || held.uid() != own || held.mode() & WRITABLE_BY_OTHERS != 0 {
        return None;
    }
    let listening = std::fs::symlink_metadata(&child).ok()?;
    listening.file_type().is_socket().then_some(child)
}

/// Asks whatever serves `socket` to join `session` at `size`, saying it
/// can do `features`: its answer and the connection it accepted, or none
/// when it closed before answering.
async fn attach(
    socket: &Path,
    session: &str,
    size: Size,
    features: &[String],
) -> io::Result<Option<(Value, Joined)>> {
    let stream = UnixStream::connect(socket).await?;
    let (from, mut to) = stream.into_split();
    let mut from = Frames::new(BufReader::new(from));
    let (rows, columns) = sides(size);
    let asked = json!({
        "v": 1, "id": "attach", "op": "attach",
        "sessionId": session, "rows": rows, "columns": columns,
        "features": features,
    });
    send(&mut to, &asked).await?;
    let Some(answer) = from.next().await? else {
        return Ok(None);
    };
    if answer["ok"] != Value::Bool(true) {
        let why = answer["error"]["message"]
            .as_str()
            .unwrap_or("the host refused");
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            why.to_owned(),
        ));
    }
    let joined = Joined {
        from,
        to,
        direct: false,
    };
    Ok(Some((answer, joined)))
}

/// Shows the conversation `joined` holds until the host lets this
/// terminal go, suspends it, restarts or goes: what is typed `here` goes
/// to its screen, each size from `sizes` is the terminal's new one, and
/// the screen's output goes to `output`. Told the host is restarting, it
/// keeps both for the next host for as long as `hold`.
async fn show(
    joined: Joined,
    here: &mut impl Here,
    mut output: impl AsyncWrite + Unpin,
    sizes: &mut mpsc::UnboundedReceiver<Size>,
    hold: Duration,
) -> io::Result<Left> {
    let Joined {
        mut from, mut to, ..
    } = joined;
    let mut typing = Typing::default();
    let mut typed = true;
    let mut resized = true;
    // Once the host has said it is restarting, its end closing is that
    // restart. Until then, what is typed and each size wait for the next
    // host, since a host stopping would read none of them; a host still
    // here once `hold` has passed stayed after all, and is sent them.
    let mut restarting: Option<tokio::time::Instant> = None;
    let ended = |restarting: Option<tokio::time::Instant>, error: io::Error| {
        if restarting.is_some() {
            Ok(Left::Restarting)
        } else {
            Err(error)
        }
    };
    loop {
        tokio::select! {
            said = from.next() => {
                let said = match said {
                    Ok(Some(said)) => said,
                    Ok(None) if restarting.is_some() => return Ok(Left::Restarting),
                    Ok(None) => return Ok(Left::Gone),
                    Err(error) => return ended(restarting, error),
                };
                if said["type"] == "restarting" {
                    restarting = Some(tokio::time::Instant::now() + hold);
                } else if let Some(left) = heed(&said, here, &mut output, &mut to).await? {
                    return Ok(left);
                }
            },
            () = tokio::time::sleep_until(restarting.unwrap_or_else(tokio::time::Instant::now)),
                if restarting.is_some() => restarting = None,
            keys = here.keys(), if typed && restarting.is_none() => match keys {
                None => typed = false,
                Some(keys) => {
                    let text = typing.text(&keys);
                    if !text.is_empty()
                        && let Err(error) =
                            send(&mut to, &json!({"type": "input", "data": text})).await
                    {
                        return ended(restarting, error);
                    }
                }
            },
            size = sizes.recv(), if resized && restarting.is_none() => match size {
                Some(size) => {
                    let (rows, columns) = sides(size);
                    let resize = json!({"type": "resize", "rows": rows, "columns": columns});
                    if let Err(error) = send(&mut to, &resize).await {
                        return ended(restarting, error);
                    }
                }
                None => resized = false,
            },
        }
    }
}

/// Does what one frame from the host says, answering how it let this
/// terminal go if it did. A frame of a kind it doesn't know is passed
/// over, so a later host can say more without leaving behind the viewers
/// it has.
async fn heed(
    said: &Value,
    here: &mut impl Here,
    output: &mut (impl AsyncWrite + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
) -> io::Result<Option<Left>> {
    match said["type"].as_str() {
        Some("output") => {
            let data = said["data"].as_str().unwrap_or_default();
            output.write_all(data.as_bytes()).await?;
            output.flush().await?;
        }
        // The host sends nothing else to this terminal until it answers,
        // and a draft it never gets back is kept.
        Some("edit") => {
            let draft = said["text"].as_str().unwrap_or_default();
            let mut edited = json!({"type": "edited", "id": said["id"]});
            if let Some(text) = here.edit(draft).await {
                edited["text"] = Value::String(text);
            }
            send(to, &edited).await?;
        }
        Some("suspend") => return Ok(Some(Left::Suspended)),
        Some("detached") => {
            let why = said["reason"].as_str().unwrap_or("detached");
            return Ok(Some(if why == RELEASED_SAYS {
                Left::Released
            } else {
                Left::Detached(why.to_owned())
            }));
        }
        Some("error") => {
            let why = said["message"].as_str().unwrap_or("the host failed");
            return Err(io::Error::other(why.to_owned()));
        }
        _ => {}
    }
    Ok(None)
}

/// Typed bytes as the text the host takes: a character split between two
/// reads waits for its end, and a byte no character starts with is said
/// as the replacement character.
#[derive(Default)]
struct Typing {
    partial: Vec<u8>,
}

impl Typing {
    fn text(&mut self, read: &[u8]) -> String {
        let mut bytes = std::mem::take(&mut self.partial);
        bytes.extend_from_slice(read);
        let mut text = String::new();
        let mut rest = bytes.as_slice();
        loop {
            match std::str::from_utf8(rest) {
                Ok(whole) => {
                    text.push_str(whole);
                    return text;
                }
                Err(error) => {
                    let (good, after) = rest.split_at(error.valid_up_to());
                    // Checked as valid just now.
                    text.push_str(std::str::from_utf8(good).unwrap_or_default());
                    if let Some(bad) = error.error_len() {
                        text.push(char::REPLACEMENT_CHARACTER);
                        rest = &after[bad..];
                    } else {
                        self.partial = after.to_vec();
                        return text;
                    }
                }
            }
        }
    }
}

/// A size as the host takes it, each side at most the largest it takes.
fn sides(size: Size) -> (u16, u16) {
    (
        size.rows.clamp(1, LARGEST_SIDE),
        size.cols.clamp(1, LARGEST_SIDE),
    )
}

async fn send(to: &mut (impl AsyncWrite + Unpin), said: &Value) -> io::Result<()> {
    let mut line = serde_json::to_vec(said).map_err(io::Error::other)?;
    line.push(b'\n');
    to.write_all(&line).await
}

/// The frames a connection sends, read so that a read another branch of a
/// `select!` outran goes on where it stopped rather than losing its start.
struct Frames<R> {
    from: R,
    line: Vec<u8>,
}

impl<R: AsyncBufRead + Unpin> Frames<R> {
    fn new(from: R) -> Self {
        Self {
            from,
            line: Vec::new(),
        }
    }

    /// The next frame, or none once the connection ends between frames.
    /// A line with no end is one of two faults, each said as what it
    /// is: past the longest a frame may be, or one the host ended the
    /// connection inside, with how many bytes of it had come.
    async fn next(&mut self) -> io::Result<Option<Value>> {
        let room = (LONGEST_FRAME + 1).saturating_sub(self.line.len());
        let limit = u64::try_from(room).unwrap_or(u64::MAX);
        (&mut self.from)
            .take(limit)
            .read_until(b'\n', &mut self.line)
            .await?;
        let mut line = std::mem::take(&mut self.line);
        if line.is_empty() {
            return Ok(None);
        }
        if line.pop() != Some(b'\n') {
            // The byte taken off was the frame's own.
            let came = line.len() + 1;
            if came > LONGEST_FRAME {
                return Err(broken("sent a frame longer than 1 MiB"));
            }
            let bytes = if came == 1 { "byte" } else { "bytes" };
            let ended = format!("ended the connection {came} {bytes} into a frame");
            return Err(broken(&ended));
        }
        serde_json::from_slice(&line)
            .map(Some)
            .map_err(|_| broken("sent a frame that isn't JSON"))
    }
}

/// A connection broken by what the host `did`.
fn broken(did: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("the host {did}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::UnixListener;

    const SIZE: Size = Size {
        rows: 40,
        cols: 120,
    };

    #[test]
    fn a_host_gone_ends_apart_from_a_leaving() {
        use crate::hold::holder::{GONE, RELEASED};
        assert_eq!(
            Left::Released.exit_code(),
            RELEASED,
            "a release, so the window carries on as plain pi"
        );
        assert_eq!(
            Left::Gone.exit_code(),
            GONE,
            "a host gone past its patience, so the window waits for it"
        );
        assert_eq!(
            Left::Unanswered(ANSWER_PATIENCE).exit_code(),
            GONE,
            "a host that never answered, so the window looks again as for one gone"
        );
        assert_eq!(
            Left::Unreachable.exit_code(),
            GONE,
            "a host not there to join, so the window waits for it to be back"
        );
        for left in [
            Left::Detached("Conversation closed".to_owned()),
            Left::Suspended,
            Left::Restarting,
        ] {
            assert_eq!(left.exit_code(), 0, "{left:?} leaves as asked");
        }
    }

    #[test]
    fn a_hosts_socket_is_its_realms_and_kinds() {
        let runtime = Path::new("/run/user/1000");
        assert_eq!(
            socket(runtime, "work", "work-attended"),
            Ok(PathBuf::from("/run/user/1000/pi-host/work-attended.sock")),
            "the attended host of realm work"
        );
        assert!(
            socket(runtime, "work", "home-attended").is_err(),
            "a host of another realm is refused"
        );
        assert!(
            socket(runtime, "work", "work-../x").is_err(),
            "a key of no kind is refused, path and all"
        );
    }

    #[test]
    fn a_character_split_between_reads_is_said_once_whole() {
        let mut typing = Typing::default();
        let snow = "❄".as_bytes();
        assert_eq!(typing.text(&snow[..1]), "", "its start waits");
        assert_eq!(typing.text(&snow[1..]), "❄", "and comes whole with its end");
        assert_eq!(
            typing.text(b"a\xffb"),
            "a\u{fffd}b",
            "a byte no character starts with is the replacement character"
        );
    }

    #[test]
    fn a_size_past_what_the_host_takes_is_its_largest() {
        assert_eq!(
            sides(Size {
                rows: 0,
                cols: 4000
            }),
            (1, 1000)
        );
    }

    /// Longer than any test here takes, so one that would wait for ever
    /// fails rather than holding up the whole run.
    const BOUND: Duration = Duration::from_secs(30);

    /// Runs `test`, failing it once it has taken longer than [`BOUND`].
    async fn bounded(test: impl Future<Output = ()>) {
        tokio::time::timeout(BOUND, test)
            .await
            .expect("the test ended within its bound, not waiting for ever");
    }

    /// What a host in a test does, in turn, once it has answered.
    enum Step {
        /// Waits for the viewer's next frame, keeping it.
        Hear,
        /// Sends the viewer this frame.
        Say(Value),
        /// Waits until the test says to go on.
        Until(tokio::sync::oneshot::Receiver<()>),
    }

    const ACCEPTED: &str =
        r#"{"v": 1, "id": "attach", "ok": true, "result": {"sessionId": "s-1"}}"#;

    fn accepted() -> Value {
        serde_json::from_str(ACCEPTED).expect("JSON")
    }

    /// A host that answers one attach as `answer`, then takes its `steps`,
    /// keeping what the viewer said. It serves on the test's runtime.
    fn host(
        answer: Value,
        steps: Vec<Step>,
    ) -> (
        tempfile::TempDir,
        PathBuf,
        tokio::task::JoinHandle<Vec<Value>>,
    ) {
        let dir = tempfile::tempdir().expect("a folder");
        let path = dir.path().join("work-attended.sock");
        let serving = serve(&path, answer, steps);
        (dir, path, serving)
    }

    /// A host on `path` that answers one attach as `answer`, then takes its
    /// `steps`, keeping what the viewer said, and closes once done.
    fn serve(path: &Path, answer: Value, steps: Vec<Step>) -> tokio::task::JoinHandle<Vec<Value>> {
        let serving = serve_each(path, vec![(answer, steps)]);
        tokio::spawn(async move {
            let mut heard = serving.await.expect("the host ran");
            heard.pop().expect("one join")
        })
    }

    /// A host on `path` that takes a join for each of `joins` in turn,
    /// answering it as its answer and then taking its steps, keeping what
    /// each viewer said.
    fn serve_each(
        path: &Path,
        joins: Vec<(Value, Vec<Step>)>,
    ) -> tokio::task::JoinHandle<Vec<Vec<Value>>> {
        let listener = UnixListener::bind(path).expect("a socket");
        tokio::spawn(async move {
            let mut each = Vec::new();
            for (answer, steps) in joins {
                let (stream, _) = listener.accept().await.expect("a viewer");
                each.push(answer_one(stream, answer, steps).await);
            }
            each
        })
    }

    async fn answer_one(stream: UnixStream, answer: Value, steps: Vec<Step>) -> Vec<Value> {
        let (from, mut to) = stream.into_split();
        let mut from = Frames::new(BufReader::new(from));
        let mut heard = vec![from.next().await.expect("a frame").expect("an attach")];
        send(&mut to, &answer).await.expect("answered");
        if answer["ok"] != Value::Bool(true) {
            return heard;
        }
        for step in steps {
            match step {
                Step::Hear => heard.push(from.next().await.expect("a frame").expect("one")),
                Step::Say(said) => send(&mut to, &said).await.expect("sent"),
                Step::Until(go) => go.await.expect("told to go on"),
            }
        }
        heard
    }

    /// A terminal in a test: it types its keys, then no more, and its
    /// editor gives each answer in turn, keeping each draft it was given.
    struct Script {
        keys: std::collections::VecDeque<Vec<u8>>,
        answers: std::collections::VecDeque<Option<String>>,
        drafts: Vec<String>,
    }

    impl Script {
        fn typing(keys: &[u8]) -> Self {
            Self {
                keys: [keys.to_vec()].into(),
                answers: std::collections::VecDeque::new(),
                drafts: Vec::new(),
            }
        }
    }

    impl Here for Script {
        fn features(&self) -> &'static [&'static str] {
            &FEATURES
        }

        #[expect(
            clippy::unused_async_trait_impl,
            reason = "taken only once polled, as the terminal's own are, so a branch made but never polled loses no keys"
        )]
        async fn keys(&mut self) -> Option<Vec<u8>> {
            self.keys.pop_front()
        }

        fn edit(&mut self, text: &str) -> impl Future<Output = Option<String>> {
            self.drafts.push(text.to_owned());
            std::future::ready(self.answers.pop_front().flatten())
        }
    }

    #[tokio::test]
    async fn a_viewer_types_and_shows_until_the_host_lets_it_go() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![
                    // What the viewer types comes before anything is sent back.
                    Step::Hear,
                    Step::Say(json!({"type": "output", "data": "hello ❄"})),
                    Step::Say(json!({"type": "detached", "reason": "Conversation closed"})),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"\x1b[13u");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            assert_eq!(
                String::from_utf8_lossy(&shown),
                "hello ❄",
                "the screen's output, as sent"
            );
            assert_eq!(
                serving.await.expect("the host ran"),
                vec![
                    json!({"v": 1, "id": "attach", "op": "attach", "sessionId": "s-1",
                       "rows": 40, "columns": 120, "features": ["edit", "suspend", "direct"]}),
                    json!({"type": "input", "data": "\x1b[13u"}),
                ],
                "the attach at its size with what it can do, then the keys as typed"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_viewer_whose_conversation_is_released_says_so_apart() {
        bounded(async {
            let (_dir, path, _serving) = host(
                accepted(),
                vec![
                    Step::Hear,
                    Step::Say(json!({"type": "detached", "reason": "Conversation released"})),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"\x1b[13u");
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect("joined");
            assert_eq!(left, Left::Released, "a release, apart from a close");
        })
        .await;
    }

    #[tokio::test]
    async fn an_edit_the_host_asks_for_comes_back_as_the_editor_left_it() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![
                    Step::Hear,
                    Step::Say(json!({"type": "edit", "id": "e1", "text": "a draft"})),
                    Step::Hear,
                    Step::Say(json!({"type": "edit", "id": "e2", "text": "again"})),
                    Step::Hear,
                    Step::Say(json!({"type": "detached", "reason": "Conversation closed"})),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"\x07");
            here.answers = [Some("a draft and more".to_owned()), None].into();
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect("joined");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            assert_eq!(
                here.drafts,
                ["a draft", "again"],
                "each draft, in its editor"
            );
            let heard = serving.await.expect("the host ran");
            assert_eq!(
                heard[2..],
                [
                    json!({"type": "edited", "id": "e1", "text": "a draft and more"}),
                    json!({"type": "edited", "id": "e2"}),
                ],
                "each edit's answer, with no text where the editor failed"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_suspends_the_viewer_lets_it_go_to_come_back() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![Step::Hear, Step::Say(json!({"type": "suspend"}))],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"\x1a");
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect("joined");
            serving.await.expect("the host ran");
            assert_eq!(left, Left::Suspended);
        })
        .await;
    }

    #[tokio::test]
    async fn a_frame_that_comes_in_pieces_between_keys_is_read_whole() {
        bounded(async {
            let (mut near, far) = tokio::io::duplex(64);
            let mut frames = Frames::new(BufReader::new(far));
            near.write_all(br#"{"type": "out"#).await.expect("written");
            let outran = tokio::select! {
                biased;
                _ = frames.next() => false,
                () = std::future::ready(()) => true,
            };
            assert!(outran, "half a frame is no frame yet");
            near.write_all(b"put\"}\n").await.expect("written");
            assert_eq!(
                frames.next().await.expect("read"),
                Some(json!({"type": "output"})),
                "the start read before is kept"
            );
        })
        .await;
    }

    /// What reading a frame said went wrong, where the host wrote
    /// `sent` and then ended the connection.
    async fn broke_after(sent: &[u8]) -> String {
        let (mut near, far) = tokio::io::duplex(sent.len().max(1));
        let mut frames = Frames::new(BufReader::new(far));
        near.write_all(sent).await.expect("written");
        drop(near);
        let broke = frames.next().await.expect_err("no frame was whole");
        assert_eq!(
            broke.kind(),
            io::ErrorKind::InvalidData,
            "as a broken frame is"
        );
        broke.to_string()
    }

    // Joel, 10 December 2026, of a window that said «the host sent a
    // frame longer than 1 MiB, or cut short»: one line named two
    // faults, and which of them it was is what whoever reads it needs.
    #[tokio::test]
    async fn a_frame_past_the_longest_is_said_as_too_long_and_not_as_one_cut_short() {
        bounded(async {
            let long = vec![b'x'; LONGEST_FRAME + 1];
            assert_eq!(
                broke_after(&long).await,
                "the host sent a frame longer than 1 MiB",
                "the longest and a byte more, with no end"
            );
            // The longest itself, with its end, is a frame: read, and
            // found to be no JSON.
            let mut most = vec![b'x'; LONGEST_FRAME];
            most.push(b'\n');
            assert_eq!(
                broke_after(&most).await,
                "the host sent a frame that isn't JSON",
                "the longest a frame may be is read whole"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_ends_inside_a_frame_is_said_so_with_how_far_in_it_ended() {
        bounded(async {
            assert_eq!(
                broke_after(br#"{"type": "out"#).await,
                "the host ended the connection 13 bytes into a frame",
                "a frame begun and never ended"
            );
            assert_eq!(
                broke_after(b"{").await,
                "the host ended the connection 1 byte into a frame",
                "one byte is said as one"
            );
            let nearly = vec![b'x'; LONGEST_FRAME];
            assert_eq!(
                broke_after(&nearly).await,
                format!("the host ended the connection {LONGEST_FRAME} bytes into a frame"),
                "the longest with no end is one cut short, not one too long"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_goes_away_mid_join_lets_the_viewer_go() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![
                    Step::Hear,
                    Step::Say(json!({"type": "title", "data": "a kind a later host might add"})),
                    Step::Say(json!({"type": "output", "data": "bye"})),
                ],
            );
            // The terminal still has a size to say, so only the host ends it.
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"x");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined");
            serving.await.expect("the host ran");
            assert_eq!(
                left,
                Left::Gone,
                "an unknown frame is passed over, and a closed connection says the host has gone"
            );
            assert_eq!(
                String::from_utf8_lossy(&shown),
                "bye",
                "what it showed before it went"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_dies_once_it_has_answered_has_gone() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let listener = UnixListener::bind(&path).expect("a socket");
            let dying = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.expect("a viewer");
                // Read byte by byte, so what the viewer types next stays
                // unread, and the host dying with it there breaks the
                // connection rather than ending it.
                let mut byte = [0];
                while byte[0] != b'\n' {
                    stream.read_exact(&mut byte).await.expect("the attach");
                }
                send(&mut stream, &accepted()).await.expect("answered");
                // Readiness from the attach is still cached, so it waits on
                // until a byte of what the viewer typed is read, leaving the
                // rest of its frame unread.
                let mut first = [0];
                loop {
                    stream.readable().await.expect("the viewer typed");
                    match stream.try_read(&mut first) {
                        Ok(1) => break,
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                        other => panic!("the viewer left before typing: {other:?}"),
                    }
                }
            });
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"x");
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .map_err(|error| error.kind());
            dying.await.expect("the host ran");
            assert_eq!(
                left,
                Ok(Left::Gone),
                "a host that answered, then broke the connection dying, has gone"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_session_the_host_refuses_says_why() {
        bounded(async {
            let (_dir, path, _serving) = host(
                json!({"v": 1, "id": "attach", "ok": false,
                   "error": {"code": "not_found", "message": "Conversation is not hosted: s-9"}}),
                Vec::new(),
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let refused = join(&path, "s-9", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect_err("refused");
            assert_eq!(refused.to_string(), "Conversation is not hosted: s-9");
        })
        .await;
    }

    /// What a viewer that joins children itself says as it attaches to
    /// the host.
    fn attach_saying(features: &[&str]) -> Value {
        json!({"v": 1, "id": "attach", "op": "attach", "sessionId": "s-1",
               "rows": 40, "columns": 120, "features": features})
    }

    /// A host's answer naming its child's socket at `child`.
    fn naming(child: &Path) -> Value {
        json!({"v": 1, "id": "attach", "ok": true,
               "result": {"sessionId": "s-1", "socket": child}})
    }

    /// A host's folder of children beside its socket at `host`, this
    /// login's and writable by nobody else, as the host makes it.
    fn children_of(host: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let folder = host.with_extension("d");
        std::fs::create_dir(&folder).expect("the children's folder");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))
            .expect("its mode");
        folder
    }

    #[tokio::test]
    async fn a_viewer_joins_the_child_its_host_names_and_the_host_hears_no_more() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let child = children_of(&path).join("s1.sock");
            let hosting = serve(&path, naming(&child), Vec::new());
            let running = serve(
                &child,
                accepted(),
                vec![
                    Step::Hear,
                    Step::Say(json!({"type": "output", "data": "from the child"})),
                    Step::Say(closed()),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"x");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            assert_eq!(String::from_utf8_lossy(&shown), "from the child");
            assert_eq!(
                hosting.await.expect("the host ran"),
                vec![attach_saying(&["edit", "suspend", DIRECT])],
                "the host hears the attach alone, saying it can join a child"
            );
            assert_eq!(
                running.await.expect("the child ran"),
                vec![
                    attach_saying(&["edit", "suspend"]),
                    json!({"type": "input", "data": "x"}),
                ],
                "the child hears the attach, as the host would pass it, and what is typed"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_child_that_cant_be_joined_is_joined_through_the_host() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            // Named, but not there to take the join.
            let child = children_of(&path).join("s1.sock");
            let hosting = serve_each(
                &path,
                vec![
                    (naming(&child), Vec::new()),
                    (
                        accepted(),
                        vec![
                            Step::Say(json!({"type": "output", "data": "passed on"})),
                            Step::Say(closed()),
                        ],
                    ),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined, not refused");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            assert_eq!(String::from_utf8_lossy(&shown), "passed on");
            assert_eq!(
                hosting.await.expect("the host ran"),
                vec![
                    vec![attach_saying(&["edit", "suspend", DIRECT])],
                    vec![attach_saying(&["edit", "suspend"])],
                ],
                "asked again without joining a child, so the host passes it on"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_child_that_takes_the_join_and_never_answers_is_joined_through_the_host() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let child = children_of(&path).join("s1.sock");
            let hanging = UnixListener::bind(&child).expect("the child's socket");
            let (_hung, hung_until) = tokio::sync::oneshot::channel::<()>();
            let holding = tokio::spawn(async move {
                let (_stream, _) = hanging.accept().await.expect("a viewer");
                let _ = hung_until.await;
            });
            let hosting = serve_each(
                &path,
                vec![
                    (naming(&child), Vec::new()),
                    (
                        accepted(),
                        vec![
                            Step::Say(json!({"type": "output", "data": "passed on"})),
                            Step::Say(closed()),
                        ],
                    ),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined, not refused");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            assert_eq!(String::from_utf8_lossy(&shown), "passed on");
            assert_eq!(
                hosting.await.expect("the host ran").len(),
                2,
                "asked the host again once the child kept quiet"
            );
            holding.abort();
        })
        .await;
    }

    #[tokio::test]
    async fn a_child_that_ends_without_a_word_is_joined_again_through_the_host() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let child = children_of(&path).join("s1.sock");
            let _hosting = serve(&path, naming(&child), Vec::new());
            let _running = serve(
                &child,
                accepted(),
                vec![Step::Say(json!({"type": "output", "data": "parked"}))],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect("joined");
            assert_eq!(
                left,
                Left::Restarting,
                "joined again through the host, which starts or names a child again"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_child_that_keeps_ending_without_a_word_is_joined_through_the_host_next() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let child = children_of(&path).join("s1.sock");
            // A host that names the child to every terminal saying it can
            // join one, and passes on one that doesn't, which then closes.
            let hosting = serve_each(
                &path,
                vec![
                    (naming(&child), Vec::new()),
                    (accepted(), vec![Step::Say(closed())]),
                ],
            );
            // A child that takes each join and ends it without a word.
            let _running = serve(&child, accepted(), Vec::new());
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let mut direct = true;
            let mut tries = 0;
            let left = loop {
                tries += 1;
                let (left, was_direct) = join_again_as(
                    &path,
                    "s-1",
                    SIZE,
                    &mut here,
                    Vec::new(),
                    &mut sizes,
                    PATIENT,
                    direct,
                )
                .await;
                direct = joins_directly_next(&left, was_direct);
                if !matches!(left, Ok(Left::Restarting)) || tries > 3 {
                    break left;
                }
            };
            assert_eq!(
                left.expect("joined"),
                Left::Detached("Conversation closed".to_owned())
            );
            assert_eq!(
                tries, 2,
                "one try straight to the child, then one through the host"
            );
            assert_eq!(
                hosting.await.expect("the host ran"),
                vec![
                    vec![attach_saying(&["edit", "suspend", DIRECT])],
                    vec![attach_saying(&["edit", "suspend"])],
                ],
                "after the child ended without a word, the host is asked without joining a child"
            );
        })
        .await;
    }

    #[test]
    fn only_a_direct_join_that_restarts_sends_the_next_through_the_host() {
        assert!(!joins_directly_next(&Ok(Left::Restarting), true));
        assert!(joins_directly_next(&Ok(Left::Restarting), false));
        assert!(joins_directly_next(&Ok(Left::Gone), true));
        assert!(joins_directly_next(&Ok(Left::Suspended), true));
    }

    #[test]
    fn only_a_socket_in_the_hosts_own_children_folder_is_joined() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a folder");
        let host = dir.path().join("work-attended.sock");
        let folder = children_of(&host);
        let child = folder.join("s1.sock");
        let _listening = std::os::unix::net::UnixListener::bind(&child).expect("a socket");
        assert_eq!(own_child_socket(&host, &child), Some(child.clone()));

        let elsewhere = dir.path().join("work-background.d");
        std::fs::create_dir(&elsewhere).expect("another host's folder");
        let theirs = elsewhere.join("s1.sock");
        let _theirs = std::os::unix::net::UnixListener::bind(&theirs).expect("a socket");
        assert_eq!(
            own_child_socket(&host, &theirs),
            None,
            "another host's child"
        );
        for named in [
            folder.join("..").join("work-attended.d").join("s1.sock"),
            folder.join(".").join("s1.sock"),
            folder.join("s2.sock"),
            folder.clone(),
            dir.path().join("s1.sock"),
        ] {
            assert_eq!(own_child_socket(&host, &named), None, "{named:?}");
        }

        let file = folder.join("plain");
        std::fs::write(&file, b"").expect("a file");
        assert_eq!(own_child_socket(&host, &file), None, "a file, not a socket");
        let linked = folder.join("linked.sock");
        std::os::unix::fs::symlink(&theirs, &linked).expect("a link");
        assert_eq!(own_child_socket(&host, &linked), None, "a link to a socket");

        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o770))
            .expect("its mode");
        assert_eq!(
            own_child_socket(&host, &child),
            None,
            "a folder its group can write in"
        );
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))
            .expect("its mode");

        let real = dir.path().join("real.d");
        std::fs::rename(&folder, &real).expect("moved");
        std::os::unix::fs::symlink(&real, &folder).expect("the folder as a link");
        assert_eq!(
            own_child_socket(&host, &child),
            None,
            "a children's folder that is a link"
        );
    }

    /// Trying often, for longer than any test takes, and less long than
    /// its bound, so a host that never answers is said to have gone.
    const PATIENT: Patience = Patience {
        every: Duration::from_millis(5),
        within: Duration::from_secs(20),
        hold: Duration::from_secs(20),
    };

    fn restarting() -> Value {
        json!({"type": "restarting"})
    }

    fn closed() -> Value {
        json!({"type": "detached", "reason": "Conversation closed"})
    }

    #[tokio::test]
    async fn a_host_that_says_it_is_restarting_lets_the_viewer_go_to_come_back() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![
                    Step::Hear,
                    Step::Say(json!({"type": "output", "data": "before"})),
                    Step::Say(restarting()),
                ],
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"x");
            let left = join(&path, "s-1", SIZE, &mut here, &mut shown, &mut sizes)
                .await
                .expect("joined");
            serving.await.expect("the host ran");
            assert_eq!(
                left,
                Left::Restarting,
                "a host that closes after saying it restarts is coming back"
            );
            assert_eq!(String::from_utf8_lossy(&shown), "before");
        })
        .await;
    }

    #[tokio::test]
    async fn a_viewer_joins_the_same_conversation_again_once_its_host_is_back() {
        bounded(async {
            let (_dir, path, first) = host(accepted(), vec![Step::Hear, Step::Say(restarting())]);
            let (tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"x");
            let left = join(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes)
                .await
                .expect("joined");
            assert_eq!(left, Left::Restarting);
            first.await.expect("the first host ran");

            // The stopped host's socket stays behind with nobody accepting, so
            // the first try is refused; the host comes back on the same path.
            let resized = Size {
                rows: 30,
                cols: 100,
            };
            tell.send(resized).expect("a size");
            let mut shown = Vec::new();
            let mut here = Script::typing(b"");
            let back = async {
                std::fs::remove_file(&path).expect("the stopped host's socket");
                let steps = vec![
                    Step::Hear,
                    Step::Say(json!({"type": "output", "data": "again"})),
                    Step::Say(closed()),
                ];
                serve(&path, accepted(), steps)
                    .await
                    .expect("the restarted host ran")
            };
            let joining = join_again(
                &path, "s-1", SIZE, &mut here, &mut shown, &mut sizes, PATIENT,
            );
            let (left, second) = tokio::join!(joining, back);
            assert_eq!(
                left.expect("joined again"),
                Left::Detached("Conversation closed".to_owned())
            );
            assert_eq!(
                String::from_utf8_lossy(&shown),
                "again",
                "the restarted host's screen"
            );
            assert_eq!(
                second,
                vec![
                    json!({"v": 1, "id": "attach", "op": "attach", "sessionId": "s-1",
                       "rows": 40, "columns": 120, "features": ["edit", "suspend", "direct"]}),
                    json!({"type": "resize", "rows": 30, "columns": 100}),
                ],
                "the same conversation, then the size the terminal took while it waited"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_try_a_stopping_host_drops_unread_is_made_again() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            // The stopped host's socket still listens while a copy of it is
            // open, as one is in a child forked before it closed, until that
            // child execs: the try is taken, and dropped unread, so the viewer
            // reads that it was reset.
            let stopping = UnixListener::bind(&path).expect("a socket");
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut shown = Vec::new();
            let mut here = Script::typing(b"");
            // The restarted host is awaited only once the viewer is done,
            // so a viewer that gave up fails here rather than leaving it
            // waiting.
            let mut second = None;
            let back = async {
                let (dropped, _) = stopping.accept().await.expect("the try");
                dropped.readable().await.expect("its attach");
                drop((dropped, stopping));
                std::fs::remove_file(&path).expect("the stopped host's socket");
                second = Some(serve(&path, accepted(), vec![Step::Say(closed())]));
            };
            let joining = join_again(
                &path, "s-1", SIZE, &mut here, &mut shown, &mut sizes, PATIENT,
            );
            let (left, ()) = tokio::join!(joining, back);
            assert_eq!(
                left.expect("joined again, not ended by the reset"),
                Left::Detached("Conversation closed".to_owned())
            );
            second
                .expect("the host came back")
                .await
                .expect("the restarted host ran");
        })
        .await;
    }

    #[tokio::test]
    async fn a_restarted_host_that_refuses_the_conversation_ends_the_wait() {
        bounded(async {
            let (_dir, path, _serving) = host(
                json!({"v": 1, "id": "attach", "ok": false,
                   "error": {"code": "not_found", "message": "Conversation is not hosted: s-1"}}),
                Vec::new(),
            );
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let refused = join_again(
                &path,
                "s-1",
                SIZE,
                &mut here,
                Vec::new(),
                &mut sizes,
                PATIENT,
            )
            .await
            .expect_err("refused at once, not waited out");
            assert_eq!(refused.to_string(), "Conversation is not hosted: s-1");
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_never_comes_back_has_gone() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let brief = Patience {
                every: Duration::from_millis(5),
                within: Duration::from_millis(20),
                hold: Duration::from_secs(30),
            };
            let left = join_again(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes, brief)
                .await
                .expect("waited");
            assert_eq!(left, Left::Gone, "no socket within its patience");
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_accepts_and_never_answers_has_gone_within_its_patience() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            // A socket held for a host that never starts, as systemd holds one:
            // the connection is taken and nothing is ever said on it.
            let listener = UnixListener::bind(&path).expect("a socket");
            let holding = tokio::spawn(async move {
                let (_held, _) = listener.accept().await.expect("a connection");
                std::future::pending::<()>().await;
            });
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let brief = Patience {
                every: Duration::from_millis(5),
                within: Duration::from_millis(50),
                hold: Duration::from_secs(30),
            };
            // Bounded far past its patience, so a try that waits for ever fails
            // here rather than holding up the whole run.
            let left = tokio::time::timeout(
                Duration::from_secs(10),
                join_again(&path, "s-1", SIZE, &mut here, Vec::new(), &mut sizes, brief),
            )
            .await
            .expect("ended with its patience, not waiting for ever on the answer")
            .expect("waited");
            assert_eq!(left, Left::Gone, "an unanswered try ends with its patience");
            holding.abort();
        })
        .await;
    }

    #[tokio::test]
    async fn a_first_join_the_host_never_answers_leaves_unanswered_and_lets_it_go() {
        bounded(async {
            let dir = tempfile::tempdir().expect("a folder");
            let path = dir.path().join("work-attended.sock");
            // A host that takes the connection, hears the attach and never
            // answers it, as one left a window's attach unanswered for over
            // two hours; it keeps what it heard until the join lets it go.
            let listener = UnixListener::bind(&path).expect("a socket");
            let holding = tokio::spawn(async move {
                let (stream, _) = listener.accept().await.expect("a connection");
                let (from, _to) = stream.into_split();
                let mut from = Frames::new(BufReader::new(from));
                let heard = from.next().await.expect("a frame").expect("an attach");
                let after = from.next().await;
                (heard, matches!(after, Ok(None)))
            });
            let (_tell, mut sizes) = mpsc::unbounded_channel();
            let mut here = Script::typing(b"");
            let mut shown = Vec::new();
            // The patience covers connecting and sending too, so it is long
            // enough that a loaded machine still sends the attach inside it.
            let patience = Duration::from_millis(500);
            // Bounded far past its patience, so a join that waits for ever
            // fails here rather than holding up the whole run.
            let left = tokio::time::timeout(
                Duration::from_secs(10),
                join_within(
                    &path, "s-1", SIZE, &mut here, &mut shown, &mut sizes, patience, true,
                ),
            )
            .await
            .expect("ended with its patience, not waiting for ever on the answer")
            .0
            .expect("waited");
            assert_eq!(
                left,
                Left::Unanswered(patience),
                "an unanswered join leaves with its patience"
            );
            assert!(
                shown.is_empty(),
                "the terminal is left as it was: {shown:?}"
            );
            let (heard, closed) = holding.await.expect("the host ran");
            assert_eq!(
                heard["op"], "attach",
                "the host heard the attach it never answered"
            );
            assert!(closed, "and the join let its connection go");
        })
        .await;
    }

    /// Reads what `seen` is shown until it has shown `what`.
    async fn until_shown(seen: &mut tokio::io::DuplexStream, what: &str) {
        use tokio::io::AsyncReadExt;
        let mut shown = Vec::new();
        let mut chunk = [0; 256];
        while !String::from_utf8_lossy(&shown).contains(what) {
            let read = seen.read(&mut chunk).await.expect("shown");
            assert_ne!(read, 0, "the viewer stopped showing before {what}");
            shown.extend_from_slice(&chunk[..read]);
        }
    }

    const RESIZED: Size = Size {
        rows: 30,
        cols: 100,
    };

    #[tokio::test]
    async fn a_viewer_told_of_a_restart_keeps_what_it_would_send_for_the_next_host() {
        bounded(async {
            let (go, going) = tokio::sync::oneshot::channel();
            let (_dir, path, first) = host(
                accepted(),
                vec![
                    Step::Say(restarting()),
                    Step::Say(json!({"type": "output", "data": "told"})),
                    Step::Until(going),
                ],
            );
            let (tell, mut sizes) = mpsc::unbounded_channel();
            let (shown, mut seen) = tokio::io::duplex(1024);
            let mut here = Script::typing(b"");
            let resizing = async {
                until_shown(&mut seen, "told").await;
                tell.send(RESIZED).expect("a size");
                go.send(()).expect("the host waits");
            };
            let joining = join_again(&path, "s-1", SIZE, &mut here, shown, &mut sizes, PATIENT);
            let (left, ()) = tokio::join!(joining, resizing);
            assert_eq!(left.expect("joined"), Left::Restarting);
            first.await.expect("the first host ran");

            std::fs::remove_file(&path).expect("the stopped host's socket");
            let second = serve(&path, accepted(), vec![Step::Hear, Step::Say(closed())]);
            let left = join_again(
                &path,
                "s-1",
                SIZE,
                &mut here,
                Vec::new(),
                &mut sizes,
                PATIENT,
            )
            .await
            .expect("joined again");
            assert_eq!(left, Left::Detached("Conversation closed".to_owned()));
            let heard = second.await.expect("the restarted host ran");
            assert_eq!(
                heard.get(1),
                Some(&json!({"type": "resize", "rows": 30, "columns": 100})),
                "the size taken while the host stopped goes to the next one"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_stays_after_saying_it_restarts_is_sent_what_waited() {
        bounded(async {
            let (_dir, path, serving) = host(
                accepted(),
                vec![
                    Step::Say(restarting()),
                    Step::Say(json!({"type": "output", "data": "told"})),
                    Step::Hear,
                    Step::Say(closed()),
                ],
            );
            let (tell, mut sizes) = mpsc::unbounded_channel();
            let (shown, mut seen) = tokio::io::duplex(1024);
            let mut here = Script::typing(b"");
            let brief = Patience {
                hold: Duration::from_millis(20),
                ..PATIENT
            };
            let resizing = async {
                until_shown(&mut seen, "told").await;
                tell.send(RESIZED).expect("a size");
            };
            let joining = join_again(&path, "s-1", SIZE, &mut here, shown, &mut sizes, brief);
            let (left, ()) = tokio::join!(joining, resizing);
            assert_eq!(
                left.expect("joined"),
                Left::Detached("Conversation closed".to_owned())
            );
            assert_eq!(
                serving.await.expect("the host ran").get(1),
                Some(&json!({"type": "resize", "rows": 30, "columns": 100})),
                "once the hold has passed, the size waiting goes to the host that stayed"
            );
        })
        .await;
    }
}
