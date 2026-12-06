//! The node: one per machine and realm. It keeps its store linked with the
//! stores of the machines discovery finds, holds the sessions and messages
//! in memory, and serves the local socket every client reads.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Notify, mpsc, watch};
use tokio::task::JoinSet;

use crate::awake::{self, Awake};
use crate::builders::{self, Builders};
use crate::carry::easing::{self, Eases, Easing};
use crate::carry::settle::{self, Settler, Settles};
use crate::carry::{chain, ease, ground, kept, ordered, sleep, through};
use crate::daemon;
use crate::facts::{self, Readiness};
use crate::feed;
use crate::flow::{self, Flows};
use crate::forage;
use crate::group::{Group, Pattern, Routes};
use crate::handover::{self, Sleeping, Told};
use crate::hold::{self, start, start::Starter};
use crate::hosted_attach;
use crate::lend::lender::STOPPING;
use crate::lend::{Lend, Lent};
use crate::link::dial::{Dial, Program};
use crate::link::discovery::{Discovery, Found, Named};
use crate::link::refused::{self, Refusals};
use crate::link::starts::{Asking, Asks, START_ANSWERED_WITHIN, Starting, Unsent};
use crate::link::{self, membership::Hello, membership::Membership};
use crate::made::{self, Book, Made};
use crate::mesh;
use crate::murmur::{self, Murmurs};
use crate::offer::{self, Offer};
use crate::own_health;
use crate::place;
use crate::placement::{self, DeclaredFence, FenceFrom, FenceKind, Miss, Need, Placement, Work};
use crate::placements;
use crate::receptor;
use crate::record::{Intent, Message, Session, State as SessionState};
use crate::room;
use crate::run;
use crate::served::{self, Served};
use crate::share::exchange::Places;
use crate::sprout;
use crate::state::State;
use crate::steer::{self, Steer};
use crate::store::{self, Change, Store};
use crate::wire::{
    Answer, By, Draft, Event, Fork, Forked, Offers, Ran, Reply, Request, Response, Run, Sprout,
    Start, Started, Taking,
};
use crate::within;
use crate::{unanswered, words};
use turns::{Asked, Turns};

mod arrival;
mod asker;
pub use asker::Processes;
mod cell;
#[cfg(target_os = "linux")]
mod viewed;
pub use cell::{KIND as CELL_KIND, records as cell_records};
mod crossing;
mod cut;
pub mod demand;
mod ended;
mod enters;
mod feeding;
mod fences;
mod formed;
pub use formed::Formed;
pub(crate) mod document;
mod glyph;
mod hub;
mod hyphae;
mod idle;
pub use hub::{
    Holder as HubHolder, KIND as HUB_KIND, holders as hub_holders, records as hub_records,
};
mod link_end;
mod network;
mod nowhere;
mod once;
pub use network::{Holding, Standing, records as network_records};
mod run_beside;
mod secret_asks;
mod sensed;
mod sensing;
mod signals;
mod spares;
pub use spares::Trees;
pub(crate) mod standing;
mod starts;
mod team;
mod tie;
mod woven;
pub use tie::{
    HALF_LIFE as TIE_HALF_LIFE, KIND as TIE_KIND, Talk, aliases as tie_aliases,
    records as tie_records, talk,
};
mod turns;
mod worker;
pub use worker::Worker;

/// The most of its newest starts a node lists when asked.
const STARTS_LISTED: usize = 100;

/// The longest an agent's start waits for room under its limits, in
/// milliseconds, before it is refused and told when to ask again.
const START_WAITS_MOST: i64 = 60_000;

/// The most starts one `Takes` weighs, so one line can't ask the node to
/// place, and log, without end: a carry of more asks in parts.
const TAKES_MOST: usize = 128;

/// How long a link waits before dialling again after it dropped, at first
/// and at most; each failure in a row doubles the wait.
const REDIAL_FIRST: Duration = Duration::from_secs(2);
pub(crate) const REDIAL_MOST: Duration = Duration::from_secs(60);

/// How long a link waits at most before dialling again a machine that
/// never came up, as one that won't answer or never says hello. Such a
/// machine was dialled every minute and a half for good, at a cost each
/// time, so its waits go on doubling past [`REDIAL_MOST`] to this. One
/// that comes up and stands a while starts the waits over.
const REDIAL_UNHEARD_MOST: Duration = Duration::from_secs(600);

/// How lately a link must have dropped for a start naming its machine to
/// wait for it to link again, and how long that start waits at most,
/// looking this often. A link redials [`REDIAL_FIRST`] after it drops, so
/// a drop the network mends at once is linked again within the wait,
/// where refusing would send the start elsewhere for a few seconds' gap;
/// a machine gone longer is refused at once, as before. The wait and a
/// relayed start's answer stay within [`START_ANSWERED_ALL`].
const REDIAL_AWAITED_SINCE: Duration = Duration::from_secs(120);
const REDIAL_AWAITED_MOST: Duration = Duration::from_secs(25);
const REDIAL_LOOKED_EVERY: Duration = Duration::from_secs(1);

/// How long open-ended work asked of the cloud past every machine's room
/// is judged to last, so a cloud machine leaving sooner doesn't take it.
const PAST_ROOM_LASTS_LEAST: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

/// How long, in milliseconds, a cloud machine that answered a start past
/// every machine's room with a refusal that stands is passed over for
/// the next, so one refusing every start fails one in that while, not
/// each. A refusal of one session's start alone passes none over
/// ([`refused_for_one_session`]).
const PAST_ROOM_PASSED_OVER: i64 = 10 * 60_000;

/// The most machines a start is asked of past the first, each after
/// the one before answered it hasn't the folder the start names
/// ([`Shared::asked_where_its_folder_is`]).
const FOLDER_ASKED_OF_MOST: usize = 3;

/// What a node answers a start relayed to it that it would place on
/// another machine, named after it; and the words a machine, named
/// before each, answers one it doesn't take now, why after it, or can't
/// begin: each said once, so an asker can tell it began nothing
/// ([`began_nothing_here`]).
const RELAYED_ELSEWHERE: &str = "a start relayed here starts here or nowhere, and it would go to ";
const DECLINED_NOW: &str = " doesn't take it now: ";
const LAUNCHER_REFUSED: &str = " can't start this held session ";
const STARTS_NO_SESSIONS: &str = "'s node starts no sessions";
const NO_HOME_TO_START: &str = " has no home to start it in";
/// Why a machine whose sessions run apart refuses a fenced start no
/// launcher it declares takes, after [`LAUNCHER_REFUSED`] and the fence.
const NO_LAUNCHER_APART: &str = "its sessions run as an account of their own and it \
     declares no launcher for this fence, so it starts none as its node's own account";
/// Why a machine refuses the agent's held start in a fence it declares
/// holds none ([`crate::declared::Doors::holds_no_agent`]), after
/// [`LAUNCHER_REFUSED`] and the fence.
const NO_AGENT_HELD: &str = "it declares that no agent's session starts in that fence there, \
     which runs commands alone, so start it on another machine";
/// Why a machine whose sessions run apart refuses an unfenced start,
/// after [`LAUNCHER_REFUSED`] and the word unfenced, before why its
/// agent fence's launcher refused it.
const UNFENCED_APART: &str = "its sessions run as an account of their own, so it starts \
     an unfenced one in its agent fence, and ";
/// Why a machine whose sessions run apart refuses a start no launcher
/// it declares takes, after [`UNFENCED_APART`].
const NO_AGENT_LAUNCHER: &str =
    "it declares no launcher for that fence, so it starts none as its node's own account";

/// The words a machine, named between them, answers a start naming a
/// session where its carries can't be read. It began nothing, but
/// stands, since the machine couldn't tell whether the session is its
/// own, and placed elsewhere, one that ended there would open a second
/// log.
const NAMING_UNTAKEN: &str = "no start naming a session is taken on ";
const CARRIES_UNREAD: &str = ", as its carries can't be read";

/// How the node says what settling carries came to can't be read, the
/// reader's error after it.
const SETTLED_UNREAD: &str = "what settling carries came to can't be read";

/// The words a machine, named after the first, answers a start of a
/// session another start holds, and how each of its other refusals of
/// one session coming back or parked ends, as [`starts::UNLESS_RUNNING`]
/// does too: each said once, so an asker can tell a refusal of one
/// session from one of every start ([`refused_for_one_session`]).
const BEING_REOPENED: &str = " is being reopened on ";
const NOT_REOPENED: &str = ", so it isn't reopened";

/// What joins a start's refusal where placement chose to its refusal
/// here, where it was tried instead ([`Shared::started_where_placed`]).
const AND_HERE: &str = ", and here: ";

/// How a machine, named before it, ends its refusal of a reopening of a
/// session that never ended there, which began nothing and leaves no log
/// there to open twice ([`began_nothing_here`]).
const NOTHING_REOPENED: &str = ", so nothing is reopened here";
const STEER_IT: &str = ": steer it rather than starting it again";

/// How `machine` refuses a start of `asked`, a session a holder there
/// holds already.
fn held_already(asked: &str, machine: &str) -> String {
    let shown = asked.escape_debug();
    format!("{shown} is held on {machine} already{NOT_REOPENED}")
}

/// How `machine` refuses a start of `asked`, a session carried away from
/// there lately, or waiting there for its turn.
fn coming_back_here(asked: &str, machine: &str) -> String {
    let shown = asked.escape_debug();
    format!("{shown} is coming back on {machine}, carried or waiting for its turn{NOT_REOPENED}")
}

/// How a relayed start taken as an agent's is told it was refused
/// ([`relay_refused`]): after the machine where no person works, or after
/// it and up to how it was judged where one does, the refusal following.
const UNATTENDED_RELAY: &str = ", so it takes a relayed start as an agent's";
const ATTENDED_RELAY: &str = " takes a relayed start as an agent's where ";
const REFUSED_IT: &str = ", and refused it: ";

/// What a machine no person works on, keeping which one made it, adds
/// to its refusal of a run asked from another machine.
const RUNS_ITS_MAKERS: &str = " but the one its link's end says made it, and what that end \
                               let of a room beside it";

/// How a start relayed here is taken ([`Shared::judged_relaying`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taken {
    /// As the person's, on a machine that keeps none as having made it.
    ThePersons,
    /// As the person's, relayed by the machine kept as having made this.
    ItsMakers,
    /// As an agent's; `kept` where this machine's record of which
    /// one made it ruled it out, as it does every relay there but a
    /// carry's arrival where no person works.
    AnAgents { kept: bool },
}

/// How a machine that keeps which one made it says a relay its link's
/// end didn't mark as that one's was judged ([`relay_refused`]), before
/// its own name.
const NOT_ITS_MAKERS: &str = "its link's end didn't say it came from the machine that made ";

/// How a link's end judged by the session a presence claims says so
/// ([`judged_as`]): before the claim, quoted, and after it.
const CLAIMED_AS: &str = ", as session ";
const CLAIMS_IT: &str = " claims it";

/// The longest a start placed here takes, from its ask to its answer,
/// with what it waited for room and for a link and what it waits on
/// another machine's answer, so it stays under the two minutes the
/// harness waits on a start it asks for and the harness never gives up
/// and asks again while the first is still going. A relayed start is
/// still given [`RELAYED_ANSWERED_LEAST`], so a clock stepped forward
/// doesn't refuse it unasked.
const START_ANSWERED_ALL: Duration = Duration::from_secs(115);
const RELAYED_ANSWERED_LEAST: Duration = Duration::from_secs(30);
const _: () = assert!(
    REDIAL_AWAITED_MOST.as_secs() + RELAYED_ANSWERED_LEAST.as_secs()
        <= START_ANSWERED_ALL.as_secs()
        && START_ANSWERED_ALL.as_secs() < 120,
    "a start's waits stay under the two minutes the harness waits on it"
);

/// How long a link's way in may take to finish saying why it ended, once
/// the link is over.
const SAID_WITHIN: Duration = Duration::from_secs(5);

/// How often the node looks whether its machine leaves soon enough for its
/// sessions to be told to hand over (`handover`).
const LEAVING_EVERY: Duration = Duration::from_secs(60);

/// How often at most the machine's processes are looked through for the
/// fences its sessions show, as their presences change: each look reads
/// below each pi where the kernel tells a process's children, and every
/// process's status where it doesn't, and presences change many times a
/// second.
const FENCES_SEEN_EVERY: Duration = Duration::from_secs(2);

/// The longest a session is held as being reopened by a start running
/// here, relayed or asked of this node, that hasn't answered. One
/// answered is let go at once, since its holder's record then says it is
/// held, or it failed and may be asked again. A start here runs to its
/// answer even once its asker hangs up, and a holder silent for ten
/// seconds is killed, so this bounds only a start stuck before it
/// answers: a minute past the longest an asker waits on one, a first
/// start on a machine just made, so no second ask, as the harness's after
/// its own two minutes, is let in beside a start still waited on.
const REOPENING_HELD: Duration = Duration::from_secs(MADE_ANSWERED_WITHIN.as_secs() + 60);
const _: () = assert!(
    REOPENING_HELD.as_secs() > MADE_ANSWERED_WITHIN.as_secs()
        && REOPENING_HELD.as_secs() > START_ANSWERED_ALL.as_secs(),
    "a start's hold outlasts the longest its answer is waited on"
);

/// How long a carry the node carries on itself waits, all told, for its
/// session to carry and then to end. Longer than a command's, since no
/// one waits on it, and a session in a long turn took 18 minutes to carry
/// on 23 November. Its answer, each session seen to run there, then
/// waits the few minutes of its own every carry's does.
const CARRIED_ON_WITHIN: Duration = Duration::from_secs(60 * 60);

/// How many events a watch may fall behind by before the node lets it go;
/// a client that can't keep up connects again and is sent the whole state.
const WATCH_BACKLOG: usize = 4096;

/// How long a watch's client may take to read one event before the node
/// lets it go.
const WATCH_PATIENCE: Duration = Duration::from_secs(10);

/// A node's socket, bound and taken down when dropped.
pub struct Socket {
    listener: UnixListener,
    path: PathBuf,
    /// Where it is linked in besides ([`Socket::also_at`]), with the
    /// device and file it is there, to take down only while it is still
    /// this socket.
    also: Option<(PathBuf, (u64, u64))>,
}

impl Socket {
    /// The next client to connect.
    pub async fn accept(&self) -> io::Result<UnixStream> {
        self.listener.accept().await.map(|(stream, _)| stream)
    }

    /// Links the socket in at `former` too, where a node served before the
    /// runtime folder moved, so a client started then reaches this node
    /// for one release. A live node serving there is left alone, as is a
    /// path that isn't a socket, and so is a folder open to others.
    pub fn also_at(&mut self, former: &Path) -> io::Result<()> {
        if let Some(parent) = former.parent() {
            private_folder(parent)?;
        }
        take_over(former)?;
        fs::hard_link(&self.path, former).map_err(|error| in_use(error, former))?;
        let linked = fs::symlink_metadata(former)?;
        self.also = Some((former.to_owned(), (linked.dev(), linked.ino())));
        Ok(())
    }
}

/// How long the node stops taking clients after one couldn't be taken
/// for a want that passes, so a full table of files isn't asked again at
/// once while the clients already served let theirs go.
const ACCEPT_REST: Duration = Duration::from_millis(250);

/// A clock ticking each `period`, whose tick missed while the node's one
/// thread was busy comes late rather than in a burst of those it missed.
fn ticking(period: Duration) -> tokio::time::Interval {
    let mut every = tokio::time::interval(period);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    every
}

/// Whether a client that couldn't be taken leaves the socket able to take
/// the next: the process or the system out of files, buffers or memory, or
/// a client that left before it was taken. Each passes as clients end, so
/// the node rests and carries on rather than ending every link it holds.
fn accept_passes(error: &io::Error) -> bool {
    use rustix::io::Errno;
    matches!(
        Errno::from_io_error(error),
        Some(
            Errno::MFILE
                | Errno::NFILE
                | Errno::NOBUFS
                | Errno::NOMEM
                | Errno::CONNABORTED
                | Errno::INTR
        )
    )
}

/// Says how the read of the messages the store held at start `ended`
/// where it failed.
fn read_ended(ended: &Result<(), tokio::task::JoinError>) {
    if let Err(error) = ended {
        said!("the messages the store holds couldn't all be read: {error}");
    }
}

/// Takes each client of the node's socket, and each worker of its worker
/// socket where it serves one, serving each in a task of its own, apart
/// from the node's loop, so a step of the loop that waits keeps none in
/// the backlog. The node runs on one thread, so a step that blocks it
/// still would: the judgements, which wait on the disk longest, run off
/// it for that. None is taken until the messages the store held at start
/// are read (`unread`), so none lists a part of them. After one that
/// couldn't be taken for a want that passes, it rests [`ACCEPT_REST`]
/// before taking more; one that won't pass ends it, and the node, with
/// its error.
async fn take_clients<S: Store>(
    (socket, workers): (Arc<Socket>, Option<Arc<worker::Listening>>),
    unread: Option<tokio::task::JoinHandle<()>>,
    shared: Shared<S>,
    holdings: worker::Holdings,
) -> io::Result<()> {
    if let Some(reading) = unread {
        read_ended(&reading.await);
    }
    // A build on trial is timed from here, as the read before may take
    // minutes on a busy node ([`crate::take::started::prove`]).
    shared.builds.taking.notify_one();
    // A build this run of the node proves is passed on from here.
    tokio::spawn(pass_on(shared.clone()));
    loop {
        let failed = tokio::select! {
            accepted = socket.accept() => match accepted {
                Ok(stream) => {
                    tokio::spawn(serve(stream, shared.clone()));
                    None
                }
                Err(error) => Some((error, "client")),
            },
            accepted = worker::accept(workers.as_deref()) => match accepted {
                Ok((stream, whom)) => {
                    tokio::spawn(worker::serve(stream, shared.clone(), whom, holdings.clone()));
                    None
                }
                Err(error) => Some((error, "worker")),
            },
        };
        let Some((error, taken)) = failed else {
            continue;
        };
        if !accept_passes(&error) {
            return Err(error);
        }
        said!("a {taken} couldn't be taken, so the node rests before taking more: {error}");
        tokio::time::sleep(ACCEPT_REST).await;
    }
}

/// Passes the build this node's own health proved on to the rooms
/// beside this machine, once its trial ends: each is asked to take it
/// as a person's take asks it ([`Shared::asks_take`]), and which rooms,
/// in what turn, how often each and for how long is
/// [`crate::take::passed`]'s to say. A node that started on no build
/// on trial is told of none, and waits here for as long as it runs.
/// Nothing ends it as the node is asked to stop: it passes on until
/// the node is down.
async fn pass_on<S: Store>(shared: Shared<S>) {
    let take = shared.builds.proved.told().await;
    let moved = shared.said.machines.subscribe();
    let whom = || shared.rooms_beside(&take);
    let ask = |room: String| {
        let (node, take) = (shared.clone(), take.clone());
        async move {
            let unasked = |why| crate::take::passed::Unasked(why);
            node.asks_take(&room, take).await.map_err(unasked)
        }
    };
    crate::take::passed::on(&take, moved, whom, ask).await;
}

impl Drop for Socket {
    fn drop(&mut self) {
        // The socket is the node's alone, made at bind; if it's already
        // gone there is nothing to take down.
        let _ = fs::remove_file(&self.path);
        if let Some((former, file)) = &self.also {
            let still =
                fs::symlink_metadata(former).is_ok_and(|now| (now.dev(), now.ino()) == *file);
            if still {
                // Another node may have taken it since it was looked at;
                // what it took is its own to keep or take down.
                let _ = fs::remove_file(former);
            }
        }
    }
}

/// Binds the socket at `path` in a folder only this account can enter,
/// refusing a folder anyone else could, and refusing to take over a socket
/// a live node still serves or a path that isn't a socket.
///
/// The socket is bound and made private under a name of its own beside
/// `path`, then linked into place, so `path` appears already listening
/// and private: a client waiting for it to appear was once refused, as
/// binding makes the file before it listens (seen failing on 14
/// November). Linking, unlike renaming, refuses a path another node took
/// meanwhile. Hidden names left by binds whose process died before
/// linking in are swept first.
pub fn bind(path: &Path) -> io::Result<Socket> {
    if let Some(parent) = path.parent() {
        private_folder(parent)?;
        sweep_staged(parent);
    }
    take_over(path)?;
    let staged = staged(path);
    let _ = fs::remove_file(&staged);
    let listener = UnixListener::bind(&staged)?;
    let placed = link_in(&staged, path);
    let _ = fs::remove_file(&staged);
    placed.map(|()| Socket {
        listener,
        path: path.to_owned(),
        also: None,
    })
}

/// Makes `folder` if it isn't there, only this account's to enter,
/// refusing one anyone else could.
fn private_folder(folder: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let made = fs::metadata(folder)?;
    if made.uid() != rustix::process::geteuid().as_raw() || made.mode() & 0o077 != 0 {
        return Err(no_socket(format!(
            "{} is open to others, so the socket can't go there",
            folder.display()
        )));
    }
    Ok(())
}

/// Clears `path` for a socket of this node's: refusing a path that isn't a
/// socket or one a live node serves, and taking down one nothing serves.
fn take_over(path: &Path) -> io::Result<()> {
    let Ok(held) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if !held.file_type().is_socket() {
        return Err(no_socket(format!(
            "{} is not a socket, so it is left alone",
            path.display()
        )));
    }
    if std::os::unix::net::UnixStream::connect(path).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            format!("a node already serves {}", path.display()),
        ));
    }
    fs::remove_file(path)
}

/// A refusal to put a socket where `why` says.
fn no_socket(why: String) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, why)
}

/// Makes the socket bound at `staged` private and links it in at `path`,
/// refusing a `path` another node took since this one looked.
fn link_in(staged: &Path, path: &Path) -> io::Result<()> {
    fs::set_permissions(staged, fs::Permissions::from_mode(0o600))?;
    fs::hard_link(staged, path).map_err(|error| in_use(error, path))
}

/// A link refused at `path` as in use where something took it since it
/// was looked at, else as `error` says.
fn in_use(error: io::Error, path: &Path) -> io::Error {
    if error.kind() == io::ErrorKind::AlreadyExists {
        io::Error::new(
            io::ErrorKind::AddrInUse,
            format!("a node already serves {}", path.display()),
        )
    } else {
        error
    }
}

/// Where the socket for `path` is bound before it is linked into place:
/// beside it, hidden, and named for this process and its count of binds,
/// so two binds never share one.
fn staged(path: &Path) -> PathBuf {
    static BINDS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let count = BINDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let name = format!(".{}-{count}", std::process::id());
    path.with_file_name(name)
}

/// Removes the sockets in `folder` that binds left under their hidden
/// names when their process died between binding and linking in, so
/// none gather there. A name whose process still runs, or might, stays.
fn sweep_staged(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(staged_by) else {
            continue;
        };
        if pid != std::process::id()
            && gone(pid)
            && entry.file_type().is_ok_and(|kind| kind.is_socket())
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The process that bound under `name`, when `name` is one `staged` gives.
fn staged_by(name: &str) -> Option<u32> {
    let (pid, count) = name.strip_prefix('.')?.split_once('-')?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(pid) || !digits(count) {
        return None;
    }
    pid.parse().ok()
}

/// Whether no process holds the id `pid`: only the kernel's "no such
/// process" says so, so a zombie, or one the signal may not reach, stays.
fn gone(pid: u32) -> bool {
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|pid| rustix::process::test_kill_process(pid) == Err(rustix::io::Errno::SRCH))
}

/// Whether the sessions `carried` from `here`, by id, carry their
/// `quest`'s own trees too: where no other of `sessions` stands here in
/// it, and only where the quests' record holds them there (`recorded`). A
/// quest a session only says it runs is carried no further than its own
/// trees, since that name could be another quest's.
fn carries_whole(
    recorded: bool,
    (quest, carried, here): (&str, &[&str], &str),
    sessions: &[Session],
) -> bool {
    recorded
        && !sessions.iter().any(|one| {
            !carried.contains(&easing::id(one))
                && one.machine == here
                && stands(one)
                && one.quest.as_deref() == Some(quest)
        })
}

/// The temporary folder an agent's run of `quest` is told, asked here
/// or `from` another machine: its `tmp` in the quests' `scratch`, or
/// why it is told none. Refused as [`Untold::Quest`] for a quest that
/// doesn't count here ([`counts_here`]), and as [`Untold::Folder`]
/// where this machine keeps no scratch or its folder can't be had.
fn temporary_for(
    scratch: Option<&Path>,
    shares: Option<&Places>,
    from: Option<(&str, bool)>,
    quest: &str,
) -> Result<PathBuf, Untold> {
    counts_here(shares, from, quest).map_err(Untold::Quest)?;
    let scratch = scratch.ok_or_else(|| format!("this machine keeps no scratch for {quest}"));
    scratch
        .and_then(|scratch| temporary_of(scratch, quest))
        .map_err(Untold::Folder)
}

/// Why an agent's run is told no scratch of its quest.
enum Untold {
    /// The quest doesn't count here, so the run runs for none.
    Quest(String),
    /// The quest counts, but its folder can't be had.
    Folder(String),
}

/// Whether `quest` counts here for a run asked here or `from` another
/// machine, or why not: one no folder may be named by is no quest, and
/// one asked from a machine it isn't shared with, as [`spares`] shares
/// a tree, isn't this machine's to run for. `from` says besides
/// whether this machine's end of a link let the run as a room
/// beside's ([`Shared::room_besides`]): that end held the room to the
/// word of the machine that made this one that the room was given the
/// quest, and no exchange writes a room beside into a ledger, so such
/// a run's quest counts where this machine shares it itself, not
/// aside and not only as one above another.
fn counts_here(
    shares: Option<&Places>,
    from: Option<(&str, bool)>,
    quest: &str,
) -> Result<(), String> {
    if !plain_quest(quest) {
        return Err(format!("{quest:?} names no quest's scratch"));
    }
    // A quest another node says is taken only where it is shared with
    // that machine, not aside and not only as one above another, so a
    // far machine writes in no scratch of a quest it doesn't share.
    // One whose ledger can't be read can't be shown shared, so it is
    // refused too, said as such.
    if let Some((far, beside)) = from {
        let unshared = || {
            if beside {
                format!(
                    "{quest} isn't one this machine shares, so it runs nothing {far:?} asks for it"
                )
            } else {
                format!("{quest} isn't shared with {far:?}")
            }
        };
        let ledger = match shares.map(|places| places.ledgers().read(quest)) {
            Some(Ok(ledger)) => ledger,
            None => return Err(unshared()),
            Some(Err(error)) if error.kind() == io::ErrorKind::NotFound => {
                return Err(unshared());
            }
            Some(Err(error)) => {
                return Err(format!("{quest}'s ledger couldn't be read: {error}"));
            }
        };
        let theirs = beside || ledger.theirs.contains_key(far);
        if ledger.aside || ledger.above || !theirs {
            return Err(unshared());
        }
    }
    Ok(())
}

/// Refuses a room beside's run, asked `from` it, that would begin
/// anywhere but the scratch of its quest, never in the node's home
/// nor anywhere it names, saying `why`.
fn begins_nowhere(from: &str, why: Option<&str>) -> String {
    let why = format!(
        "a run handed on as {from:?}'s, a room beside, begins nowhere: {}",
        why.unwrap_or("it is told no scratch of its quest")
    );
    refused(&why);
    why
}

/// The temporary folder of `quest` in the quests' `scratch`, its `tmp`,
/// made where it isn't yet. Each folder below `scratch` is made and
/// opened in the one above it without following a link, so the node
/// makes nothing through a planted link. The path is handed on, not the
/// folder held, so a session of that quest, which may write there, can
/// still change it before the run reads it.
fn temporary_of(scratch: &Path, quest: &str) -> Result<PathBuf, String> {
    use rustix::fs::{Mode, OFlags};
    use rustix::io::Errno;
    let temporary = scratch.join(quest).join("tmp");
    let shown = temporary.display().to_string().escape_debug().to_string();
    let unmade = |error: &dyn std::fmt::Display| format!("{shown} couldn't be made: {error}");
    fs::create_dir_all(scratch).map_err(|error| unmade(&error))?;
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let mut folder =
        rustix::fs::open(scratch, flags, Mode::empty()).map_err(|error| unmade(&error))?;
    for name in [quest, "tmp"] {
        match rustix::fs::mkdirat(&folder, name, Mode::from_raw_mode(0o700)) {
            Ok(()) | Err(Errno::EXIST) => {}
            Err(error) => return Err(unmade(&error)),
        }
        folder = rustix::fs::openat(&folder, name, flags | OFlags::NOFOLLOW, Mode::empty())
            .map_err(|error| format!("{shown} is no folder of its own: {error}"))?;
    }
    Ok(temporary)
}

/// Whether `quest` is an id a folder may be named by: letters, digits,
/// dashes and underscores, never a path.
fn plain_quest(quest: &str) -> bool {
    !quest.is_empty()
        && quest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// What each log under `logs` continues, the folder scanned once, as a
/// lapse of the record of orchestrations asks only where a claim lapses;
/// none where the folder can't be read, so what lapses is kept until it
/// can be. That, each folder in it passed over as unreadable, and the
/// paths of each session's logs that disagree are said once, through
/// `say`, so claims kept with no end name their cause and where to mend
/// it; a claim kept as logs disagree is said by the lapse itself
/// ([`said_lapsed`]).
fn continuing<Say: Fn(&str)>(
    logs: &Path,
    unreadable: &Arc<through::Unreadable>,
    say: Say,
) -> Option<impl Fn(&str) -> chain::Continued + use<Say>> {
    let unreadable = Arc::clone(unreadable);
    let first = move |why: &str| {
        if unreadable.first(why) {
            say(why);
        }
    };
    let found = chain::Logs::scan(logs)
        .inspect_err(|error| {
            first(&format!(
                "claims that lapse are kept, as the logs under {} can't be read: {error}",
                logs.display()
            ));
        })
        .ok()?;
    for why in found.unread() {
        first(&format!(
            "the sessions logged in a folder that can't be read continue none: {why}"
        ));
    }
    Some(move |session: &str| {
        let follows = found.follows(session);
        if follows.is_err()
            && let Some(why) = found.disagreeing(session)
        {
            first(&why);
        }
        follows
    })
}

/// Says `line` in the node's log.
fn logged(line: &str) {
    said!("{line}");
}

/// Says what became of each claim in `lapsed` in the node's log, where
/// the record keeping it was `kept`: a claim handed on or forgotten only
/// then, as a record read and let go of changes nothing, and one held
/// once each, through `unreadable`, as it's held again at every lapse
/// until the logs can tell.
fn said_lapsed(lapsed: &[chain::Lapsed], kept: bool, unreadable: &through::Unreadable) {
    for line in lapsed_lines(lapsed, kept, unreadable) {
        said!("{line}");
    }
}

/// A carry this node is asking another machine's node to make, as it
/// is told ([`Shared::tell_asking`]). Dropped, its line is out of
/// what is told from the next telling on, so an ask dropped as it
/// waits, or whose task unwinds, leaves none told past the minute.
/// No closing socket drops one: the daemon runs a carry in a task of
/// its own.
struct AskingCarry {
    /// The carries this node is asking for, this one among them.
    asking: Arc<Mutex<Vec<serde_json::Value>>>,
    /// The line told of this one.
    line: serde_json::Value,
}

impl Drop for AskingCarry {
    fn drop(&mut self) {
        let asking = self.asking.lock();
        let mut asking = asking.unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(this) = asking.iter().position(|one| *one == self.line) {
            asking.remove(this);
        }
    }
}

/// What the asks of one carry that are out at once know between them
/// of the seat given for it ([`Shared::seat_for_asked`]).
#[derive(Default)]
struct SeatAsked {
    /// How many of them have no answer yet.
    out: usize,
    /// Whether one of them gave the seat.
    gave: bool,
    /// Whether one of them may have landed a session there.
    landed: bool,
}

/// The asks of carries out now, by the quest and the machine carried
/// to ([`AskingSeat`]).
type SeatsAsked = Arc<Mutex<HashMap<(String, String), SeatAsked>>>;

/// One ask of a carry this node makes of another machine's node,
/// counted among those of the same quest to the same machine that are
/// out ([`Shared::asking_seat`]). The seat given for the carry is one
/// seat whichever of them gave it, and each that follows finds it
/// standing, so what becomes of it is settled by the last of them
/// answered, on what they all found ([`Self::over`]). Dropped with no
/// answer, as one whose task unwinds is, it counts as one that may
/// have landed a session, so the seat is left, and so is the carry's
/// mark as asked, which the node's next start speaks of
/// ([`through::asked_as_stopped`]): where the one dropped gave the
/// seat, no ask answered after it knows one was given, so none
/// settles it or takes that mark.
struct AskingSeat {
    /// The asks out, this one among them.
    seats: SeatsAsked,
    /// The quest it carries, and the machine it carries to.
    carry: (String, String),
    /// Whether it was answered, and so counted out already.
    over: bool,
}

impl AskingSeat {
    /// Counts this ask as answered, having given the seat or not
    /// (`gave`) and perhaps landed a session there or not (`landed`),
    /// and answers what `settle` makes of what it owes the seat: none
    /// where no ask out with it gave one. `settle` runs while the
    /// count is held, so an ask of the carry begun meanwhile is
    /// counted only once the seat is settled, and finds none standing
    /// that is then taken from under it.
    fn over<T>(
        mut self,
        gave: bool,
        landed: bool,
        settle: impl FnOnce(Option<through::Owed>) -> T,
    ) -> T {
        use through::Owed;
        self.over = true;
        let seats = Arc::clone(&self.seats);
        let seats = seats.lock();
        let mut seats = seats.unwrap_or_else(std::sync::PoisonError::into_inner);
        let found = seats.get_mut(&self.carry).map(|asked| {
            asked.gave |= gave;
            asked.landed |= landed;
            asked.out = asked.out.saturating_sub(1);
            (asked.gave, asked.out, asked.landed)
        });
        if matches!(found, Some((_, 0, _))) {
            seats.remove(&self.carry);
        }
        settle(found.and_then(|found| match found {
            (false, ..) => None,
            (true, 0, false) => Some(Owed::Nowhere),
            (true, 0, true) => Some(Owed::Landed),
            (true, ..) => Some(Owed::Beside),
        }))
    }
}

impl Drop for AskingSeat {
    fn drop(&mut self) {
        if self.over {
            return;
        }
        let seats = self.seats.lock();
        let mut seats = seats.unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(asked) = seats.get_mut(&self.carry) {
            asked.landed = true;
            asked.out = asked.out.saturating_sub(1);
            if asked.out == 0 {
                seats.remove(&self.carry);
            }
        }
    }
}

/// The lines [`said_lapsed`] says of `lapsed`, in order.
fn lapsed_lines(
    lapsed: &[chain::Lapsed],
    kept: bool,
    unreadable: &through::Unreadable,
) -> Vec<String> {
    lapsed
        .iter()
        .map(ToString::to_string)
        .zip(lapsed)
        .filter(|(line, lapsed)| match lapsed {
            chain::Lapsed::Held { .. } => unreadable.first(line),
            chain::Lapsed::Handed { .. } | chain::Lapsed::Forgotten { .. } => kept,
        })
        .map(|(line, _)| line)
        .collect()
}

/// Whether `machine` holds `session`, as a carry's hold here waits on:
/// the one presence the node keeps of the session, among `sessions`,
/// stands on that machine, and its node says a holder there keeps it,
/// which its link writes into the presence it carries. A presence
/// alone is its session's word; that a holder keeps whoever said it is
/// its node's. One on any other machine, or back on this one, is
/// that one presence, so it holds nothing there.
fn held_on(sessions: &[Session], session: &str, machine: &str) -> bool {
    sessions
        .iter()
        .any(|one| one.id == session && stands(one) && one.machine == machine && one.held.is_some())
}

/// Whether `session` stands where a carry reaches it: running, or parked
/// to read its inbox as it wakes.
fn stands(session: &Session) -> bool {
    matches!(session.state, SessionState::Busy | SessionState::Idle) || parked_presence(session)
}

/// Why a start's title can't name its cell, or its owner is no cell's
/// address, where it names either, as the command refuses them before
/// asking: a node is asked by whatever writes to its socket or relays
/// to it, not by the command alone.
fn start_unfit(asked: &Start) -> Option<String> {
    let owner = asked.owner.as_deref();
    asked
        .title
        .as_deref()
        .and_then(crate::wire::title_refused)
        .or_else(|| {
            owner
                .filter(|owner| !forage::is_address(owner))
                .map(|owner| format!("{owner:?} is not a cell's address, so it can't own the work"))
        })
}

/// Whether `asking` heads `heading`, the open quest going by
/// `orchestrator`, as that orchestrator: `record`, this node's record
/// of orchestrations, must say its session goes by `orchestrator`, as it
/// claimed when it began to orchestrate, since a quest id is the
/// claimer's own word and a sibling could head a made-up one ending in
/// that address; and both that record and the quest's own must say it
/// heads `heading`.
fn heads_as(
    orchestrator: &str,
    asking: ordered::Known<'_>,
    heading: &serde_json::Value,
    record: &chain::Orchestrations,
) -> Result<(), String> {
    let asker = asking.address;
    let claimed = record.sessions.get(asking.session);
    if !claimed.is_some_and(|claim| claim.address.eq_ignore_ascii_case(orchestrator))
        || !asker.eq_ignore_ascii_case(orchestrator)
    {
        return Err(format!(
            "{asker} isn't {orchestrator} by this node's record of orchestrations"
        ));
    }
    if record.heads(asking.session) != Some(ordered::id(heading))
        || !ordered::attached(heading, asking.session)
    {
        return Err(format!(
            "{asker} doesn't head {orchestrator}'s quest by both this node's record and the \
             quests' record"
        ));
    }
    Ok(())
}

/// The id pi runs `session` as, which its presence says, else the one
/// it is kept by, as a quest's record attaches it.
fn session_id(session: &Session) -> &str {
    session
        .presence
        .get("session")
        .and_then(serde_json::Value::as_str)
        .unwrap_or(&session.id)
}

/// Why a start bringing back a session its holder brings back itself is
/// refused: one `parked`, which a steer wakes, or one `turning`, whose
/// holder opens its log as its turn comes; either started again would
/// open its log twice. None where neither is.
fn left_to_its_holder(parked: Option<String>, turning: Option<String>) -> Option<String> {
    match (parked, turning) {
        (Some(id), _) => Some(format!(
            "{id} is parked, and its holder brings it back as it's steered{STEER_IT}"
        )),
        (None, Some(id)) => Some(format!(
            "{id} is coming back already, waiting for its turn or running it: ask again once \
             it has come back,{}",
            starts::UNLESS_RUNNING
        )),
        (None, None) => None,
    }
}

/// What the node's sessions say of a start asked of it.
struct Judged {
    /// The cell it counts toward, by its address.
    started_by: Option<String>,
    /// The quest that cell's session worked on as it asked, as its
    /// presence said.
    quest: Option<String>,
    /// The session it brings back uncounted where the book lets it, with
    /// the machine and folder it ran in: one going to its own machine and
    /// naming no other folder.
    reopened: Option<(String, String, Option<PathBuf>)>,
    /// The session it brings back to its own machine, counted or not.
    reopens: Option<String>,
    /// The machine that session ran on, which a start bringing it back
    /// is pinned to, counted or not, since pi finds its log only there.
    on: Option<String>,
    /// That session, where it is parked here this boot for its holder to
    /// wake and an agent asks.
    parked: Option<String>,
    /// That session, where it is coming back through a turn here, its
    /// holder waiting for one or running it, and an agent asks.
    turning: Option<String>,
}

/// The folder `session` ran in, as its presence says, for a start that
/// brings it back: a `~/` path as one within home and a full path as it
/// is, both for the machine that runs it to judge, whose home and disk
/// they name; none for `~/` alone, another relative path, one climbing
/// with `..`, or a `~/` one going on as a full path, so a `~/` path stays
/// within home, or none said. This is no fence: an agent may name any
/// folder itself, counted, and the folder said here only decides whether
/// the start counts.
fn ran_in(session: &Session) -> Option<PathBuf> {
    let cwd = session.presence.get("cwd")?.as_str()?;
    match cwd.strip_prefix("~/") {
        Some(under) => Some(PathBuf::from(under)).filter(|under| under.is_relative()),
        None => Some(PathBuf::from(cwd)).filter(|cwd| cwd.is_absolute()),
    }
    .filter(|cwd| cwd.components().next().is_some())
    .filter(|cwd| {
        cwd.components()
            .all(|part| part != std::path::Component::ParentDir)
    })
}

/// How long a fork waits for its new session to be present once it has
/// started: as long as a resume waits for its program to draw.
const FORK_PRESENT_WITHIN: Duration = Duration::from_secs(120);

/// How long a sprout waits for a session of its start to be present, as
/// a fork does.
const SPROUT_PRESENT_WITHIN: Duration = FORK_PRESENT_WITHIN;

/// The fence a fork of `source` runs in, no looser than the source's:
/// the stricter of what its presence says and the strictest it was
/// `seen` in here, strict where that can't be told. A presence saying no
/// fence, as one before fences were said does, leaves it to what was
/// seen; one saying a fence this build doesn't know is taken as strict.
fn source_fence(
    source: &Session,
    seen: Result<crate::declared::Kind, String>,
) -> crate::declared::Kind {
    use crate::declared::Kind;
    let says = match source.presence.get("fence") {
        None | Some(serde_json::Value::Null) => Kind::None,
        Some(said) => match said.as_str() {
            Some("none") => Kind::None,
            Some("fence") => Kind::Fence,
            _ => Kind::Strict,
        },
    };
    seen.unwrap_or(Kind::Strict).max(says)
}

/// The log of the session `from`, as pi keeps it in `sessions`, the
/// folder it ran in `cwd` looked in first, copied for forking into the
/// session `id`, whole where it is `idle` ([`crate::fork::cut`]), off the
/// node's serving thread.
async fn copied_for(
    sessions: PathBuf,
    cwd: Option<PathBuf>,
    (from, idle): (&str, bool),
    id: &str,
) -> Result<crate::fork::Copied, String> {
    let (from, id) = (from.to_owned(), id.to_owned());
    tokio::task::spawn_blocking(move || {
        let log = crate::fork::log_of(&sessions, cwd.as_deref(), &from)?
            .ok_or_else(|| format!("no log of {} is kept here", from.escape_debug()))?;
        crate::fork::Copied::of(&log, &id, idle)
    })
    .await
    .unwrap_or_else(|error| Err(format!("its log couldn't be copied: {error}")))
}

/// Who a fork asked `by` starts as, of a session fenced as `kind`: as
/// asked, but the person forking a fenced session forks it fenced as it
/// was, as an agent of that fence, since the person's own starts are
/// unfenced.
fn forked_by(by: By, kind: crate::declared::Kind) -> By {
    match (by, kind) {
        (By::Person, crate::declared::Kind::None) => By::Person,
        (By::Person, kind) => By::Agent(kind),
        (agent, _) => agent,
    }
}

/// The address of the session that `is`, where `event` says it is
/// present.
fn present_as(event: &Event, is: &(dyn Fn(&Session) -> bool + Sync)) -> Option<String> {
    match event {
        Event::SessionsChanged { sessions } => sessions
            .iter()
            .find(|one| is(one))
            .map(|one| one.address.clone()),
        Event::SessionChanged { session } if is(session) => Some(session.address.clone()),
        _ => None,
    }
}

/// A fork's steps as they finish, for its timings line.
struct Forking {
    /// When the fork was asked.
    began: std::time::Instant,
    /// When its last step finished, or it was asked.
    last: std::time::Instant,
    /// Each finished step and how long it took.
    steps: Vec<crate::timings::Took>,
}

impl Forking {
    fn began(at: std::time::Instant) -> Self {
        Self {
            began: at,
            last: at,
            steps: Vec::new(),
        }
    }

    /// Says `step` finished now, timed from the step before it.
    fn finished(&mut self, step: &str) {
        let now = std::time::Instant::now();
        self.steps.push(crate::timings::Took {
            step: step.to_owned(),
            ms: crate::timings::millis(now.saturating_duration_since(self.last)),
        });
        self.last = now;
    }

    /// The record of the fork from `machine` into the session `id`,
    /// failed at `failed` where it did, that step timed as it ended.
    fn record(mut self, machine: &str, id: &str, failed: Option<&str>) -> crate::timings::Record {
        if let Some(step) = failed {
            self.finished(step);
        }
        crate::timings::Record {
            at: jiff::Timestamp::now().to_string(),
            act: crate::timings::Act::Fork,
            subject: id.to_owned(),
            from: machine.to_owned(),
            to: None,
            failed: failed.map(str::to_owned),
            ms: crate::timings::millis(self.last.saturating_duration_since(self.began)),
            steps: self.steps,
        }
    }
}

/// Whether `session` has ended parked, which reads its inbox as it wakes.
fn parked_presence(session: &Session) -> bool {
    session.state == SessionState::Ended
        && session
            .presence
            .get("state")
            .and_then(serde_json::Value::as_str)
            == Some("parked")
}

/// `session` as a carry knows it, and the one quest among `quests`
/// whose record holds it ([`ordered::quest_of`]); none where its
/// presence names no session, or no one record holds it.
fn recorded_quest<'a>(
    session: &'a Session,
    quests: &[serde_json::Value],
) -> Option<(ordered::Known<'a>, String)> {
    let known = ordered::Known {
        session: crate::carry::session_id(session)?,
        address: &session.address,
    };
    Some((known, ordered::quest_of(known, quests).ok()?))
}

/// Where `sessions`, and the sessions other machines ran that were let go
/// here as `gone`, are seen, for judging carries: each running or parked,
/// by its pi session's id where its presence names one, on its machine;
/// each ended, on every machine it is seen ended on; and each quest, on
/// every machine a session of it runs or is parked on, with when that
/// session was begun where its id says ([`kept::begun`]) and that is no
/// further past `now`, in milliseconds since the epoch, than
/// [`kept::BEGUN_AHEAD`]. A session seen running anywhere isn't taken as
/// ended, though another sighting says it is.
fn sightings_of(sessions: Vec<Session>, gone: &[store::Presence], now: i64) -> kept::Sightings {
    let pi_id = |presence: &serde_json::Value, id: &str| {
        presence
            .get("session")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(id)
            .to_owned()
    };
    let mut sightings = kept::Sightings::default();
    for one in gone {
        if let Some(machine) = &one.elsewhere {
            sightings
                .ended_on
                .entry(pi_id(&one.body, &one.session))
                .or_default()
                .insert(machine.clone());
        }
    }
    for session in sessions {
        let id = pi_id(&session.presence, &session.id);
        if !stands(&session) {
            if session.state == SessionState::Ended {
                sightings
                    .ended_on
                    .entry(id)
                    .or_default()
                    .insert(session.machine);
            }
            continue;
        }
        let ahead = i64::try_from(kept::BEGUN_AHEAD.as_millis())
            .map_or(i64::MAX, |slack| now.saturating_add(slack));
        let begun = kept::begun(&id).filter(|begun| *begun <= ahead);
        if let (Some(quest), Some(begun)) = (&session.quest, begun) {
            sightings
                .quest_on
                .entry(quest.clone())
                .or_default()
                .push((session.machine.clone(), begun));
        }
        sightings.runs_on.insert(id, session.machine);
    }
    let running = &sightings.runs_on;
    sightings.ended_on.retain(|id, _| !running.contains_key(id));
    sightings
}

/// Waits until `told` says its records changed, or forever where there is
/// none or it can say no more, so a loop selecting on it never spins.
async fn changed(told: &mut Option<watch::Receiver<u64>>) {
    if let Some(told) = told
        && told.changed().await.is_ok()
    {
        return;
    }
    std::future::pending::<()>().await;
}

/// How long the node sees a session ended before telling it
/// ([`ended::SETTLED_AFTER`]).
#[cfg(not(test))]
const ENDS_SETTLE: i64 = ended::SETTLED_AFTER;

/// None in the node's tests, which see an end told as it is first seen
/// rather than ten minutes on; `ended`'s own tests run the ten minutes.
#[cfg(test)]
const ENDS_SETTLE: i64 = 0;

/// Since when a carry is shown: a day ago.
fn shown_since() -> jiff::Timestamp {
    let now = jiff::Timestamp::now();
    now.checked_sub(kept::SHOWN_FOR).unwrap_or(now)
}

/// The start a sprout asked `by` someone makes on `here`, judged on the
/// disk as the asker sees it where `processes` shows it: the asker's
/// process and its start ticks as it connected. Where that can't be
/// read, the person's ask is judged on this disk from where it says it
/// is, and an agent's is refused, since its view is the bound. What the
/// judging refuses is answered `Refused` with its code, so a launcher
/// tells each apart; anything else, `Err`. As this machine has `declared`
/// work like it should go ([`sprout::as_declared`]), judged on the same
/// disk, so a rule never begins an agent's work where it couldn't reach;
/// with the move a rule made, if one did, for the node's log.
fn sprouted(
    asked: &Sprout,
    by: By,
    connected: Option<(i32, u64)>,
    processes: &Processes,
    home: &Path,
    here: &str,
    declared: Option<&crate::declared::Declared>,
) -> Result<(sprout::Sprouted, Option<String>), Answer> {
    #[cfg(target_os = "linux")]
    let unseen = match (connected, processes.kernel()) {
        (Some((pid, ticks)), Processes::Folder(procs)) => {
            match viewed::Viewed::of(procs, pid, ticks) {
                Ok(view) => return judged_on(asked, view.cwd(), (home, here), &view, declared),
                Err(why) => why,
            }
        }
        _ => "the asker's folders can't be read here".to_owned(),
    };
    #[cfg(not(target_os = "linux"))]
    let unseen = {
        let _ = (connected, processes);
        "the asker's folders can't be read here".to_owned()
    };
    match by {
        By::Person => {
            let cwd = asked.cwd.as_deref().unwrap_or(home);
            judged_on(asked, cwd, (home, here), &sprout::ThisDisk, declared)
        }
        By::Agent(_) => Err(Answer::Err(format!(
            "an agent's sprout is judged on the disk as it sees it, and {unseen}; \
             the person can start it"
        ))),
    }
}

/// The start `asked` makes on `here`, from `cwd`, judged on `disk`, then
/// as `declared` says work like it should go, on that same disk, by the
/// rules a sprout here is judged by (`Declared::sprouts_ruled_by`); with
/// the move a rule made, if one did.
fn judged_on(
    asked: &Sprout,
    cwd: &Path,
    (home, here): (&Path, &str),
    disk: &impl sprout::Disk,
    declared: Option<&crate::declared::Declared>,
) -> Result<(sprout::Sprouted, Option<String>), Answer> {
    let mut judged = sprout::starting(asked, cwd, home, here, disk).map_err(Answer::Refused)?;
    let moved = declared.and_then(|declared| {
        sprout::as_declared(&mut judged, asked, home, declared.sprouts_ruled_by(), disk)
    });
    Ok((judged, moved))
}

/// `start`, sprouted by `by`, declaring the fence it runs in where it
/// goes: a room takes a start relayed to it as an agent's, strict where
/// it declares none, and a strict session there can't work in a
/// repository (AKOHVB, 2 December). A room keeps the agent fence a start
/// declares ([`asker::relayed_to_a_room`]), so the person's sprout to the
/// cloud declares it, and runs there as an agent's session here runs. An
/// agent's sprout, one naming a fence and one staying here keep theirs.
fn fenced_for_the_cloud(by: By, mut start: Start) -> Start {
    let cloud = start.work.needs.contains(&Need::Cloud);
    if by == By::Person && cloud && start.work.fence.is_none() {
        start.work.fence = Some(DeclaredFence {
            kind: FenceKind::Fence,
            from: FenceFrom::Spawn,
        });
    }
    start
}

/// `asked`'s work as this node places it: where it carries a zone a cut
/// may be given ([`cut::is_a_zone`]), rather a machine that cuts trees
/// ([`Need::Trees`]), after all it prefers itself, so a start never goes
/// to one it didn't choose for that alone, and still goes where none
/// cuts one. Only this node weighs that; none it asks hears it.
fn placed_as(asked: &Start) -> std::borrow::Cow<'_, Work> {
    if !rather_a_cutter(asked) {
        return std::borrow::Cow::Borrowed(&asked.work);
    }
    let mut work = asked.work.clone();
    work.prefers.push(Need::Trees);
    std::borrow::Cow::Owned(work)
}

/// Whether this node would rather `asked` went to a machine cutting
/// trees, beyond what `asked` prefers itself: where `asked` carries a
/// zone a cut may be given and doesn't prefer such a machine already,
/// which this node weighs where `asked` names it. Among offers to make,
/// what this node would rather is weighed after the price
/// ([`placement::to_make`]).
fn rather_a_cutter(asked: &Start) -> bool {
    asked.zone.as_deref().is_some_and(cut::is_a_zone) && !asked.work.prefers.contains(&Need::Trees)
}

/// `asked`, the person's start past room, as it is asked of the cloud:
/// needing it, and strict where it names a folder, so a machine lacking
/// that refuses it rather than beginning it at home; and the work as
/// judged there, lasting at least [`PAST_ROOM_LASTS_LEAST`], so
/// open-ended work isn't begun on a machine about to leave, and rather
/// one cutting trees as this node places any start ([`placed_as`]).
fn asked_of_the_cloud(asked: &Start) -> (Start, Work) {
    let mut cloud = asked.clone();
    cloud.work.needs.push(Need::Cloud);
    cloud.strict |= cloud.folder.is_some();
    let mut judged = placed_as(&cloud).into_owned();
    judged.lasts = Some(judged.lasts.map_or(PAST_ROOM_LASTS_LEAST, |lasts| {
        lasts.max(PAST_ROOM_LASTS_LEAST)
    }));
    (cloud, judged)
}

/// What `machine` tells a start relayed to it and taken as an agent's
/// when refused for `why`: that it was judged an agent's, since the
/// person's may be among them and would otherwise read a refusal for a
/// fence it never asked. Where no person works (`unattended`) that is
/// said so, and elsewhere as it was `judged`. The person's carry is told
/// [`Shared::carry_refused`] instead, since no orchestrator of theirs
/// paces it.
fn relay_refused(machine: &str, unattended: bool, judged: &str, why: &str) -> String {
    if unattended {
        format!("no person works on {machine}{UNATTENDED_RELAY}{REFUSED_IT}{why}")
    } else {
        format!("{machine}{ATTENDED_RELAY}{judged}{REFUSED_IT}{why}")
    }
}

/// The refusal `said` wraps, where it is `machine`'s [`relay_refused`].
/// Where a person works it follows how the link's end was judged
/// ([`judged_as`]): past the session a presence claims, read to its
/// closing quote, since a claim may say anything, [`REFUSED_IT`] among
/// it; else past the first [`REFUSED_IT`], as the node's own words for
/// why no session claims it never say it. A claim is read only where
/// [`CLAIMED_AS`] comes before the first [`REFUSED_IT`], since the
/// node's words before a claim say neither, so a refusal's own words
/// never choose how it is read.
fn relayed_why<'a>(said: &'a str, machine: &str) -> Option<&'a str> {
    said.strip_prefix(&format!(
        "no person works on {machine}{UNATTENDED_RELAY}{REFUSED_IT}"
    ))
    .or_else(|| {
        let judged = said.strip_prefix(&format!("{machine}{ATTENDED_RELAY}"))?;
        let seam = judged.find(REFUSED_IT)?;
        match judged.split_once(CLAIMED_AS) {
            Some((before, claimed)) if before.len() < seam => past_quoted(claimed)?
                .strip_prefix(CLAIMS_IT)?
                .strip_prefix(REFUSED_IT),
            _ => Some(&judged[seam + REFUSED_IT.len()..]),
        }
    })
}

/// What follows the string `quoted` opens with, as `{:?}` quotes it, or
/// none where it opens with no quote or never closes.
fn past_quoted(quoted: &str) -> Option<&str> {
    let mut escaped = false;
    let quoted = quoted.strip_prefix('"')?;
    for (at, letter) in quoted.char_indices() {
        match letter {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return Some(&quoted[at + 1..]),
            _ => {}
        }
    }
    None
}

/// Whether `why`, `machine`'s own refusal of a start here naming
/// `folder`, was raised before anything began: placed elsewhere or not
/// taken now ([`Shared::here`]), or unable to begin it, lacking a
/// launcher for its fence, a starter, a home, its folder or leave to
/// begin at home ([`start::begins_strictly`]) or in a folder its
/// launcher's account or its own can't enter ([`Shared::holdable`]), or a
/// reopening of a session that never ended there
/// ([`Shared::reopened_here`]), so has no log there. Each is matched
/// whole from its start, so words a refusal only quotes never match.
fn began_nothing_here(why: &str, machine: &str, folder: Option<&Path>) -> bool {
    let opens = [
        RELAYED_ELSEWHERE.to_owned(),
        format!("{machine}{DECLINED_NOW}"),
        format!("{machine}{LAUNCHER_REFUSED}"),
        format!("{machine}{}", enters::CANT_BEGIN_IN),
    ];
    let whole = [
        format!("{machine}{STARTS_NO_SESSIONS}"),
        format!("{machine}{NO_HOME_TO_START}"),
        format!("{machine}{}", start::AT_HOME_STRICTLY),
    ];
    let unended = format!(" ended on {machine}{NOTHING_REOPENED}");
    opens.iter().any(|said| why.starts_with(said.as_str()))
        || whole.iter().any(|said| why == said)
        || (why.starts_with("no session ") && why.ends_with(&unended))
        || folder.is_some_and(|folder| why == start::no_folder(machine, folder))
}

/// Whether `why`, a refusal of a start placed here, alone or after one
/// elsewhere that began nothing ([`here_where_it_lacks_its_folder`]),
/// is `machine`'s hold refusing it before anything began: another start
/// there holds a session it names. Only `machine`'s own words are taken,
/// whole: the refusal alone, or what follows [`AND_HERE`] where a start
/// placed elsewhere was tried here, its word one unbroken token or one
/// of the start's own `named` words (a log's path may hold a space), so
/// a peer's or a starter's refusal only ending in those words never
/// escapes the limits. It isn't one [`began_nothing_here`] takes, since
/// a start past room so refused stands rather than going elsewhere with
/// a second log of the session.
fn held_here_already(why: &str, machine: &str, named: &[String]) -> bool {
    let own = why.rsplit_once(AND_HERE).map_or(why, |(_, here)| here);
    own.strip_suffix(&format!("{BEING_REOPENED}{machine} already"))
        .is_some_and(|word| {
            !word.is_empty()
                && (!word.contains(char::is_whitespace)
                    || named
                        .iter()
                        .any(|name| name.escape_debug().eq(word.chars())))
        })
}

/// Whether `why`, `machine`'s refusal of a start naming `named`, is its
/// own hold refusing it ([`held_here_already`]), alone or wrapped as a
/// relay taken as an agent's ([`relayed_why`]), so it began nothing
/// there.
// Followup 530: no path of today's node reaches it wrapped. A relay is
// wrapped only in `relayed_start`, the one caller of `relay_refused`, and
// `relayed` asks the hold before calling it, answering the hold's refusal
// bare; a start naming no session is held to nothing, and one relayed here
// starts through `here`, which never asks the hold. The wrapped reading is
// kept as a guard, should a hold ever be asked within the relay.
fn held_there_already(why: &str, machine: &str, named: &[String]) -> bool {
    held_here_already(relayed_why(why, machine).unwrap_or(why), machine, named)
}

/// Whether `why`, a refusal of an agent's start a relay was taken as
/// ([`relayed_why`]), was raised as it was admitted, before anything
/// began: the person's stop, whether it stands unknown, or the limits
/// pacing agents. Only a relay's is read so, as no other start answered
/// past room is admitted as an agent's.
fn refused_as_admitted(why: &str) -> bool {
    why.starts_with(starts::UNTOLD_FOR_AN_AGENT)
        || why.ends_with(starts::STOPPED_FOR_AN_AGENT)
        || why.ends_with(starts::PACED_FOR_AN_AGENT)
}

/// Whether `answered`, `machine`'s answer to a start past room naming
/// `folder`, says nothing began there, so it may go where placement chose
/// with nothing begun twice: no link took the ask, or the machine refused
/// it before beginning it ([`began_nothing_here`], [`refused_as_admitted`]),
/// alone or wrapped as a relay taken as an agent's ([`relayed_why`]). Any
/// other answer, a lost one among them, stands.
fn began_nowhere(answered: &Result<Reply, Unsent>, machine: &str, folder: Option<&Path>) -> bool {
    match answered {
        Err(Unsent { sent, .. }) => !sent,
        Ok(Err(said)) => match relayed_why(said, machine) {
            Some(why) => began_nothing_here(why, machine, folder) || refused_as_admitted(why),
            None => began_nothing_here(said, machine, folder),
        },
        Ok(Ok(_)) => false,
    }
}

/// Whether `answered`, another machine's node's answer to a carry of
/// `quest` to `to` this node asked of it, says no session can have
/// started on `to`: no link took the ask, or that node refused it at
/// a step before any start ([`through::landed_nowhere`]). Any other
/// answer, one lost once the ask went to a link among them, may have
/// landed one.
fn carried_nowhere(answered: &Result<Reply, Unsent>, quest: &str, to: &str) -> bool {
    match answered {
        Err(Unsent { sent, .. }) => !sent,
        Ok(Err(why)) => through::landed_nowhere(why, quest, to),
        Ok(Ok(_)) => false,
    }
}

/// Whether `answered`, the answer of the node of `from` to a carry of
/// `quest` to `to` this node asked of it, says no session of the quest
/// is on `to`: the carry landed none there ([`carried_nowhere`]), and
/// `to` isn't `from`, the machine its sessions run on already. A
/// carry to that machine is refused at its first step, and they are
/// there all the same.
fn asked_nowhere(answered: &Result<Reply, Unsent>, quest: &str, (from, to): (&str, &str)) -> bool {
    from != to && carried_nowhere(answered, quest, to)
}

/// Why `answered`, a cloud machine's answer within `within` to a start
/// past room that began somewhere or may have ([`began_nowhere`]),
/// passes it over past room a while: its refusal, or its answer lost
/// though it had at least [`RELAYED_ANSWERED_LEAST`], since a node that
/// hangs costs each start its whole wait, while one asked with less may
/// only have been slower than what was left. A refusal of one session
/// alone ([`refused_for_one_session`]) leaves it as it is, and where it
/// started, or may only have been slow, a pass-over another start set
/// meanwhile ends. The start names the sessions `named`.
fn passed_over_for<'a>(
    answered: &'a Result<Reply, Unsent>,
    within: Duration,
    (machine, named): (&str, &[String]),
) -> PassOver<'a> {
    match answered {
        Ok(Err(why)) if refused_for_one_session(answered, machine, named) => PassOver::Left(why),
        Ok(Err(why)) => PassOver::For(why),
        Err(Unsent { why, .. }) if within >= RELAYED_ANSWERED_LEAST => PassOver::For(why),
        Err(_) | Ok(Ok(_)) => PassOver::Ended,
    }
}

/// What a cloud machine's answer to a start past room does to its
/// pass-over ([`passed_over_for`]).
#[derive(Debug, PartialEq, Eq)]
enum PassOver<'a> {
    /// Passed over past room a while, for why.
    For(&'a str),
    /// Left as it is, refusing one session, for why.
    Left(&'a str),
    /// Ended, as it took a start or may only have been slow.
    Ended,
}

/// Whether `answered`, `machine`'s answer to a start past room, refused
/// it for one session it names alone: held by another start, or live,
/// parked, held or coming back there. It stands, since the start may go
/// nowhere else without a second log of that session, but says nothing
/// of the machine's other starts, so passes it over for none. Only its
/// ending is read, as the session it names leads it and a relay taken as
/// an agent's ([`relay_refused`]) leaves it last; only the held one's
/// ending names the machine, read as the unbooking reads it
/// ([`held_there_already`]), and a node says the others only of its own.
fn refused_for_one_session(
    answered: &Result<Reply, Unsent>,
    machine: &str,
    named: &[String],
) -> bool {
    let Ok(Err(said)) = answered else {
        return false;
    };
    held_there_already(said, machine, named)
        || [NOT_REOPENED, STEER_IT, starts::UNLESS_RUNNING]
            .iter()
            .any(|ending| said.ends_with(ending))
}

/// Whether a cloud machine whose refusal past room stood when `refused`
/// is passed over past room `now`, within [`PAST_ROOM_PASSED_OVER`] of
/// it, so one refusing every start fails one in that while, not each.
fn passes_over(refused: Option<i64>, now: i64) -> bool {
    refused.is_some_and(|refused| (refused..refused + PAST_ROOM_PASSED_OVER).contains(&now))
}

/// How long a start asked at `at` may wait, `now`, on a cloud machine
/// past every machine's room, keeping [`RELAYED_ANSWERED_LEAST`] for
/// asking where placement chose should it begin nothing there, so both
/// stay within [`START_ANSWERED_ALL`]; none where that is all that is
/// left.
fn past_room_within(at: i64, now: i64) -> Option<Duration> {
    let within = relayed_within(at, now).saturating_sub(RELAYED_ANSWERED_LEAST);
    (!within.is_zero()).then_some(within)
}

/// Whether `work` names `machine` by a need, as a machine booked for
/// another asker opens only to work needing it by name: a preference by
/// name only ranks, so it opens no booking.
fn named_by_need(work: &Work, machine: &str) -> bool {
    work.needs.contains(&Need::Machine(machine.to_owned()))
}

/// What follows `reply`, the answer of `chosen`, the machine placement
/// chose, to `asked`: `asked` pinned to `here`, this machine, with
/// `chosen`'s refusal, where `chosen` refused it for lacking the folder it
/// names, a strict start naming no machine (a sprout's, or any asker's),
/// so it is placed here, as sprouts began before they were placed,
/// within the one start it is booked and counted as; else the answer
/// itself. So a start whose answer was lost, which may have started
/// there, is never asked again.
fn here_where_it_lacks_its_folder(
    (chosen, here): (&str, &str),
    asked: Start,
    reply: Reply,
) -> Result<(Start, String), Reply> {
    let placed = asked.strict && asked.work.needs.is_empty() && chosen != here;
    match (reply, &asked.folder) {
        (Err(why), Some(folder)) if placed && start::lacks_folder(&why, chosen, folder) => {
            let mut pinned = asked;
            pinned.work.needs = vec![Need::Machine(here.to_owned())];
            Ok((pinned, why))
        }
        (reply, _) => Err(reply),
    }
}

/// `chosen`'s refusal of `asked` as placement is told it for the rest
/// of this start's placing, where `reply`, its answer, says it hasn't
/// the folder `asked` names, so began nothing, and `asked` names no
/// machine by a need, so may go to another; none otherwise, nor for
/// `here`, this machine, which a start refused here is never asked of
/// again, nor for a strict start naming no need, which comes straight
/// back here, where its folder was found
/// ([`here_where_it_lacks_its_folder`]).
fn lacks_its_folder((chosen, here): (&str, &str), asked: &Start, reply: &Reply) -> Option<Miss> {
    let Err(why) = reply else {
        return None;
    };
    let folder = asked.folder.as_deref()?;
    let names = |need: &Need| matches!(need, Need::Machine(_));
    let back_here = asked.strict && asked.work.needs.is_empty();
    let elsewhere = chosen != here && !back_here && !asked.work.needs.iter().any(names);
    (elsewhere && start::lacks_folder(why, chosen, folder)).then(|| Miss {
        machine: chosen.to_owned(),
        because: vec![placement::Because::Refuses(crate::declared::Taint {
            key: placement::LACKS_FOLDER.to_owned(),
            effect: crate::declared::Effect::Never,
            why: why.clone(),
        })],
    })
}

/// What asking a start of the machines placement chose, one after
/// another, came to ([`Shared::asked_where_its_folder_is`]).
enum Sought {
    /// The machine last asked, when it was weighed there, and its
    /// answer, where that isn't one [`lacks_its_folder`] takes.
    Answered(String, jiff::Timestamp, Reply),
    /// No machine asked had the start's folder, so it weighs on none of
    /// them: the last one's refusal, and whether placement, with each
    /// passed over, then chose this machine.
    Lacked {
        /// The refusal of the machine last asked.
        why: String,
        /// Whether placement then chose this machine.
        here: bool,
    },
}

/// The places work can begin in under `home`, listed as a sprout is
/// judged ([`sprouted`]): on the disk as the asker sees it where
/// `processes` shows it, else on this disk for the person, and for no
/// agent, so an agent is never shown a place it couldn't begin in.
fn placed(by: By, connected: Option<(i32, u64)>, processes: &Processes, home: &Path) -> Reply {
    #[cfg(target_os = "linux")]
    let unseen = match (connected, processes.kernel()) {
        (Some((pid, ticks)), Processes::Folder(procs)) => {
            match viewed::Viewed::of(procs, pid, ticks) {
                Ok(view) => return Ok(Response::Places(crate::places::on(home, &view))),
                Err(why) => why,
            }
        }
        _ => "the asker's folders can't be read here".to_owned(),
    };
    #[cfg(not(target_os = "linux"))]
    let unseen = {
        let _ = (connected, processes);
        "the asker's folders can't be read here".to_owned()
    };
    match by {
        By::Person => Ok(Response::Places(crate::places::on(home, &sprout::ThisDisk))),
        By::Agent(_) => Err(format!(
            "an agent's places are those on the disk as it sees it, and {unseen}"
        )),
    }
}

/// When the process `pid` started, in clock ticks since boot, where the
/// machine's processes can be read; none otherwise, as on a Mac.
fn started_at(pid: Option<i32>, processes: &Processes) -> Option<u64> {
    match (pid, processes.kernel()) {
        (Some(pid), Processes::Folder(procs)) => asker::started(procs, pid),
        _ => None,
    }
}

/// The word an end passed from a starter that has ended opens its
/// refusal with while the held session is at work, or where one came
/// or changed in the hold since the node last judged its sessions
/// before reading its jobs ([`Shared::orphan_barred_here`]), so a
/// sweep tells it apart.
const ORPHAN_BUSY: &str = "busy:";

/// The word such an end opens its refusal with while steers wait unread
/// for the held session.
const ORPHAN_UNREAD: &str = "unread_steers:";

/// The word such an end opens its refusal with where its ender says
/// nothing of the hold's tree.
const ORPHAN_NO_WORD: &str = "no_word:";

/// The word such an end opens its refusal with while the starter it
/// passes from is on a machine out of reach, no presence shows what
/// the held session does, or the sessions weren't judged again past
/// its jobs' read, so whether something still answers for the hold
/// can't be told.
const ORPHAN_UNREACHABLE: &str = "unreachable:";

/// The word such an end opens its refusal with while the held session
/// waits on the person, who may still answer for it.
const ORPHAN_WANTS: &str = "waits_on_person:";

/// Why the end of `held` on `machine`, passed from the starter `orphaned`
/// names as it has ended, isn't taken, if it isn't. No session standing
/// on `machine` may go by that starter, since this machine sees its own
/// sessions afresh. At least one presence among `sessions` must show
/// the hold, since with none what it does can't be told. And no
/// session `sessions` show held there, a fresh presence beside a stale
/// one included, may be at work, waiting on the person, or have steers
/// waiting unread in the inbox of any address it goes by among
/// `inboxes`, since each says something still answers for it, or may.
/// An inbox that can't be read bars it too, as what waits there can't
/// be told. A session whose presence has ended, parked or with its pi
/// quit, is at work nowhere, but its holder starts it again on what
/// waits in its inbox, so its steers bar the end as a standing one's do;
/// so does a parked one's question to the person, whose answer wakes it.
/// Nor may one wait on work of its own, a job its presence `waits` on or
/// one of the sessions `working` names, or any where `working` couldn't
/// be read, since a lane waiting on its job is at work, not orphaned.
fn orphan_barred(
    (held, machine): (&str, &str),
    orphaned: &hold::end::Orphaned,
    sessions: &[Session],
    (inboxes, working): (&Path, Option<&HashSet<String>>),
) -> Result<(), String> {
    let starter = &orphaned.starter;
    let here = sessions.iter().filter(|session| session.machine == machine);
    if let Some(standing) = here
        .clone()
        .find(|session| stands(session) && session.goes_by(starter))
    {
        return Err(format!(
            "{held}'s end is passed from {starter} as ended, but {starter} stands on {machine} \
             as {}, so it isn't taken",
            standing.id
        ));
    }
    let ender = &orphaned.ender;
    let present: Vec<&Session> = here
        .filter(|session| session.held.as_deref() == Some(held))
        .collect();
    if present.is_empty() {
        return Err(format!(
            "{ORPHAN_UNREACHABLE} no presence on {machine} shows what {held} does, so whether \
             something still answers for it can't be told, and it isn't ended for {ender}"
        ));
    }
    for session in present {
        let address = &session.address;
        if session.state == SessionState::Busy {
            return Err(format!(
                "{ORPHAN_BUSY} {address} is at work in {held}, so it isn't ended for {ender} \
                 until it's idle"
            ));
        }
        // A presence ended with its pi waits on nothing, whatever lease
        // or note that pi left behind.
        let standing = session.state != SessionState::Ended || parked_presence(session);
        let noted = working.is_none_or(|working| working.contains(&session.id));
        if standing && (idle::waits(session) || noted) {
            return Err(format!(
                "{ORPHAN_BUSY} {address} waits on a job of its own in {held}, or its jobs can't \
                 be read, so it isn't ended for {ender} until it's done"
            ));
        }
        if let Some(want) = session
            .wants
            .as_ref()
            .filter(|_| session.state != SessionState::Ended || parked_presence(session))
        {
            return Err(format!(
                "{ORPHAN_WANTS} {address} waits on the person in {held} ({}: {}), so it isn't \
                 ended for {ender} until the person answers",
                want.kind, want.said
            ));
        }
        let mut addresses: Vec<String> = session.presence["addresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .chain([address.as_str()])
            .map(str::to_ascii_uppercase)
            .collect();
        addresses.sort_unstable();
        addresses.dedup();
        for each in &addresses {
            let waiting = steer::unread(inboxes, each).map_err(|error| {
                format!(
                    "{ORPHAN_UNREAD} {each}'s inbox in {held} can't be read ({error}), so it \
                     isn't ended for {ender} until what waits there can be told"
                )
            })?;
            if waiting > 0 {
                return Err(format!(
                    "{ORPHAN_UNREAD} {waiting} steers wait unread for {each} in {held}, so it \
                     isn't ended for {ender} until it has read them"
                ));
            }
        }
    }
    Ok(())
}

/// Why `starter`, which started `held`, can't be told to have ended, if
/// it can't: a session of its own, as `its_own` tells, is on a machine
/// out of reach, as `sessions` say, so it may still run there.
fn starter_in_sight(
    (starter, held): (&str, &str),
    sessions: &[Session],
    its_own: impl Fn(&Session) -> bool,
) -> Result<(), String> {
    match sessions
        .iter()
        .find(|session| session.state == SessionState::Unreachable && its_own(session))
    {
        Some(away) => Err(format!(
            "{ORPHAN_UNREACHABLE} {starter}, which started {held}, was last seen on {}, which is \
             out of reach, so whether it has ended can't be told",
            away.machine
        )),
        None => Ok(()),
    }
}

/// The groups the mesh put each session on `machine` in, running or
/// parked, by its id, as its presence gives them, so an orchestrator's
/// chain is believed only where the mesh agrees with the quests' record.
fn grouped(sessions: &[Session], machine: &str) -> BTreeMap<String, Vec<String>> {
    sessions
        .iter()
        .filter(|session| session.machine == machine)
        .filter(|session| {
            matches!(session.state, SessionState::Busy | SessionState::Idle)
                || parked_presence(session)
        })
        .filter_map(|session| {
            let id = session.presence.get("session")?.as_str()?.to_owned();
            let groups = session
                .presence
                .get("groups")?
                .as_array()?
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect();
            Some((id, groups))
        })
        .collect()
}

/// What a node is given to run with besides its seams.
pub struct Given {
    /// The quests this machine shares, whose files its links carry.
    pub sharing: Option<Places>,
    /// How it starts the sessions it is asked to, if it starts any.
    pub starter: Option<Starter>,
    /// Whether it starts an agent's held session through the launcher
    /// its fence declares, as a node on a Mac must ([`facts::FENCES_HELD`]).
    /// It says this to its realm as [`facts::Machine::fences_held`], so
    /// what it says and what it does are one value.
    pub fences_held: bool,
    /// Whether it counts how busy its machine's processors are, as a
    /// node measuring the machine it runs on does. The count moves with
    /// whatever else runs there, so a node standing in for another
    /// machine, as a test's does on its builder, leaves it unsaid.
    pub counts_busy: bool,
    /// The queue's record another account than its own keeps, as a
    /// room's worker does, read for what its machine's queue would start
    /// now ([`facts::Sources::told_queue`]); none where its own account
    /// keeps the queue.
    pub queue_record: Option<PathBuf>,
    /// How it keeps the refusals of links whose way in turned it away.
    pub refusals: Refusals,
    /// This machine's sessions' steer inboxes.
    pub steers: PathBuf,
    /// The quests' waiting files, which its cells' forages say.
    pub waiting: PathBuf,
    /// How it keeps its machine awake while it holds sessions.
    pub awake: Awake,
    /// The socket its machine's updater takes asks on.
    pub updater: PathBuf,
    /// The files it serves in the daemon interface, as kinds of their own.
    pub serves: BTreeMap<String, served::Source>,
    /// The providers' programs asked what machines they could make.
    pub providers: Vec<String>,
    /// Where it keeps each machine it makes and lets go.
    pub book: Book,
    /// The marks of the machines it was given by `--via`, and the budget
    /// its makes are held to.
    pub demand: demand::Given,
    /// The realms its messages may go to and come from, and where it
    /// keeps each crossing.
    pub flows: Flows,
    /// Where the harness marks each session it parks here.
    pub parked: PathBuf,
    /// The realm's folder of held sessions on this machine.
    pub held: PathBuf,
    /// The folder of the mesh's own store on this machine, where the
    /// realm's messages and presences are kept, as the node's store was
    /// opened on it.
    pub mesh: PathBuf,
    /// Mycelium's own folder on this machine, where its realm, its
    /// claims and its ledgers are kept: the very folder its shares keep
    /// their ledgers in, where it shares, or it says no folder at all
    /// ([`folders_said`]).
    pub state: PathBuf,
    /// Where its membership reads which machines it holds off, if it
    /// reads any, which it says with its folders ([`folders_said`])
    /// for the word that holds one off to know it is read.
    pub holds: Option<PathBuf>,
    /// Where the machine tells who runs its processes, which says whether
    /// a client asking to steer as the person is an agent's.
    pub processes: Processes,
    /// Where it keeps each carry an orchestrator ordered, a line each.
    pub carries: PathBuf,
    /// Where it keeps each command it runs, and who may say how a fenced
    /// one runs.
    pub runs: run::Given,
    /// Where pi's hosts each keep their record of the sessions they hold,
    /// which proves who owns a session a host holds.
    pub hosts: PathBuf,
    /// Where it keeps who orchestrates which quests, as each orchestrator
    /// told it (`carry::chain`).
    pub orchestrations: PathBuf,
    /// Where pi keeps each session's log, whose first line says which
    /// session it continues.
    pub logs: PathBuf,
    /// Where it keeps what the person says to sessions through it.
    pub words: words::Book,
    /// Where this machine's configuration declares it, whose fences say
    /// what ground a carry ordered from here may land on.
    pub declared: PathBuf,
    /// The folder its receptors each say how they stand in, if it serves
    /// any (`receptor`).
    pub receptors: Option<PathBuf>,
    /// The person's table of which receptors' climbs are said, as a
    /// sealed file (`stimuli`); unnamed, every source is silent.
    pub stimuli: Option<PathBuf>,
    /// The person's table of which units of outside sources its cells
    /// may sense, as a sealed file (`sense::Open`); unnamed, none is.
    pub senses: Option<PathBuf>,
    /// The machines files naming the builders this machine sends Nix
    /// builds to, and how each is heard.
    pub builders: builders::Given,
    /// Where it keeps each placement it makes, if it keeps them
    /// (`placements`).
    pub placements: Option<placements::Log>,
    /// The socket its machine's own health daemon answers on, if it asks
    /// one (`own_health`).
    pub health: Option<PathBuf>,
    /// The quests' scratch folders, whose webs its cells murmur in, if it
    /// serves their murmurs (`murmur`).
    pub scratch: Option<PathBuf>,
    /// Where it keeps what it would do to ease its machine, and how
    /// often it looks, if it looks (`carry::easing`).
    pub eases: Option<Eases>,
    /// The file of the machines its looks may carry onto, a name a
    /// line, if it is held to one ([`EasesOnto`]).
    pub eases_onto: Option<PathBuf>,
    /// How it lets go of the trees a carry it ordered left here, once the
    /// carry has arrived, if it does (`carry::settle`).
    pub settles: Option<Settles>,
    /// The machine this one borrows model calls from, if it borrows any
    /// (`lend`): a worker's maker, through the link it was accepted by.
    /// Named on the node's own command line; with none, a lend asked
    /// here is refused, so a lender's own node hands on no lend.
    pub lends_from: Option<String>,
    /// The folders this machine writes the tokens the machine it borrows
    /// from feeds it into, if it takes any (`lend::lender::feeds`): each
    /// one's set-group bit gives each file the folder's group, whose
    /// members alone read them.
    pub feeds_to: Option<crate::lend::lender::feeds::Folders>,
    /// What this machine lends the machines it made, as its sealed file
    /// says, if it lends any (`lend::lender`): their links' ends answer
    /// each lend they ask by it, and refuse every one without it. Made
    /// by whoever runs the node, so its stop can wait on its lends.
    pub lend: Option<Arc<crate::lend::lender::Lender>>,
    /// Where this machine's sessions, running as another account, are
    /// present and speak on the mesh through the node, if they do, as a
    /// worker machine's do (`worker`).
    pub worker: Option<Worker>,
    /// The gates this machine answers for the workers it names, the one
    /// start a worker may ask of it, if it answers any (`gate`).
    pub gates: Option<Arc<crate::gate::Gates>>,
    /// What it takes a signed build with when asked (`take`).
    pub builds: crate::take::Given,
    /// The command it runs, its words whole, for each secret a session on
    /// another machine asks for (`secret_asks`); empty, it runs none.
    pub secret_asks: Vec<String>,
}

/// How long a machine made has to link: a provider's machine is ready in
/// seconds, and its node in a few more.
const LINKED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// What a start that waited for a machine to link says of it where it
/// didn't start there: what was done to the machine, what it isn't where
/// its own facts don't take the work, and what becomes of it.
struct Awaited {
    was: &'static str,
    isnt: &'static str,
    then: &'static str,
}

/// A machine just made, let go where nothing starts on it.
const MADE: Awaited = Awaited {
    was: "was made",
    isnt: "isn't what was offered",
    then: "so it is let go",
};

/// A machine started again, which no start's failing lets go: it stands
/// as any machine the node keeps does.
const STARTED_AGAIN: Awaited = Awaited {
    was: "was started again",
    isnt: "doesn't take the work now",
    then: "and is kept as it stands",
};

/// The answer to one asking of a provider to start a machine again, once
/// it came and when, as each start waiting on it reads it
/// ([`Shared::started_again`]).
type StartedAgain = watch::Receiver<Option<(Result<(), String>, tokio::time::Instant)>>;

/// How long a start on a machine just made is given to answer: the first
/// start there readies what its node runs it with, and on 25 November one
/// on a cloud machine answered past the 90 seconds a start on a machine
/// standing is given, so the machine was let go with its session
/// starting.
const MADE_ANSWERED_WITHIN: Duration = Duration::from_secs(10 * 60);

/// Whether a start by `by` asking `work` may cost money unasked: the
/// person's, where it names a machine or needs the cloud, since he pays
/// for what he names. His other starts go where room is, as an agent's
/// do, so none makes a machine he didn't ask for.
fn may_cost_unasked(by: By, work: &Work) -> bool {
    by == By::Person
        && work
            .needs
            .iter()
            .any(|need| matches!(need, Need::Cloud | Need::Machine(_)))
}

/// Whether a machine made for `made`'s start is let go when nothing
/// started on it: not one made for the person, which its provider keeps
/// until he releases it, so asking would only be refused again.
fn let_go_unstarted(made: &Made) -> bool {
    made.asker.as_deref() != Some(made::PERSON)
}

impl<S: Store> Shared<S> {
    /// Whether `machine` is one this node made and keeps, as its book of
    /// machines made says; one the book can't be read for isn't.
    fn was_made(&self, machine: &str) -> bool {
        self.book
            .standing()
            .is_ok_and(|standing| standing.made.iter().any(|made| made.machine == machine))
    }
}

/// The kinds the node holds itself in the daemon interface, which no
/// served file may take.
pub const HOLDS: [&str; 22] = [
    "session",
    "machine",
    "message",
    team::KIND,
    network::KIND,
    cell::KIND,
    unanswered::KIND,
    words::KIND,
    EVENT,
    receptor::KIND,
    BUILDER,
    kept::KIND,
    forage::KIND,
    murmur::KIND,
    tie::KIND,
    formed::KIND,
    ended::KIND,
    feed::KIND,
    hub::KIND,
    woven::KIND,
    sensing::KIND,
    hyphae::KIND,
];

/// The kind of record that is one thing a session did, as its presence's
/// `events` says it.
pub const EVENT: &str = "event";

/// The kind of a builder's records.
pub const BUILDER: &str = "builder";

/// How many of each group's latest messages the daemon interface holds as
/// `message` records: a conversation's recent tail, as a person reads it,
/// rather than every message the node keeps, which a watch would rebuild
/// and compare at every message heard.
pub const MESSAGES_EACH: usize = 100;

/// A presence as a session, with what holds it here and the window it is
/// in. A hosted session is held too when a holder here joins it, as
/// Joel's own window does once its pi handed it to a host.
fn session_held(presence: &store::Presence, machine: &str, held: &[hold::Held]) -> Option<Session> {
    let mut session = mesh::session(presence, machine)?;
    let holding = mesh::held_by(presence, held).or_else(|| mesh::joined_by(presence, held));
    if let Some(one) = holding {
        session.held = Some(one.id.clone());
        // A held session is in whichever window joined it last and is
        // still joined, or in none.
        session.window = one.windows.last().cloned();
    }
    Some(session)
}

/// Tells each machine within this one, as its configuration declares
/// them, this one's power and room as `here` measures them.
fn tell_hosted(here: &facts::Machine) {
    let Some(hosts) = here.declared.as_ref().map(|declared| &declared.hosts) else {
        return;
    };
    let said = within::Said {
        at: jiff::Timestamp::now(),
        power: here.power,
        room: here.room.clone(),
    };
    for hosted in hosts {
        if let Err(error) = within::tell(&hosted.file, &said) {
            said!(
                "{} wasn't told this machine's power and room: {error}",
                hosted.machine
            );
        }
    }
}

/// The worker the node answers, with its socket bound: none where it was
/// given none, or where its socket can't be put in place, for any of
/// bind's reasons, a folder another account may change among them, so
/// nothing is bound there; and then the words that say why and what to
/// do, for the node to say as it serves its own socket without it.
fn serve_workers(given: Option<Worker>) -> Result<Option<(Worker, worker::Listening)>, String> {
    let Some(serving) = given else {
        return Ok(None);
    };
    match worker::bind(&serving) {
        Ok(listening) => Ok(Some((serving, listening))),
        Err(error) => Err(format!(
            "the worker socket {} isn't served, so no session of account {} reaches this \
             node through it, though the node's own socket still serves: {error}; make its \
             folder, changeable by this account or the system's alone, and start the node \
             again",
            serving.socket.display(),
            serving.uid
        )),
    }
}

/// Runs a node serving `socket` until `stop` resolves, then ends its links
/// and lets go of the sessions they carried.
#[expect(
    clippy::too_many_lines,
    reason = "the node's one loop, each of whose arms is a source it waits on"
)]
pub async fn run<S, M, D>(
    store: S,
    membership: M,
    discovery: D,
    mut given: Given,
    socket: Socket,
    stop: impl Future<Output = ()>,
) -> io::Result<()>
where
    S: Store,
    M: Membership + Clone,
    D: Discovery,
{
    // When this run began, which it sees every machine gone from at the
    // soonest, as it saw none of the time it was down.
    let began = jiff::Timestamp::now().as_millisecond();
    // One machine it can't claim costs only that machine's sight, said as
    // it fails: a mark left unseen is timed from its drop, and lets its
    // lanes go, so the node runs on rather than refusing the realm.
    if let Err(error) = store::out_of_reach_of_unclaimed(&store, began) {
        said!("the start's sweep of machines out of reach failed: {error}");
    }
    // A worker socket that can't be put in place, as where its folder
    // is missing, costs only the workers' sessions, said as it fails: the
    // node runs on for its own, rather than leaving the machine with no
    // node at all.
    let (serving, workers) = match serve_workers(given.worker.clone()) {
        Ok(served) => served.unzip(),
        Err(said) => {
            said!("{said}");
            (None, None)
        }
    };
    // Said by the node, never left to its environment, so what it holds
    // is told the socket it serves and no other.
    if let Some(starter) = given.starter.as_mut() {
        starter.worker_socket = serving.as_ref().and_then(Worker::told_to_starts);
    }
    let holdings = worker::Holdings::default();
    let (to_dial, mut made) = mpsc::unbounded_channel();
    redial_standing(&given.book, &given.providers, &store, &to_dial);
    let eases = given.eases.clone();
    let eases_onto = given.eases_onto.clone();
    // Asked before any task is spawned, so a store that can't tell its
    // changes leaves nothing running.
    let mut changes = store.changes()?;
    let (shared, kept) = Shared::of(
        store.clone(),
        (membership.hello(), socket.path.clone()),
        given,
        to_dial,
    );
    let seeing_fences = tokio::spawn(shared.clone().see_fences());
    let signalling = tokio::spawn(shared.clone().signal_receptors());
    let telling = tokio::spawn(shared.clone().tell_nowhere());
    let feeding = tokio::spawn(shared.clone().feed_cells());
    let sensing = tokio::spawn(shared.clone().gather_senses());
    let indexing = tokio::spawn(shared.clone().index_hyphae());
    let easing = eases.map(|eases| tokio::spawn(shared.clone().ease(eases, eases_onto)));
    // Only where it serves workers, whose sessions reach the mesh's
    // messages through it: elsewhere the harness's own sweep tidies
    // them.
    let tidying = (serving.as_ref()).map(|_| tokio::spawn(store::tidy_hourly(store.clone())));
    let Kept {
        sharing,
        refusals,
        mut awake,
        receptors: keeping_receptors,
        mut judged,
    } = kept;
    let (_watching_held, mut held) = watch(&shared.held, "what is held");
    let (_watching_parks, mut parks) = watch(&shared.parked, "what is parked");
    // The quests' record says whose sessions' ends are told, and to whom.
    let mut quests_told = shared.served.told("quest");
    // Sessions are judged before anything can ask, as ever. The messages
    // the store holds are read off the node's one thread, which took no
    // dial until it had opened every one: some 97,000 on the busiest
    // machine, read for minutes while its links stood down. Clients are
    // taken once they are read, so none lists a part of them, or misses
    // one the read held without telling. The first judgement is waited
    // for, though off the node's thread, as no client is taken before it.
    let first = shared.clone();
    tokio::task::spawn_blocking(move || first.read_sessions())
        .await
        .map_err(io::Error::other)?;
    let unread = shared.read_messages_apart();
    // Clients are taken in a task of their own, never by a step of this
    // loop, so a step that waits keeps none in the socket's backlog; one
    // that blocks the thread still would, as take_clients says. The
    // socket is kept here too, to be let go where it was.
    let (socket, workers) = (Arc::new(socket), workers.map(Arc::new));
    let mut taking = JoinSet::new();
    taking.spawn(take_clients(
        (Arc::clone(&socket), workers.clone()),
        unread,
        shared.clone(),
        holdings.clone(),
    ));
    let mut links = JoinSet::new();
    let mut found = discovery.found();
    let mut leaving = ticking(LEAVING_EVERY);
    // What the machine runs on, read with each minute's measure rather
    // than as each session changes: a battery's charge is read from its
    // embedded controller, which blocks the node's one thread on every
    // read, and a charge moves too slowly for a minute to matter. Measured
    // before anything can ask, so the first reader of the machines finds
    // this one among them.
    let mut power = shared.keep_measured(&shared.measure());
    // A word of this machine's own health moving is said at once rather
    // than with the next minute's measure.
    let mut health = shared.health.subscribe();
    // What its runner drains as it stops is the lend file's lender; what
    // this node was handed to lend, as a room lends to itself, only the
    // node holds, so the node drains it too once asked to stop, taking
    // no new lend and letting those in flight end before the links go.
    let handed = Arc::clone(&shared.handed);
    let stop = async move {
        stop.await;
        let within = crate::lend::lender::LENDS_DRAIN_WITHIN;
        handed.drain(within, crate::stop::stopped()).await;
    };
    tokio::pin!(stop);
    // However the node ends, dropped mid-step as by its runtime ending
    // too, what it carries on in the background hears it.
    let _stops = Stops(shared.stopped.clone());
    // Lanes sprouted below a hold that went while the node was down end
    // at once; later ones as what is held changes, or with the minute.
    let sweeping = Arc::new(std::sync::atomic::AtomicBool::new(false));
    worker::end_orphans(&shared, &sweeping);
    let result = loop {
        tokio::select! {
            () = &mut stop => break Ok(()),
            // Taking clients ends only where one couldn't be taken for a
            // want that won't pass, which ends the node.
            Some(taken) = taking.join_next() => {
                break taken.unwrap_or_else(|error| Err(io::Error::other(error)));
            }
            Some(Found { dial, named }) = found.recv() => {
                let dial = Arc::new(dial);
                let quests = sharing.clone();
                let carries = (quests, shared.starting(&dial, &socket.path), refusals.clone());
                let whose = Whose::Given(named);
                let (store, membership) = (store.clone(), membership.clone());
                let linked = keep_linked(dial, store, membership, carries, whose, || false);
                links.spawn(async move {
                    linked.await;
                });
            }
            Some((made, unwanted)) = made.recv() => {
                let dial = shared.book_for(&made);
                let quests = sharing.clone();
                let carries = (quests, shared.starting(&dial, &socket.path), refusals.clone());
                let kept = shared.kept_past_handover(&made);
                let (store, membership) = (store.clone(), membership.clone());
                let whose = Whose::Made;
                let linked = keep_linked(dial.clone(), store, membership, carries, whose, kept);
                let keeping = shared.keeping(&made);
                links.spawn(keep_made(dial, made, keeping, unwanted, linked));
            }
            Some(()) = held.recv() => {
                worker::end_orphans(&shared, &sweeping);
                // A worker's session that stood for a hold now gone goes.
                holdings.let_go_ended(&shared);
                drop(shared.judge_sessions_apart());
            }
            () = shared.rejudge.notified() => drop(shared.judge_sessions_apart()),
            Some(working) = judged.recv() => {
                // A session seen arriving where it was carried may let the
                // trees it left here go.
                shared.settle_moved();
                // A room's session may have raised or lowered a secret ask.
                shared.ask_secrets();
                // A held session going idle, or busy, may let it sleep.
                awake.keep(awake::wanted(working, power.as_ref()));
            }
            // A park's marker says nothing of the session itself, so only
            // how it stands, which records read from the markers, moves.
            Some(()) = parks.recv() => shared.said.sessions_moved(),
            // The slot lives as long as the node, so it never closes.
            Ok(()) = health.changed() => shared.keep_health(health.borrow_and_update().clone()),
            // A holder that ended without letting its session go says
            // nothing, so what is held is looked at each minute too.
            _ = leaving.tick() => {
                worker::end_orphans(&shared, &sweeping);
                holdings.let_go_ended(&shared);
                power = shared.each_minute();
            }
            () = changed(&mut quests_told) => shared.said.ended_moved(),
            gathered = changes.gathered() => {
                let Some(gathered) = gathered else {
                    break Err(io::Error::other("the store stopped telling its changes"));
                };
                for change in gathered {
                    shared.changed(change);
                }
            }
        }
    };
    // A link stopped mid-step can't say its sessions are out of reach, so
    // once every one has stopped and given up its claim, the node says so
    // for them.
    let stopping = std::time::Instant::now();
    // Nothing is taken once the node stops, as before, though the socket
    // stays bound until it is let go below.
    taking.shutdown().await;
    seeing_fences.abort();
    signalling.abort();
    telling.abort();
    feeding.abort();
    sensing.abort();
    indexing.abort();
    // Neither the easing, the keeping of receptors nor the tidying of
    // messages outlives the node.
    for task in [&easing, &keeping_receptors, &tidying]
        .into_iter()
        .flatten()
    {
        task.abort();
    }
    links.shutdown().await;
    let ended = stopping.elapsed();
    let letting_go = std::time::Instant::now();
    // What this run saw of each machine out of reach is put away, so the
    // time the node is down isn't counted as seen at its next start.
    store::stop_seeing_out_of_reach(&store, began, jiff::Timestamp::now().as_millisecond())?;
    drop(socket);
    drop(workers);
    // A stop's time is the service manager's to bound, so each is said.
    said!(
        "stopped: its links ended in {} ms, and what they carried was let go in {} ms more",
        ended.as_millis(),
        letting_go.elapsed().as_millis(),
    );
    result
}

/// How a kept link ended, where it did: a link is otherwise kept for as
/// long as the node runs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Linked {
    /// The machine's work handed over, and it was released.
    HandedOver,
    /// The machine's provider says it no longer exists, in these words.
    Gone(String),
    /// The machine's provider says it is stopped, in these words.
    Stopped(String),
    /// What named the machine no longer does.
    Unnamed,
}

/// Whose a kept link's machine is, which says what ends its link.
enum Whose {
    /// This node made it, so its link ends once its provider says it is
    /// gone or stopped.
    Made,
    /// The node was given it, so its link ends once what named it no
    /// longer does. It is dialled again after its provider says it is
    /// gone, since the node can't let it go, and after it says it is
    /// stopped once it is named afresh, since dialling it before only
    /// fails again.
    Given(Named),
}

impl Whose {
    /// The write that names the machine now, as [`Named::write`] says;
    /// none for one this node made.
    fn write(&self) -> u64 {
        match self {
            Self::Made => 0,
            Self::Given(named) => named.write(),
        }
    }
}

/// The refusal a way in described as `described` said, where it counts:
/// only one that brought no link up, `unheard`, refuses. Once one came
/// up, it was the far machine's to say, so it is only told.
fn refusal<'a>(described: &str, said: Option<&'a refused::Said>, unheard: bool) -> Option<&'a str> {
    let Some(refused::Said::TurnedAway(why)) = said else {
        return None;
    };
    if unheard {
        return Some(why);
    }
    said!(
        "{described} said it turned this machine away ({why}), but its link came up, \
         so that was said there and it is dialled again"
    );
    None
}

/// Keeps a link up as [`linking`] does, and for a machine the node was
/// given, until what named it no longer does, as when its line is taken
/// out of the links file.
async fn keep_linked(
    dial: Arc<impl Dial>,
    store: impl Store,
    membership: impl Membership,
    carries: (Option<Places>, Starting, Refusals),
    whose: Whose,
    kept: impl Fn() -> bool,
) -> Linked {
    let Whose::Given(named) = &whose else {
        return linking(dial, store, membership, carries, &whose, kept).await;
    };
    let (named, described) = (named.clone(), dial.describe());
    let (ending, marking) = (Arc::clone(&dial), store.clone());
    tokio::select! {
        linked = linking(dial, store, membership, carries, &whose, kept) => linked,
        () = named.unnamed() => {
            said!("nothing names {described} now, so its link ends");
            // The link was dropped mid-run, so it never marked itself
            // left, and its machine would stand ready with nothing
            // carrying it; the claim it held went with it.
            // Nothing names it to come back, so it leaves the realm, as
            // one the node made does, and the sessions it carried go
            // with it rather than reading out of reach; with no mark of
            // the node's, so a line put back links it again as it says.
            if let Some(machine) = ending.machine() {
                let at = jiff::Timestamp::now();
                store::ended_unmarked(&marking, &machine, at.as_millisecond());
                if store::left_unheld(&marking, &machine, at) {
                    said!("{machine} leaves the realm, as nothing names it to come back");
                }
            }
            Linked::Unnamed
        }
    }
}

/// The hold of the way `dial` on the machine it reaches among this
/// node's ways in, once it knows which that is: none before a link over
/// it has said, nor for a way that never keeps its machine's name, as
/// the node's own `--ssh`. Where another way carries that machine,
/// this one gives way until that one lets it go, saying so as it
/// starts to and as it is dialled again: dialled meanwhile, its link
/// would take the other's over as a newer link from the machine, and
/// the other's, dialled again, would take it back, for as long as both
/// were named. A hold it has already, `held`, is kept as it is.
async fn carrying_alone(
    dial: &impl Dial,
    carried: &refused::Carried,
    held: Option<refused::Carrying>,
) -> Option<refused::Carrying> {
    if held.is_some() {
        return held;
    }
    let machine = dial.machine()?;
    let mut gave_way = false;
    loop {
        let other = match carried.take(&machine, &dial.describe()) {
            Ok(carrying) => {
                if gave_way {
                    said!(
                        "{} is dialled again, as no other way carries {machine} now",
                        dial.describe()
                    );
                }
                return Some(carrying);
            }
            Err(other) => other,
        };
        if !std::mem::replace(&mut gave_way, true) {
            said!(
                "{} reaches {machine}, which {other} carries, so it isn't dialled until \
                 that way lets it go",
                dial.describe()
            );
        }
        carried.let_go(&machine).await;
    }
}

/// Keeps a link up for as long as the node runs, dialling again after each
/// drop, carrying the quests shared and starts. A link whose way in turned
/// this machine away waits until its refusal is withdrawn instead, logging
/// it once. A way in saying its machine is gone or stopped ends the link
/// of one this node made, as [`Whose`] says, since nothing is left to
/// dial; one the node was given is dialled again. A machine whose
/// handover `kept` says keeps it, as a room made for agents while cells
/// may still come, isn't released as it hands over but dialled again, so
/// what keeps it lets it go once it has stood empty.
async fn linking(
    dial: Arc<impl Dial>,
    store: impl Store,
    membership: impl Membership,
    (shares, starting, refusals): (Option<Places>, Starting, Refusals),
    whose: &Whose,
    kept: impl Fn() -> bool,
) -> Linked {
    let words = dial.there(&[]);
    if refusals.stands(&words) {
        said!(
            "{} turned this machine away before, so it isn't dialled {}",
            dial.describe(),
            until_withdrawn(&refusals, &words),
        );
        tried_again(&*dial, &refusals, refusals.withdrawn(&words).await);
    }
    let (mut wait, mut ever_up, mut carrying) = (REDIAL_FIRST, false, None);
    loop {
        // Held from before the dial, so no other way of this node's to
        // the same machine is dialled meanwhile, and through the next
        // dial by a way whose link came up, so the way that carries a
        // machine goes on carrying it across a drop.
        carrying = carrying_alone(&*dial, &refusals.carried, carrying).await;
        let started = tokio::time::Instant::now();
        // What names the machine as it is dialled, so one named afresh
        // while its way in was saying it is stopped is dialled again.
        let write = whose.write();
        let dialling = dial.dial(&membership.hello().realm).await;
        let dialled = dialling.is_ok();
        let (ended, said) = match dialling {
            Ok(mut connection) => {
                let said = connection.said.take();
                let starting = Some(starting.clone());
                let ended = link::run(
                    store.clone(),
                    &membership,
                    connection,
                    shares.clone(),
                    starting,
                )
                .await;
                (ended, said_why(said).await)
            }
            Err(error) => (Err(error), None),
        };
        // A dial that can't even start fails at once, here, so it keeps
        // to a minute's waits rather than being taken as never up.
        let up = !matches!(&ended, Err(error) if link::never_up(error));
        // A way whose dial failed, or whose link never stood, lets its
        // machine go to any other: one turned away as it began, its
        // hello refused, carries nothing however often it is answered.
        carrying = carrying.filter(|_| dialled && !ended.as_ref().is_err_and(link::never_stood));
        // A way in turns this machine away before any link comes up, so
        // only one that brought none up refuses: once one did, what is
        // said may be the far machine's own words, quoting anything.
        let unheard = matches!(&ended, Err(error) if link::closed_unheard(error));
        if let Some(why) = refusal(&dial.describe(), said.as_ref(), unheard) {
            said!(
                "{} turned this machine away ({why}), so it isn't dialled again {}",
                dial.describe(),
                until_withdrawn(&refusals, &words),
            );
            if let Err(error) = refusals.remember(&words, why) {
                said!("its refusal isn't remembered past this node: {error}");
            }
            // A machine that turns this one away answered, so it isn't
            // stopped, and its refusal is said as any other's is.
            said_otherwise(&*dial, &store);
            carrying = None;
            tried_again(&*dial, &refusals, refusals.withdrawn(&words).await);
            wait = REDIAL_FIRST;
            continue;
        }
        if let Err(error) = refusals.forget(&words) {
            said!("a refusal of {} wasn't forgotten: {error}", dial.describe());
        }
        match heeded(&dial.describe(), said, unheard, whose) {
            Heeded::Ends(linked) => return linked,
            Heeded::Afresh(said) => {
                carrying = None;
                stood_aside(&*dial, &store, whose, write, &said).await;
                wait = REDIAL_FIRST;
                continue;
            }
            // Its way in said something other than stopped this time, so
            // nothing says it is stopped now.
            Heeded::Redials => said_otherwise(dial.as_ref(), &store),
        }
        ever_up |= up;
        match ended {
            Ok(link::Ending::HandedOver) if kept() => said!(
                "the machine over {} handed over, but it is a room cells may still come to, \
                 so it is kept till it stands empty a while",
                dial.describe()
            ),
            Ok(link::Ending::HandedOver) => match released_whole(&dial, whose).await {
                Some(Ok(())) => {
                    said!(
                        "the machine over {} handed over and was released",
                        dial.describe()
                    );
                    return Linked::HandedOver;
                }
                Some(Err(error)) => said!(
                    "the machine over {} handed over, but wasn't released: {error}",
                    dial.describe()
                ),
                None => said!(
                    "the machine over {} handed over, but nothing here releases it",
                    dial.describe()
                ),
            },
            Ok(link::Ending::Left) => said!("the link over {} ended", dial.describe()),
            Err(error) => said!(
                "the link over {} failed: {}",
                dial.describe(),
                link::failure_said(&error)
            ),
        }
        let (now, next) = redial_waits(wait, started.elapsed(), up, ever_up);
        tokio::time::sleep(now).await;
        wait = next;
    }
}

/// How long a link waits before it dials again, and the wait after that,
/// from `wait`, this one's, whether the last link came `up`, having
/// `stood` this long, and whether any link to the machine came up
/// `ever` since this node started. A link that stood a while starts the
/// waits over; each failure in a row doubles the wait, to
/// [`REDIAL_MOST`] for a machine that came up ever, so one asleep or cut
/// off a while is linked again within a minute of its waking, or past it
/// to [`REDIAL_UNHEARD_MOST`] for one that never did, however long its
/// dial took to say so.
fn redial_waits(wait: Duration, stood: Duration, up: bool, ever: bool) -> (Duration, Duration) {
    let most = if ever {
        REDIAL_MOST
    } else {
        REDIAL_UNHEARD_MOST
    };
    let wait = if up && stood > REDIAL_MOST {
        REDIAL_FIRST
    } else {
        wait.min(most)
    };
    (wait, (wait * 2).min(most))
}

/// Says, whole, that a machine is stopped since the time given, on its
/// provider's words, as [`Keeping`] keeps it.
type SaysStopped = Box<dyn FnOnce(jiff::Timestamp, &str) + Send>;

/// Says a made machine left at a time, ending its link by the second
/// it is handed, as [`Keeping`] keeps it.
type SaysLeft = Box<dyn FnOnce(jiff::Timestamp, &mut dyn FnMut()) + Send>;

/// Where a machine made from an offer is kept: the book of what was made
/// and let go, its leaving from the realm's machines once let go, and
/// its booking, taken away then, so no start is held to a machine that
/// is gone.
struct Keeping {
    book: Book,
    /// Says, whole, that the machine left at the time given, unless a
    /// make of its name was booked since, ending its link by what it
    /// is handed as it does ([`Shared::leaves`]).
    leaves: SaysLeft,
    /// Says, whole, that the machine is stopped since the time given, on
    /// its provider's words, unless a make of its name was booked since.
    stops: SaysStopped,
    unbook: Box<dyn FnOnce() + Send>,
    /// How it is used now, so a room made for agents is let go once it
    /// has stood empty a while ([`demand::emptied`]).
    used: Box<dyn Fn() -> demand::Use + Send>,
}

/// Tells `to_dial` of each machine `book` says this node made before it
/// started and hasn't let go, so it links each, as it would one it made
/// now. Nothing ever finds one of these unwanted, so it is let go at its
/// time or once its work hands over. One whose time passed while the node
/// was down was ended by its provider, so it is booked as let go and
/// leaves the realm's machines, its name its way's no more
/// ([`forget_kept`]). Its provider is the one of `providers`
/// named the same, or else the same program built again into the Nix
/// store, as an upgrade moves its path; one whose provider the node no
/// longer asks is left to end at its time, since the node runs only the
/// programs it was given.
fn redial_standing(
    book: &Book,
    providers: &[String],
    store: &impl Store,
    to_dial: &mpsc::UnboundedSender<(Made, Arc<Notify>)>,
) {
    let standing = match book.standing() {
        Ok(standing) => standing,
        Err(error) => {
            said!("the book of machines made can't be read, so none is linked again: {error}");
            return;
        }
    };
    if standing.unread > 0 {
        said!(
            "{} lines of the book of machines made can't be read, so what they kept isn't linked again",
            standing.unread
        );
    }
    if !standing.unnamed.is_empty() {
        said!(
            "{} machines were kept in the book before makes named their realm, so none is linked again; each ends at its time",
            standing.unnamed.len()
        );
    }
    let now = jiff::Timestamp::now();
    for mut made in standing.made {
        if made.until <= now {
            let why = "its time was up while its node was down";
            said!("{} was let go: {why}", made.machine);
            store::left(store, &made.machine, now);
            forget_kept(store, &made);
            if let Err(error) = book.released(&made, why) {
                said!(
                    "{} was let go, but the book doesn't say so: {error}",
                    made.machine
                );
            }
        } else if let Some(asked) = still_asked(providers, &made.provider) {
            said!(
                "{} was made before this node started, so it is linked again",
                made.machine
            );
            made.provider.clone_from(asked);
            // Named again, as a make now is once its start lands: its
            // start ended with the node that asked it, and one made before
            // makes were named, or whose naming failed, is named now.
            name_made_room(book, &made);
            // The loop that reads it hasn't started, so it holds the sender.
            // Nothing is told on this Notify: no start waits on a machine
            // made before the node did, so none finds it unwanted, and it is
            // let go at its time or once its work hands over.
            let _ = to_dial.send((made, Arc::new(Notify::new())));
        } else {
            said!(
                "{} was made by {}, which this node no longer asks, so it ends at its time",
                made.machine,
                made.provider
            );
        }
    }
}

/// The one of `providers` that is `provider`, or else the only one that is
/// it built again into the Nix store: the same path past the store's hash.
/// Each is read through its links too, so a provider asked by a link into
/// the store is still the one that made a machine by the path it names,
/// and the other way round, and stays so once the link names a new build.
fn still_asked<'a>(providers: &'a [String], provider: &str) -> Option<&'a String> {
    asked_through(providers, provider, resolved)
}

/// [`still_asked`], with each path read through its links by `resolve`.
fn asked_through<'a>(
    providers: &'a [String],
    provider: &str,
    resolve: impl Fn(&str) -> String,
) -> Option<&'a String> {
    if let Some(same) = providers.iter().find(|one| *one == provider) {
        return Some(same);
    }
    let theirs = resolve(provider);
    let ours = providers
        .iter()
        .map(|one| (one, resolve(one)))
        .collect::<Vec<_>>();
    if let Some(&(same, _)) = ours.iter().find(|(_, path)| *path == theirs) {
        return Some(same);
    }
    let built = past_the_hash(&theirs)?;
    let mut again = ours
        .iter()
        .filter(|(_, path)| past_the_hash(path) == Some(built));
    match (again.next(), again.next()) {
        (Some(&(only, _)), None) => Some(only),
        _ => None,
    }
}

/// `path` with every link in it followed, or as it is where that can't be
/// done, as for a build the store has since let go.
fn resolved(path: &str) -> String {
    fs::canonicalize(path)
        .ok()
        .and_then(|real| real.into_os_string().into_string().ok())
        .unwrap_or_else(|| path.to_owned())
}

/// What follows the hash in a path in the Nix store, such as
/// `lend-1.0/bin/lend`.
fn past_the_hash(path: &str) -> Option<&str> {
    let (hash, rest) = path.strip_prefix("/nix/store/")?.split_at_checked(32)?;
    let rest = rest.strip_prefix('-')?;
    hash.bytes()
        .all(|byte| byte.is_ascii_alphanumeric())
        .then_some(rest)
}

/// How long a release that failed waits before each time it is asked
/// again, as a provider whose machine has just gone may still be clearing
/// it away. The asks and their waits end within [`RELEASED_WITHIN`], and
/// so within [`ENDED_LET_GO_AFTER`], so a machine whose time was up is
/// booked by what keeps it, not by [`let_go_ended`] too.
const RELEASE_AGAIN_AFTER: [Duration; 3] = if cfg!(test) {
    [Duration::from_millis(10); 3]
} else {
    [
        Duration::from_secs(30),
        Duration::from_secs(2 * 60),
        Duration::from_secs(5 * 60),
    ]
};

/// Keeps a machine made from an offer `linked` until it is done with:
/// until its work has handed over and it was released, it isn't wanted
/// once made, or its time is up, when it is released, or its provider
/// says it is gone, when it is released too, so nothing it left is kept.
/// It leaves the realm's machines at once, so nothing lists a machine
/// that is gone, even while a release that fails is asked again, as
/// [`RELEASE_AGAIN_AFTER`] says. Keeps in the book that it was let go,
/// and why, once the release has ended. One its provider says is
/// stopped is left as [`unlinked`] says, never released.
async fn keep_made(
    dial: Arc<Program>,
    made: Made,
    Keeping {
        book,
        leaves,
        stops,
        unbook,
        used,
    }: Keeping,
    unwanted: Arc<Notify>,
    linked: impl Future<Output = Linked>,
) {
    let left = jiff::Timestamp::now().duration_until(made.until);
    // A room's link keeps it past its handover ([`keep_linked`]), so it is
    // let go here once nothing has run there a while.
    let emptied = demand::emptied(used);
    // Kept past the choice below, so its link is ended by the leaving
    // and nowhere before it.
    let mut linked = Box::pin(linked);
    // A link lets its machine go itself once its work has handed over.
    let (release, gone) = tokio::select! {
        linked = &mut linked => match linked {
            Linked::HandedOver => (None, false),
            Linked::Gone(said) => (Some(format!("its provider says it is gone ({said})")), true),
            Linked::Stopped(said) => {
                let why = format!("its provider says it is stopped ({said})");
                // It stays among the machines, read as stopped, rather than
                // leaving, so nothing reads it as lost or gone.
                let by = refused::stopped_by(&said).to_owned();
                return unlinked(&made, &why, Box::new(move |at| stops(at, &by)), unbook);
            }
            Linked::Unnamed => {
                let leaves = Box::new(move |at: jiff::Timestamp| leaves(at, &mut || ()));
                return unlinked(&made, "nothing names it now", leaves, unbook);
            }
        },
        () = unwanted.notified() => {
            (Some("nothing started on it once it was made".to_owned()), false)
        }
        () = emptied => (Some(demand::emptied_why()), false),
        () = tokio::time::sleep(Duration::try_from(left).unwrap_or_default()) => {
            (Some("its time was up".to_owned()), false)
        }
    };
    // A make of the same name since stands, so its sessions and its
    // record are its own: the leaving is said whole under the bookings'
    // lock, where no such make can be booked meanwhile. Its link, where
    // it stands yet, is dropped by the leaving, which tells what that
    // kept of what waited from what was kept before.
    let mut link = Some(linked);
    leaves(jiff::Timestamp::now(), &mut || drop(link.take()));
    unbook();
    let why = match release {
        None => "its work handed over".to_owned(),
        Some(why) => match released(&*dial).await {
            Some(Ok(())) => why,
            // A machine gone has no time left to end at, so what it left
            // is its provider's to clear.
            Some(Err(error)) if gone => format!(
                "{why}, but it wasn't released, asked {} times, so what it left stays: {error}",
                RELEASE_AGAIN_AFTER.len() + 1
            ),
            Some(Err(error)) => format!(
                "{why}, but it wasn't released, asked {} times, so it ends at its time: {error}",
                RELEASE_AGAIN_AFTER.len() + 1
            ),
            None => format!("{why}, but nothing releases it, so it ends at its time"),
        },
    };
    said!("{} was let go: {why}", made.machine);
    if let Err(error) = book.released(&made, &why) {
        said!(
            "{} was let go, but the book doesn't say so: {error}",
            made.machine
        );
    }
}

/// Lets go of the link of `made`, for `why`, without releasing it, as one
/// its provider says is stopped, which keeps what lanes left there: it
/// is said as `ends` says, reading stopped or leaving the realm's
/// machines, and takes no start, but the book keeps it standing, so a
/// node started again before its time dials it again.
fn unlinked(
    made: &Made,
    why: &str,
    ends: Box<dyn FnOnce(jiff::Timestamp) + Send>,
    unbook: Box<dyn FnOnce() + Send>,
) {
    ends(jiff::Timestamp::now());
    unbook();
    said!(
        "{} isn't dialled again until the node starts again, nor released, so what it \
         holds is kept: {why}",
        made.machine
    );
}

/// How long releasing a machine is given in all, its asks again and their
/// waits included: a provider's release that never answers would
/// otherwise leave what keeps the machine waiting for good, and its book
/// never saying it was let go. It is under [`ENDED_LET_GO_AFTER`], with
/// time to spare for writing the book.
// In tests it stays well inside their patience but long enough that a
// stand-in's shell, slow on a loaded machine, isn't cut off mid-answer:
// at 2 s one was, and its test failed though nothing was wrong.
const RELEASED_WITHIN: Duration = if cfg!(test) {
    Duration::from_secs(20)
} else {
    Duration::from_secs(9 * 60)
};

/// What a link does on what its way in said of its machine, as
/// [`linking`] heeds it.
enum Heeded {
    /// The link ends, as this says.
    Ends(Linked),
    /// Its machine is stopped, as its way in's line says, so it is dialled
    /// again at once once what names it names it afresh ([`stood_aside`]).
    Afresh(String),
    /// It is dialled again after the wait a dropped link waits.
    Redials,
}

/// What `said` means for a link over `described`, whose way in brought no
/// link up where `unheard`, for a machine `whose` says. A provider says
/// its machine is gone or stopped before it dials, so only a way in that
/// brought no link up says it: once one did, what is said may be the
/// machine's own, which can't let itself go. One the node was given and
/// said to be stopped waits until what names it names it afresh, as
/// [`stood_aside`] says.
fn heeded(described: &str, said: Option<refused::Said>, unheard: bool, whose: &Whose) -> Heeded {
    match said {
        Some(refused::Said::Gone(why)) if unheard && matches!(whose, Whose::Made) => {
            Heeded::Ends(Linked::Gone(why))
        }
        Some(refused::Said::Stopped(why)) if unheard => match whose {
            Whose::Made => Heeded::Ends(Linked::Stopped(why)),
            Whose::Given(named) => {
                said!(
                    "{described} says its machine is stopped ({why}), so it isn't dialled again \
                     until {}",
                    named.afresh_by()
                );
                Heeded::Afresh(why)
            }
        },
        Some(refused::Said::Gone(why)) => {
            let because = if unheard {
                "the node was given it"
            } else {
                "its link came up, so that was said there"
            };
            said!(
                "{described} says its machine is gone ({why}), but {because}, so it is dialled \
                 again"
            );
            Heeded::Redials
        }
        Some(refused::Said::Stopped(why)) => {
            said!(
                "{described} says its machine is stopped ({why}), but its link came up, so that \
                 was said there, and it is dialled again"
            );
            Heeded::Redials
        }
        Some(refused::Said::TurnedAway(_)) | None => Heeded::Redials,
    }
}

/// Marks the machine `dial` reaches, where a link has named it, as no
/// longer stopped, since its way in said otherwise.
fn said_otherwise(dial: &impl Dial, store: &impl Store) {
    if let Some(machine) = dial.machine() {
        store::no_longer_stopped(store, &machine);
    }
}

/// Waits, for a machine `whose` says the node was given and whose way in
/// `dial` says is stopped, until what names it names it afresh since
/// `write`, as its way in's line `said` says. Meanwhile it reads stopped
/// on those words, as a stopped machine the node made does ([`unlinked`]),
/// and the sessions it carried here are let go, so nothing reads a
/// machine stopped on purpose as one out of reach, with no mark of the
/// node's, so its next link's word of it stands
/// ([`store::stopped_unheld`]). One another link holds, as one that
/// dialled in, stays as that link says. One whose name no link has said
/// since the node started is said by the name kept when one last did
/// ([`Store::named_over`]), so a restart doesn't read a machine still
/// stopped as out of reach; one no link over its way ever named reads as
/// it last did.
async fn stood_aside(dial: &impl Dial, store: &impl Store, whose: &Whose, write: u64, said: &str) {
    let Whose::Given(named) = whose else {
        return;
    };
    let (at, by) = (jiff::Timestamp::now(), refused::stopped_by(said));
    let kept = || dial.lasting().and_then(|way| store.named_over(&way));
    let Some(machine) = dial.machine().or_else(kept) else {
        said!(
            "{} is said stopped, but no link over it has named its machine, so it reads as \
             it did",
            dial.describe()
        );
        named.afresh(write).await;
        return;
    };
    match store::stopped_unheld(store, &machine, at, by) {
        store::StopSaid::Reads(Readiness::Stopped) => {
            said!("{machine} reads stopped till it is named afresh");
        }
        store::StopSaid::Reads(_) => {
            said!(
                "{machine} is said stopped, but declared nothing, so it reads out of reach till \
                 it is named afresh"
            );
        }
        store::StopSaid::Unkept => {
            said!("{machine} is said stopped, but that isn't kept, so it reads as it did");
        }
        store::StopSaid::Held => {
            said!("{machine} is said stopped, but another link holds it, so it stays");
        }
    }
    named.afresh(write).await;
}

/// What `dial` says of releasing its machine as its work hands over. For
/// one the node was given, it is asked on a task of its own, so a link
/// ended meanwhile, as its line is taken out of the links file, can't
/// cut the release off part-way. One the node made is asked here, since
/// what ends its link, as its time coming, releases it itself, and a
/// release left running would be asked twice at once.
async fn released_whole(dial: &Arc<impl Dial>, whose: &Whose) -> Option<io::Result<()>> {
    if matches!(whose, Whose::Made) {
        return dial.release().await;
    }
    let releasing = Arc::clone(dial);
    tokio::spawn(async move { releasing.release().await })
        .await
        .unwrap_or_else(|error| Some(Err(io::Error::other(error))))
}

/// What `dial` says of releasing its machine, asked again after each
/// wait of [`RELEASE_AGAIN_AFTER`] while it fails, and its last answer;
/// a failure once [`RELEASED_WITHIN`] has passed, the ask under way let
/// go.
async fn released(dial: &impl Dial) -> Option<io::Result<()>> {
    tokio::time::timeout(RELEASED_WITHIN, releasing(dial))
        .await
        .unwrap_or_else(|_| {
            Some(Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("no release answered within {} s", RELEASED_WITHIN.as_secs()),
            )))
        })
}

/// What `dial` says of releasing its machine, asked again after each
/// wait of [`RELEASE_AGAIN_AFTER`] while it fails, and its last answer,
/// however long that takes.
async fn releasing(dial: &impl Dial) -> Option<io::Result<()>> {
    let mut answer = dial.release().await;
    for wait in RELEASE_AGAIN_AFTER {
        let Some(Err(error)) = &answer else {
            break;
        };
        said!(
            "the machine over {} wasn't released, so it is asked again in {} s: {error}",
            dial.describe(),
            wait.as_secs()
        );
        tokio::time::sleep(wait).await;
        answer = dial.release().await;
    }
    answer
}

/// How long past its time a machine made is given to be let go by what
/// keeps it, before [`let_go_ended`] lets it go instead.
const ENDED_LET_GO_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// How long past its time a make that names no realm is still looked
/// for among the realm's machines: nothing books it let go, so past this
/// its name is no longer taken for that machine's.
const UNNAMED_LOOKED_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(7 * 24);

/// `machine` as leaving no later than the make that made it ends, where
/// `ends` holds one: its provider ends it then whatever it declares, so
/// a machine made to live an hour that declares no leaving never reads
/// to a carry as staying. A machine no make booked, or one that declares
/// nothing, is as it said.
fn leaving_as_made(
    mut machine: facts::Machine,
    ends: &BTreeMap<String, jiff::Timestamp>,
) -> facts::Machine {
    if let (Some(end), Some(said)) = (ends.get(&machine.name), machine.declared.as_mut()) {
        said.leaves_at = Some(said.leaves_at.map_or(*end, |leaves| leaves.min(*end)));
    }
    machine
}

/// Of the machines `released`, those no link reaches, as
/// [`let_go_ended`] judges one: one the realm doesn't list, or lists as
/// unreachable. One of the same name a link reaches, made again
/// elsewhere or whose release failed, isn't let go of yet.
fn unreached(
    released: std::collections::BTreeSet<String>,
    store: &impl Store,
) -> std::collections::BTreeSet<String> {
    let machines = store.machines();
    let unreached = |name: &String| {
        machines
            .iter()
            .find(|one| one.name == *name)
            .is_none_or(|one| unreached_as(one.state))
    };
    released.into_iter().filter(unreached).collect()
}

/// Whether a machine reading `state` is one no link reaches, as
/// [`let_go_ended`] judges one: out of reach, or stopped, since a stopped
/// machine past its time is spent, its provider having ended it then
/// whatever its state. Named, so a state added later fails toward
/// keeping it.
fn unreached_as(state: Readiness) -> bool {
    matches!(state, Readiness::Unreachable | Readiness::Stopped)
}

/// Lets go of each machine `book` says was made and stands, though its
/// time was up [`ENDED_LET_GO_AFTER`] before `now`, where no link reaches
/// it. Its provider ended it at its time whatever else happened, so one
/// deleted where this node never saw, made by a provider it no longer
/// asks, or kept before makes named their realm, would otherwise stay
/// among the realm's machines, out of reach, for good.
///
/// Only one the realm lists as out of reach or stopped, or doesn't list,
/// is let go ([`unreached_as`]): one a link reaches is alive, and a state
/// that comes later fails toward keeping it. A name a make not yet ended holds is that make's,
/// so none ended under it leaves the realm's machines. One this realm's
/// book names is booked as let go; one that names no realm is nobody's
/// to book, so it only leaves this realm's machines, once, and only
/// within [`UNNAMED_LOOKED_FOR`] of its time. Answers the makes booked as
/// let go.
///
/// A make booked as let go has its machine said left by this node
/// ([`store::left`]), once, where the realm lists it, whatever the
/// machine said of its own leaving: one that said it leaves at its time
/// or declared nothing has no other word of this node's that it went,
/// and a secret ask from such a room, which waits on that word
/// ([`Shared::rooms_let_go`]), would wait out its hour. One listed no
/// more is only booked, since a record that can't be read for a minute
/// reads the same. None is said of a name `newer` says the node books
/// at another place than the make's: a later make's, whose line the
/// book may never have kept, and told from the ended one by its place
/// alone.
fn let_go_ended(
    book: &Book,
    store: &impl Store,
    now: jiff::Timestamp,
    newer: impl Fn(&Made) -> bool,
) -> Vec<Made> {
    let standing = match book.standing() {
        Ok(standing) => standing,
        Err(error) => {
            said!(
                "the book of machines made can't be read, so none whose time is up is let go: {error}"
            );
            return Vec::new();
        }
    };
    let machines = store.machines();
    // A time past what a timestamp holds is never up.
    let past = |made: &Made, by: jiff::SignedDuration| {
        made.until.checked_add(by).is_ok_and(|at| at <= now)
    };
    let living: std::collections::BTreeSet<&str> = standing
        .made
        .iter()
        .filter(|made| !past(made, ENDED_LET_GO_AFTER))
        .map(|made| made.machine.as_str())
        .collect();
    let listed = |name: &str| machines.iter().find(|one| one.name == name);
    let unreached = |name: &str| listed(name).is_none_or(|one| unreached_as(one.state));
    // One that declared nothing has no time to leave by, as
    // [`store::left`] says, and one already left needn't be again, so
    // a make naming no realm, which nothing books, tries neither each
    // minute.
    let leaves = |name: &str| {
        !living.contains(name)
            && listed(name).is_some_and(|one| {
                unreached_as(one.state)
                    && one
                        .declared
                        .as_ref()
                        .is_some_and(|said| !said.has_left(now))
            })
    };
    // One this node already said left isn't said so again, as where
    // the book couldn't be written the minute before, or a name was
    // made twice.
    let unsaid = |made: &Made| {
        let name = &made.machine[..];
        let held = living.contains(name) || newer(made);
        !held && listed(name).is_some() && store.left_at(name).is_none()
    };
    let why = "its time was up and no link reached it";
    let mut gone = Vec::new();
    for made in standing
        .made
        .iter()
        .filter(|made| past(made, ENDED_LET_GO_AFTER))
    {
        if !unreached(&made.machine) {
            continue;
        }
        if unsaid(made) {
            said!("{} was let go: {why}", made.machine);
            store::left(store, &made.machine, now);
        }
        // Before the book says so, after which no minute comes back
        // to it: a node ended between the two forgets it at the next.
        forget_kept(store, made);
        if let Err(error) = book.released(made, why) {
            said!(
                "{} at {} was let go, but the book doesn't say so: {error}",
                made.machine,
                made.place
            );
        }
        gone.push(made.clone());
    }
    let named: std::collections::BTreeSet<&str> = standing
        .made
        .iter()
        .map(|made| made.machine.as_str())
        .collect();
    for made in &standing.unnamed {
        let lately = past(made, ENDED_LET_GO_AFTER) && !past(made, UNNAMED_LOOKED_FOR);
        if lately && !named.contains(made.machine.as_str()) && leaves(&made.machine) {
            said!("{} was let go: {why}", made.machine);
            store::left(store, &made.machine, now);
        }
    }
    gone
}

/// The way in a machine made as `made` is dialled by.
fn dialled(made: &Made) -> Program {
    Program {
        program: made.provider.clone(),
        place: made.place.clone(),
        // The provider said what it made, so the machine's own word
        // for its name isn't taken.
        named: Arc::new(std::sync::OnceLock::from(made.machine.clone())),
        // A machine made for the person is theirs, a peer as any
        // machine of the realm is; one an agent's make asked for is a
        // worker, so no agent makes a peer for itself.
        worker: made.asker.as_deref() != Some(made::PERSON),
    }
}

/// The words the name of `machine` is kept under once this node, which
/// made it, has let it go ([`forget_kept`]): those of no way in that
/// links, and each name's own, so none is ever the ninth that goes. A
/// way is said by its program's file name and its place
/// ([`link::dial::Program::lasting`]), and one that began with a NUL
/// is a program that can't be run, so no hello comes over it.
fn let_go_way(machine: &str) -> String {
    format!("\0let go {machine}")
}

/// Forgets the name the way `made` was dialled by kept for its machine
/// ([`Store::keep_named_over`]), as that machine is let go: its place
/// given out again, or another program of that file name at it, would
/// else say the name of a machine that is gone and be let in as it.
/// Only that way forgets it, so a newer make of the name, which is
/// dialled at another place, is kept by its own; and what the way
/// reached beside it stays. A node that dials the machine again, as
/// one started again does where the book keeps it standing, keeps the
/// name anew, as its provider said it.
///
/// The name is first kept as let go ([`let_go_way`]), in the store as
/// any way's names are: a known name no way keeps is the first way's
/// that keeps none, the old place among them, so forgetting alone
/// would let in more than it kept out. Kept so it is another way's to
/// every way that says it, past the node and under a build that knows
/// nothing of this, until the node next books a make of that name
/// ([`Shared::book_for`]). It is kept so whether or not a newer make
/// of the name stands: that one is booked says nothing of whether its
/// way keeps the name, its own dial is let in by the name it was made
/// under, and a name kept beside its make's way is refused to no way
/// that wasn't refused it already. Where it can't be kept so, its way
/// keeps it still.
fn forget_kept(store: &impl Store, made: &Made) {
    let Some(way) = dialled(made).lasting() else {
        return;
    };
    let name = &made.machine;
    if let Err(error) = store.keep_named_over(&let_go_way(name), name) {
        said!(
            "{name} isn't kept as let go, so it is still kept as a machine {way} reaches: {error}"
        );
        return;
    }
    said!("{name} is kept as let go: no other way in may say it until this node makes it again");
    if let Err(error) = store.forget_named_over(&way, &made.machine) {
        said!(
            "{} is still kept as a machine {way} reaches: {error}",
            made.machine
        );
    }
}

/// Who a provider is told asks for a machine ([`made::ASKER`]), and why
/// it is told [`made::UNKNOWN`] where it is.
struct Asker {
    told: String,
    unknown_because: Option<String>,
    /// Its own address where it is told [`made::PERSON`] by the person's
    /// grant to it ([`made::Grant`]) rather than being the person.
    granted: Option<String>,
}

/// `said` as a provider is told a mesh address, in capitals as the node
/// reads addresses: letters and digits, at most [`ADDRESS_MOST`], and
/// never [`made::PERSON`] or [`made::UNKNOWN`] whatever its case; else
/// nothing.
fn address_told(said: &str) -> Option<String> {
    let address = said.to_ascii_uppercase();
    let reads = !address.is_empty()
        && address.len() <= ADDRESS_MOST
        && address
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        && !address.eq_ignore_ascii_case(made::PERSON)
        && !address.eq_ignore_ascii_case(made::UNKNOWN);
    reads.then_some(address)
}

/// The longest a mesh address is read as, which a quest's six letters and
/// a session's eight hex digits fit.
const ADDRESS_MOST: usize = 16;

/// How long a machine made of `offer` for `work` is to live: past the
/// work's end by the time its sessions are given to hand over, though no
/// longer than the offer lives; or as long as the offer lives, where the
/// work doesn't say.
///
/// # Errors
///
/// When neither says, since no machine is made without an end.
fn lasting(work: &Work, offer: &Offer) -> Result<Duration, String> {
    let wanted = work
        .lasts
        .and_then(|lasts| Duration::try_from(lasts + handover::HANDOVER).ok());
    let offered = offer.lasts.map(Duration::from_secs);
    match (wanted, offered) {
        (Some(wanted), Some(offered)) => Ok(wanted.min(offered)),
        (Some(one), None) | (None, Some(one)) => Ok(one),
        (None, None) => Err(format!(
            "{} from {} would be made with no end, as neither it nor the work says how long \
             it lives; say how long the work lasts",
            offer.shape, offer.provider
        )),
    }
}

/// Why nothing was made for work no machine of the realm takes, as
/// `misses` say: each offer's reasons, as `offered` says, and each
/// provider that couldn't say what it offers.
fn nothing_offered(
    misses: &[Miss],
    offered: &[Miss],
    unanswered: &BTreeMap<String, String>,
) -> String {
    let mut why = format!("nowhere: {}", placement::said(misses));
    if offered.is_empty() && unanswered.is_empty() {
        why.push_str("; and no provider offers a machine");
    }
    if !offered.is_empty() {
        why.push_str("; and no offer would do: ");
        why.push_str(&placement::said(offered));
    }
    for (program, unsaid) in unanswered {
        // Writing to a string can't fail.
        let _ = write!(why, "; {program} couldn't say what it offers: {unsaid}");
    }
    why
}

/// What a way in that has ended said of the other machine, if anything.
async fn said_why(
    said: Option<tokio::task::JoinHandle<Option<refused::Said>>>,
) -> Option<refused::Said> {
    // The link is over and its process gone, so what it said is all but
    // read; a way in that hangs on to its output is taken as saying
    // nothing.
    tokio::time::timeout(SAID_WITHIN, said?).await.ok()?.ok()?
}

/// The group that reaches the session going by `address`.
fn peer(address: &str) -> Result<Group, String> {
    Group::new(format!("peer.{}", address.to_ascii_lowercase())).map_err(|error| error.to_string())
}

/// What has a refused link dialled again.
fn until_withdrawn(refusals: &Refusals, words: &[String]) -> String {
    let removed = refusals.record(words).map_or_else(
        || "until the node starts again".to_owned(),
        |record| format!("until {} is removed", record.display()),
    );
    match refusals.again_after {
        Some(after) => format!("{removed}, or for {} s", after.as_secs()),
        None => removed,
    }
}

/// Says that the link over `dial` is dialled again because its refusal
/// `lapsed`, having stood as long as `refusals` lets one, rather than
/// being withdrawn.
fn tried_again(dial: &impl Dial, refusals: &Refusals, lapsed: bool) {
    if let (true, Some(after)) = (lapsed, refusals.again_after) {
        said!(
            "{} turned this machine away {} s ago or more, so it is dialled again",
            dial.describe(),
            after.as_secs()
        );
    }
}

/// What the node's loop keeps of what it was given, apart from what it
/// shares with every client.
struct Kept {
    sharing: Option<Places>,
    refusals: Refusals,
    awake: Awake,
    /// What keeps the receptors, where the node has a folder of them,
    /// ended as the node stops.
    receptors: Option<tokio::task::JoinHandle<()>>,
    /// Whether what this machine holds is at work, as each judgement of
    /// the sessions apart found it.
    judged: mpsc::UnboundedReceiver<bool>,
}

/// Sets its flag as it drops: held by the node's loop, so the flag says
/// the node has stopped however it ends.
struct Stops(Arc<std::sync::atomic::AtomicBool>);

impl Drop for Stops {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// An ordered carry this node told a session here, kept a while so the
/// command telling several of a quest's sessions in a row may have the
/// node carry them all on with the last it tells, as it names them
/// `with` ([`Shared::ordered_carry`]).
#[derive(Clone)]
struct ToldCarry {
    /// The session told, as it stood then.
    session: Session,
    /// The quest it was carried in.
    quest: String,
    /// The orchestrator the node proved ordered it.
    by: String,
    /// The machine it goes to.
    to: String,
    /// When it was told, just before it was.
    began: jiff::Timestamp,
    /// Whether the node carries it on already.
    carried_on: bool,
}

/// How long a told carry is kept for a later one to name `with`. A
/// command tells each of a quest's sessions in a row, a few seconds
/// apart, so this is ample, and a carry asked again later is its own.
const TOLD_KEPT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// What a carry an orchestrator ordered is kept saying beside its steer:
/// the session asking, the quest, the chain the order was proved by, and
/// where that chain came from, so a forged one is traced.
fn ordered_kept(asker: &str, order: &ordered::Order) -> serde_json::Value {
    serde_json::json!({
        "asker": asker,
        "quest": order.quest,
        "chain": order.chain.iter().map(|link| serde_json::json!({
            "quest": link.quest,
            "orchestrator": link.orchestrator,
        })).collect::<Vec<_>>(),
        "source": chain::SOURCE,
    })
}

/// The addresses an ordered carry's steer names `with`, in capitals:
/// sessions of its quest told the same carry before it, which the node
/// may carry on with it. None where it names none.
fn carried_with(said: &serde_json::Value) -> Result<Vec<String>, String> {
    let Some(with) = said.get("with") else {
        return Ok(Vec::new());
    };
    let refused = || "an ordered carry's `with` is a list of addresses".to_owned();
    let mut addresses = with
        .as_array()
        .ok_or_else(refused)?
        .iter()
        .map(|one| {
            one.as_str()
                .filter(|it| !it.is_empty() && it.bytes().all(|byte| byte.is_ascii_alphanumeric()))
                .map(str::to_ascii_uppercase)
                .ok_or_else(refused)
        })
        .collect::<Result<Vec<_>, _>>()?;
    addresses.sort();
    addresses.dedup();
    Ok(addresses)
}

/// The carries `told` lately of the sessions going by `with`'s addresses
/// that a carry naming them is carried on with: each told this same carry
/// of `quest`, ordered `by` the same orchestrator and going `to` the same
/// machine, and none carried on yet, so none is carried twice. None where
/// `with` names none, or any it names wasn't so told.
fn told_with(
    told: &[ToldCarry],
    with: &[String],
    (quest, by, to): (&str, &str, &str),
) -> Option<Vec<ToldCarry>> {
    if with.is_empty() {
        return None;
    }
    with.iter()
        .map(|address| {
            told.iter()
                .rev()
                .find(|one| {
                    one.session.address.eq_ignore_ascii_case(address)
                        && one.quest == quest
                        && one.by == by
                        && one.to == to
                })
                .filter(|one| !one.carried_on)
                .cloned()
        })
        .collect()
}

/// Who asked a carry of itself, as the node judged them while they ran,
/// which the node's own asks carrying it on are judged as, since by then
/// the session and the command below it have ended; or who asked a
/// sprout on the worker socket, as the kernel and the node's own listing
/// named them, since that ask reaches no client the node could judge.
struct Vouched {
    /// Who asked, as [`asker::judge`] told it.
    by: By,
    /// The session its starts count toward.
    charged: Option<String>,
    /// The sessions claiming it, each with its quest, where it was shown
    /// unfenced, as [`Shared::unfenced_asking`] says.
    unfenced: Option<Vec<(String, serde_json::Value)>>,
    /// The hold here whose session sprouted the start, which the book
    /// keeps, so the start ends once that hold is gone.
    sprouted_from: Option<String>,
}

/// The machine a rooms ask names, trimmed, where it reads as a machine's
/// name does: letters, digits, `.`, `-` and `_` alone, so what is
/// written in `agent-rooms` is the machine judged and no other, never a
/// `#` or a line's end that would read as something else.
fn room_named(machine: Option<&str>) -> Result<String, String> {
    let name = machine
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "name the machine".to_owned())?;
    let plain = |one: char| one.is_ascii_alphanumeric() || matches!(one, '.' | '-' | '_');
    if name.len() > 253 || !name.chars().all(plain) {
        return Err(format!(
            "\"{}\" isn't a machine's name, which holds only letters, digits, '.', '-' and \
             '_'",
            name.escape_debug()
        ));
    }
    Ok(name.to_owned())
}

/// Names `machine` a room in `book`'s rooms file for `who`, where
/// [`may_name_room`] lets it, saying whether that changed the file, or
/// why not. It is judged again once written, so a release whose book
/// line landed meanwhile, which takes the name out only after it, never
/// leaves the name behind it.
fn name_room_for(book: &Book, machine: &str, who: &str) -> Result<bool, String> {
    let refused = |why: String| {
        said!("{who} asked to name {machine} a room, refused: {why}");
        why
    };
    may_name_room(book, machine, who).map_err(refused)?;
    let named = book
        .name_room(machine)
        .map_err(|error| format!("{machine} isn't named a room: {error}"))?;
    // Only a name this ask wrote is taken back: one there before it is
    // left to its own release or remove.
    if let Err(why) = may_name_room(book, machine, who) {
        return Err(match named.then(|| book.unname_room(machine)) {
            None | Some(Ok(_)) => refused(why),
            Some(Err(error)) => refused(format!("{why}; and it stays named one: {error}")),
        });
    }
    Ok(named)
}

/// Where a node's looks may carry to ease its machine: the workers it
/// was told by name, and, where it is held to a file, only the machines
/// the file names, read anew at each look, so a machine lent to work,
/// which sheds onto others lent as it is, is told which as they come
/// and go, and never carries onto the person's own. The file is a
/// machine's name a line, past blank lines and those opening `#`, and
/// is trusted as the links file is ([`link::discovery::read`]). While
/// it can't be read, or names none, the node carries nowhere.
struct EasesOnto {
    /// The workers it was told by name.
    workers: std::collections::BTreeSet<String>,
    /// The file it is held to, if any.
    file: Option<PathBuf>,
    /// What the file last said, or why it couldn't be read, as the log
    /// was last told.
    said: Option<Result<std::collections::BTreeSet<String>, String>>,
}

impl EasesOnto {
    /// The workers a look may carry to now, and, where the node is held
    /// to a file, the only machines it may: those the file names now,
    /// each a worker it may carry to as one told by name is. The log is
    /// told what the file says whenever that changes.
    async fn looked(
        &mut self,
    ) -> (
        std::collections::BTreeSet<String>,
        Option<std::collections::BTreeSet<String>>,
    ) {
        let Some(file) = self.file.clone() else {
            return (self.workers.clone(), None);
        };
        let reading = file.clone();
        let named = tokio::task::spawn_blocking(move || link::discovery::read(&reading))
            .await
            .unwrap_or_else(|error| Err(error.to_string()))
            .map(|said| {
                said.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(str::to_owned)
                    .collect::<std::collections::BTreeSet<String>>()
            });
        if self.said.as_ref() != Some(&named) {
            said!("{}", eases_onto_said(&file, &named));
            self.said = Some(named.clone());
        }
        let only = named.unwrap_or_default();
        (self.workers.union(&only).cloned().collect(), Some(only))
    }
}

/// What a node held to `file` for where it eases onto says in its log:
/// the machines `named` in it, the only ones it carries onto, or that it
/// carries nowhere, and why.
fn eases_onto_said(
    file: &Path,
    named: &Result<std::collections::BTreeSet<String>, String>,
) -> String {
    let file = file.display();
    match named {
        Ok(named) if named.is_empty() => {
            format!("to ease its machine this node carries nowhere: {file} names no machine")
        }
        Ok(named) => format!(
            "to ease its machine this node carries only onto the machines {file} names: {}",
            named
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Err(why) => {
            format!("to ease its machine this node carries nowhere: {file} can't be read ({why})")
        }
    }
}

/// What a node says in its log once it eases: how many sessions its
/// looks carry away in a day at most, `daily`, and whether it makes the
/// carries they choose, `carries`, or only says which.
fn eases_said(daily: usize, carries: bool) -> String {
    if carries {
        format!("to ease its machine this node carries at most {daily} sessions away in a day")
    } else {
        format!(
            "to ease its machine this node would carry at most {daily} sessions away in a day, \
             and only says which"
        )
    }
}

/// Names a machine `made` for a proven agent a room, as its asker would
/// ask, so every agent's work may go to its places: on 27 November a
/// start naming no room asked for a thirteenth machine past the
/// provider's cap of twelve while a spot machine an agent had made held
/// 39 places free, since its booking kept it for that agent alone. One
/// made for the person, or for no agent proven, stays as booked, as
/// [`may_name_room`] judges, and is said on the log only where naming
/// one fails for another reason. Its name is its provider's word, so it
/// is held to what a rooms ask's is, [`room_named`]: a line's end or a
/// `#` in it would write some other machine into `agent-rooms`.
fn name_made_room(book: &Book, made: &Made) {
    let Some(asker) = made.asker.as_deref() else {
        return;
    };
    if asker == made::PERSON || asker == made::UNKNOWN {
        return;
    }
    // Trimmed, it would be another machine's name than the one booked.
    let plain = match room_named(Some(&made.machine)) {
        Ok(name) if name == made.machine => Ok(()),
        Ok(name) => Err(format!("\"{name}\" has spaces about it")),
        Err(why) => Err(why),
    };
    if let Err(why) = plain {
        said!("a machine made for {asker} stays theirs alone: {why}");
        return;
    }
    match name_room_for(book, &made.machine, asker) {
        Ok(true) => said!("{} is named a room, made for {asker}", made.machine),
        Ok(false) => {}
        Err(why) => said!("{} stays {asker}'s alone: {why}", made.machine),
    }
}

/// Whether `who` may name `machine` a room, as `rooms_asked_by` says, by
/// what `book` holds standing now, or why not.
fn may_name_room(book: &Book, machine: &str, who: &str) -> Result<(), String> {
    let standing = book
        .standing()
        .map_err(|error| format!("the book can't be read: {error}"))?;
    let made = standing
        .made
        .iter()
        .rev()
        .find(|made| made.machine == machine);
    match made.map(|made| made.asker.as_deref()) {
        None => Err(format!(
            "{machine} isn't named a room, since this node's book holds no such machine made \
             and standing: one another node made, or the person's own, is never one"
        )),
        Some(Some(made::PERSON)) => Err(format!(
            "{machine} isn't named a room, since it was made for the person"
        )),
        Some(None) => Err(format!(
            "{machine} isn't named a room, since its make was booked before makes said for \
             whom: it takes no asker's work, so release it and make another"
        )),
        Some(Some(made::UNKNOWN)) => Err(format!(
            "{machine} isn't named a room, since no proven agent asked for it: its make is \
             booked for {}",
            made::UNKNOWN
        )),
        Some(Some(asker)) if who != made::PERSON && !who.eq_ignore_ascii_case(asker) => {
            Err(format!(
                "{machine} isn't named a room for {who}, since it was made for {asker}: only \
                 its asker or the person names it one"
            ))
        }
        Some(Some(_)) => Ok(()),
    }
}

/// Whether process `pid` runs in the program held here as `held`, among
/// `holds`, as the kernel tells its forebears in `processes`, so a session
/// ends only the hold it runs in. A parked hold runs no program, so
/// nothing runs in it.
fn runs_in(
    holds: &[hold::Held],
    held: &str,
    pid: i32,
    processes: &Processes,
) -> Result<(), String> {
    let one = holds
        .iter()
        .find(|one| one.id == held)
        .ok_or_else(|| format!("nothing is held here as {held}"))?;
    let program = i32::try_from(one.pid)
        .ok()
        .filter(|program| *program > 1 && !one.parked)
        .ok_or_else(|| format!("{held} is parked, so nothing runs in it"))?;
    if processes.runs_below(pid, program) {
        Ok(())
    } else {
        Err(format!("it doesn't run in {held}"))
    }
}

/// `folder`, which a node keeps its `kind` in, as it says it to a
/// process standing elsewhere: whole, from the root, as this node reads
/// it from where it stands, with no link followed.
///
/// # Errors
///
/// When it can't be made whole, or its name isn't UTF-8, which no line
/// holds, naming its kind and the folder as nearly as a line can.
fn said_whole(kind: &str, folder: &Path) -> Result<PathBuf, String> {
    let whole = std::path::absolute(folder).map_err(|error| {
        format!(
            "its folder of {kind}, \"{}\", can't be said whole: {error}",
            folder.display()
        )
    })?;
    if whole.to_str().is_none() {
        return Err(format!(
            "its folder of {kind}, {}, isn't named in UTF-8, so no line says it",
            whole.display()
        ));
    }
    Ok(whole)
}

/// [`said_whole`], or nothing where it can't be said, `unsaid` then
/// holding why.
fn whole_or_unsaid(unsaid: &mut Vec<String>, kind: &str, folder: &Path) -> PathBuf {
    said_whole(kind, folder).unwrap_or_else(|why| {
        unsaid.push(why);
        PathBuf::new()
    })
}

/// The folders a node `given` these says it keeps ([`Shared::keeps`]),
/// worked out once as it starts: each is said from where the node stood
/// then, wherever it stands when asked, and one that can't be said is
/// in the node's own log from its start, not only in what a later asker
/// is refused. One folder is said as its state, where its realm and
/// claims are kept and its shares keep their ledgers.
///
/// # Errors
///
/// When a folder can't be said whole or in a line ([`said_whole`]), or
/// its shares keep their ledgers in another folder than its state, each
/// such folder named. One refuses them all: an asker given some would
/// work the rest out from its own environment, which is what asking is
/// for it not to do.
fn folders_said(given: &Given) -> Result<crate::wire::Keeps, String> {
    let mut unsaid = Vec::new();
    let state = whole_or_unsaid(&mut unsaid, "its own state", &given.state);
    let shares = given.sharing.as_ref().map(|places| {
        // One folder told for both, as a node run from its flags is, is
        // said, or goes unsaid, once.
        if places.state != given.state {
            let ledgers = whole_or_unsaid(&mut unsaid, "its shares' ledgers", &places.state);
            if unsaid.is_empty() && ledgers != state {
                unsaid.push(format!(
                    "its shares keep their ledgers in {}, not in its own state folder, {}, \
                     and one folder is said for both",
                    ledgers.display(),
                    state.display()
                ));
            }
        }
        crate::wire::Shares {
            quests: whole_or_unsaid(&mut unsaid, "shared quests", &places.quests),
            scratch: whole_or_unsaid(&mut unsaid, "quests' scratch", &places.scratch),
            home: whole_or_unsaid(&mut unsaid, "the account's home", &places.home),
        }
    });
    let keeps = crate::wire::Keeps {
        steers: whole_or_unsaid(&mut unsaid, "steer inboxes", &given.steers),
        waiting: whole_or_unsaid(&mut unsaid, "waiting files", &given.waiting),
        parked: whole_or_unsaid(&mut unsaid, "parked sessions", &given.parked),
        held: whole_or_unsaid(&mut unsaid, "held sessions", &given.held),
        mesh: whole_or_unsaid(&mut unsaid, "the mesh's store", &given.mesh),
        state,
        shares,
        holds: (given.holds.as_ref())
            .map(|holds| whole_or_unsaid(&mut unsaid, "machines held off", holds)),
    };
    if unsaid.is_empty() {
        Ok(keeps)
    } else {
        Err(unsaid.join("; "))
    }
}

/// The queue's record a node is told of, which another account than its
/// own keeps, and the fault with it the node last said.
struct ToldQueue {
    file: PathBuf,
    /// Why it couldn't be read when the node last looked, as said on
    /// its log; none while it reads or nobody keeps it.
    fault: Mutex<Option<String>>,
}

/// The queue's record a node told of none looks for in its data home,
/// which another account than its own keeps there, and what the node
/// last said of it.
#[derive(Default)]
struct FoundQueue {
    /// Where it is looked for; nowhere on a node with no data home.
    file: Option<PathBuf>,
    /// What the node last said of it on its log.
    said: Mutex<FoundSaid>,
}

/// What a node last said of the record found in its data home.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum FoundSaid {
    /// Nothing, as while nothing of that name is there.
    #[default]
    Nothing,
    /// That it is read for this node's room.
    Speaks,
    /// That nobody keeps it.
    Unkept,
    /// That it can't be read, and why, but for the numbers in that.
    Fault(String),
}

/// What the node's loop and every client share.
struct Shared<S> {
    store: S,
    /// When this run of the node began, in milliseconds since the epoch:
    /// a link let in or standing since then spoke of its machine this run
    /// ([`Shared::as_heard`]).
    began: i64,
    machine: String,
    realm: String,
    /// The realm's folder of held sessions on this machine.
    held: PathBuf,
    /// Where the harness marks each session it parks here.
    parked: PathBuf,
    /// The boot this machine runs in, which says which sessions ended
    /// this boot.
    boot: Arc<standing::Boot>,
    /// This machine's sessions' steer inboxes.
    steers: PathBuf,
    /// The quests' waiting files, the mesh's store and mycelium's own
    /// folder, which it only says, with its other folders
    /// ([`Self::keeps`]).
    keeps: Arc<Result<crate::wire::Keeps, String>>,
    /// Where the machine tells who runs its processes, which says who asks
    /// to steer.
    processes: Arc<Processes>,
    /// The process at the other end of the connection served, as the
    /// kernel says, or none for the node's own loop and one it won't name.
    client: Option<i32>,
    /// When that process started, in clock ticks since boot, read as it
    /// connected, so a later read of it can tell its id wasn't taken
    /// again; none where it can't be read, as on a Mac.
    client_started: Option<u64>,
    /// The account that process runs as, as the kernel says, which a
    /// take is logged with.
    client_user: Option<u32>,
    /// Who the node asks as where it carries on a carry a session asked
    /// of itself, as it judged that asker while it still ran; none for
    /// every client, each judged as it asks.
    vouched: Option<Arc<Vouched>>,
    /// Set once the node stops, so what it carries on in the background
    /// waits no longer.
    stopped: Arc<std::sync::atomic::AtomicBool>,
    /// Where it keeps each carry an orchestrator ordered.
    carries: PathBuf,
    /// What lets go of the trees a carry ordered from here left, once it
    /// has arrived, if anything does.
    settles: Option<Arc<Settler>>,
    /// The quests' scratch folders, where each machine's sessions hand
    /// over as they leave or refuse, or none where it shares no quests.
    scratch: Option<PathBuf>,
    /// This machine's hostname, read once at start, which names its
    /// sessions' handover folder as the harness names it.
    hostname: Arc<str>,
    /// The refusals in that handover that couldn't be read, each said on
    /// the node's stderr once.
    unreadable: Arc<through::Unreadable>,
    /// The carries this node is asking other machines' nodes to make
    /// and has no answer to yet, each as it is told
    /// ([`Self::tell_asking`]).
    carries_asking: Arc<Mutex<Vec<serde_json::Value>>>,
    /// The asks among them that may have given a machine a seat on the
    /// quest carried, counted by carry ([`Self::asking_seat`]).
    seats_asked: SeatsAsked,
    /// The holds carried sessions left parked that are being let go, or
    /// couldn't be, by their ids: a look starts no second end of one.
    letting_go: Arc<Mutex<HashSet<String>>>,
    /// Whether the messages the store holds are being read apart.
    reads: Arc<Reads>,
    /// Where it says what each sprout's seed left out: its stderr, where
    /// the rest of its log goes, or what a test reads back.
    log: Arc<Mutex<dyn io::Write + Send>>,
    /// Where it keeps each command it runs, and who may say how a fenced
    /// one runs.
    runs: Arc<run::Given>,
    /// Each session it started or refused to, beside its runs.
    starts: Arc<starts::Starts>,
    /// Told when a start's book line may name a session, its title, owner,
    /// starter and maker with it, so the node's loop has the sessions
    /// judged again, apart from it.
    rejudge: Arc<Notify>,
    /// Each start asked under a name, so an ask again joins it.
    onces: Arc<once::Onces>,
    /// Why runs here were told no session, kept the node's temporary
    /// folder, or were granted nothing on a maker's word
    /// ([`Shared::is_its_makers`]), said once for each reason.
    untold: Arc<run::Untold>,
    /// Each hosted session's spawner, as its host said it.
    spawners: Arc<asker::Spawners>,
    /// Where pi's hosts keep their records of the sessions they hold.
    hosts: PathBuf,
    /// Where it keeps who orchestrates which quests.
    orchestrations: PathBuf,
    /// Where pi keeps each session's log.
    logs: PathBuf,
    /// What the person said to sessions through it.
    words: Arc<words::Book>,
    /// What their talks said when last read.
    talks: Arc<words::Talks>,
    /// Where this machine's configuration declares it.
    declared: PathBuf,
    /// Where it keeps each placement it makes, if it does.
    placements: Option<Arc<placements::Log>>,
    /// Where it keeps how long each carry it carried on took.
    timings: Arc<crate::timings::Log>,
    /// The strictest fence each session here was seen to run in.
    fences: Arc<fences::Seen>,
    /// The tree and files networks formed, kept across restarts.
    formed: Arc<Formed>,
    /// The networks of ties as last woven, and how often a weaving
    /// wove others than the one before it.
    weaving: Arc<woven::Weaving>,
    /// The cells sessions carried here arrived with.
    arrivals: Arc<arrival::Arrivals>,
    /// This node's own socket, which a carry the person asks of it runs
    /// its steps through, as `mycelium carry` does.
    node: PathBuf,
    /// Where this machine keeps quests, which a carry the person asks of
    /// it shares, if it shares any.
    shares: Option<Arc<Places>>,
    /// Held while the record of orchestrations is read and kept again, so
    /// two claims at once never undo each other.
    claiming: Arc<Mutex<()>>,
    /// Held while a carry from here is judged and kept, so an ordered
    /// carry and the node's own never both pass for one session, over the
    /// ordered carries told lately.
    carrying: Arc<tokio::sync::Mutex<Vec<ToldCarry>>>,
    /// The fence each session here ran in as it was last told to carry
    /// as the person, and when, for as long as this node runs: what its
    /// arrival declares where no line kept since says one
    /// ([`Self::told_fence_of`]).
    carried_fences: Arc<Mutex<HashMap<String, (jiff::Timestamp, crate::declared::Kind)>>>,
    /// The socket its machine's updater takes asks on.
    updater: PathBuf,
    starter: Option<Arc<Starter>>,
    /// Whether it starts an agent's held session through its fence's
    /// launcher, as it says it does.
    fences_held: bool,
    /// Whether it counts how busy its machine's processors are.
    counts_busy: bool,
    /// The queue's record it was told of, which another account than
    /// its own keeps ([`Given::queue_record`]).
    queue_record: Option<Arc<ToldQueue>>,
    /// The queue's record it looks for in its data home while it is
    /// told of none.
    found_queue: Arc<FoundQueue>,
    /// Whether the sessions it starts run as an account of their own,
    /// the worker's, so none of them reaches its own socket, which only
    /// its own account opens ([`Worker::keeps_starts_apart`]).
    starts_apart: bool,
    /// The links this node asks other machines' starts through.
    asks: Asks,
    inner: Arc<Mutex<Inner>>,
    /// Each time a kind the daemon interface serves may have changed.
    said: Arc<Said>,
    /// The files it serves as kinds of their own.
    served: Arc<Served>,
    /// The providers' programs asked what machines they could make.
    providers: Arc<[String]>,
    /// The builders this machine sends Nix builds to, kept heard.
    builders: Arc<Builders>,
    /// What this machine's cells murmured in the quests' webs, kept read.
    murmurs: Arc<Murmurs>,
    /// Where it keeps each machine it makes and lets go.
    book: Book,
    /// What its machines' makers marked them, and the budget its makes
    /// are held to.
    demand: Arc<demand::Demand>,
    /// The node's loop, which links each machine made, and lets it go
    /// when told it isn't wanted.
    to_dial: mpsc::UnboundedSender<(Made, Arc<Notify>)>,
    /// The realms its messages may go to and come from.
    flows: Arc<Flows>,
    /// This machine as its last minute's measure found it, which the
    /// daemon interface says beside the others rather than measuring it
    /// again for each reader, since a measure reads every part.
    measured: Arc<Mutex<Option<facts::Machine>>>,
    /// Whether this machine's processors are saturated, judged across its
    /// measures and said in its room.
    saturation: Arc<placement::Saturation>,
    /// This machine's own health, as its health daemon last said it, which
    /// each measure and each link it keeps carries (`own_health`).
    health: own_health::Slot,
    /// The records its watches read, built once for each change and shared
    /// by every connection's.
    built: Arc<daemon::Built>,
    /// Its receptors, as last judged.
    receptors: receptor::Held,
    /// The person's table of which receptors' climbs are said
    /// (`stimuli`), if one is named.
    stimuli: Option<PathBuf>,
    /// What its cells are taken to sense of outside sources (`sensing`).
    sensing: Arc<sensing::Sensing>,
    /// The quests this machine's store holds, as last looked at (`hyphae`).
    hyphae: Arc<hyphae::Hyphae>,
    /// The documents of those quests, each got by name (`document`).
    documents: Arc<document::Documents>,
    /// The machine this one borrows model calls from, if any.
    lends_from: Option<Arc<str>>,
    /// Where the tokens that machine feeds this one are written: nowhere,
    /// said once in the log, where the node is given no folder.
    feeds_to: Arc<crate::lend::lender::feeds::Writing>,
    /// What this machine lends the machines it made, if it lends any.
    lender: Option<Arc<crate::lend::lender::Lender>>,
    /// What the machine this one borrows from handed it to lend its own
    /// sessions, which lends nothing until something is handed.
    handed: Arc<crate::lend::lender::Lender>,
    /// Whether this node is nobody's worker, as a room's is its asker's,
    /// so its links tell each other's machines of their sessions
    /// ([`Starting::relays`]).
    relays: Relays,
    /// The gates this machine answers its workers, if it answers any.
    gates: Option<Arc<crate::gate::Gates>>,
    /// What it takes a signed build with when asked.
    builds: crate::take::Given,
    /// What it runs for each secret a session on another machine asks
    /// for, and the asks it ran, if it runs any (`secret_asks`).
    secret_asks: Option<Arc<secret_asks::Asking>>,
    /// The account its fences' launchers run what it starts as, where it
    /// is another than the node's own, as a worker machine's is
    /// (`worker`); none otherwise, and then no folder is judged for it.
    launches_as: Option<u32>,
    /// The home of the account in `launches_as`, as the machine's records
    /// say, which a start its launcher runs as that account finds the
    /// folder it names under; none where it is the node's own account or
    /// the records name no home, and then the node's own home is used.
    launches_home: Option<PathBuf>,
    /// The ids of the signals this node said as its receptors this run,
    /// the only messages from a receptor's name it takes (`signals`).
    spoken: Arc<Mutex<HashSet<String>>>,
    /// The ids of messages from a receptor's name it didn't say, refused
    /// once and never opened again when the store is read whole. It is
    /// kept for the node's life and never trimmed: it grows by one id for
    /// each such file the store has held this run, which is this node's
    /// own signals from earlier runs, still in the store until it lets
    /// them go, and whatever something writing the account's own files
    /// planted. Nothing else can add one, and it empties when the node
    /// starts again.
    refused: Arc<Mutex<HashSet<String>>>,
    /// The lanes whose owners were told they sat idle (`idle`).
    idle_told: Arc<idle::Told>,
    /// The harness's job notes the log was told are unread, so it says
    /// each as it is first found so ([`Shared::waiting_here`]).
    notes_unread: Arc<idle::Unreads>,
    /// The folder its receptors say how they stand in, where each also
    /// keeps the items it feeds to cells (`feed`); none when it has none.
    receptors_at: Option<PathBuf>,
    /// What each receptor has fed to cells this run.
    feeders: Arc<Mutex<BTreeMap<receptor::Source, feed::Feeder>>>,
    /// Its cells' forages, as last read from the quest store.
    forages: forage::Held,
    /// Asks for a quest a cell works on to be read, when it hasn't been;
    /// none when the node has no quest store.
    to_read: Option<mpsc::UnboundedSender<String>>,
    /// Whether the sessions are being judged apart
    /// ([`Shared::judge_sessions_apart`]), and asked for again while they
    /// are.
    judging: Arc<Reads>,
    /// Whether idle lanes are being told of apart
    /// ([`Shared::tell_idle_apart`]), and asked for again while they are.
    idling: Arc<Reads>,
    /// Told after each judgement apart whether what this machine holds is
    /// at work, so the node's loop keeps it awake by what was just read.
    judged: mpsc::UnboundedSender<bool>,
    /// How many judgements apart have begun and which last ended, so an
    /// ask that weighs who may reopen what, or an orphan's end, waits
    /// for one begun after it ([`Shared::judged_anew`]).
    judgements: Arc<Judgements>,
    /// The lines kept whose senders are told if they reach nobody
    /// ([`nowhere`]).
    nowhere: Arc<Mutex<nowhere::Watched>>,
}

/// What changes each time the node's sessions or the realm's machines may
/// have, for the daemon interface's watches.
struct Said {
    sessions: watch::Sender<u64>,
    /// Told as the sessions are, whose records the networks are made
    /// of, and as a weaving wove other networks than the one before,
    /// which the networks of ties among them are made of.
    networks: watch::Sender<u64>,
    /// Told as the cells are, which the networks of ties are woven of,
    /// and as a weaving moved at all: a network of ties' record says
    /// its cells' order and its bridges, which no cell's does.
    woven: watch::Sender<u64>,
    machines: watch::Sender<u64>,
    messages: watch::Sender<u64>,
    /// Told as the receptors' files change, which is what signalling
    /// and feeding wait on.
    receptors: watch::Sender<u64>,
    /// Told as the receptors' records may have changed: as their files
    /// do, as the node reads its table, and as what cells want of a
    /// source moves, which their watchers hear and nothing else does.
    served: watch::Sender<u64>,
    forages: watch::Sender<u64>,
    /// Told as a receptor feeds a cell, or a feeding leaves the records.
    fed: watch::Sender<u64>,
    /// Told as any of the sessions, the machines or the receptors are,
    /// whose records the cells are made of.
    cells: watch::Sender<u64>,
    /// Told as the messages are, whose ties they make, as a find's
    /// feeding of a cell counts, and each minute, as a message or a
    /// feeding leaves a tie's hour or its day.
    ties: watch::Sender<u64>,
    /// Told as the sessions or the quests are, whose ends it tells, and
    /// each minute, as an end settles or leaves its day.
    ended: watch::Sender<u64>,
}

impl Default for Said {
    fn default() -> Self {
        Self {
            sessions: watch::Sender::new(0),
            networks: watch::Sender::new(0),
            woven: watch::Sender::new(0),
            machines: watch::Sender::new(0),
            messages: watch::Sender::new(0),
            receptors: watch::Sender::new(0),
            served: watch::Sender::new(0),
            forages: watch::Sender::new(0),
            fed: watch::Sender::new(0),
            cells: watch::Sender::new(0),
            ties: watch::Sender::new(0),
            ended: watch::Sender::new(0),
        }
    }
}

impl Said {
    /// Tells the watches of the sessions, and of the cells, that the
    /// sessions may have changed.
    fn sessions_moved(&self) {
        self.sessions_said();
        self.cells_moved();
        self.ended_moved();
    }

    /// Tells the watches of the cells, and of the networks of ties
    /// woven of them, that the cells may have changed.
    fn cells_moved(&self) {
        self.cells.send_modify(|said| *said += 1);
        self.woven.send_modify(|said| *said += 1);
    }

    /// Tells the watches of the cells, of their ties and of the
    /// networks that a session carried here was read with the cell it
    /// brought: the cell's name and its ties change with it, and each
    /// network's record names the session as it goes by now.
    fn arrived(&self) {
        self.cells_moved();
        self.ties.send_modify(|said| *said += 1);
        self.networks.send_modify(|said| *said += 1);
    }

    /// Tells the watches of the sessions, and of the networks made of
    /// them, that what a session's record says may have changed, where
    /// no cell's did.
    fn sessions_said(&self) {
        self.sessions.send_modify(|said| *said += 1);
        self.networks.send_modify(|said| *said += 1);
    }

    /// Tells the watches of what is made of a weaving that one moved
    /// from the one before: the networks and the networks of ties
    /// always, and the cells where some cell's network did (`cells`),
    /// since a cell's record says nothing of the order it stands in
    /// or of a bridge, which move with every few messages. A
    /// session's own record says nothing of a weaving, so its watches
    /// are left asleep.
    fn woven_moved(&self, cells: bool) {
        if cells {
            self.cells.send_modify(|said| *said += 1);
        }
        self.woven.send_modify(|said| *said += 1);
        self.networks.send_modify(|said| *said += 1);
    }

    /// Tells the watches of the ended sessions that what they are made of
    /// may have changed.
    fn ended_moved(&self) {
        self.ended.send_modify(|said| *said += 1);
    }

    /// Tells the watches of the machines, and of the cells, that the
    /// machines may have changed.
    fn machines_moved(&self) {
        self.machines.send_modify(|said| *said += 1);
        self.cells_moved();
    }

    /// Tells the watches of the messages, and of the ties, that a message
    /// came.
    fn messages_moved(&self) {
        self.messages.send_modify(|said| *said += 1);
        self.ties.send_modify(|said| *said += 1);
    }

    /// Tells the watches of the ties that a minute passed, in which a
    /// message may have left a tie's hour or its day.
    fn minute_passed(&self) {
        self.ties.send_modify(|said| *said += 1);
        self.ended_moved();
    }

    /// Tells the watches of the receptors, and of the cells, that the
    /// receptors changed, and what signals and feeds from them.
    fn receptors_moved(&self) {
        self.receptors.send_modify(|said| *said += 1);
        self.wanted_moved();
    }

    /// Tells the watches of the receptors, and of the cells, that what
    /// is wanted of a receptor's source moved, which its record says
    /// and its file doesn't: so nothing that waits on the files wakes.
    fn wanted_moved(&self) {
        self.served.send_modify(|said| *said += 1);
        self.cells_moved();
    }
}

/// Whether a node's links tell each other's machines of their sessions,
/// as only a node that is nobody's worker's do ([`Starting::relays`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Relays {
    /// Its links tell each other's machines of their sessions as stubs.
    Stubs,
    /// It is another's worker, so its links tell of no session but their
    /// own machine's.
    Nothing,
}

impl<S: Clone> Clone for Shared<S> {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            began: self.began,
            machine: self.machine.clone(),
            realm: self.realm.clone(),
            held: self.held.clone(),
            parked: self.parked.clone(),
            boot: self.boot.clone(),
            steers: self.steers.clone(),
            keeps: self.keeps.clone(),
            processes: self.processes.clone(),
            client: self.client,
            client_started: self.client_started,
            client_user: self.client_user,
            vouched: self.vouched.clone(),
            stopped: self.stopped.clone(),
            carries: self.carries.clone(),
            settles: self.settles.clone(),
            scratch: self.scratch.clone(),
            hostname: Arc::clone(&self.hostname),
            unreadable: Arc::clone(&self.unreadable),
            carries_asking: Arc::clone(&self.carries_asking),
            seats_asked: Arc::clone(&self.seats_asked),
            letting_go: Arc::clone(&self.letting_go),
            reads: Arc::clone(&self.reads),
            log: Arc::clone(&self.log),
            runs: self.runs.clone(),
            starts: Arc::clone(&self.starts),
            rejudge: Arc::clone(&self.rejudge),
            onces: Arc::clone(&self.onces),
            untold: Arc::clone(&self.untold),
            spawners: Arc::clone(&self.spawners),
            hosts: self.hosts.clone(),
            orchestrations: self.orchestrations.clone(),
            logs: self.logs.clone(),
            words: self.words.clone(),
            talks: self.talks.clone(),
            declared: self.declared.clone(),
            placements: self.placements.clone(),
            timings: self.timings.clone(),
            fences: self.fences.clone(),
            formed: self.formed.clone(),
            weaving: self.weaving.clone(),
            arrivals: self.arrivals.clone(),
            node: self.node.clone(),
            shares: self.shares.clone(),
            claiming: self.claiming.clone(),
            carrying: self.carrying.clone(),
            carried_fences: self.carried_fences.clone(),
            updater: self.updater.clone(),
            starter: self.starter.clone(),
            fences_held: self.fences_held,
            counts_busy: self.counts_busy,
            queue_record: self.queue_record.clone(),
            found_queue: self.found_queue.clone(),
            starts_apart: self.starts_apart,
            asks: self.asks.clone(),
            inner: self.inner.clone(),
            said: self.said.clone(),
            served: self.served.clone(),
            providers: self.providers.clone(),
            builders: self.builders.clone(),
            murmurs: self.murmurs.clone(),
            book: self.book.clone(),
            demand: self.demand.clone(),
            to_dial: self.to_dial.clone(),
            flows: self.flows.clone(),
            measured: self.measured.clone(),
            saturation: self.saturation.clone(),
            health: self.health.clone(),
            built: self.built.clone(),
            receptors: self.receptors.clone(),
            stimuli: self.stimuli.clone(),
            sensing: Arc::clone(&self.sensing),
            hyphae: Arc::clone(&self.hyphae),
            documents: Arc::clone(&self.documents),
            lends_from: self.lends_from.clone(),
            feeds_to: Arc::clone(&self.feeds_to),
            lender: self.lender.clone(),
            handed: Arc::clone(&self.handed),
            relays: self.relays,
            gates: self.gates.clone(),
            builds: self.builds.clone(),
            secret_asks: self.secret_asks.clone(),
            launches_as: self.launches_as,
            launches_home: self.launches_home.clone(),
            spoken: Arc::clone(&self.spoken),
            refused: Arc::clone(&self.refused),
            idle_told: Arc::clone(&self.idle_told),
            notes_unread: Arc::clone(&self.notes_unread),
            receptors_at: self.receptors_at.clone(),
            feeders: Arc::clone(&self.feeders),
            forages: self.forages.clone(),
            to_read: self.to_read.clone(),
            judging: Arc::clone(&self.judging),
            idling: Arc::clone(&self.idling),
            judged: self.judged.clone(),
            judgements: Arc::clone(&self.judgements),
            nowhere: Arc::clone(&self.nowhere),
        }
    }
}

/// Fields of a session that change while it lives, as hello names them
/// to a reader that keeps a record by its lasting words. What its
/// node's book names of it, its title among them, comes once its
/// start's line is kept and goes with the line. It is no whole list:
/// what follows a hold joined later (`held`, `window`, `attach`) and
/// `since` move too and aren't among them yet.
const SESSION_LIVE: [&str; 16] = [
    "state",
    "step",
    "title",
    "started_by",
    "owner",
    "starter_quest",
    "made_by",
    "wants",
    "landings",
    "doing",
    "events",
    "working_on",
    "presence",
    "standing",
    "told",
    "fence_shown",
];

/// The node in the daemon interface: the realm's sessions, wherever they
/// run, and its other machines, as `Sessions` and `Machines` answer, and
/// each group's latest messages, as `Messages` does.
impl<S: Store + Clone + Send + Sync + 'static> daemon::Holds for Shared<S> {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        // A served file's fields are its program's, so none is marked live.
        let served = self
            .served
            .kinds()
            .map(|kind| (kind.to_owned(), Vec::new()));
        let [
            sessions,
            machines,
            messages,
            teams,
            networks,
            cells,
            open,
            words,
            events,
            receptors,
            builders,
            carries,
            forages,
            murmurs,
            ties,
            formed,
            ended,
            fed,
            hubs,
            woven,
            wanted,
            hyphae,
        ] = HOLDS.map(str::to_owned);
        BTreeMap::from([
            (
                sessions,
                // A session's busy, worksOn and paused are its presence's.
                SESSION_LIVE.to_vec(),
            ),
            (
                machines,
                vec![
                    "state",
                    "measured_at",
                    "power",
                    "room",
                    "reached",
                    "disk_band",
                ],
            ),
            // A message is said once and never changes, nor does an event.
            (messages, Vec::new()),
            (events, Vec::new()),
            (teams, vec!["title", "worst", "counts", "members", "landed"]),
            (
                networks,
                vec![
                    "title", "glyph", "within", "cells", "machines", "bridges", "counts",
                ],
            ),
            (cells, cell::LIVE.to_vec()),
            // A hold says nothing more until it ends, when it is gone.
            (open, vec!["waiting_on"]),
            (words, vec!["taken_up", "answered", "failed"]),
            (receptors, vec!["state", "read_at", "counts", "wanted"]),
            (builders, vec!["state", "said", "heard_at"]),
            // What was kept of a carry never changes; how it stands does.
            (carries, vec!["state", "refused", "stuck"]),
            (
                forages,
                vec![
                    "purpose",
                    "status",
                    "documents",
                    "waits",
                    "lineage",
                    "serves",
                    "relies",
                ],
            ),
            (murmurs, vec!["text", "tied_to", "purpose", "settled"]),
            (ties, tie::LIVE.to_vec()),
            (formed, vec!["left"]),
            (ended, ended::LIVE.to_vec()),
            // A cell fed again is fed later, and of another kind maybe.
            (fed, vec!["at", "kind"]),
            (hubs, hub::LIVE.to_vec()),
            (woven, woven::LIVE.to_vec()),
            // A unit wanted says nothing more until it isn't, when it is
            // gone.
            (wanted, Vec::new()),
            (hyphae, hyphae::LIVE.to_vec()),
        ])
        .into_iter()
        .chain(served)
        .collect()
    }

    // A session's presence is most of its record, and its time moves at
    // every beat, so said whole it went again each time: of Joel's 80
    // sessions' changes held back over 90 s on 2026-11-15, 128 KB of
    // 207 KB was presence that hadn't moved.
    fn deep(&self, kind: &str) -> Vec<&'static str> {
        if kind == HOLDS[0] {
            vec!["presence"]
        } else {
            Vec::new()
        }
    }

    // A page reads the latest murmurs first, and most read only those.
    fn newest_first(&self, kind: &str) -> bool {
        kind == murmur::KIND
    }

    // A network's, a cell's and a network of ties' records are made of
    // the realm's ties woven, which every reader of them shares and
    // waits on while one weaves, so it is woven before their turn. The
    // quests' index is read from the store, which is looked at before
    // a reader's turn too, so none reads a store it never looked at.
    fn readies(&self, kind: &str) -> bool {
        kind == hyphae::KIND || woven::made_of_weaving(kind)
    }

    fn ready(&self, kind: &str) {
        if kind == hyphae::KIND {
            self.hyphae.ready(std::time::Instant::now());
        } else {
            self.woven();
        }
    }

    // A get or a list of them takes the weaving it made ready while that
    // stands, so a cell coming or going since weaves none in its turn.
    fn read_records(&self, kind: &str) -> Option<BTreeMap<String, daemon::Record>> {
        if !woven::made_of_weaving(kind) {
            return daemon::Holds::records(self, kind);
        }
        let weave = self
            .weaving
            .standing(|| jiff::Timestamp::now().as_millisecond())
            .unwrap_or_else(|| self.woven());
        Some(match kind {
            network::KIND => self.made_records(network::records, &weave.networks),
            cell::KIND => self.made_records(cell::records, &weave.networks),
            _ => self.woven_records_of(&weave),
        })
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, daemon::Record>> {
        let made = match kind {
            network::KIND => return Some(self.network_records()),
            formed::KIND => {
                // The making is what forms a network, so it runs first;
                // no tie forms one, so it weaves none.
                self.made_records(network::records, &[]);
                let now = jiff::Timestamp::now().as_millisecond();
                return Some(self.formed.records(now));
            }
            cell::KIND => return Some(self.cell_records()),
            "session" => {
                let parked = standing::parked(&self.parked);
                let sessions = self.lock().state.sessions();
                Some(
                    sessions
                        .into_iter()
                        .map(|session| self.session_record(kind, &session, &parked))
                        .collect(),
                )
            }
            "machine" => Some(self.machine_records()),
            "message" => Some(
                self.lock()
                    .state
                    .latest_by_group(MESSAGES_EACH)
                    .into_iter()
                    .map(|message| {
                        let heard = millis_at(&message.at);
                        let id = message.id.clone();
                        let record = daemon::record(kind, &id, heard, json_of(&message));
                        (daemon::key(kind, &id), record)
                    })
                    .collect(),
            ),
            team::KIND => Some(self.team_records()),
            unanswered::KIND => Some(self.unanswered_records()),
            words::KIND => Some(self.word_records()),
            EVENT => Some(self.event_records()),
            receptor::KIND => Some(self.receptor_records()),
            BUILDER => Some(self.builder_records()),
            kept::KIND => Some(self.carry_records()),
            forage::KIND => Some(self.forage_records()),
            murmur::KIND => Some(self.murmur_records()),
            tie::KIND => return Some(self.tie_records()),
            ended::KIND => Some(self.ended_records()),
            feed::KIND => Some(self.fed_records()),
            hub::KIND => return Some(self.hub_records()),
            woven::KIND => return Some(self.woven_records()),
            hyphae::KIND => return Some(self.hyphae.records()),
            sensing::KIND => Some(self.sensing.records()),
            // Shown but any whose act is done; the node's own judgements
            // read every record.
            _ => self.served.shown(kind),
        }?;
        // Each held as its bytes as soon as it is made, so the kind is never
        // held whole twice.
        Some(
            made.into_iter()
                .map(|(key, record)| (key, daemon::Record::from(record)))
                .collect(),
        )
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        match kind {
            // A team changes only as its sessions do; a quest's new title
            // shows with the next change to any.
            // An event comes with its session's presence.
            "session" | team::KIND | EVENT => Some(self.said.sessions.subscribe()),
            // A network changes as its sessions do and, for one of ties,
            // as a weaving wove other networks, so the network a cell's
            // record names is sent as that cell is. It also holds the
            // machines, which come and go far more seldom than sessions
            // change, so a machine come or gone shows with the next.
            network::KIND => Some(self.said.networks.subscribe()),
            // A network forms, is left and fades as a making sees it,
            // which the minute's pass makes too, so one fading on time
            // alone is told.
            formed::KIND => Some(self.formed.told()),
            "machine" => Some(self.said.machines.subscribe()),
            // A cell is a session's, a machine's or a receptor's, so is
            // told as any of them changes, and a machine's shows at once.
            cell::KIND => Some(self.said.cells.subscribe()),
            // What waits changes as messages come, and a peer's addresses,
            // which change far more seldom, show with the next message,
            // as does a question or hold past its two hours.
            "message" | unanswered::KIND => Some(self.said.messages.subscribe()),
            // The person's words are taken up and answered as their
            // session takes its turn on them, which its presence says, and
            // a word kept tells its watchers too. A carry stands as its
            // session is seen, so it changes as sessions do, and a carry
            // kept tells its watchers too. A refusal comes as its session
            // ends the turn that wrote it, which its presence says. A hub
            // moves as cells come, go or declare otherwise; how much each
            // was heard shows with the next, so a busy hour of talk never
            // shuffles them a message at a time.
            words::KIND | kept::KIND | hub::KIND => Some(self.said.sessions.subscribe()),
            // A network of ties is woven again as cells come, go, change or
            // arrive, which renames them, so an hour of talk never reweaves
            // it at each message, and is told as a weaving moved at all.
            woven::KIND => Some(self.said.woven.subscribe()),
            // An end is told as the sessions or the quests change, and as
            // a minute settles it or its day ends.
            ended::KIND => Some(self.said.ended.subscribe()),
            // A receptor's record changes with its file, with the table's
            // reading, and with what cells want of its source.
            receptor::KIND => Some(self.said.served.subscribe()),
            BUILDER => Some(self.builders.told()),
            forage::KIND => Some(self.said.forages.subscribe()),
            // A cell's purpose shows with its next murmur.
            murmur::KIND => Some(self.murmurs.told()),
            // A tie moves as its messages come, as a find feeds a cell,
            // and as either leaves its hour or its day, which the minute's
            // tick tells.
            tie::KIND => Some(self.said.ties.subscribe()),
            // A cell is fed, or a feeding leaves its ten minutes, as the
            // node's feeding pass says.
            feed::KIND => Some(self.said.fed.subscribe()),
            // A unit is wanted, or no longer, as a gathering of the
            // cells' senses says.
            sensing::KIND => Some(self.sensing.told()),
            // A quest comes, goes or changes in the store, as a look at it
            // finds.
            hyphae::KIND => Some(self.hyphae.told()),
            _ => self.served.told(kind),
        }
    }

    fn built(&self) -> Option<&daemon::Built> {
        Some(&self.built)
    }

    fn health(&self) -> serde_json::Map<String, serde_json::Value> {
        let sources: Vec<serde_json::Value> = self
            .machines()
            .into_iter()
            .filter(|machine| machine.name != self.machine)
            .map(|machine| match machine.state {
                Readiness::Ready => {
                    serde_json::json!({"name": machine.name, "state": "answering"})
                }
                // Stopped on purpose, nothing is wrong: "refused" is read as
                // broken, which told a person a stopped machine was lost.
                // Only where the stop stands, as the machines list says it.
                Readiness::Stopped if self.stop_stands(&machine) => serde_json::json!({
                    "name": machine.name,
                    "state": "stopped",
                    "why": machine.stopped.map(|stopped| stopped.by).unwrap_or_default(),
                }),
                Readiness::Stopped | Readiness::Unreachable => serde_json::json!({
                    "name": machine.name,
                    "state": "refused",
                    // Why its last link was refused, as for another version,
                    // says what brings it back, which its last word doesn't.
                    "why": self.store.link_refused(&machine.name).unwrap_or_else(|| format!(
                        "no link reaches it; it last said itself at {}",
                        machine.measured_at
                    )),
                }),
            })
            .chain(self.served.health())
            .chain(self.builders.health())
            .chain(self.murmurs.health())
            // A lend not taken refuses every machine it lends to, so it
            // is said here, not only in the log.
            .chain(
                self.lender
                    .as_deref()
                    .map(crate::lend::lender::Lender::health),
            )
            // A token running out stops what workers do with it, so it
            // is said before it does.
            .chain(
                self.lender
                    .as_deref()
                    .and_then(crate::lend::lender::Lender::feeds)
                    .map(|feeds| feeds.health(jiff::Timestamp::now().as_second())),
            )
            .collect();
        serde_json::Map::from_iter([
            ("version".to_owned(), daemon::VERSION.into()),
            ("domain".to_owned(), "node".into()),
            ("state".to_owned(), "answering".into()),
            ("sources".to_owned(), sources.into()),
        ])
    }
}

/// The node steering a session for a client of the daemon interface, as
/// it does for `Steer`, here or through the link reaching its machine.
impl<S: Store + Clone + Send + Sync + 'static> daemon::Steers for Shared<S> {
    async fn steer(&self, address: &str, said: &serde_json::Value) -> Result<String, String> {
        // The daemon interface's client says no link proved it.
        match Shared::steer(self, address, said, false).await? {
            Response::Steered { machine, .. } => Ok(machine),
            other => Err(format!(
                "its machine answered {other:?}, not that it was steered"
            )),
        }
    }

    async fn update(&self, machine: &str) -> Result<serde_json::Value, String> {
        match Shared::update(self, machine).await? {
            Response::Updated(ending) => Ok(ending),
            other => Err(format!(
                "its machine answered {other:?}, not how its update ended"
            )),
        }
    }

    async fn carry(&self, quest: &str, to: &str) -> Result<serde_json::Value, String> {
        match Shared::carry_back(self, quest, to).await? {
            Response::Carried(carried) => Ok(carried),
            other => Err(format!(
                "its machine answered {other:?}, not where its sessions went"
            )),
        }
    }
}

/// The one machine a steer for `address` goes to, of those it runs on
/// (`running`, each once), `sessions` being every session going by it:
/// the only one; or `only`, where what is said was meant for that machine
/// alone and the address runs there, whoever else goes by it elsewhere.
///
/// # Errors
///
/// When it runs nowhere, on more machines than one with none named, or
/// not on the machine named, saying where it does.
fn steered_to(
    address: &str,
    running: &[String],
    only: Option<&str>,
    sessions: &[Session],
) -> Result<String, String> {
    match (only, running) {
        (Some(only), running) if running.iter().any(|one| one == only) => Ok(only.to_owned()),
        (Some(only), [_, ..]) => Err(format!(
            "{address} runs on {} now, not on {only}, where it asked from",
            running.join(" and ")
        )),
        (_, [one]) => Ok(one.clone()),
        (_, []) => Err(sessions
            .iter()
            .find(|session| session.state == SessionState::Unreachable)
            .map_or_else(
                || format!("no session goes by {address} now"),
                |session| {
                    format!(
                        "{} is out of reach, so {address} can't be told now",
                        session.machine
                    )
                },
            )),
        (_, many) => Err(format!(
            "{address} runs on {}, so it isn't told twice",
            many.join(" and ")
        )),
    }
}

/// `value` as JSON, or null for what can't be, which a node's own records
/// never are.
fn json_of(value: &impl serde::Serialize) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or_default()
}

/// An RFC 3339 time in milliseconds since the epoch, or now where it
/// doesn't read as one.
fn millis_at(time: &str) -> i64 {
    time.parse::<jiff::Timestamp>()
        .unwrap_or_else(|_| jiff::Timestamp::now())
        .as_millisecond()
}

#[derive(Default)]
struct Inner {
    state: State,
    watches: HashMap<u64, mpsc::Sender<Event>>,
    routes: Routes<u64>,
    next_watch: u64,
    /// The connection each present process holds now, by its id, so a
    /// connection another replaced says nothing when it closes.
    present: HashMap<i32, u64>,
    next_present: u64,
    /// The sessions told this machine leaves.
    told: Told,
    /// The sessions told this machine runs low on its battery.
    sleeping: Sleeping,
    /// The messages waiting to cross into another realm by a flow of this
    /// one's, by id, which no one here hears.
    waiting: BTreeMap<String, Message>,
    /// The ids of the messages handed across, or being handed, or refused
    /// for good, which aren't handed across again.
    crossed: HashSet<String>,
    /// The held sessions waiting to come back, and those on their first
    /// turn, kept only while the node runs (see [`turns`]).
    turns: Turns,
    /// What the node has seen of sessions ending here, kept only while it
    /// runs (see [`ended`]).
    ended: ended::Seen,
    /// The starts placed lately, each load on its machine until its room
    /// shows it, kept only while the node runs.
    starts: placement::Starts,
    /// Each machine made from an offer, by name, with its place and who
    /// its make was told asked, or none where its book line didn't say:
    /// only that asker's starts and runs, and the person's, are placed
    /// there. The place tells two makes of one name apart, as the book
    /// does, so letting one go never unbooks the other.
    booked: HashMap<String, (String, Option<String>)>,
    /// How many sessions the offer each booked machine was made of
    /// promised it holds at most, where it promised any, weighed while
    /// the machine's own configuration says none ([`placement::full`]).
    promised: BTreeMap<String, u32>,
    /// When each booked machine's make ends, whatever the machine says,
    /// so a machine made to live an hour never reads as staying because
    /// it declares no leaving of its own ([`leaving_as_made`]).
    ends: BTreeMap<String, jiff::Timestamp>,
    /// The sessions a relayed start is reopening here now, and since
    /// when, kept only while the node runs (see [`Reopening`]).
    reopening: Reopening,
    /// Each cloud machine whose answer to a start past every machine's
    /// room stood ([`passed_over_for`]), by name and whether the person
    /// asked it, with when it answered and what, so it is passed over
    /// past room a while for starts asked as that one was
    /// ([`passes_over`]), and no agent's start passes it over for the
    /// person's; kept only while the node runs.
    passed_over: HashMap<(String, bool), (i64, String)>,
    /// Each machine whose provider this node last asked to start it
    /// again, by name, with the asking's answer, so starts that would take
    /// it meanwhile share the one asking ([`Shared::started_again`]); kept
    /// only while the node runs.
    starting_again: HashMap<String, StartedAgain>,
    /// When this node first heard each kit its machines carry, so work
    /// needing a cloud machine goes first to the newest.
    kits: placement::Kits,
    /// The runs going here that rooms beside this machine asked,
    /// counted apart from every other ([`Shared::room_besides`]); kept
    /// only while the node runs.
    beside: run_beside::Going,
}

/// What a node sees bringing its ended sessions back, for judging a
/// reopening relayed to it.
struct Seen<'a> {
    /// The sessions its holders hold, starting or running.
    held: &'a [hold::Held],
    /// The sessions carried away lately or waiting for their turn.
    coming_back: &'a HashSet<String>,
    /// The park markers and the holders' folders, read once for the
    /// judgement ([`Shared::looked`]), so a park a presence names is
    /// judged from the same look as a marker's ([`Shared::parked_here`]).
    looked: &'a Looked,
}

/// What one judgement of parks reads, outside the node's lock: the park
/// markers this boot wrote, read first, then this node's own holders'
/// folder, each one the presences of the sessions judged name and each
/// one a marker names, each once ([`look`]). Read in that order, a holder
/// that parks between the two is seen parked, so no marker is judged
/// against a record older than it.
#[derive(Default)]
struct Looked {
    /// The park markers, each with what its holder's records said of it.
    marked: Vec<Marked>,
    /// Each holders' folder read, by its path.
    folders: HashMap<PathBuf, Vec<hold::Held>>,
}

impl Looked {
    /// Whether the holder `id` in `folder` still runs, and if so whether
    /// its own record says its program is parked
    /// ([`steer::its_holder_among`]), as this look read it. Every folder a
    /// judgement asks of is one the look read, since the presences it
    /// judges name them; one it missed is a fault ([`missed`]), and is
    /// read afresh, as a running holder is never taken as gone.
    fn holder(&self, folder: &Path, id: &str) -> Option<bool> {
        if let Some(holders) = self.folders.get(folder) {
            steer::its_holder_among(id, holders)
        } else {
            missed(folder);
            steer::its_holder_among(id, &hold::held(folder))
        }
    }

    /// The holders of this node's own folder `held`, which every look
    /// reads first ([`look`]); the empty look of a judgement needing no
    /// park has none, and is never asked.
    fn held(&self, held: &Path) -> &[hold::Held] {
        let read = self.folders.get(held);
        if read.is_none() {
            missed(held);
        }
        read.map_or(&[], Vec::as_slice)
    }
}

/// A holders' `folder` a judgement asked its look of and the look never
/// read, which the sessions it judges rule out: it fails the node's
/// tests, in the gate's release build too, rather than a debug build's
/// alone.
#[cfg(test)]
fn missed(folder: &Path) {
    panic!("the look missed {}", folder.display());
}

/// A holders' `folder` the look never read, said on stderr once, so the
/// fault surfaces in the shipped node rather than reading afresh unseen.
#[cfg(not(test))]
fn missed(folder: &Path) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
        said!(
            "a park judgement's look missed {}, so it was read afresh; this is a fault",
            folder.display()
        );
    }
}

/// The look [`Shared::looked`] takes, given its two reads, so their order
/// is pinned by a test: `parks` reads the park markers, first, and `read`
/// reads a holders' folder, each once however many name it: this node's
/// own `held`, each one the wake files `wakes` name, then each a marker
/// names. Every marker is judged against the very holders the rest of
/// the judgement reads, never a second read that may disagree with it.
fn look(
    held: &Path,
    wakes: &[&Path],
    parks: impl FnOnce() -> Vec<crate::wake::Parked>,
    mut read: impl FnMut(&Path) -> Vec<hold::Held>,
) -> Looked {
    let parks = parks();
    let mut folders = HashMap::from([(held.to_path_buf(), read(held))]);
    for wake in wakes {
        if let Some((folder, _)) = steer::holder_of(wake, held) {
            read_once(&mut folders, folder, &mut read);
        }
    }
    let marked = parks
        .into_iter()
        .map(|parked| Marked {
            holder: steer::holder_of(&parked.wake, held).and_then(|(folder, id)| {
                steer::its_holder_among(id, read_once(&mut folders, folder, &mut read))
            }),
            session: parked.session,
            wake: parked.wake,
        })
        .collect();
    Looked { marked, folders }
}

/// The holders of `folder` as `folders` keeps them, read with `read` and
/// kept there the first time it is asked, so a look reads it once.
fn read_once<'a>(
    folders: &'a mut HashMap<PathBuf, Vec<hold::Held>>,
    folder: &Path,
    read: &mut impl FnMut(&Path) -> Vec<hold::Held>,
) -> &'a [hold::Held] {
    folders
        .entry(folder.to_path_buf())
        .or_insert_with(|| read(folder))
}

/// A park marker this boot wrote, with what its holder's records said of
/// it, read once per judgement outside the node's lock
/// ([`Shared::looked`]), so the lock is never held over the markers'
/// folder and the holders' records, once per session judged.
struct Marked {
    /// The session it parks.
    session: String,
    /// The file that wakes it.
    wake: PathBuf,
    /// Whether a running holder reads it, and if so whether that holder's
    /// own record says its program is parked ([`steer::holder_of`],
    /// [`steer::its_holder_among`]).
    holder: Option<bool>,
}

/// The reopenings a start asked of this node holds while it starts here
/// ([`Shared::hold_while_starting`]), let go if it is dropped, as where
/// a later hold is refused, unless they were [`kept`](Self::kept).
struct Reopenings<'a, S: Store> {
    node: &'a Shared<S>,
    holds: Vec<(String, u64)>,
}

impl<S: Store> Reopenings<'_, S> {
    /// The holds, kept past this guard for their start to let go once
    /// it ends: a start stopped part way may leave its pi still
    /// starting, so its holds then stand till [`REOPENING_HELD`] runs
    /// out rather than going before it does.
    fn kept(mut self) -> Vec<(String, u64)> {
        std::mem::take(&mut self.holds)
    }
}

impl<S: Store> Drop for Reopenings<'_, S> {
    fn drop(&mut self) {
        self.node.let_reopenings_go(&self.holds);
    }
}

/// Whether the messages the store holds are being read apart
/// ([`Shared::read_messages_apart`]), and whether they were asked for
/// again while they were.
#[derive(Default)]
struct Reads(Mutex<ReadsAsked>);

#[derive(Default)]
struct ReadsAsked {
    running: bool,
    again: bool,
}

impl Reads {
    fn asked(&self) -> MutexGuard<'_, ReadsAsked> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Begins a read, unless one runs, which is asked to read again.
    fn begin(&self) -> bool {
        let mut asked = self.asked();
        if asked.running {
            asked.again = true;
            return false;
        }
        asked.running = true;
        true
    }

    /// Whether the read running was asked for again, so reads once more;
    /// where not, it ends, in the same look, so no ask falls between.
    fn again(&self) -> bool {
        let mut asked = self.asked();
        asked.running = std::mem::take(&mut asked.again);
        asked.running
    }
}

/// The judgements apart of this machine's sessions, each numbered as it
/// begins: `begun` counts those begun, and `ended` says the number of the
/// last to end, which a waiting ask watches.
#[derive(Default)]
struct Judgements {
    begun: std::sync::atomic::AtomicU64,
    ended: watch::Sender<u64>,
}

/// The longest an orphan's end waits for a judgement of the sessions
/// begun once its lane's jobs were read
/// ([`Shared::orphan_barred_here`]). A node relaying such an end waits
/// 40 s for its answer, the grace a hold has to end in and the 30 s
/// of `link::starts`' own `ANSWERED_WITHIN`, so this is kept well
/// short of that: a refusal a minute on, as [`JUDGED_WITHIN`] would
/// give, could reach no asker over a link. It covers the rest of a
/// judgement running at the ask and the whole of the one after. The
/// jobs' read before it has no bound yet.
const ORPHAN_JUDGED_WITHIN: Duration = Duration::from_secs(10);

/// The longest an ask that weighs a reopening waits for a judgement of
/// the sessions begun after it ([`Shared::judged_since_asked`]): the
/// presence folder waited on a contended disk for seconds on 29
/// November, and one past this is refused rather than judged stale.
const JUDGED_WITHIN: Duration = Duration::from_secs(60);

/// A read running ([`Reads::begin`]), which ends where it panics too, so
/// the next ask reads again.
struct Reading<'a>(&'a Reads);

impl Drop for Reading<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            *self.0.asked() = ReadsAsked::default();
        }
    }
}

/// The sessions being reopened here by a start, relayed or asked of this
/// node and placed here, each held while its start runs here, and at
/// most [`REOPENING_HELD`] where that start is stuck before it answers.
/// Each hold is told by its own number, so a start outliving its while
/// lets go only its own hold, never a later ask's that took the session
/// since. Each says, too, whether it is a word a start names as written,
/// which its pi may take for the start of a longer id, or an id it opens
/// as it is.
#[derive(Default)]
struct Reopening {
    held: HashMap<String, (std::time::Instant, u64, bool)>,
    taken: u64,
}

impl Reopening {
    /// Holds `session` as being reopened from `now`, as an id its start
    /// opens as it is, answering the number that lets this hold go,
    /// unless it is held already.
    fn hold(&mut self, session: &str, now: std::time::Instant) -> Option<u64> {
        self.holding(session, now, false)
    }

    /// Holds `word` as [`Self::hold`] does, as a word its start's pi may
    /// take for the start of a longer id.
    fn hold_word(&mut self, word: &str, now: std::time::Instant) -> Option<u64> {
        self.holding(word, now, true)
    }

    fn holding(&mut self, session: &str, now: std::time::Instant, word: bool) -> Option<u64> {
        self.held
            .retain(|_, (at, _, _)| now.saturating_duration_since(*at) < REOPENING_HELD);
        if self.held.contains_key(session) {
            return None;
        }
        self.taken += 1;
        self.held
            .insert(session.to_owned(), (now, self.taken, word));
        Some(self.taken)
    }

    /// Each session held as being reopened at `now` but `except`, which
    /// are an asker's own, with whether it is held as a word its pi may
    /// take for the start of a longer id. A word holding a `/` is a
    /// log's path, which is no id.
    fn held_now<'a>(
        &'a self,
        now: std::time::Instant,
        except: &'a [String],
    ) -> impl Iterator<Item = (&'a str, bool)> {
        self.held
            .iter()
            .filter(move |(session, (at, _, _))| {
                now.saturating_duration_since(*at) < REOPENING_HELD
                    && !session.contains('/')
                    && !except.contains(session)
            })
            .map(|(session, (_, _, word))| (session.as_str(), *word))
    }

    /// Whether another start holds, as a word, one shorter than `id`
    /// that begins it, whose pi may open `id` by it once `id` is here.
    fn begun_word(&self, id: &str, now: std::time::Instant, except: &[String]) -> bool {
        self.held_now(now, except)
            .any(|(held, word)| word && held.len() < id.len() && id.starts_with(held))
    }

    /// Holds `session` no longer, as when its start answered, if the hold
    /// numbered `number` is still the one on it; answering whether this
    /// hold outlived its while instead, so another ask may have begun a
    /// start beside this one's. A hold goes only by its own answer or by
    /// outliving its while, so one found gone outlived it as surely as
    /// one found taken by a later ask, whichever start answered first.
    fn let_go(&mut self, session: &str, number: u64) -> bool {
        match self.held.get(session) {
            Some((_, held, _)) if *held == number => {
                self.held.remove(session);
                false
            }
            Some(_) | None => true,
        }
    }
}

/// Which of the machines booked for one asker ([`Inner::booked`]) a
/// placement may choose.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Admits {
    /// Every machine: a preview, or a start already pinned to its machine.
    All,
    /// Those booked for this asker, as a make would tell it: for
    /// [`made::PERSON`], only those booked for the person, never one an
    /// agent's make booked, whose worker home that agent wrote, nor one
    /// booked for nobody told, which is read as an agent's, as its worker
    /// mark reads it; and none for [`made::UNKNOWN`].
    Asker(String),
    /// A session the person granted ([`made::Grant`]), whose makes are
    /// booked for the person: of those booked, only the person's own,
    /// those booked for the person, and only where its work names them.
    Granted,
    /// Of the machines booked here, only rooms made for agents to share,
    /// for the person's run sent to one as an agent's
    /// ([`Shared::as_a_room_takes`]). A machine not booked here at all is
    /// taken as every admits take it, so what holds that run to its room
    /// is the one machine it names.
    Rooms,
}

impl Admits {
    /// Whether a machine booked for `booked` is one this placement may
    /// choose, for work that names it or not (`named`). A room made for
    /// agents to share (`room`, [`made::Book::agent_rooms`]) is every
    /// agent's, granted or not, since its booking says who pays for it and
    /// may let it go, not who may use it; the person's own starts are held
    /// to the person's machines all the same, never where an agent's make
    /// booked, whose worker home that agent wrote. A booking for nobody
    /// told (`None`), as one written before makes told askers, is read as
    /// an agent's whose asker is unknown, as one for [`made::UNKNOWN`] is,
    /// so that worker's home is held from the person's starts too. It is
    /// only asked of a machine booked here ([`Shared::admitted_among`]):
    /// one not booked at all is every placement's, the person's included.
    fn takes(&self, booked: Option<&str>, room: bool, named: bool) -> bool {
        let the_persons = booked == Some(made::PERSON);
        match self {
            Self::All => true,
            Self::Asker(told) if told == made::PERSON => the_persons,
            _ if room => true,
            Self::Rooms => false,
            Self::Granted => named && the_persons,
            Self::Asker(told) => told != made::UNKNOWN && booked == Some(told.as_str()),
        }
    }
}

/// Watches a folder of records, of what is held or what is parked, or,
/// when it can't be watched, says so: `what` it holds is then read again
/// only as a presence changes, so its change waits on the next one.
fn watch(
    folder: &Path,
    what: &str,
) -> (
    Option<notify::RecommendedWatcher>,
    mpsc::UnboundedReceiver<()>,
) {
    match hold::watch(folder) {
        Ok((watcher, changed)) => (Some(watcher), changed),
        Err(error) => {
            said!("{what} isn't watched, so is read again only as a presence changes: {error}");
            (None, mpsc::unbounded_channel().1)
        }
    }
}

/// How many of `sessions` each machine holds live, busy or idle, as a
/// machine's most counts them ([`placement::full`]).
fn holding(sessions: &[Session]) -> BTreeMap<String, u32> {
    let mut holding = BTreeMap::new();
    for one in sessions {
        if matches!(one.state, SessionState::Busy | SessionState::Idle) {
            let held: &mut u32 = holding.entry(one.machine.clone()).or_default();
            *held = held.saturating_add(1);
        }
    }
    holding
}

/// The machines of those of `sessions` that weigh on their machine beyond
/// what its room already shows, one for each: only those busy, since an
/// idle one costs memory its room already counts as taken.
fn running(sessions: &[Session]) -> impl Iterator<Item = &str> {
    sessions
        .iter()
        .filter(|one| one.state == SessionState::Busy)
        .map(|one| one.machine.as_str())
}

/// Keeps `forages` true to the quests in `places` for the cells of
/// `machine` that `inner` holds, telling `said` as they change, and gives
/// what asks for a quest to be read.
fn keep_forages(
    places: &Places,
    forages: &forage::Held,
    said: &Said,
    inner: &Arc<Mutex<Inner>>,
    machine: &str,
    starts: &Arc<starts::Starts>,
) -> mpsc::UnboundedSender<String> {
    let (to_read, wanted) = mpsc::unbounded_channel();
    let (state, machine, starts) = (Arc::clone(inner), machine.to_owned(), Arc::clone(starts));
    tokio::spawn(forage::keep(
        places.quests.clone(),
        Arc::clone(forages),
        wanted,
        said.sessions.subscribe(),
        move || {
            forage_cells(
                &state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
                &machine,
                &starts,
            )
        },
        said.forages.clone(),
    ));
    to_read
}

/// Why nothing is carried to `to`, a machine a provider's link lent, a
/// room included. A session carried to one ended where it ran and
/// started nowhere (4 December): its start there ended at once, and
/// what it would write of its quest isn't taken, since a carry gives a
/// worker's link the quest to read. So it is refused before any session
/// is told to carry, by the ask a carry makes of its starts
/// ([`Shared::would_take`]) and by the node's own carries
/// ([`Shared::carry_from_here`]), until a carried session is shown to
/// start there.
fn carried_starts_nowhere(to: &str) -> String {
    format!(
        "{to} is a room or a worker, where a carried session doesn't start yet, so nothing \
         is carried there and each session stays where it runs; start a new session there \
         instead"
    )
}

/// The carried session `command` starts, in words for the log: its
/// session, its quest and the machine it left; or none, where it starts
/// no carried session.
fn carried_words(command: &[String]) -> Option<String> {
    crate::carry::arrives(command).map(|arrives| {
        format!(
            "session {} of {} from {}",
            arrives.session, arrives.quest, arrives.from
        )
    })
}

/// Whether a start asked by `by` to run `command` is marked as the
/// person's carry of a session: only the person's, and only of a carry's
/// shape. It is marked where it is asked, since who asked is known only
/// there, so the node it is relayed to takes no agent's start shaped as a
/// carry for one.
fn marks_a_carry(by: By, command: &[String]) -> bool {
    by == By::Person && crate::carry::arrives(command).is_some()
}

/// The note of the session `command` brings as a carry from `from`,
/// where it is shaped as one and names that machine: the session, and
/// the quest and machine whose handover its cell was left in, as of
/// now ([`arrival::Carried`]).
fn carry_noted(from: &str, command: &[String]) -> Option<(String, arrival::Carried)> {
    crate::carry::arrives(command)
        .filter(|arrives| arrives.from.eq_ignore_ascii_case(from))
        .map(|arrives| {
            (
                arrives.session.to_owned(),
                arrival::Carried {
                    quest: arrives.quest.to_owned(),
                    from: from.to_owned(),
                    at: jiff::Timestamp::now().as_millisecond(),
                },
            )
        })
}

/// The machine an agent's start `asked` by `by` reopens a session on, and
/// that session: pi's bare resume of it alone ([`starts::reopens`]), in
/// no folder of the asker's, on the one machine the start needs. On
/// looser ground its asker's fence doesn't place it, since it starts
/// none of the asker's work, nor carries anything of the asker's into
/// the session: that machine's node takes it only for a session that
/// ended there ([`Shared::reopened_here`]). On ground no looser it keeps
/// the fence and goes as any start.
fn reopening(by: By, asked: &Start) -> Option<(String, String)> {
    // A folder of the asker's choosing would start the session somewhere
    // other than where it ended, which carries the asker's choice in.
    if by == By::Person || asked.folder.is_some() {
        return None;
    }
    let session = starts::reopens(&asked.command)?;
    let mut machines = asked.work.needs.iter().filter_map(|need| match need {
        Need::Machine(name) => Some(name),
        _ => None,
    });
    let (Some(machine), None) = (machines.next(), machines.next()) else {
        return None;
    };
    Some((machine.clone(), session.to_owned()))
}

/// How an agent's start held to its own ground is refused, after who asks.
const LOOSER_REFUSED: &str = "so it starts nothing on looser ground";

/// `answered`, where a reopening held to its asker's ground for being
/// another's, as `within` says, says who may reopen it rather than only
/// that the ground is looser.
fn says_who(answered: Reply, within: Option<Result<(), String>>) -> Reply {
    match (answered, within) {
        (Err(why), Some(Err(who))) if why.contains(LOOSER_REFUSED) => Err(format!("{why}; {who}")),
        (answered, _) => answered,
    }
}

/// Whether an agent asking as the session `asker`, as the kernel and pi's
/// records prove it alone ([`asker::session_alone`]), or as none where
/// none is, saying why, may reopen `reopened` with its fence left behind
/// (WCJQSG, 19 November): only a session of its own quest, or one this
/// node's book of `starts` says it or its orchestrator started, read as
/// every reader of the book reads it, naming a hold's starter only where
/// one of the living `sessions` claims that hold, the reopened one
/// counted among them though it has ended. The
/// nearest claim above the asker isn't enough: a pi host's sessions share
/// its process, so any of them could be named. A proved session's quest,
/// address and orchestrator are its presence's, which its pi host writes
/// under pi's state, a folder the fence keeps read-only to the agent: so
/// they say what the harness has it work on, and an agent moves them
/// only through the harness, as by loading another quest. Otherwise,
/// says who may reopen it, its quest escaped as its id is, since another
/// machine's presence says it. One going by its id alone, as a link
/// keeps a session without each name another session holds, is reopened
/// only by the person, as it was while it read as no session.
fn reopens_within(
    asker: Result<&Session, &str>,
    reopened: Option<&Session>,
    sessions: &[Session],
    starts: &starts::Starts,
) -> Result<(), String> {
    let who = |reopened: &str, quest: Option<&str>| match quest.map(str::escape_debug) {
        Some(quest) => format!(
            "{reopened} is reopened from fenced ground only by an agent of {quest}, one its \
             orchestrator started, or the person"
        ),
        None => format!(
            "{reopened} is reopened from fenced ground only by an agent its orchestrator \
             started, or the person"
        ),
    };
    let Some(reopened) = reopened else {
        return Err(
            "a session this node keeps no record of from the last week is reopened from \
             fenced ground only by the person"
                .to_owned(),
        );
    };
    let shown = reopened.id.escape_debug().to_string();
    // Its quest is its own word, and a link judged its names another's.
    if reopened.address == reopened.id {
        return Err(format!(
            "{shown} goes by no name of its own here, so it is reopened from fenced ground \
             only by the person"
        ));
    }
    let asker = asker.map_err(|why| {
        format!(
            "{}, and this asks as no session proved alone: {why}",
            who(&shown, reopened.quest.as_deref())
        )
    })?;
    let same_quest = asker.quest.is_some() && asker.quest == reopened.quest;
    // One that ended still claims its hold beside a living twin.
    let living = sessions
        .iter()
        .any(|one| one.id == reopened.id && one.machine == reopened.machine);
    let ended: &[Session] = if living {
        &[]
    } else {
        std::slice::from_ref(reopened)
    };
    let starters = starts
        .starters()
        .but_shared(claims(sessions).chain(claims(ended)));
    let started_by = reopened
        .held
        .as_deref()
        .and_then(|held| starters.of(&reopened.machine, held));
    let started_within = started_by.is_some_and(|cell| {
        cell == asker.address || asker.orchestrated_by.as_deref() == Some(cell)
    });
    if same_quest || started_within {
        Ok(())
    } else {
        Err(who(&shown, reopened.quest.as_deref()))
    }
}

/// Where a start counted here goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whither {
    /// Wherever placement chooses, or a machine made for it.
    Placed,
    /// This machine alone, or nowhere, as a start relayed here.
    Here,
}

/// The launcher a held start runs within here, the first start and every
/// one after a park. On a Mac, a node that `fences` its held starts, one
/// in the fence `kind` runs within the launcher that fence declares
/// (`launch`), since pi lifts its own fence on a Mac, which has no
/// Landlock. Elsewhere pi fences its own commands, so an agent's start
/// of the realm's `agent` program, or a carried session's arrival, runs
/// told the fence to keep ([`fencing_itself`]), as the node's environment
/// names none. Any other command an agent holds there runs within the
/// launcher too, as its runs do: through the login shell alone, a shell
/// or a script would run as the account does. The person's, and one
/// shown unfenced, run within none.
///
/// # Errors
///
/// When the launcher for `kind` is refused, so it starts nowhere rather
/// than outside its fence.
fn held_within(
    fences: bool,
    kind: Option<crate::declared::Kind>,
    (command, agent): (&[String], &str),
    launch: impl FnOnce(crate::declared::Kind) -> Result<Vec<String>, String>,
) -> Result<Vec<String>, String> {
    let Some(kind) = kind.filter(|kind| *kind > crate::declared::Kind::None) else {
        return Ok(Vec::new());
    };
    if !fences && fences_itself(command, agent) {
        return Ok(fencing_itself(kind));
    }
    launch(kind)
}

/// What a start, `strict` or not, run in `kind` as [`held_within`] runs
/// it, needs of the folder it begins in. One within the strict fence's
/// launcher, which won't let a command write home, must name a folder
/// this machine has and that isn't home, since begun at home it would
/// only die (9R6RA6, 23 November). Otherwise one strict itself needs the
/// folder it names, where it names one, and where pi fences itself it
/// begins at home as before.
fn needs_its_folder(
    strict: bool,
    fences: bool,
    kind: Option<crate::declared::Kind>,
    (command, agent): (&[String], &str),
) -> start::Needs {
    if kind == Some(crate::declared::Kind::Strict) && (fences || !fences_itself(command, agent)) {
        start::Needs::AwayFromHome
    } else if strict {
        start::Needs::ItsFolder
    } else {
        start::Needs::Nothing
    }
}

/// The variables a harness hands a pi it starts that keep a start pi
/// fencing itself: the quest it loads and its first word, each a plain
/// word, and `PI_SANDBOX` naming the strict sandbox, the tightest there
/// is. Any other, such as `PATH`, `NODE_OPTIONS` or another `PI_`
/// variable, can load code into pi or loosen it before it fences
/// anything, so a start setting one goes through the launcher.
fn set_by_a_harness(word: &str) -> bool {
    match word.split_once('=') {
        Some(("PI_SANDBOX", value)) => value == "strict",
        Some(("QUEST_WORKFLOW_AUTOLOAD_ID" | "QUEST_WORKFLOW_FIRST_WORDS", value)) => plain(value),
        _ => false,
    }
}

/// The variable a harness's held spawn names a session's first words
/// in, which are the person's or an agent's own and so any text: pi
/// reads them as it would a prompt. `env` takes it as one word and the
/// node runs it by its words, never through a shell, so what it holds
/// is never run there.
const FIRST_TEXT: &str = "QUEST_WORKFLOW_FIRST_TEXT=";

/// Whether `word` sets the first words to text that reads as a prompt
/// rather than a command: not `!`, which pi runs in a shell, nor `/`,
/// which names one of its commands.
fn first_text(word: &str) -> bool {
    word.strip_prefix(FIRST_TEXT).is_some_and(prompts)
}

/// Whether `text`, given pi as its first words, reads as a prompt alone:
/// not empty, and not a flag (`-`), a file to read in (`@`), a shell
/// command (`!`) or one of pi's own commands (`/`).
fn prompts(text: &str) -> bool {
    !text.is_empty() && !text.starts_with(['-', '@', '!', '/'])
}

/// Whether `command`, held in the fence `kind` where pi fences itself,
/// is pi fencing itself: a carried session's arrival, word for word as a
/// carry gives it, or the realm's `agent` program named bare with only
/// the arguments [`runs_pi`] lets through, after at most `env`, the
/// variables a harness sets ([`set_by_a_harness`]) and its first words
/// ([`first_text`]). That program may be run as a harness's held spawn
/// runs it, through `sh -c` and a script that is the program alone or
/// the program resuming a session by a plain id, word for word. Anything
/// else, a shell, a script, pi by a path, or pi told to load code or
/// approve its own asks, isn't.
fn fences_itself(command: &[String], agent: &str) -> bool {
    if crate::carry::ordered_arrival(command).is_some()
        || crate::carry::unordered_arrival(command).is_some()
    {
        return true;
    }
    let run = match command {
        [env, rest @ ..] if env == "env" => {
            let set = rest
                .iter()
                .take_while(|word| set_by_a_harness(word) || first_text(word))
                .count();
            &rest[set..]
        }
        _ => command,
    };
    match run {
        [sh, c, script] if sh == "sh" && c == "-c" => resumes(script, agent),
        _ => runs_pi(run, agent),
    }
}

/// How long a sprout's lane relayed here has for a session of it to
/// show before this node ends it ([`Shared::ends_a_lane_never_shown`]):
/// ten minutes, twice what its asker beside waits before it is refused
/// ([`worker::sprout`]), so no lane is ended within its asker's first
/// wait, and three times the slowest cut of a tree a room has taken.
/// An asker asking again under its name may wait past it.
#[cfg(not(test))]
const LANE_SHOWN_WITHIN: Duration = Duration::from_secs(600);

/// Fifteen seconds in the node's tests, which hold a lane for real
/// within them: five failed a start on a machine building beside the
/// tests, as the tests' own patience says.
#[cfg(test)]
const LANE_SHOWN_WITHIN: Duration = Duration::from_secs(15);

/// Whether a session is one `started` shows: busy or idle on its machine
/// in its hold. One parked or gone lives no more, though its hold is the
/// start's.
fn shown_by(started: &Started) -> impl Fn(&Session) -> bool + Sync + '_ {
    |one| {
        matches!(one.state, SessionState::Busy | SessionState::Idle)
            && one.machine == started.machine
            && one.held.as_deref() == Some(started.held.as_str())
    }
}

/// Whether `command` starts a session of the realm's `agent` program, or
/// of `pi`: a carried session's arrival, though never the arrival of a
/// quest's own trees, which starts none ([`crate::carry::arrives`]); a
/// sprout's own command; or that program, by its file name whatever
/// path names it, as its first word after at most `env` and the
/// variables set before it, or so in the script `sh -c` runs, past an
/// `exec` there, whatever its arguments. Wider than [`fences_itself`], which lets only
/// some arguments and no path by, since a match there loosens and one
/// here only refuses: a fence that holds no session of the agent's
/// ([`crate::declared::Doors::holds_no_agent`]) holds none however it
/// is told.
fn starts_the_agent(command: &[String], agent: &str) -> bool {
    fn named(program: &str) -> Option<&std::ffi::OsStr> {
        Path::new(program).file_name()
    }
    if crate::carry::arrives(command).is_some() || sprout::is_a_sprouts(command) {
        return true;
    }
    let sets = |word: &str| {
        word.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty()
                && !name.starts_with(|first: char| first.is_ascii_digit())
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
    };
    let run = match command {
        [env, rest @ ..] if env == "env" => {
            let set = rest.iter().take_while(|word| sets(word)).count();
            &rest[set..]
        }
        _ => command,
    };
    let program = match run {
        [sh, c, script, ..] if sh == "sh" && c == "-c" => {
            // What its shell hands over to, and what `env` runs there.
            let mut words = script.split_whitespace().peekable();
            words.next_if_eq(&"exec");
            if words.next_if_eq(&"env").is_some() {
                while words.next_if(|word| sets(word)).is_some() {}
            }
            words.next()
        }
        [program, ..] => Some(program.as_str()),
        [] => None,
    };
    program
        .and_then(named)
        .is_some_and(|program| Some(program) == named(agent) || program == "pi")
}

/// Whether `script`, as a harness's held spawn gives `sh -c` it, is the
/// realm's `agent` program or `pi` alone, or either resuming a session
/// by a plain id, word for word: nothing a shell would read as more
/// than those words.
fn resumes(script: &str, agent: &str) -> bool {
    let words: Vec<&str> = script.split(' ').collect();
    match words.as_slice() {
        [program] => *program == agent || *program == "pi",
        [program, "--session", id] => (*program == agent || *program == "pi") && plain(id),
        _ => false,
    }
}

/// Whether `word` is plain: letters, digits and `._-` alone, so a shell
/// reads it as itself.
fn plain(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

/// Whether `words` run the realm's `agent` program, or `pi`, named bare,
/// with only arguments that resume or continue a session (`-c`,
/// `--continue`, `--session` and a plain id) and a prompt last that reads
/// as one ([`prompts`]), or that fork a copy the node made, as
/// [`forks_pi`] says. An extension (`-e`), approving its own asks
/// (`-a`) or a flag this doesn't know goes through the launcher, since
/// each loads code or loosens pi before its fence holds.
fn runs_pi(words: &[String], agent: &str) -> bool {
    let Some((program, arguments)) = words.split_first() else {
        return false;
    };
    if program != agent && program != "pi" {
        return false;
    }
    if let Some(forks) = forks_pi(arguments, &place::logs()) {
        return forks;
    }
    let mut arguments = arguments.iter().peekable();
    while let Some(argument) = arguments.next() {
        let last = arguments.peek().is_none();
        let kept = match argument.as_str() {
            "-c" | "--continue" => true,
            "--session" => arguments.next().is_some_and(|id| plain(id)),
            prompt => last && prompts(prompt),
        };
        if !kept {
            return false;
        }
    }
    true
}

/// Whether `arguments`, opening with `--fork`, fork a session as the
/// node's own fork starts pi (KP0L6A, 28 November): `--fork` naming the
/// copy the node made for the new session, as [`crate::fork::copied_here`]
/// proves it of pi's `sessions` folder, `--session-id` its bare id, and
/// at most a prompt last that reads as one. Pi forking any other file
/// reads what an agent chose, and goes through the launcher. None where
/// they don't open with `--fork`.
fn forks_pi(arguments: &[String], sessions: &Path) -> Option<bool> {
    if arguments.first().is_none_or(|first| first != "--fork") {
        return None;
    }
    let [_, copy, named, id, rest @ ..] = arguments else {
        return Some(false);
    };
    let prompted = match rest {
        [] => true,
        [prompt] => prompts(prompt),
        _ => false,
    };
    Some(
        named == "--session-id"
            && plain(id)
            && prompted
            && crate::fork::copied_here(Path::new(copy), id, sessions),
    )
}

/// The words a pi started in the fence `kind` begins within, where it
/// fences its own commands: `PI_SANDBOX` naming it, and beside the fence
/// the mark that keeps pi from lifting it, as a harness's spawn sets
/// them. Outside the login shell, so they hold for each start of it.
fn fencing_itself(kind: crate::declared::Kind) -> Vec<String> {
    let mut words = vec!["/usr/bin/env".to_owned()];
    if kind == crate::declared::Kind::Strict {
        words.push("PI_SANDBOX=strict".to_owned());
    } else {
        words.extend([
            "PI_SANDBOX=fence".to_owned(),
            "PI_FENCE_DECLARED=1".to_owned(),
        ]);
    }
    words
}

/// The fence a start placed in `fence` through `screen` starts in: none
/// for an agent shown unfenced, let through as a run is, since it runs
/// unfenced wherever it runs, so a Mac takes it as it did before; and
/// otherwise `fence`.
fn starts_in(
    fence: Option<crate::declared::Kind>,
    screen: Screen,
) -> Option<crate::declared::Kind> {
    match screen {
        Screen::Run => None,
        Screen::Ground | Screen::Held => fence,
    }
}

/// What a start running `command` declares where it brings a session
/// carried from `here` back on another machine: `declared`, raised to the
/// fence `ran_in` says that session ran in here, so the machine taking it
/// starts it no looser than it ran, whoever runs the carry, whose own
/// fence may be looser. Any other start declares as it was asked.
fn declaring_carried(
    command: &[String],
    here: &str,
    declared: Option<DeclaredFence>,
    ran_in: impl FnOnce(&str) -> crate::declared::Kind,
) -> Option<DeclaredFence> {
    match crate::carry::arrives(command) {
        Some(arrives) if arrives.from == here => {
            declaring_at_least(declared, Some(ran_in(arrives.session)))
        }
        _ => declared,
    }
}

/// What a start running `command` declares where it is pi's bare resume
/// of a session ([`starts::reopens`]): `declared`, raised to the
/// strictest fence `seen` says that session ran in, so a session brought
/// back after a restart resumes no looser than it ran, whoever asks. A
/// Mac's sessions come back so after it boots, asked by launchd, which
/// declares no fence. Any other start declares as it was asked.
fn declaring_resumed(
    command: &[String],
    declared: Option<DeclaredFence>,
    seen: impl FnOnce(&str) -> crate::declared::Kind,
) -> Option<DeclaredFence> {
    match starts::reopens(command) {
        Some(session) => declaring_at_least(declared, Some(seen(session))),
        None => declared,
    }
}

/// What a start sent to another machine declares: `declared`, raised to
/// `fence` where that is stricter, so the machine taking it knows the
/// fence it was placed in. What declared it stays where it already
/// declared one as strict, and is otherwise the default, which vouches
/// for nothing, since only the kind moves anything.
fn declaring_at_least(
    declared: Option<DeclaredFence>,
    fence: Option<crate::declared::Kind>,
) -> Option<DeclaredFence> {
    let kind = match fence {
        Some(crate::declared::Kind::Strict) => FenceKind::Strict,
        Some(crate::declared::Kind::Fence) => FenceKind::Fence,
        _ => return declared,
    };
    match declared {
        Some(said) if crate::declared::Kind::from(said.kind) >= kind.into() => Some(said),
        _ => Some(DeclaredFence {
            kind,
            from: FenceFrom::Default,
        }),
    }
}

/// The fence an agent asking `by` runs in, for a carry it asks to be
/// judged by, since the start that brings the session back, where that
/// agent asks it, starts no looser ([`fence_of`]); none for the person,
/// and none for an agent shown `unfenced`, whose start is let through
/// in no fence of its asker's ([`starts_in`]).
fn asks_in(by: By, unfenced: bool) -> Option<crate::declared::Kind> {
    match by {
        By::Agent(kind) if !unfenced => Some(kind),
        By::Agent(_) | By::Person => None,
    }
}

/// For whom this node carries a session from here.
#[derive(Clone, Copy)]
enum ForWhom {
    /// An agent whose command asks it, an orchestrator's or the
    /// session's own, with the fence that agent runs in where its
    /// start is held to one ([`asks_in`]).
    AnAgent(Option<crate::declared::Kind>),
    /// The node itself, to ease this machine: nobody asked it, so its
    /// arrival is raised to no fence for who works where it goes. A
    /// room another's make booked still takes it in the agent fence,
    /// as it takes any session carried there
    /// ([`Shared::carry_fenced_at_least`]).
    Itself,
}

/// The fence an asker `by` runs in: an agent's at least the agent fence,
/// as its runs are, and none for the person, whose work goes wherever
/// placement says.
fn fence_of(by: By) -> Option<crate::declared::Kind> {
    match by {
        By::Agent(kind) => Some(kind.max(crate::declared::Kind::Fence)),
        By::Person => None,
    }
}

/// Why a link's end was judged `by`, for a refusal to say: the session
/// whose claim above it made it an agent's, the nearest of `claims`,
/// where one did, and otherwise what the kernel says of it.
fn judged_as(by: By, claims: &[String], unclaimed: &str) -> String {
    match claims.first() {
        // Quoted, since a presence may say anything as its session.
        Some(session) => format!("its link's end is judged {by}{CLAIMED_AS}{session:?}{CLAIMS_IT}"),
        None => format!("its link's end is judged {by}, as {unclaimed}"),
    }
}

/// The machine and hold of each of `sessions` that names one, which the
/// book's starters are held to ([`starts::Starters::but_shared`]).
fn claims(sessions: &[Session]) -> impl Iterator<Item = (&str, &str)> {
    sessions
        .iter()
        .filter_map(|session| Some((session.machine.as_str(), session.held.as_deref()?)))
}

/// `sessions` named as this node's book of `starts` names them: the cell
/// that started each, the title its start gave it, the owner its asker
/// named, the quest its starter worked on and who its asker said asked
/// for its cell, by its machine and hold.
/// The book names the starts this node was asked, on this machine or
/// relayed to another; past it, a session elsewhere keeps the starter
/// its own machine's book told the link, and its window's name. A hold
/// two sessions claim is named by neither, since the book can't say
/// which of them it started. Only the presences and the book are read,
/// so it runs wherever the sessions are judged.
fn named_by_book(sessions: &mut [Session], starts: &starts::Starts) {
    let starters = starts.starters().but_shared(claims(sessions));
    let named = starts.named().but_shared(claims(sessions));
    for session in sessions {
        let Some(held) = session.held.as_deref() else {
            continue;
        };
        let started_by = starters.of(&session.machine, held).map(str::to_owned);
        let naming = named
            .of(&session.machine, held)
            .cloned()
            .unwrap_or_default();
        session.started_by = started_by.or(session.started_by.take());
        session.title = naming.title.or(session.title.take());
        session.owner = naming.owner;
        session.starter_quest = naming.quest;
        session.made_by = naming.made_by.map(Box::new);
    }
}

/// The cells of `machine` that work on a quest, each with what its forage
/// is made of, ordered by address. A cell was started by the cell this
/// node's book of `starts` says asked for its hold, by the session that
/// claimed the asker as it started it, else by the orchestrator its
/// presence names, and the forage says which. It split from and into the
/// cells its presence names, and serves and relies on the needs it lists,
/// each kept only where it reads.
fn forage_cells(inner: &Inner, machine: &str, starts: &starts::Starts) -> Vec<forage::Cell> {
    // The book names a hold's starter only where one living session
    // claims it, as every reader of it here does.
    let sessions = inner.state.sessions();
    let starters = starts.starters().but_shared(claims(&sessions));
    let mut cells: Vec<forage::Cell> = sessions
        .into_iter()
        .filter(|session| session.machine == machine)
        .filter_map(|session| {
            let started = session
                .held
                .as_deref()
                .and_then(|held| starters.of(machine, held))
                .map(str::to_owned);
            let lineage = &session.presence["lineage"];
            let split_from = lineage["split_from"]
                .as_str()
                .filter(|address| forage::is_address(address))
                .map(str::to_owned);
            Some(forage::Cell {
                quest: session.quest?,
                address: session.address,
                session: session.id,
                started_by_book: started.is_some(),
                started_by: started.or_else(|| {
                    session
                        .orchestrated_by
                        .filter(|address| forage::is_address(address))
                }),
                split_from,
                split_into: forage::addresses(&lineage["split_into"]),
                serves: forage::joins(&session.presence["serves"]),
                relies: forage::joins(&session.presence["relies"]),
            })
        })
        .collect();
    cells.sort_by(|one, other| one.address.cmp(&other.address));
    cells
}

impl Inner {
    /// What a node of `realm` holds as it starts: nothing, but the crossings
    /// its log says were judged before it restarted, which aren't handed
    /// across again.
    fn after(flows: &Flows, realm: &str) -> Self {
        Self {
            crossed: flow::settled(&flows.log, realm),
            ..Self::default()
        }
    }
}

/// This machine's own health, kept as its health daemon at `socket`, if
/// it has one, says it.
fn keep_own_health(socket: Option<PathBuf>) -> own_health::Slot {
    let own = own_health::Slot::new(None);
    if let Some(socket) = socket {
        tokio::spawn(own_health::keep(socket, own.clone()));
    }
    own
}

/// The receptors the node judges in `folder`, if it has one, kept as each
/// changes and telling `said` so, those `sensing` says the node serves
/// held ahead of any other, and judged again as it comes to serve more.
fn keep_receptors(
    folder: Option<PathBuf>,
    realm: &str,
    said: &Arc<Said>,
    sensing: &Arc<sensing::Sensing>,
) -> (receptor::Held, Option<tokio::task::JoinHandle<()>>) {
    let held = receptor::Held::default();
    let keeping = folder.map(|folder| {
        let (telling, serving) = (Arc::clone(said), Arc::clone(sensing));
        let asked = Arc::clone(sensing);
        tokio::spawn(receptor::keep(
            folder,
            realm.to_owned(),
            Arc::clone(&held),
            move |source| serving.keeps(source),
            move || asked.table_read(),
            sensing.serves_more(),
            move || telling.receptors_moved(),
        ))
    });
    (held, keeping)
}

/// Which placements count as a start placed, so the next placement weighs
/// it while its machine's room doesn't yet show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Counts {
    /// None: an ask of where, which may lead to a start.
    Never,
    /// None, and it takes no session's room: a run, which no hold keeps
    /// and which ends when its asker stops waiting, so a machine holding
    /// the most sessions it holds still takes it. Its load still weighs
    /// it, as it weighs every placement, and its cores count against its
    /// machine while it goes on and its room doesn't yet show it
    /// ([`placement::cores_counted`]).
    Run,
    /// Every one: a start this node makes.
    Always,
    /// Only one placed on this machine: an asker that starts the work
    /// itself here, and through a start of this node anywhere else, which
    /// is counted then.
    Here,
}

impl Counts {
    /// The machine `placement`, made by the node of `here`, counts a
    /// start on, if it counts one: work placed nowhere counts nowhere.
    fn counted<'a>(self, placement: &'a Placement, here: &str) -> Option<&'a str> {
        let Placement::Placed { machine, .. } = placement else {
            return None;
        };
        match self {
            Self::Never | Self::Run => None,
            Self::Always => Some(machine),
            Self::Here => (machine == here).then_some(machine.as_str()),
        }
    }
}

impl<S: Store> Shared<S> {
    /// What a node of `hello`'s machine and realm shares, from what it was
    /// `given`, telling `to_dial` of each machine it makes, with what its
    /// loop keeps apart.
    #[expect(
        clippy::too_many_lines,
        reason = "each of the node's parts, named once from what it was given to its field"
    )]
    fn of(
        store: S,
        (hello, node): (Hello, PathBuf),
        given: Given,
        to_dial: mpsc::UnboundedSender<(Made, Arc<Notify>)>,
    ) -> (Self, Kept) {
        let keeps = folders_said(&given);
        if let Err(why) = &keeps {
            said!("this node will refuse to say where it keeps its folders, since {why}");
        }
        let Given {
            sharing,
            starter,
            fences_held,
            counts_busy,
            queue_record,
            refusals,
            steers,
            waiting,
            awake,
            updater,
            serves,
            providers,
            book,
            demand,
            flows,
            parked,
            held: held_here,
            mesh: _,
            state: _,
            holds: _,
            processes,
            carries,
            runs,
            hosts,
            orchestrations,
            logs,
            words,
            declared,
            receptors,
            stimuli,
            senses,
            builders,
            placements,
            health,
            scratch,
            eases: _,
            eases_onto: _,
            settles,
            lends_from,
            feeds_to,
            lend: lender,
            // Bound and served by `run` alone; here only whose account
            // its sessions run as is kept.
            worker,
            gates,
            builds,
            secret_asks,
        } = given;
        let starts_apart = worker.as_ref().is_some_and(Worker::keeps_starts_apart);
        let relays = if worker.is_none() {
            Relays::Stubs
        } else {
            Relays::Nothing
        };
        let launches_as = worker
            .map(|worker| worker.uid)
            .filter(|uid| *uid != rustix::process::geteuid().as_raw());
        let (unattended, apart) = (processes.is_unattended(), launches_as.is_some());
        let said = Arc::<Said>::default();
        let inner = Arc::new(Mutex::new(Inner {
            kits: placement::Kits::at(runs.journal.with_file_name("kits.tsv")),
            ..Inner::after(&flows, &hello.realm)
        }));
        let forages: forage::Held = Arc::new(Mutex::new(forage::Shelf::with_waits(waiting)));
        let starts = Arc::new(starts::Starts::at(starts::beside(&runs.journal)));
        let (judged, judgements) = mpsc::unbounded_channel();
        let to_read = sharing
            .as_ref()
            .map(|places| keep_forages(places, &forages, &said, &inner, &hello.machine, &starts));
        let sensing = Arc::new(sensing::Sensing::at(senses).resting_in(receptors.as_deref()));
        let (held, keeping_receptors) =
            keep_receptors(receptors.clone(), &hello.realm, &said, &sensing);
        let demand = Arc::new(demand::Demand::of(demand, &hello.realm));
        if let Some(places) = &sharing {
            // Before any ask of this run can mark a carry of its own.
            through::asked_as_stopped(places);
        }
        let quests = sharing.as_ref().map(|places| places.quests.clone());
        let hyphae = Arc::new(hyphae::Hyphae::at(quests.clone()));
        let shared = Self {
            began: jiff::Timestamp::now().as_millisecond(),
            processes: processes.into(),
            // Beside the carries it judges, so it needs no place of its own.
            fences: Arc::new(fences::Seen::at(carries.with_file_name("fences.json"))),
            // Beside the carries too, its realm's own in the machine's state.
            formed: Arc::new(Formed::beside(&carries, &hello.realm)),
            // Beside the carries too, as `mycelium timings` reads them.
            timings: Arc::new(crate::timings::Log::at(
                carries.with_file_name(crate::timings::FOLDER),
            )),
            weaving: Arc::default(),
            arrivals: Arc::default(),
            carries,
            settles: settles.map(|settles| Arc::new(Settler::new(settles))),
            scratch: sharing.as_ref().map(|places| places.scratch.clone()),
            hostname: rustix::system::uname().nodename().to_string_lossy().into(),
            unreadable: Arc::default(),
            carries_asking: Arc::default(),
            seats_asked: Arc::default(),
            reads: Arc::default(),
            log: Arc::new(Mutex::new(crate::lines::Log::default())),
            letting_go: Arc::default(),
            starts,
            rejudge: Arc::default(),
            onces: Arc::default(),
            runs: Arc::new(runs),
            untold: Arc::default(),
            spawners: Arc::default(),
            hosts,
            orchestrations,
            logs,
            words: Arc::new(words),
            talks: Arc::default(),
            declared,
            placements: placements.map(Arc::new),
            node,
            shares: sharing.clone().map(Arc::new),
            claiming: Arc::default(),
            carrying: Arc::default(),
            carried_fences: Arc::default(),
            client: None,
            client_started: None,
            client_user: None,
            vouched: None,
            stopped: Arc::default(),
            served: Arc::new(Served::start(serves)),
            builders: Arc::new(Builders::start(builders)),
            murmurs: Arc::new(Murmurs::start(scratch, hello.machine.clone())),
            providers: providers.into(),
            book,
            demand,
            to_dial,
            held: held_here,
            parked,
            boot: Arc::new(standing::Boot::this()),
            steers,
            keeps: Arc::new(keeps),
            updater,
            store,
            inner,
            machine: hello.machine,
            realm: hello.realm,
            starter: starter.map(Arc::new),
            fences_held,
            counts_busy,
            queue_record: queue_record.map(|file| {
                Arc::new(ToldQueue {
                    file,
                    fault: Mutex::default(),
                })
            }),
            found_queue: Arc::new(FoundQueue {
                file: facts::Sources::here().found_queue,
                said: Mutex::default(),
            }),
            starts_apart,
            asks: Asks::default(),
            said,
            flows: Arc::new(flows),
            measured: Arc::default(),
            saturation: Arc::default(),
            health: keep_own_health(health),
            built: Arc::default(),
            receptors: held,
            stimuli,
            sensing,
            documents: Arc::new(document::Documents::of(quests, Arc::clone(&hyphae))),
            hyphae,
            lends_from: lends_from.map(Into::into),
            feeds_to: Arc::new(feeds_to.map_or_else(
                crate::lend::lender::feeds::Writing::nowhere,
                crate::lend::lender::feeds::Writing::to,
            )),
            lender,
            handed: Arc::new(crate::lend::lender::Lender::handed(unattended, apart)),
            relays,
            gates,
            builds,
            secret_asks: secret_asks::Asking::new(secret_asks).map(Arc::new),
            launches_as,
            launches_home: launches_as.and_then(enters::home_of),
            spoken: Arc::default(),
            refused: Arc::default(),
            idle_told: Arc::default(),
            notes_unread: Arc::default(),
            receptors_at: receptors,
            feeders: Arc::default(),
            forages,
            to_read,
            judging: Arc::default(),
            idling: Arc::default(),
            judged,
            judgements: Arc::default(),
            nowhere: Arc::default(),
        };
        let kept = Kept {
            sharing,
            refusals,
            awake,
            receptors: keeping_receptors,
            judged: judgements,
        };
        (shared, kept)
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic while holding the lock leaves the state as it was before
        // the change that panicked, so carrying on with it is sound.
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Reads the messages as [`Self::read_messages`] does, off the node's
    /// one thread, so the node takes its dials as they are read. One read
    /// runs at a time: asked again while one runs, as a watch that
    /// overflowed twice asks, it reads once more when that one ends,
    /// rather than starting a second beside it, and answers none.
    fn read_messages_apart(&self) -> Option<tokio::task::JoinHandle<()>> {
        if !self.reads.begin() {
            return None;
        }
        let shared = self.clone();
        Some(tokio::task::spawn_blocking(move || {
            let reading = Reading(&shared.reads);
            loop {
                shared.read_messages();
                if !reading.0.again() {
                    break;
                }
            }
        }))
    }

    /// Reads the messages the store holds that the node doesn't yet, the
    /// newest [`crate::state::KEPT_MESSAGES`] at most, since the node
    /// keeps no more and would let go of the oldest as it read them. A
    /// message is written once by its id and never changes, so one
    /// already held isn't read again: a rescan after a watch overflowed
    /// lists the messages rather than reading them all, whose every open
    /// a Linux watch hears, which would overflow it again. The node holds
    /// far more messages than the mesh keeps, its week, so none it let go
    /// is read again.
    fn read_messages(&self) {
        let began = std::time::Instant::now();
        let mut ids = self.store.message_ids(0);
        let listed = ids.len();
        // An id opens with when it was sent, in milliseconds, so the
        // newest sort last, by that time rather than as text.
        ids.sort_by_cached_key(|id| (store::folders::sent_at(id), id.clone()));
        // The newest the node keeps, held or not: an older one would be
        // let go as soon as read, so a rescan with every kept message
        // held opens none. A message older than all those, waiting to
        // cross to another realm, isn't read again after a restart.
        let newest = ids.split_off(ids.len().saturating_sub(crate::state::KEPT_MESSAGES));
        let unread: Vec<String> = {
            let refused = self.refused_ids();
            let inner = self.lock();
            newest
                .into_iter()
                .filter(|id| !inner.state.holds_message(id) && !refused.contains(id))
                .collect()
        };
        let (waiting, messages): (Vec<Message>, Vec<Message>) = unread
            .iter()
            .filter_map(|id| mesh::message(&self.store.message(id)?))
            .filter(|message| self.takes(message))
            .partition(|message| message.for_realm.is_some());
        self.lock().state.add_messages(messages);
        self.wait_to_cross(waiting);
        self.said.messages_moved();
        said!(
            "read {} of the {listed} messages the store holds in {:.1}s",
            unread.len(),
            began.elapsed().as_secs_f64()
        );
    }

    /// Judges every session again as [`Shared::read_sessions`] does, off
    /// the node's one thread, then tells `judged` whether what this machine
    /// holds is at work. Its reads open every presence and what is held,
    /// which on a busy disk waits for seconds; the node's loop, waiting,
    /// took no client. One judgement runs at a time, and any number asked
    /// while it does become one more after it, since it reads them all.
    /// It answers the judging begun, or none where one already runs.
    fn judge_sessions_apart(&self) -> Option<tokio::task::JoinHandle<()>> {
        if !self.judging.begin() {
            return None;
        }
        let shared = self.clone();
        Some(tokio::task::spawn_blocking(move || {
            let judging = Reading(&shared.judging);
            loop {
                // Numbered before it reads, so a pass numbered past what
                // an ask saw began reading after that ask.
                let pass = shared
                    .judgements
                    .begun
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    + 1;
                shared.read_sessions();
                shared.judgements.ended.send_replace(pass);
                // A node whose loop has ended keeps nothing awake.
                let _ = shared.judged.send(shared.holds_work());
                if !judging.0.again() {
                    break;
                }
            }
        }))
    }

    /// Waits for a judgement of the sessions begun after this ask, asking
    /// for one, so who may reopen what is weighed from a presence written
    /// just before the ask, never from the judgement before it: a session
    /// that ended a moment ago, or an asker that just wrote its own
    /// presence, would be judged as it stood before. Refused where none
    /// ends within [`JUDGED_WITHIN`], since a reopening weighed stale may
    /// slip its fence.
    async fn judged_since_asked(&self) -> Result<(), String> {
        if self.judged_anew(JUDGED_WITHIN).await {
            return Ok(());
        }
        Err(format!(
            "the sessions on {} weren't judged again within {} s, so who may reopen what \
             can't be told yet; ask again",
            self.machine,
            JUDGED_WITHIN.as_secs()
        ))
    }

    /// Waits for a judgement of the sessions begun after this ask, asking
    /// for one: whether one ended `within` that long. The sessions then
    /// hold each presence as the store reads it for a judgement begun
    /// past the ask: never past a change the store was told of, though
    /// one its watch hasn't told it of yet may not be in it
    /// ([`Store::reading`]).
    async fn judged_anew(&self, within: Duration) -> bool {
        let asked = self
            .judgements
            .begun
            .load(std::sync::atomic::Ordering::SeqCst);
        let mut ended = self.judgements.ended.subscribe();
        drop(self.judge_sessions_apart());
        let judged = async { ended.wait_for(|pass| *pass > asked).await.map(|_| ()) };
        matches!(tokio::time::timeout(within, judged).await, Ok(Ok(())))
    }

    /// Judges every session again and sends what changed, with what is
    /// held on this machine, which the node also watches.
    fn read_sessions(&self) {
        let held = hold::held(&self.held);
        let mut sessions: Vec<_> = self
            .store
            .presences()
            .iter()
            .filter_map(|presence| {
                let mut session = session_held(presence, &self.machine, &held)?;
                session.attach = self.attach(&session);
                Some(session)
            })
            .collect();
        // Before the book names them, so a line it kept past its bound
        // for a hold that has since gone names nothing.
        let here = held
            .iter()
            .map(|one| (self.machine.as_str(), one.id.as_str()));
        let now = jiff::Timestamp::now().as_millisecond();
        let let_go = self.starts.lives(claims(&sessions).chain(here), now);
        if let_go > 0 {
            said!(
                "the book of starts held more starts past its bound than it may, so it let \
                 go of {let_go}, those of the holds started or named longest ago: a cell \
                 whose start was among them is told as started and asked for by nobody"
            );
        }
        named_by_book(&mut sessions, &self.starts);
        let mut inner = self.lock();
        let events = inner.state.set_sessions(sessions);
        if !events.is_empty() {
            self.said.sessions_moved();
        }
        for event in events {
            inner.send_all(&event);
        }
    }

    /// The questions waiting and holds standing on the mesh as the daemon
    /// interface holds them, a peer going by each address its sessions'
    /// presences give it.
    fn unanswered_records(&self) -> BTreeMap<String, serde_json::Value> {
        let now = jiff::Timestamp::now().as_millisecond();
        let inner = self.lock();
        let mut aliases: HashMap<String, Vec<String>> = HashMap::new();
        for session in inner.state.sessions() {
            let mut addresses: Vec<String> = session.presence["addresses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_ascii_uppercase)
                .collect();
            addresses.push(session.address.to_ascii_uppercase());
            for address in &addresses {
                aliases
                    .entry(address.clone())
                    .or_default()
                    .extend(addresses.iter().cloned());
            }
        }
        let open = inner.state.unanswered(
            |address| {
                aliases
                    .get(&address.to_ascii_uppercase())
                    .cloned()
                    .unwrap_or_default()
            },
            now,
        );
        drop(inner);
        open.iter()
            .map(|open| {
                let (id, fields) = open.fields();
                let heard = millis_at(&open.message.at);
                let record = daemon::record(unanswered::KIND, &id, heard, fields);
                (daemon::key(unanswered::KIND, &id), record)
            })
            .collect()
    }

    /// The carries this node ordered over the last day, as the daemon
    /// interface holds them, each standing as `kept::judged` says from
    /// what is seen of its session: where it, and its quest, run now or
    /// it ended, by the node's state, and what it wrote in its quest's
    /// handover here since.
    /// Nothing is shown when the file can't be read, since a carry's
    /// line is never guessed at.
    fn carry_records(&self) -> BTreeMap<String, serde_json::Value> {
        let since = shown_since();
        let now = jiff::Timestamp::now();
        let sightings = self.sightings();
        let here = self.carries_here(since).into_iter().map(|carry| {
            let seen = self.handed(&carry);
            (self.machine.clone(), carry, seen)
        });
        // Another machine's node tells of the carries it ordered, which
        // are shown for the person as told, and never taken as orders.
        let heard = self
            .store
            .told_carries()
            .into_iter()
            .filter(|(machine, _)| *machine != self.machine && self.linked_since(machine, since))
            .flat_map(|(machine, told)| {
                told.iter()
                    .filter_map(kept::heard)
                    .filter(|(carry, _)| kept::shown(carry, since))
                    .map(|(carry, seen)| (machine.clone(), carry, seen))
                    .collect::<Vec<_>>()
            });
        here.chain(heard)
            .map(|(machine, carry, seen)| {
                let seen = sightings.seen(&carry, seen);
                let mut fields = kept::fields(&carry, &kept::judged(&carry, &seen, now));
                if let Some(fields) = fields.as_object_mut() {
                    fields.insert("machine".to_owned(), serde_json::Value::from(&*machine));
                }
                // Two machines' nodes may keep carries of the same session
                // at the same moment, so the machine names each.
                let id = format!("{machine}:{}", carry.id);
                let record = daemon::record(kept::KIND, &id, carry.at.as_millisecond(), fields);
                (daemon::key(kept::KIND, &id), record)
            })
            .collect()
    }

    /// The carries this node ordered that are shown at `since`
    /// (`kept::shown`), newest first; none where they can't be read.
    fn carries_here(&self, since: jiff::Timestamp) -> Vec<kept::Kept> {
        self.carries_here_read(since).unwrap_or_default()
    }

    /// As [`Shared::carries_here`], or why they can't be read.
    fn carries_here_read(&self, since: jiff::Timestamp) -> io::Result<Vec<kept::Kept>> {
        let settled = match self.settles.as_ref().map(|settler| settler.settled()) {
            Some(Ok(settled)) => {
                // Read, so a later outage of it is said again, though its
                // error be the same.
                self.unreadable.read_again(SETTLED_UNREAD);
                settled
            }
            Some(Err(error)) => {
                let error = format!("{SETTLED_UNREAD}: {error}");
                if self.unreadable.first(&error) {
                    said!("{error}");
                }
                HashMap::new()
            }
            None => HashMap::new(),
        };
        Ok(self
            .carries_looked_at_read()?
            .into_iter()
            .map(|mut carry| {
                if let (Some(said), Some(line)) =
                    (settled.get(&carry.id), carry.line.as_object_mut())
                {
                    line.insert("settle".to_owned(), said.clone());
                }
                carry
            })
            .filter(|carry| kept::shown(carry, since))
            .collect())
    }

    /// The carries this node ordered as far back as settling looks
    /// (`settle::LOOKED_FOR`), newest first; none where they can't be
    /// read.
    fn carries_looked_at(&self) -> Vec<kept::Kept> {
        self.carries_looked_at_read().unwrap_or_default()
    }

    /// As [`Shared::carries_looked_at`], or why they can't be read.
    fn carries_looked_at_read(&self) -> io::Result<Vec<kept::Kept>> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        kept::read(&self.carries, since)
    }

    /// Settles each carry ordered from here that is due (`settle::due`),
    /// off the node's loop, and only one whose settling came to nothing
    /// that stands yet (`settle::stands_at`), each session's newest carry
    /// alone (`settle::newest_each`). One asked of before is taken as
    /// arrived, even by a node started afresh, until its session is seen
    /// back here.
    /// Where what settling came to can't be read, none is, since it can't
    /// be told which were. It watches where the sessions of the rest run,
    /// for `settle_moved`.
    fn settle_carries(&self) {
        self.let_go_carried();
        let Some(settler) = &self.settles else {
            return;
        };
        let Ok(settled) = settler.settled() else {
            return;
        };
        let now = jiff::Timestamp::now();
        let runs_on = self.runs_on();
        let mut places = HashMap::new();
        for carry in settle::to_look_at(self.carries_looked_at(), &settled, &self.machine) {
            let session = carry.said("session");
            let mut seen = self.handed(&carry);
            seen.runs_on = runs_on.get(session).cloned();
            places.insert(session.to_owned(), seen.runs_on.clone());
            let said = settled.get(&carry.id);
            let state = settler.stands(&carry, kept::standing(&carry, &seen), said);
            // A line that stands is never asked again, so settle() needn't
            // read the file to say so.
            let stands = said.is_some_and(|said| settle::stands_at(said, now));
            if !stands && settle::due(&carry, &state, &self.machine, now) {
                let node = self.clone();
                let address = carry.said("address").to_owned();
                settler.settle(&carry, move |told| {
                    if let Some(told) = told {
                        node.tell_settled(&address, told);
                    }
                    node.said.sessions_moved();
                });
            }
        }
        settler.watch(places);
    }

    /// Lets go each hold a session carried from here left parked, once
    /// the machine it went to holds it: a room's session marks its own
    /// hold parked as it leaves on a carry, so its holder keeps it, and
    /// this machine holds the session until the other does. Only where
    /// no person works, each session's newest carry alone, as its line
    /// names the hold (`held`). The other machine holds it once the
    /// session wrote here that it left and the one presence the node
    /// keeps of it is that machine's, its node saying a holder there
    /// keeps it ([`held_on`]); one refused or back keeps its hold. So
    /// does a hold another session stands in here, since a hold
    /// outlives a conversation and the line names it as it was when
    /// the carry was ordered; for the same reason the newest carry
    /// naming a hold judges it alone, so a session carried on from it
    /// later and held nowhere yet keeps it. So does one whose program
    /// runs: the look
    /// passes it over, and the end, run off the node's loop, reads it
    /// again and keeps one that no longer says parked or has a wake
    /// beside it (`hold::end::end_parked`). A look says each hold it
    /// lets go, and starts no second end of one being let go, nor of
    /// one that couldn't be, which is said once and left to `holds
    /// <id> end`.
    fn let_go_carried(&self) {
        if !self.processes.is_unattended() {
            return;
        }
        let holds = hold::held(&self.held);
        if !holds.iter().any(|one| one.parked) {
            return;
        }
        let sessions = self.lock().state.sessions();
        let mut named = HashSet::new();
        for carry in settle::newest_each(self.carries_looked_at()) {
            let (id, to) = (carry.said("held"), carry.said("to"));
            // Newest first, so a hold a later carry named is that one's.
            if !named.insert(id.to_owned()) {
                continue;
            }
            let parked = holds.iter().any(|one| one.parked && one.id == id);
            let stood_in = sessions.iter().any(|one| {
                stands(one) && one.machine == self.machine && one.held.as_deref() == Some(id)
            });
            if !parked || stood_in || carry.said("from") != self.machine {
                continue;
            }
            let mut seen = self.handed(&carry);
            seen.runs_on = held_on(&sessions, carry.said("session"), to).then(|| to.to_owned());
            let arrived = kept::standing(&carry, &seen) == kept::State::Arrived;
            // Remembered last, so only a hold let go is.
            if !(arrived && seen.left && self.letting_go().insert(id.to_owned())) {
                continue;
            }
            said!(
                "{}, carried to {} and held there, left its hold here, {id}, parked: it is \
                 let go",
                carry.said("address").escape_debug(),
                to.escape_debug()
            );
            let (node, id) = (self.clone(), id.to_owned());
            let let_go = move || node.let_go_parked(&id);
            match tokio::runtime::Handle::try_current() {
                Ok(runtime) => drop(runtime.spawn_blocking(let_go)),
                Err(_) => let_go(),
            }
        }
    }

    /// The holds being let go for a carry, or that couldn't be.
    fn letting_go(&self) -> MutexGuard<'_, HashSet<String>> {
        self.letting_go
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Ends the hold `id`, which a look judged left parked by a session
    /// another machine holds now, saying how that went; it waits on the
    /// holder, so it is run off the node's loop. One that couldn't be
    /// ended stays among those being let go, so no look tries it again.
    fn let_go_parked(&self, id: &str) {
        match hold::end::end_parked(&self.held, id) {
            Ok(Some(_)) => said!("{id}, left parked by a carried session, has gone"),
            Ok(None) => said!("{id}, left parked by a carried session, was woken, so it is kept"),
            // Gone already, by whoever ended it since the look.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                said!(
                    "{id}, left parked by a carried session, couldn't be ended, and isn't \
                     tried again: {error}; `mycelium holds {id} end` ends it"
                );
                return;
            }
        }
        self.letting_go().remove(id);
    }

    /// Tells the session at `address`, wherever it runs now, what settling
    /// its carry from here came to, `told`, as a finding from this node, or
    /// says in the log why it can't be told.
    fn tell_settled(&self, address: &str, told: String) {
        let draft = peer(address).map(|session| Draft {
            from: self.speaker(),
            groups: vec![session],
            intent: Some(Intent::Finding),
            text: told,
            re: None,
            realm: None,
            proposes: false,
        });
        if let Err(error) = draft.and_then(|draft| self.send(&draft)) {
            said!(
                "{}'s session can't be told where its trees stay: {error}",
                address.escape_debug()
            );
        }
    }

    /// Tells each cell running here of the lanes it started or owns that
    /// sat idle past the mark, once each stretch (`idle`); a notice that
    /// can't be sent is tried again the next minute.
    fn tell_idle(&self) {
        let sessions = self.lock().state.sessions();
        let now = jiff::Timestamp::now();
        // A notes folder there but unread could hide any lane's jobs, so
        // none is told this minute.
        let Some(waiting) = self.waiting_here(now) else {
            return;
        };
        // A lane here ends from here; one elsewhere only where this book
        // started it there, as its machine's own book then takes the end
        // ([`Self::end_start`]).
        let ends_here = |lane: &Session| {
            lane.machine == self.machine
                || lane.held.as_deref().is_some_and(|held| {
                    self.starts.landed_on(held).as_deref() == Some(lane.machine.as_str())
                })
        };
        let told = &self.idle_told;
        for notice in idle::notices(&sessions, &self.machine, now, told, (&waiting, ends_here)) {
            let draft = peer(&notice.cell).map(|session| Draft {
                from: self.speaker(),
                groups: vec![session],
                intent: Some(Intent::Finding),
                text: notice.text.clone(),
                re: None,
                realm: None,
                proposes: false,
            });
            match draft.and_then(|draft| self.send(&draft)) {
                Ok(_) => {
                    self.idle_told.sent(&notice, now);
                    said!(
                        "told {} of {} idle lanes",
                        notice.cell.escape_debug(),
                        notice.stretches.len()
                    );
                }
                Err(error) => said!(
                    "{} can't be told of its idle lanes: {error}",
                    notice.cell.escape_debug()
                ),
            }
        }
    }

    /// Tells the idle lanes' cells ([`Shared::tell_idle`]) apart from the
    /// node's one thread, since its leases and the harness's notes are
    /// files. One telling runs at a time, and any asked while it does
    /// become one more after it, so two never send one notice twice. It
    /// answers the telling begun, or none where one already runs.
    fn tell_idle_apart(&self) -> Option<tokio::task::JoinHandle<()>> {
        if !self.idling.begin() {
            return None;
        }
        let shared = self.clone();
        Some(tokio::task::spawn_blocking(move || {
            let idling = Reading(&shared.idling);
            loop {
                shared.tell_idle();
                if !idling.0.again() {
                    break;
                }
            }
        }))
    }

    /// The sessions of this machine waiting on work of their own at `now`,
    /// by id: each holding a background command's lease, or whose pi the
    /// harness notes jobs out for, as a wait, a fleet or a round. None
    /// where the notes' folder is there but can't be read, since then any
    /// session may be at work. The log says each note unread, and such a
    /// folder, as a read first finds it so ([`idle::Unreads`]), or
    /// nothing would show why a lane is never told idle nor ended.
    fn waiting_here(&self, now: jiff::Timestamp) -> Option<HashSet<String>> {
        let mut waiting = idle::waiting(&self.store.holdings(), now);
        // The harness notes each session's jobs beside its steer inboxes.
        let running = self.steers.with_file_name("job-workflow").join("running");
        let mut unread = Vec::new();
        let noted = idle::with_jobs(&running, idle::pi_runs, &mut unread);
        // Said before the read answers, since a folder unlisted is none.
        for line in self.notes_unread.newly(&running, &unread) {
            said!("{line}");
        }
        waiting.extend(noted?);
        Some(waiting)
    }

    /// What [`Self::waiting_here`] answers at `now`, read apart from
    /// the node's one thread, since the leases and the harness's notes
    /// are files; none where that reading stopped, as where the notes
    /// can't be read. Each asking reads for itself and waits for as
    /// long as the disk takes.
    async fn waiting_here_apart(&self, now: jiff::Timestamp) -> Option<HashSet<String>> {
        let shared = self.clone();
        let read = tokio::task::spawn_blocking(move || shared.waiting_here(now));
        read.await.ok().flatten()
    }

    /// Runs the command given for secrets once for each secret ask a
    /// session on another machine raised since last looked at, and stops
    /// each whose want was lowered (`secret_asks`). What each run answers
    /// goes back to its session as the answer to its want; the log says
    /// only who asked and how it went, never what was answered.
    ///
    /// What the sessions say is judged here, from memory, in the order
    /// they said it. Whether a session said no more ended with a room
    /// a link reaches is said only by files, so those are read apart
    /// from the node's one thread ([`Self::read_reached_apart`]).
    fn ask_secrets(&self) {
        let Some(asking) = self.secret_asks.clone() else {
            return;
        };
        let sessions = self.lock().state.sessions();
        let new = asking.moved(&secret_asks::asked(&sessions, &self.machine));
        self.read_reached_apart(&asking);
        for (ask, why) in asking.refused() {
            let shared = self.clone();
            let who = format!("{} ({})", Self::asker(&ask), ask.want.escape_debug());
            said!("the secret ask from {who} wasn't put: {why}");
            tokio::spawn(async move {
                let of = format!("the session of the secret ask from {who}");
                let told = [" was told it wasn't put", " can't be told it wasn't put"];
                let told = told.map(|told| format!("{of}{told}"));
                shared
                    .answer_ask(&ask, &secret_asks::unasked(&why), told)
                    .await;
            });
        }
        // A room names its wants, so what is said of those refused is
        // paced, with one line for the rest after those that are said.
        for machine in asking.paced() {
            let (machine, each) = (machine.escape_debug(), secret_asks::REFUSALS_EACH);
            said!(
                "more secret asks from {machine} weren't put: {each} refusals a minute \
                 are said for a machine, so the rest wait"
            );
        }
        for (ask, stopped) in new {
            let (shared, asking) = (self.clone(), Arc::clone(&asking));
            tokio::spawn(async move {
                let (words, who) = (asking.words(&ask), Self::asker(&ask));
                said!(
                    "a secret ask from {who} ({}) is put to the person",
                    ask.want.escape_debug()
                );
                let line = match secret_asks::run(&words, &ask.asked, stopped).await {
                    Ok(Some(line)) => line,
                    Ok(None) => {
                        Self::say_taken_back(&who, asking.taken_back(&ask));
                        // A want that waited on this one's place is put.
                        shared.ask_secrets();
                        return;
                    }
                    Err(why) => {
                        said!("the secret ask from {who} wasn't put: {why}");
                        secret_asks::unasked(&why)
                    }
                };
                asking.ended(&ask);
                let of = format!("the secret ask from {who}");
                let answered = [" was answered", " can't be answered"];
                let answered = answered.map(|answered| format!("{of}{answered}"));
                shared.answer_kept(&asking, &ask, &line, answered).await;
            });
        }
    }

    /// Who raised `ask`, for the log. A room names its session and
    /// itself, so both are said escaped, as a line of this node's own
    /// they can't be made to look like.
    fn asker(ask: &secret_asks::Ask) -> String {
        let (address, machine) = (ask.address.escape_debug(), ask.machine.escape_debug());
        format!("{address} on {machine}")
    }

    /// Answers `ask` with `line`, and says how that went: the first
    /// of `said` where its session was sent it, and the second with
    /// why where it wasn't.
    async fn answer_ask(&self, ask: &secret_asks::Ask, line: &str, said: [String; 2]) {
        let [sent, unsent] = said;
        // The person was shown who asked, so the answer is for that
        // session, not another come to go by its address.
        let sessions = self.lock().state.sessions();
        if secret_asks::anothers(&sessions, ask) {
            let address = ask.address.escape_debug();
            said!("{unsent}: another session goes by {address} there now");
            return;
        }
        let answer = secret_asks::answer(&ask.want, line);
        // The person was shown the machine it asked from, so its
        // answer is for the session there and no other.
        let there = Some(&ask.machine[..]);
        match self.steer_where(&ask.address, &answer, there).await {
            Ok(_) => said!("{sent}"),
            Err(error) => said!("{unsent}: {error}"),
        }
    }

    /// Answers `ask` with `line` as [`Self::answer_ask`] does, but
    /// keeps an answer its machine can't be given just then, out of
    /// reach or its inbox refusing it ([`secret_asks::unwritten`]). It
    /// is steered again at each word of the sessions `asking` judges,
    /// for [`secret_asks::ANSWER_KEPT`] at most and while its session
    /// still stands there to take it ([`secret_asks::awaited`]), which
    /// is asked before each time it is steered again: the person
    /// answered, and nothing asks them for that want again. The log
    /// says once that it waits, and why one kept is let go. One that
    /// may have been written is never steered twice, and no more are
    /// kept for a machine at once than [`secret_asks::Asking::keeping`]
    /// has places for. One whose session left its machine on a carry
    /// and runs nowhere since ([`Self::gone_on_a_carry`]) is held
    /// among those kept and not steered, which the log says once,
    /// until its session runs again or its time is up, and is then
    /// steered once more where its session stands there to take it.
    async fn answer_kept(
        &self,
        asking: &secret_asks::Asking,
        ask: &secret_asks::Ask,
        line: &str,
        said: [String; 2],
    ) {
        let [sent, unsent] = said;
        let answer = secret_asks::answer(&ask.want, line);
        let mut judged = asking.judged();
        let kept = tokio::time::sleep(secret_asks::ANSWER_KEPT);
        tokio::pin!(kept);
        // Its place among those kept for its machine, once it is kept;
        // whether a steer of it failed, having written nothing; and
        // whether it was held for a carry since it was last steered,
        // and the log has said so.
        let mut keeping = None;
        let (mut tried, mut held, mut said_held) = (false, false, false);
        loop {
            // A carry takes no inbox along, so one whose session left
            // on a carry is held while it has a place, until its
            // session runs again or its time is up.
            let gone = !kept.is_elapsed() && self.gone_on_a_carry(ask, held).await;
            // The person was shown who asked, so the answer is for that
            // session, not another come to go by its address, which
            // ends one held too.
            let sessions = self.lock().state.sessions();
            if secret_asks::anothers(&sessions, ask) {
                let address = ask.address.escape_debug();
                said!("{unsent}: another session goes by {address} there now");
                return;
            }
            if gone {
                keeping = keeping.or_else(|| asking.keeping(&ask.machine).ok());
            }
            if gone && keeping.is_some() {
                if !said_held {
                    let machine = ask.machine.escape_debug();
                    said!(
                        "{unsent} yet: its session left {machine} on a carry and is \
                         said to run nowhere since"
                    );
                }
                (held, said_held) = (true, true);
                Self::judged_or_over(&mut judged, kept.as_mut()).await;
                continue;
            }
            // One kept is steered again only for a session that still
            // stands there to take it, and for no longer than it is
            // kept; one held since it was last steered is steered once
            // more as that is up.
            let over = self.kept_no_more(ask, kept.is_elapsed() && !held);
            if (tried || held)
                && let Some(why) = over
            {
                said!("{unsent}: {why}");
                return;
            }
            // The person was shown the machine it asked from, so its
            // answer is for the session there and no other.
            let there = Some(&ask.machine[..]);
            let Err(error) = self.steer_where(&ask.address, &answer, there).await else {
                said!("{sent}");
                return;
            };
            // Only one known to have written nothing is kept, and its
            // session may have said more while it was steered.
            let over = self.kept_no_more(ask, kept.is_elapsed());
            if !secret_asks::unwritten(&error) || (over.is_some() && !tried) {
                said!("{unsent}: {error}");
                return;
            }
            if let Some(why) = over {
                said!("{unsent}: {why}");
                return;
            }
            if keeping.is_none() {
                // No more are kept for a machine than it may have asks
                // before the person, so a room can't pile them up.
                match asking.keeping(&ask.machine) {
                    Ok(place) => keeping = Some(place),
                    Err(full) => {
                        said!("{unsent}: {error}; {full}");
                        return;
                    }
                }
            }
            if !tried {
                said!("{unsent} yet: {error}");
            }
            (tried, held) = (true, false);
            Self::judged_or_over(&mut judged, kept.as_mut()).await;
        }
    }

    /// Waits for the next word of the sessions `judged` tells of, or
    /// for `kept`, the time an answer is kept, to be up.
    async fn judged_or_over(
        judged: &mut watch::Receiver<u64>,
        kept: std::pin::Pin<&mut tokio::time::Sleep>,
    ) {
        // The watch is its asking's own, which outlives this.
        tokio::select! {
            _ = judged.changed() => {}
            () = kept => {}
        }
    }

    /// Whether the session of `ask` left its machine on a carry and
    /// runs nowhere since ([`secret_asks::gone_on_a_carry`]), as this
    /// node's told carries and that machine's say. They are files, so
    /// they are read apart from the node's one thread, and only for an
    /// ask that names its session, the carries told being matched by
    /// that id, where it isn't said running. Unread is not none told: the
    /// log says once which can't be read, and an answer `held` stays
    /// so while its session runs nowhere, but none is newly held
    /// unless what the other told, read, says its session left.
    async fn gone_on_a_carry(&self, ask: &secret_asks::Ask, held: bool) -> bool {
        let named = !ask.session.is_empty();
        if !named || secret_asks::runs_somewhere(&self.lock().state.sessions(), ask) {
            return false;
        }
        let (shared, there) = (self.clone(), ask.machine.clone());
        let read = tokio::task::spawn_blocking(move || {
            [shared.machine.clone(), there].map(|teller| {
                let told = shared.store.told_carries_of(&teller);
                (teller, told)
            })
        });
        let Ok(read) = read.await else {
            return held;
        };
        let mut unread = false;
        let told = read.map(|(teller, read)| {
            let teller = teller.escape_debug();
            let whose = format!("what {teller} told of its carries can't be read");
            read.map_or_else(
                |error| {
                    let why = format!(
                        "{whose}, so an answer held stays held and none is held \
                         by them: {error}"
                    );
                    if self.unreadable.first(&why) {
                        said!("{why}");
                    }
                    unread = true;
                    Vec::new()
                },
                |carries| {
                    self.unreadable.read_again(&whose);
                    carries
                },
            )
        });
        let sessions = self.lock().state.sessions();
        secret_asks::gone_on_a_carry([&told[0], &told[1]], &sessions, ask)
            || (unread && held && !secret_asks::runs_somewhere(&sessions, ask))
    }

    /// Why an answer kept for `ask` is kept no longer, where it isn't,
    /// `elapsed` saying whether its time is up. What it was kept for
    /// may hold no more by then, so the log says this.
    fn kept_no_more(&self, ask: &secret_asks::Ask, elapsed: bool) -> Option<&'static str> {
        let sessions = self.lock().state.sessions();
        if !secret_asks::awaited(&sessions, ask) {
            return Some("its session no longer stands there to take it");
        }
        elapsed.then_some("it was kept an hour and its machine couldn't be given it")
    }

    /// Says that the secret ask from `who` was taken back, and why.
    fn say_taken_back(who: &str, why: secret_asks::Stopped) {
        match why {
            secret_asks::Stopped::Lowered => {
                said!("the secret ask from {who} was lowered, so it was taken back");
            }
            secret_asks::Stopped::LetGo => {
                said!("the secret ask from {who} was taken back, its room let go");
            }
            secret_asks::Stopped::Moved(now) => {
                // The person sees why one ask went, and where its
                // session is said to be now.
                said!(
                    "the secret ask from {who} was taken back, \
                     its session said to be on {} now",
                    now.escape_debug()
                );
            }
        }
    }

    /// The machines this node made that its book shows let go, each by
    /// when this node said it left ([`Store::left_at`]): it dials none
    /// of them again. One the node hasn't said left since it started
    /// isn't among them, since a session heard from it since is of a
    /// room alive, nor is any where the book can't be read, so an ask
    /// from one runs on as it did. The book is read only as the
    /// sessions are judged, so a release booked is seen at the next
    /// judgement, which each minute brings where nothing else does.
    fn rooms_let_go(&self) -> HashMap<String, jiff::Timestamp> {
        let Ok(standing) = self.book.standing() else {
            return HashMap::new();
        };
        let left = |machine: String| {
            let at = self.store.left_at(&machine)?;
            Some((machine, at))
        };
        standing.let_go.into_iter().filter_map(left).collect()
    }

    /// Reads the machines a link reaches now, those let go
    /// ([`Self::rooms_let_go`]) and the carries told of, which say
    /// whether a session said elsewhere moved, for the asks running whose
    /// session is said no more ([`secret_asks::Asking::unsettled`]), apart
    /// from the node's one thread, since they are files. One read runs
    /// at a time, and any asked for while it does become one more after
    /// it, so a session said no more is judged by a read begun since.
    fn read_reached_apart(&self, asking: &Arc<secret_asks::Asking>) {
        if !asking.unsettled() || !asking.looks.begin() {
            return;
        }
        let (shared, asking) = (self.clone(), Arc::clone(asking));
        drop(tokio::task::spawn_blocking(move || {
            let looking = Reading(&asking.looks);
            loop {
                let begun = asking.word();
                asking.told(&shared.store.told_carries());
                let linked = shared.others().into_iter();
                let linked = linked.filter(|one| one.state != Readiness::Unreachable);
                let linked = linked.map(|one| one.name).collect();
                asking.reached(linked, shared.rooms_let_go(), begun);
                if !looking.0.again() {
                    break;
                }
            }
        }));
    }

    /// The name this node says its own findings under.
    fn speaker(&self) -> String {
        format!("mycelium@{}", self.machine.replace('-', "_"))
    }

    /// Settles as `settle_carries` does, but only once a session of a
    /// carry not settled yet runs elsewhere than when last looked at,
    /// since presences change far more often than carries arrive.
    fn settle_moved(&self) {
        if self
            .settles
            .as_ref()
            .is_some_and(|settler| settler.moved(&self.runs_on()))
        {
            self.settle_carries();
        }
    }

    /// What only this machine's handover shows of `carry`: whether its
    /// session refused, saying why, and whether it left.
    fn handed(&self, carry: &kept::Kept) -> kept::Seen {
        let session = carry.said("session");
        let Some(handover) = self
            .scratch
            .as_ref()
            .map(|scratch| through::handover(scratch, carry.said("quest"), &self.hostname))
        else {
            return kept::Seen::default();
        };
        kept::Seen {
            refused: through::refused(&handover, session, carry.at, &self.unreadable, |error| {
                said!("a carry's refusal couldn't be read: {error}");
            }),
            left: through::left(&handover, session, carry.at),
            ..kept::Seen::default()
        }
    }

    /// Whether a link carried `machine` here since `since`, or carries it
    /// now: a link just made keeps its mark where it began, maybe days
    /// back, until it has stood a minute past its catch-up, and what the
    /// machine told in that minute is still its own.
    fn linked_since(&self, machine: &str, since: jiff::Timestamp) -> bool {
        let linked = self
            .others()
            .iter()
            .any(|one| one.name == machine && one.state == Readiness::Ready);
        linked
            || store::last_linked(&self.store, machine)
                .and_then(|at| jiff::Timestamp::from_millisecond(at).ok())
                .is_some_and(|at| at >= since)
    }

    /// Keeps the carries this node ordered within the last day as its
    /// links tell them, when they moved, with those it asked other
    /// machines' nodes to make ([`Self::keep_asked_carry`]), each told
    /// as left, since it is kept only once that node said its session
    /// went, and those it is asking them to make now
    /// ([`Self::tell_asking`]), none of them left or asked over a day
    /// ago; and lets go of those
    /// another machine told of once no link has carried it for a day.
    ///
    /// It reads each carry's handover files every time, which is cheap at
    /// the carries of one day and a minute between, but not at a second
    /// between: run more often, it would want to hear the handover's
    /// changes instead.
    fn tell_carries(&self) {
        let since = shown_since();
        let here = self.carries_here(since);
        let here = here.iter().map(|carry| {
            let seen = self.handed(carry);
            let told = kept::told(carry, seen.refused.as_deref(), seen.left);
            (carry.at, told)
        });
        let asked = self.asked_carries_read(since);
        let asked = asked
            .iter()
            .map(|carry| (carry.at, kept::told(carry, None, true)));
        let asking = self.carries_asking.lock();
        let asking = asking
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let asking = asking.into_iter().filter_map(|line| {
            let at: jiff::Timestamp = line.get("at")?.as_str()?.parse().ok()?;
            (at >= since).then_some((at, line))
        });
        // The newest first, as each is read, whichever file kept it.
        let mut told: Vec<_> = here.chain(asked).chain(asking).collect();
        told.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let told = kept::bounded(told.into_iter().map(|(_, told)| told).collect());
        let heard = self.store.told_carries();
        let moved = heard
            .get(&self.machine)
            .map_or(!told.is_empty(), |was| *was != told);
        if moved && let Err(error) = self.store.put_told_carries(&self.machine, &told) {
            said!("this machine's carries can't be told: {error}");
        }
        for machine in heard.keys() {
            if *machine != self.machine
                && !self.linked_since(machine, since)
                && let Err(error) = self.store.put_told_carries(machine, &[])
            {
                said!("the carries {machine} told of can't be let go: {error}");
            }
        }
    }

    /// Where the node's state sees each session, by its id, and each
    /// quest, for judging carries, with the sessions other machines ran
    /// that it let go as ended.
    fn sightings(&self) -> kept::Sightings {
        let sessions = self.lock().state.sessions();
        sightings_of(
            sessions,
            &self.store.gone(),
            jiff::Timestamp::now().as_millisecond(),
        )
    }

    /// Where each session seen running, or parked, runs, by its id: all
    /// settling reads, which goes by the carried session alone, never its
    /// quest, since another session of the quest doesn't show the trees
    /// this one left were taken.
    fn runs_on(&self) -> HashMap<String, String> {
        let sessions = self.lock().state.sessions();
        sightings_of(sessions, &[], jiff::Timestamp::now().as_millisecond()).runs_on
    }

    /// The person's words as the daemon interface holds them, each marked
    /// as its talk's file here says it was taken up and answered.
    fn word_records(&self) -> BTreeMap<String, serde_json::Value> {
        let words = self.words.words();
        let talks: Vec<Option<PathBuf>> = words
            .iter()
            .map(|word| {
                let talk = word.talk.as_deref()?;
                steer::replies(&self.steers, &word.address, talk)
            })
            .collect();
        let marks = self.talks.marks(talks.iter().map(Option::as_deref));
        words
            .into_iter()
            .zip(marks)
            .map(|(word, marks)| {
                let heard = millis_at(&word.at);
                let record = daemon::record(words::KIND, &word.id, heard, word.fields(&marks));
                (daemon::key(words::KIND, &word.id), record)
            })
            .collect()
    }

    /// Says in the log what became here of the talk `steer` went with,
    /// once its session on `machine` is told, and keeps the person's
    /// word where it is one (`person`). `unopened` is why its talk
    /// didn't open here, where it didn't. The word names its talk only
    /// where that opened and its file stands as the word is kept: what
    /// its session answers is kept in a file that stands and read from
    /// nowhere else (`link::steers`, [`Self::word_records`]).
    fn keep_told(&self, steer: &Steer, machine: &str, unopened: Option<io::Error>, person: bool) {
        let stands = |talk: &&str| {
            let file = steer::replies(&self.steers, &steer.address, talk);
            unopened.is_none() && file.is_some_and(|file| file.is_file())
        };
        let standing = steer.talk().filter(stands);
        let (address, there) = (&steer.address, machine.escape_debug());
        match (steer.talk(), unopened) {
            (Some(talk), Some(error)) => said!(
                "the talk {talk} of what {address} on {there} is told didn't open here: {error}"
            ),
            (Some(talk), None) if standing.is_none() => {
                let word = if person {
                    ", so the person's word names no talk"
                } else {
                    ""
                };
                said!(
                    "the talk {talk} of what {address} on {there} is told opened here but \
                     doesn't stand as a file{word}"
                );
            }
            _ => {}
        }
        if person {
            self.keep_word(steer, machine, standing);
        }
    }

    /// Keeps what the person said to `address`, on `machine`, as `steer`
    /// put it, and tells the watchers of their words. It holds `talk`,
    /// its steer's own where that stands here ([`Self::keep_told`]),
    /// and is kept under its steer's id all the same, which the log and
    /// the machine it went to name it by.
    fn keep_word(&self, steer: &Steer, machine: &str, talk: Option<&str>) {
        let text = |field: &str| {
            steer
                .body
                .get(field)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let word = words::Word {
            id: steer.talk().map_or_else(words::talk_id, str::to_owned),
            at: jiff::Timestamp::now().to_string(),
            address: steer.address.clone(),
            machine: machine.to_owned(),
            text: text("text").unwrap_or_default(),
            act: text("act"),
            talk: talk.map(str::to_owned),
        };
        if let Err(error) = self.words.keep(word) {
            said!(
                "the person's words to {} weren't kept: {error}",
                steer.address
            );
        }
        self.said.sessions_moved();
    }

    /// How each line saying the carries kept here can't be read begins,
    /// past any words before it, so that forgetting what was said, once
    /// they read again, goes by the same words as saying it.
    fn carries_unread(&self) -> String {
        format!("the carries in {} can't be read", self.carries.display())
    }

    /// The sessions carried from here lately, as [`ended::carried`] says,
    /// judged before the node's state is locked, as judging reads the
    /// carries' handovers.
    ///
    /// # Errors
    ///
    /// Where the carries can't be read, saying so, since which session
    /// is away can't be told then.
    fn carried_away(&self) -> Result<HashSet<String>, String> {
        let carries = kept::read(&self.carries, shown_since())
            .map_err(|error| format!("{}: {error}", self.carries_unread()))?;
        // The record read, so a later outage of it is said again, though
        // its error be the same, by a node that doesn't ease as well as
        // one that does.
        self.unreadable.read_again(&self.carries_unread());
        let now = jiff::Timestamp::now().as_millisecond();
        let runs_on = self.runs_on();
        // By the carried session alone, never its quest: a sibling of the
        // quest begun here while it lands elsewhere would read it back, so
        // reopen here a session still on its way.
        let judge = |carry: &kept::Kept| {
            let mut seen = self.handed(carry);
            seen.runs_on = runs_on.get(carry.said("session")).cloned();
            kept::standing(carry, &seen)
        };
        Ok(ended::carried(&carries, judge, now))
    }

    /// The carries this node made to ease its machine that haven't landed
    /// yet, each judged as the person sees it, for easing to wait on. One
    /// ordered longer ago than [`kept::STUCK_AFTER`] stands stuck, so it
    /// isn't read.
    ///
    /// # Errors
    ///
    /// Where the carries can't be read, saying why, as the node also says
    /// on its standard error, once until they read again, since which
    /// are on their way can't be told then.
    fn easing_on_way(&self, now: jiff::Timestamp) -> Result<Vec<ease::Moved>, String> {
        let sightings = self.sightings();
        let about = self.carries_unread();
        let carries = self
            .carries_here_read(now - kept::STUCK_AFTER)
            .map_err(|error| {
                let why = format!(
                    "{about} ({error}), so which of {}'s carries are on their way can't be \
                     told",
                    self.machine
                );
                if self.unreadable.first(&why) {
                    said!("{why}");
                }
                why
            })?;
        // The record read, so a later outage of it is said again, though
        // its error be the same.
        self.unreadable.read_again(&about);
        Ok(easing::on_way(&carries, &self.machine, |carry| {
            let seen = sightings.seen(carry, self.handed(carry));
            kept::judged(carry, &seen, now)
        }))
    }

    /// The sessions here that ended while their quest goes on, as
    /// [`ended`] says, each standing as it does here, against the quests
    /// this node serves; none where it serves none.
    fn ended_records(&self) -> BTreeMap<String, serde_json::Value> {
        let quests: Vec<serde_json::Value> = self
            .served
            .records("quest")
            .unwrap_or_default()
            .into_values()
            .collect();
        // Where the park markers can't be read, which park its holder
        // wakes can't be told, so none is, and that is said once.
        if let Err(error) = fs::read_dir(&self.parked)
            && error.kind() != io::ErrorKind::NotFound
        {
            let why = format!(
                "no end is told, as the park markers in {} can't be read: {error}",
                self.parked.display()
            );
            if self.unreadable.first(&why) {
                said!("{why}");
            }
            return BTreeMap::new();
        }
        // The markers read, so a later outage of them is said again,
        // though its error be the same.
        self.unreadable.read_again(&format!(
            "no end is told, as the park markers in {} ",
            self.parked.display()
        ));
        let parked = standing::parked(&self.parked);
        // Where the carries can't be read, which ended for one can't be
        // told, so none is.
        let away = match self.carried_away() {
            Ok(away) => {
                // The record read, so a later outage of it is said again,
                // though its error be the same, by a node that doesn't
                // ease as well as one that does.
                self.unreadable
                    .read_again(&format!("no end is told, as {}", self.carries_unread()));
                away
            }
            Err(error) => {
                let why = format!("no end is told, as {error}");
                if self.unreadable.first(&why) {
                    said!("{why}");
                }
                return BTreeMap::new();
            }
        };
        let now = jiff::Timestamp::now().as_millisecond();
        // The turns waiting are read with the sessions, under one lock, so
        // a session that asks a turn is never told as ended for being read
        // a moment apart.
        let standing = |session: &Session| {
            let here = session.machine == self.machine;
            standing::standing(session, here, &parked, &self.boot)
        };
        let mut inner = self.lock();
        let sessions = inner.state.sessions();
        let coming_back = ended::coming_back(away, inner.turns.waiting());
        let judged = ended::Judged {
            machine: &self.machine,
            standing: &standing,
            coming_back: &coming_back,
            settled_after: ENDS_SETTLE,
            written: &|at| {
                at.parse::<jiff::Timestamp>()
                    .ok()
                    .map(jiff::Timestamp::as_millisecond)
            },
        };
        ended::records(ended::ended(
            &sessions,
            &judged,
            &quests,
            now,
            &mut inner.ended,
        ))
    }

    /// The swarm's teams as the daemon interface holds them, titled and
    /// named by the quests it serves, where it serves them.
    fn team_records(&self) -> BTreeMap<String, serde_json::Value> {
        let quests: BTreeMap<String, serde_json::Value> = self
            .served
            .records("quest")
            .unwrap_or_default()
            .into_values()
            .filter_map(|quest| {
                let address = quest.get("address")?.as_str()?.to_owned();
                Some((address, quest))
            })
            .collect();
        let parked = standing::parked(&self.parked);
        let sessions = self.lock().state.sessions();
        team::teams(&sessions, &quests, &parked, millis_at)
            .into_iter()
            .map(|(id, heard, fields)| {
                let record = daemon::record(team::KIND, &id, heard, fields);
                (daemon::key(team::KIND, &id), record)
            })
            .collect()
    }

    /// Every builder this machine sends Nix builds to, as the daemon
    /// interface holds it, heard when it was last heard, or never.
    fn builder_records(&self) -> BTreeMap<String, serde_json::Value> {
        self.builders
            .builders()
            .into_iter()
            .map(|builder| {
                let heard = builder.heard_at.map_or(0, jiff::Timestamp::as_millisecond);
                let record = daemon::record(BUILDER, &builder.name, heard, json_of(&builder));
                (daemon::key(BUILDER, &builder.name), record)
            })
            .collect()
    }

    /// Every murmur this machine's cells said in the last day, as the
    /// daemon interface holds it, each with what its cell's session says
    /// it works on as its purpose.
    fn murmur_records(&self) -> BTreeMap<String, serde_json::Value> {
        let purposes = self.lock().state.purposes(&self.machine);
        self.murmurs
            .records(jiff::Timestamp::now().as_second(), &purposes)
    }

    /// Every machine of the realm as the daemon interface holds it, each
    /// saying whether it is this one.
    fn machine_records(&self) -> BTreeMap<String, serde_json::Value> {
        let kind = "machine";
        self.known_machines()
            .into_iter()
            .map(|machine| {
                let heard = millis_at(&machine.measured_at);
                let name = machine.name.clone();
                let mut fields = json_of(&machine);
                if let Some(fields) = fields.as_object_mut() {
                    fields.insert("here".to_owned(), (name == self.machine).into());
                }
                let record = daemon::record(kind, &name, heard, fields);
                (daemon::key(kind, &name), record)
            })
            .collect()
    }

    /// The realm's networks as the daemon interface holds them, as the
    /// networks view makes them of the node's teams, sessions, machines,
    /// receptors and builders.
    fn network_records(&self) -> BTreeMap<String, daemon::Record> {
        self.made_records(network::records, &self.woven().networks)
    }

    /// The realm's cells as the daemon interface holds them, as the
    /// networks view makes them of the same records as its networks.
    fn cell_records(&self) -> BTreeMap<String, daemon::Record> {
        self.made_records(cell::records, &self.woven().networks)
    }

    /// The ties between the realm's cells, and each cell's talk, as the
    /// messages held say of the last day, taken shared while the node is
    /// locked and folded once it is let go, since a fold of a busy day
    /// takes milliseconds that every other reader would wait out. Beside
    /// them, what each receptor here fed which cell (`sensed::Tied`),
    /// which no network is woven of.
    fn tie_records(&self) -> BTreeMap<String, daemon::Record> {
        let now = jiff::Timestamp::now().as_millisecond();
        let who = self.who();
        let mut made = self.ties_named(&who, now);
        made.extend(self.sensing.tied.records_as(&self.machine, &who, now));
        made
    }

    /// Each name a cell goes by, by that name, as its ties name it: each
    /// session's addresses its own, and a session that arrived as the
    /// cell it brought.
    fn who(&self) -> woven::Who {
        let inner = self.lock();
        let mut aliases = tie::aliases(inner.state.each_session());
        self.arrivals
            .alias(inner.state.each_session(), &mut aliases);
        aliases
    }

    /// [`Self::tie_records`] at `now`, each cell named as `aliases` says.
    fn ties_named(&self, aliases: &woven::Who, now: i64) -> BTreeMap<String, daemon::Record> {
        let messages = self.lock().state.shared_messages();
        let mut made = tie::records(talk(messages.iter().map(AsRef::as_ref), aliases, now));
        self.arrivals.ties(&mut made, now);
        made
    }

    /// Each subject the realm's running cells declare, and its hubs, the
    /// cells heard least lately first, by their own talk ([`hub::heard`]):
    /// the ties of talk alone, so what a receptor fed is no cell's talk.
    fn hub_records(&self) -> BTreeMap<String, daemon::Record> {
        let now = jiff::Timestamp::now().as_millisecond();
        let heard: HashMap<String, f64> = self
            .ties_named(&self.who(), now)
            .into_values()
            .filter_map(|record| hub::heard(&serde_json::from_str(record.as_str()).ok()?))
            .collect();
        let mut sessions = self.lock().state.sessions();
        // A session that arrived stands as its cell, whose name its talk
        // is heard under.
        self.arrivals.named(&mut sessions);
        hub::records(&hub::holders(sessions, &heard))
    }

    /// The realm's networks of ties, as its ties weave them now, each as
    /// its record, a session that arrived named as it goes by.
    fn woven_records(&self) -> BTreeMap<String, daemon::Record> {
        self.woven_records_of(&self.woven())
    }

    /// The records of the networks of ties `weave` holds, a session that
    /// arrived named as it goes by, each titled as the cell it is named
    /// for is.
    fn woven_records_of(&self, weave: &woven::Weave) -> BTreeMap<String, daemon::Record> {
        let mut sessions = self.lock().state.sessions();
        let own = self.arrivals.own(&sessions);
        // Named as they stand as cells, so each network's first cell is
        // found as the cell records name it and titled as they title it.
        self.arrivals.named(&mut sessions);
        let parked = standing::parked(&self.parked);
        let read = |session: &Session| {
            let here = session.machine == self.machine;
            let standing = standing::standing(session, here, &parked, &self.boot);
            network::lean(session, &self.machine, standing)
        };
        woven::records(weave, &own, &woven::titles(weave, &sessions, read))
    }

    /// The realm's networks of ties, as its ties weave them now, or as
    /// they were woven a moment ago where every cell goes by the names
    /// it did then. The time and the names are read once the weaving is
    /// taken, then the node, then its arrivals, as every reader takes them.
    fn woven(&self) -> Arc<woven::Weave> {
        self.woven_at(|| jiff::Timestamp::now().as_millisecond())
    }

    /// [`Self::woven`] at the time `clock` says. A weaving that moved
    /// from the one before tells those watching what is made of it: a
    /// weaving moves with the talk as well as with who is here, and a
    /// cell's `woven`, its networks and the networks of ties they name
    /// are read by three watches, each on a channel of its own, so each
    /// is told to read the one weaving that now stands. Those watching
    /// cells are told only where a cell's network moved.
    fn woven_at(&self, clock: impl Fn() -> i64) -> Arc<woven::Weave> {
        let weave = self
            .weaving
            .woven(clock, || self.who(), |who, now| self.ties_named(who, now));
        match self.weaving.untold() {
            woven::Moved::Nothing => {}
            moved => self.said.woven_moved(moved == woven::Moved::Cells),
        }
        weave
    }

    /// The records `making` makes of what the node holds, as the networks
    /// view reads it, with the networks of ties `woven`, each session
    /// standing as it does here.
    fn made_records(
        &self,
        making: fn(&Holding<'_>, &Standing<'_>) -> BTreeMap<String, daemon::Record>,
        woven: &[crate::networks::woven::Woven],
    ) -> BTreeMap<String, daemon::Record> {
        let teams = self.team_records();
        let machines = self.machine_records();
        let receptors = self.receptor_records();
        let builders = self.builder_records();
        let parked = standing::parked(&self.parked);
        let mut sessions = self.lock().state.sessions();
        self.arrivals.named(&mut sessions);
        let standing = |session: &Session| {
            let here = session.machine == self.machine;
            standing::standing(session, here, &parked, &self.boot)
        };
        let holding = Holding {
            machine: &self.machine,
            teams: &teams,
            sessions: &sessions,
            machines: &machines,
            receptors: &receptors,
            builders: &builders,
            formed: &self.formed,
            woven,
        };
        making(&holding, &standing)
    }

    /// This machine's receptors as the daemon interface holds them:
    /// those the node serves ([`Sensing::keeps`]), each saying how many
    /// units are wanted of it where the node knows
    /// ([`Sensing::wanted_of`]). One left out is said in the log, once.
    fn receptor_records(&self) -> BTreeMap<String, serde_json::Value> {
        let mut held = self
            .receptors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        for line in self.sensing.left_out(held.keys()) {
            said!("{line}");
        }
        held.retain(|source, _| self.sensing.keeps(source));
        receptor::records(&held, &self.machine, |source| {
            self.sensing.wanted_of(source)
        })
    }

    /// A session as the daemon interface holds it: its fields, whether it
    /// runs here, how it stands (`standing`) where it's shown at all, and
    /// the digest of what a shut launcher reads of it (`told`), given the
    /// sessions `parked` here.
    fn session_record(
        &self,
        kind: &str,
        session: &Session,
        parked: &HashSet<String>,
    ) -> (String, serde_json::Value) {
        let heard = millis_at(&session.at);
        let mut fields = json_of(session);
        if let Some(fields) = fields.as_object_mut() {
            let here = session.machine == self.machine;
            fields.insert("here".to_owned(), here.into());
            if let Some(stands) = standing::standing(session, here, parked, &self.boot) {
                fields.insert("standing".to_owned(), stands.into());
            }
            if let Ok(kind) = self.fences.strictest(&session.id)
                && here
                && kind > crate::declared::Kind::None
            {
                fields.insert("fence_shown".to_owned(), serde_json::json!(kind));
            }
        }
        let told = standing::told(&fields);
        if let Some(fields) = fields.as_object_mut() {
            fields.insert("told".to_owned(), told.into());
        }
        let record = daemon::record(kind, &session.id, heard, fields);
        (daemon::key(kind, &session.id), record)
    }

    /// Each event the realm's sessions say, keyed by its session and its
    /// time, with the session's address as its cell.
    /// The forage of each of this machine's cells that works on a quest,
    /// asking for each quest not yet read to be read, which tells the
    /// forages' watchers once it is.
    fn forage_records(&self) -> BTreeMap<String, serde_json::Value> {
        let cells = forage_cells(&self.lock(), &self.machine, &self.starts);
        let (records, unread) = forage::records(
            &mut self
                .forages
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            &cells,
            &self.machine,
        );
        if let Some(to_read) = &self.to_read {
            for quest in unread {
                // Nothing reads quests once the node has stopped.
                let _ = to_read.send(quest);
            }
        }
        records
    }

    fn event_records(&self) -> BTreeMap<String, serde_json::Value> {
        let sessions = self.lock().state.sessions();
        sessions
            .iter()
            .flat_map(|session| {
                session.events.iter().map(move |event| {
                    let id = format!("{}:{}", session.id, event.at);
                    let fields = serde_json::json!({
                        "cell": session.address,
                        "session": session.id,
                        "at": event.at,
                        "what": event.kind,
                        "where": event.place,
                        "title": event.title,
                    });
                    let record = daemon::record(EVENT, &id, millis_at(&event.at), fields);
                    (daemon::key(EVENT, &id), record)
                })
            })
            .collect()
    }

    /// Reads a message that landed and sends it to those who hear it.
    fn read_message(&self, id: &str) {
        let Some(body) = self.store.message(id) else {
            return;
        };
        let Some(message) = mesh::message(&body) else {
            return;
        };
        if !self.takes(&message) {
            return;
        }
        if message.for_realm.is_some() {
            self.wait_to_cross(vec![message]);
            return;
        }
        let mut inner = self.lock();
        if let Some(message) = inner.state.add_message(message) {
            inner.send_message(message);
            self.said.messages_moved();
            drop(inner);
            // Its sender is told if it reaches nobody in a minute.
            self.watch_line(id, &body);
        }
    }

    /// Sends a message on the mesh; the store's change brings it back to
    /// every watch, as any session's message comes.
    fn send(&self, draft: &Draft) -> Result<Message, String> {
        if draft
            .realm
            .as_ref()
            .is_some_and(|realm| *realm != self.realm)
        {
            return Err("a message for another realm is sent across by a flow".to_owned());
        }
        if draft.groups.is_empty() {
            return Err("a message needs at least one group".to_owned());
        }
        if draft.proposes && draft.re.as_deref().is_none_or(str::is_empty) {
            return Err(
                "a proposal offers an answer, so it names what it answers in re".to_owned(),
            );
        }
        store::folders::safe(&draft.from).map_err(|error| format!("from: {error}"))?;
        let (id, body) = mesh::written(draft, std::process::id());
        self.store
            .put_message(&id, &body)
            .map_err(|error| format!("the store refused the message: {error}"))?;
        mesh::message(&body).ok_or_else(|| "the message didn't read back".to_owned())
    }

    /// The words that join `session` from a terminal here, when it is held,
    /// or within a pi host, here or on a machine a link of this node's
    /// reaches. A hosted session here is viewed by the words its presence
    /// says, when it says any, so a window opened on it carries on as plain
    /// pi once its host releases it; one elsewhere by its host's attach,
    /// since those words name this machine's paths.
    fn attach(&self, session: &Session) -> Option<Vec<String>> {
        let words = match (&session.held, &session.host, &session.conversation) {
            (Some(held), _, _) => start::attach_here(&self.realm, held),
            (None, Some(host), Some(conversation)) => {
                let view =
                    mesh::viewed_by(&session.presence).filter(|_| session.machine == self.machine);
                if view.is_some() {
                    return view;
                }
                hosted_attach::attach_here(&self.realm, host, conversation)
            }
            _ => return None,
        };
        if session.machine == self.machine {
            return Some(words);
        }
        let there = self.asks.there(&session.machine)?;
        Some(there(&session.machine, &words))
    }

    /// Says why the queue's record this node is told of can't be read
    /// ([`facts::Sources::told_fault`]) where that has changed since it
    /// last said, but for its numbers, which the record's writer picks,
    /// and that it reads again once it does. Its room takes
    /// none through any fault, as it does where nobody keeps the queue,
    /// so the node's log is the one place a file told wrong shows.
    fn say_told_fault(&self) {
        let Some(told) = &self.queue_record else {
            return;
        };
        let fault = self.sources().told_fault(jiff::Timestamp::now());
        // The fault as it is held against the last: with no digit, so
        // one whose numbers the record decides, as where it stops
        // reading or the shape it claims, is the same fault while only
        // they move.
        let kind = fault.as_deref().map(|why| {
            let lettered = why.chars().filter(|letter| !letter.is_ascii_digit());
            lettered.collect::<String>()
        });
        let mut said = told
            .fault
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *said == kind {
            return;
        }
        match &fault {
            Some(why) => said!(
                "the queue's record this node is told of can't be read, so its room takes \
                 none: {why}"
            ),
            None => said!(
                "the queue's record this node is told of reads again: {}",
                told.file.display()
            ),
        }
        *said = kind;
    }

    /// Says what the queue's record found in this node's data home
    /// ([`facts::Sources::found`]) does, each time that changes: that it
    /// speaks for its room, that nobody keeps it, why it can't be read,
    /// but for that fault's numbers, and that it is gone. One found
    /// silences the room's own login's for as long as anything of its
    /// name is there, so a door that stopped, or a folder left at the
    /// name, would show only as a room that says no runs in hand. A
    /// node told of a record says nothing here. What was last said
    /// isn't kept past the node, so one started with none there says
    /// nothing until one is, though one was there before it started,
    /// and one started with one there says what that does.
    fn say_found(&self) {
        let Some(looked) = &self.found_queue.file else {
            return;
        };
        let now = jiff::Timestamp::now().as_second();
        let sources = self.sources();
        let read = sources.found().map(|found| room::told(found, now));
        // One that went between the look and the read is gone: this
        // node was told of no file, so none was told wrong.
        let read = read.filter(|read| read.is_ok() || sources.found().is_some());
        let does = match &read {
            None => FoundSaid::Nothing,
            Some(Ok(Some(_))) => FoundSaid::Speaks,
            Some(Ok(None)) => FoundSaid::Unkept,
            Some(Err(why)) => {
                let lettered = why.chars().filter(|letter| !letter.is_ascii_digit());
                FoundSaid::Fault(lettered.collect())
            }
        };
        let mut said = self
            .found_queue
            .said
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *said == does {
            return;
        }
        let at = looked.display();
        match &read {
            None => said!(
                "the queue's record found in this node's data home is gone, so its own \
                 login's is read for its room again: {at}"
            ),
            Some(Ok(Some(_))) => said!(
                "a queue's record found in its data home is read for this node's room, \
                 and its own login's is left unread while anything of that name is \
                 there: {at}"
            ),
            Some(Ok(None)) => said!(
                "the queue's record found in this node's data home is one nobody keeps, so \
                 its room takes none and says no runs in hand, and its own login's stays \
                 unread until nothing of that name is there: {at}"
            ),
            Some(Err(why)) => said!(
                "the queue's record found in this node's data home can't be read, so its \
                 room takes none, and its own login's stays unread until nothing of that \
                 name is there: {why}"
            ),
        }
        *said = does;
    }

    /// Where this machine's facts are measured from.
    fn sources(&self) -> facts::Sources {
        let mut sources = facts::Sources {
            declared: Some(self.declared.clone()),
            taken: self.builds.kept.clone(),
            busy: self.counts_busy,
            told_queue: self.queue_record.as_ref().map(|told| told.file.clone()),
            found_queue: self.found_queue.file.clone(),
            ..facts::Sources::here()
        };
        // Its room's minute is read from the kernel easing reads, so the
        // two judge this machine by the same pressure.
        if let Processes::Folder(procs) = self.processes.kernel() {
            sources.procs.clone_from(procs);
        }
        sources
    }

    /// This machine as it is now, as its realm hears it: a handful of small
    /// files read, or one sysctl on a Mac, quick enough to answer in place.
    fn measure(&self) -> facts::Machine {
        let mut here = facts::measure_in(&self.machine, &self.realm, &self.sources());
        // A fence's `runs` is said only where this machine's launcher takes
        // it, so a machine judging this one by its words judges it as a run
        // here is judged, sealing and the store among them.
        let fences = here
            .declared
            .as_mut()
            .and_then(|declared| declared.fence.as_mut());
        for (kind, doors) in fences.into_iter().flatten() {
            if crate::declared::launcher(&self.declared, *kind, &self.runs.declarers).is_err() {
                doors.runs.clear();
            }
        }
        self.saturation.say(here.room.as_mut());
        here.health.clone_from(&self.health.borrow());
        here.kit = self.given_kit().and_then(start::Kit::said);
        here.fences_held = self.fences_held;
        // Where a person works, their link's end relays an arrival as
        // theirs, in the fence it declares; a room, and a machine
        // that keeps which one made it, keeps a proven relay's where
        // its agent fence opens nothing
        // ([`Self::relayed_as_an_agents`]).
        here.arrival_fence = self.keeps_an_arrivals_fence().into();
        // Only how the node was started tells it, so it says so: a node
        // carrying a session here can't see it another way.
        here.attended = (!self.processes.is_unattended()).into();
        here.holds = Some(hold::running(&self.held));
        here
    }

    /// The realm's kit as this node was given it, if it was.
    fn given_kit(&self) -> Option<&start::Kit> {
        self.starter
            .as_ref()
            .and_then(|starter| starter.kit.as_ref())
    }

    /// The folder of the realm's kit that goes first on each path, if this
    /// node was given one and carries it.
    fn kit(&self) -> Option<&Path> {
        self.given_kit().and_then(start::Kit::carried)
    }

    /// Keeps this machine's own `health`, just moved, in its last measure
    /// and tells its readers the machines changed, without measuring the
    /// rest again: a word moving is no reason to read the battery.
    fn keep_health(&self, health: Option<own_health::Health>) {
        let mut measured = self
            .measured
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(here) = measured.as_mut() else {
            return;
        };
        here.health = health;
        drop(measured);
        self.said.machines.send_modify(|said| *said += 1);
    }

    /// Takes in one change the store told. A session coming or going is
    /// judged apart, and what follows from it, the machine kept awake and
    /// carries settled, follows each judgement on the node's loop.
    fn changed(&self, change: Change) {
        match change {
            Change::Message(id) => self.read_message(&id),
            Change::Presence => drop(self.judge_sessions_apart()),
            Change::Rescan => {
                // Every message is listed off the node's one thread, as
                // at start, and so are the sessions, one judgement at a
                // time, so none on an older reading lands after one on a
                // newer.
                drop(self.read_messages_apart());
                drop(self.judge_sessions_apart());
                self.said.machines_moved();
            }
            Change::Machine(_) => self.said.machines_moved(),
            Change::Carries(_) => self.said.sessions_moved(),
        }
    }

    /// Whether what this machine holds is at work, by what is held, the
    /// jobs queued and the sessions as last judged: a folder and a file
    /// read, so asked off the node's loop.
    fn holds_work(&self) -> bool {
        let held = hold::held(&self.held);
        let sessions = self.lock().state.sessions();
        let now = jiff::Timestamp::now().as_second();
        let queued = place::queue()
            .map(|queue| room::queued_by(&queue, now))
            .unwrap_or_default();
        awake::at_work(&self.machine, &held, &sessions, &queued)
    }

    /// What the node does each minute: it measures this machine, hands its
    /// sessions over once it leaves soon, judges its sessions apart, so
    /// what is held is looked at and the machine kept awake while work
    /// wants it, says where the queue's record it is told of stops or
    /// starts reading and what one found in its data home does, tells its
    /// links of its carries, judges which tree and
    /// files networks stand, lets go of machines made whose time is up
    /// and that no link reaches, and takes away the tokens it was fed that
    /// ran out, answering what it runs on.
    fn each_minute(&self) -> Option<facts::Power> {
        let here = self.measure();
        let power = self.keep_measured(&here);
        self.say_told_fault();
        self.say_found();
        tell_hosted(&here);
        self.hand_over(&here);
        drop(self.judge_sessions_apart());
        self.cross_waiting();
        self.tell_carries();
        self.read_arrivals();
        drop(self.tell_idle_apart());
        // A making is what forms, leaves and fades a tree's or a folder's
        // network, so one runs each minute though nobody asks. No tie
        // forms one, so it weaves none: a weaving is for those who ask
        // to wait on, never the node's own loop.
        self.made_records(network::records, &[]);
        self.said.minute_passed();
        self.settle_carries();
        // A name the node books at another place is a later make's,
        // though the book never kept its line. The bookings are copied
        // and judged with their lock let go, which holds only while
        // makes are booked on this loop alone: run apart, a make booked
        // between the two would be said left, so the lock would have to
        // be held across, as [`Self::leaves`] holds it.
        let booked: HashMap<String, String> = {
            let inner = self.lock();
            let booked = inner.booked.iter();
            booked
                .map(|(name, (place, _))| (name.clone(), place.clone()))
                .collect()
        };
        let newer = |made: &Made| {
            let place = booked.get(&made.machine);
            place.is_some_and(|place| *place != made.place)
        };
        for made in let_go_ended(&self.book, &self.store, jiff::Timestamp::now(), newer) {
            self.unbook(&made);
        }
        self.forget_let_go_apart();
        self.lapse_fed();
        self.let_go_unrecorded_apart();
        power
    }

    /// Lets go of the sessions out of reach a day of each machine with no
    /// record here, as [`store::let_go_unrecorded`] does, off the node's
    /// one thread where there is a runtime to run it on, since it reads
    /// every machine's record, saying each machine it let go of.
    fn let_go_unrecorded_apart(&self) {
        let carried = self.store.clone();
        let let_go = move || {
            let at = jiff::Timestamp::now().as_millisecond();
            for machine in store::let_go_unrecorded(&carried, at) {
                said!(
                    "{machine} has no record here and no link, so its sessions out of reach \
                     over a day are let go"
                );
            }
        };
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn_blocking(let_go)),
            Err(_) => let_go(),
        }
    }

    /// Takes away each token written here that ran out, off the node's one
    /// thread where there is a runtime to run it on, so a worker its lender
    /// no longer reaches keeps none past its end.
    fn lapse_fed(&self) {
        let feeds_to = Arc::clone(&self.feeds_to);
        let now = jiff::Timestamp::now().as_second();
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn_blocking(move || feeds_to.lapse(now))),
            Err(_) => feeds_to.lapse(now),
        }
    }

    /// Lets go of machines released for good as [`Self::forget_let_go`]
    /// does, off the node's one thread where there is a runtime to run
    /// it on: it holds and writes ledgers of megabytes, which the node's
    /// loop never waits on.
    fn forget_let_go_apart(&self) {
        if self.shares.is_none() {
            return;
        }
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                let shared = self.clone();
                drop(runtime.spawn_blocking(move || shared.forget_let_go()));
            }
            Err(_) => self.forget_let_go(),
        }
    }

    /// Lets go, in every shared quest's ledger, of each machine this
    /// node made and its book shows released for good, and that no link
    /// reaches, so no deletion waits on a machine that will never link
    /// again. The person's own machines, never made, one merely unlinked,
    /// and one of the same name a link reaches, as one made again
    /// elsewhere or whose release failed, stay.
    fn forget_let_go(&self) {
        let Some(shares) = self.shares.as_deref() else {
            return;
        };
        let let_go = match self.book.standing() {
            Ok(standing) => standing.let_go,
            Err(error) => {
                said!(
                    "the book of machines made can't be read, so no ledger lets go of one: {error}"
                );
                return;
            }
        };
        let let_go = unreached(let_go, &self.store);
        if let_go.is_empty() {
            return;
        }
        let done = match shares.ledgers().let_go(&let_go) {
            Ok(done) => done,
            Err(error) => {
                said!("the ledgers couldn't let go of machines released: {error}");
                return;
            }
        };
        if !done.quests.is_empty() {
            said!(
                "{} let go of the machines released for good",
                done.quests.join(", ")
            );
        }
        for (quest, error) in done.failed {
            said!("{quest}'s ledger couldn't let go of machines released: {error}");
        }
    }

    /// Reads the cell each session carried here arrived with, and tells
    /// each watching ties that they changed, where they did.
    fn read_arrivals(&self) {
        let Some(scratch) = self.scratch.as_deref() else {
            return;
        };
        let sessions = self.lock().state.sessions();
        let now = jiff::Timestamp::now().as_millisecond();
        if self.arrivals.read(scratch, &self.machine, &sessions, now) {
            self.said.arrived();
        }
    }

    /// Tells each session running here that hasn't been told yet, once this
    /// machine leaves soon (`handover`), through its steer inbox.
    fn hand_over(&self, here: &facts::Machine) {
        let leaves = here
            .declared
            .as_ref()
            .and_then(|declared| declared.leaves_at);
        let due = {
            let inner = self.lock();
            inner.told.due(
                &self.machine,
                leaves,
                jiff::Timestamp::now(),
                &inner.state.sessions(),
            )
        };
        for steer in due {
            match steer.deliver(&self.steers) {
                Ok(_) => self.lock().told.told(&steer.address),
                Err(error) => {
                    said!("{} wasn't told this machine leaves: {error}", steer.address);
                }
            }
        }
        self.tell_sleeping(here);
    }

    /// Tells each session running here that hasn't been told yet, while
    /// this machine runs low on its battery and so is let sleep
    /// (`awake::low`), through its steer inbox.
    fn tell_sleeping(&self, here: &facts::Machine) {
        let low = here.power.as_ref().is_some_and(awake::low);
        let due = {
            let mut inner = self.lock();
            if !low {
                inner.sleeping.charged();
            }
            inner.sleeping.due(
                &self.machine,
                low,
                jiff::Timestamp::now(),
                &inner.state.sessions(),
            )
        };
        for steer in due {
            match steer.deliver(&self.steers) {
                Ok(_) => self.lock().sleeping.told(&steer.address),
                Err(error) => {
                    said!(
                        "{} wasn't told this machine runs low: {error}",
                        steer.address
                    );
                }
            }
        }
    }

    /// Keeps `here`, this machine's measure, for the daemon interface,
    /// tells its readers the machines changed, and answers what it runs on.
    fn keep_measured(&self, here: &facts::Machine) -> Option<facts::Power> {
        *self
            .measured
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(here.clone());
        self.said.machines_moved();
        here.power
    }

    /// Every machine of the realm as last known: this one as its minute's
    /// measure found it, once there has been one, then each other one as
    /// its links last carried it.
    fn known_machines(&self) -> Vec<facts::Machine> {
        let here = self
            .measured
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        here.into_iter().chain(self.others()).collect()
    }

    /// Each other machine of the realm that hasn't left, as its links last
    /// carried it, held for agents where this node names it a room
    /// ([`made::Book::agent_rooms`]), reaching and refusing as its maker
    /// marked it ([`demand::Demand::mark`]), and refusing too what the
    /// taints file gives it ([`demand::Demand::tainted`]). The one the
    /// cordon file names would rather not take new work
    /// ([`demand::Demand::cordon_over`]). One stopped
    /// reads so only where [`Shared::stop_stands`], else out of reach, so
    /// placement and a start waiting for a redial judge a stop as health
    /// does.
    fn others(&self) -> Vec<facts::Machine> {
        let now = jiff::Timestamp::now();
        let rooms = self.book.agent_rooms();
        let doubt = self.book.ends().doubt;
        let tainted = self.demand.tainted();
        let mut others: Vec<facts::Machine> = self
            .store
            .machines()
            .into_iter()
            .filter(|one| {
                one.name != self.machine
                    && !one.declared.as_ref().is_some_and(|said| said.has_left(now))
            })
            .map(|mut one| {
                // Held as the node names it, set both ways, so a carry
                // takes a room as placement does and nothing a machine
                // says of itself counts.
                one.held_for = if rooms.contains(&one.name) {
                    facts::HeldFor::Agents
                } else {
                    facts::HeldFor::AsBooked
                };
                self.unless_stop_stands(&mut one);
                self.demand.mark(&mut one, &doubt);
                // After its marks, so a `world` taint the file gives never
                // joins those the marks keep till the machine is let go:
                // the file's taints last only while it names them.
                demand::taint(&mut one, &tainted);
                one
            })
            .collect();
        self.demand.cordon_over(now, &self.machine, &mut others);
        others
    }

    /// `machines`, each other one said to be heard this run where a link
    /// was let in with it, or last stood linked with it, since this node
    /// began ([`store::last_linked`]): the links this node keeps and those
    /// another machine dialled, which run apart from it and mark no worker
    /// it can read, both keep those marks in the store. Set both ways, so
    /// nothing a machine says of itself, or its record says of it, counts.
    /// One unheard is said out of reach, whatever its record says: the
    /// record outlives the node, and a session may write it ready. The
    /// marks lie beside the claims, where a session of this machine could
    /// write one too, so they keep out a stale record, not a session set on
    /// faking a link. One stopped stays so only where [`Shared::stop_stands`].
    fn as_heard(&self, mut machines: Vec<facts::Machine>) -> Vec<facts::Machine> {
        for one in machines.iter_mut().filter(|one| one.name != self.machine) {
            one.heard = store::last_linked(&self.store, &one.name)
                .is_some_and(|at| at >= self.began)
                .into();
            if one.heard.is_unheard() && !self.stop_stands(one) {
                one.state = Readiness::Unreachable;
                one.stopped = None;
            }
        }
        machines
    }

    /// Puts `one` out of reach, its stop dropped, where it reads stopped
    /// but the stop doesn't stand ([`Shared::stop_stands`]).
    fn unless_stop_stands(&self, one: &mut facts::Machine) {
        if one.state == Readiness::Stopped && !self.stop_stands(one) {
            one.state = Readiness::Unreachable;
            one.stopped = None;
        }
    }

    /// Whether `one` reads stopped on this node's word: a stopped record
    /// stands only where this node's own way in said so since it began,
    /// since one left from before would read a lost machine as well. The
    /// mark lies in the record, so it keeps out a stale stop, not one a
    /// session of this machine wrote ([`facts::Stopped::said`]).
    fn stop_stands(&self, one: &facts::Machine) -> bool {
        one.state == Readiness::Stopped
            && one
                .stopped
                .as_ref()
                .is_some_and(|stopped| stopped.said >= self.began.div_euclid(1000))
    }

    /// `machines`, each this node booked for an agent's make marked a
    /// worker, as its link marks it ([`Shared::book_for`]), so one isn't
    /// listed as the person's own while its link is down, as it is from
    /// this node's start till the link returns, since the store knows a
    /// worker only by a link's word this run. The booking only ever adds
    /// the mark, so nothing a session writes takes it away. A worker this
    /// node made none of, as one dialling in that another node made, is
    /// still unmarked while its link is down.
    fn with_makes_marked(&self, mut machines: Vec<facts::Machine>) -> Vec<facts::Machine> {
        let inner = self.lock();
        for machine in &mut machines {
            machine.worker |= inner
                .booked
                .get(&machine.name)
                .is_some_and(|(_, asker)| asker.as_deref() != Some(made::PERSON));
        }
        drop(inner);
        machines
    }

    /// `machines` as a carry reads them: each this node made leaving no
    /// later than its make ends ([`leaving_as_made`]), since a carried
    /// session lasts. Only carries read them so: a make lives as long as
    /// the work it was made for, so placement reading its end as a
    /// leaving would refuse that very work once the machine links.
    ///
    /// Each end is the newest make's of that name: this run's where it
    /// booked one, else the last the book still stands by, so a make that
    /// stood across a restart, which only one whose provider is still
    /// asked is booked again for, still ends, and an older make of a name
    /// made again never ends the newer. A make naming no realm is passed
    /// over, as [`redial_standing`] passes it, since nothing ever releases
    /// it and it may be another realm's. Another machine whose end has
    /// passed is gone, as one past its own leaving is. Where the book
    /// may have lost a machine's make ([`made::Doubt`]), that machine is
    /// carried to only if it costs nothing or an end is known for it,
    /// its make's or the one it says itself, since one whose make was
    /// lost can't be told apart from one kept for good. The book is read
    /// again only once it changes ([`made::Book::ends`]). This machine is
    /// always kept, first where it was, since every reader takes the head
    /// of the answer for here.
    fn as_carried(&self, machines: Vec<facts::Machine>) -> Vec<facts::Machine> {
        let made::Ends {
            until: mut ends,
            doubt,
        } = self.book.ends();
        ends.extend(self.lock().ends.clone());
        let now = jiff::Timestamp::now();
        machines
            .into_iter()
            .map(|one| leaving_as_made(one, &ends))
            .filter(|one| {
                let said = one.declared.as_ref();
                let end_known = !doubt.of(&one.name)
                    || ends.contains_key(&one.name)
                    || said.is_some_and(|said| said.leaves_at.is_some());
                one.name == self.machine
                    || (end_known || !said.is_some_and(|said| said.costs_money))
                        && !said.is_some_and(|said| said.has_left(now))
            })
            .collect()
    }

    /// Waits, up to [`REDIAL_AWAITED_MOST`], for the machine `work` names
    /// to link again where its link dropped within
    /// [`REDIAL_AWAITED_SINCE`] ([`redial_awaited`]) and being out of
    /// reach is all that keeps the start from it ([`awaiting_redial`]),
    /// as placed in `fence` through `screen`, so a start isn't refused,
    /// nor sent to another machine, for a drop the next dial mends, and
    /// one refused there for something else isn't kept waiting. The wait
    /// counts from `at`, when the start was asked, in milliseconds of the
    /// wall clock, so one that already waited for room under its limits
    /// waits that much less, and none once it has waited the whole of it.
    /// Said in the log either way, with the start's program, since the
    /// start answers later.
    async fn awaits_redial(
        &self,
        (asked, at): (&Start, i64),
        fence: Option<crate::declared::Kind>,
        screen: Screen,
    ) {
        let work = &asked.work;
        let since = redial_since();
        let others = self.others();
        let Some(machine) = redial_awaited(work, &self.machine, &others, |name| {
            self.store.endings(name, since) > 0
        }) else {
            return;
        };
        let program = asked
            .command
            .first()
            .map_or("", String::as_str)
            .escape_debug();
        let Some(left) = redial_left(at, jiff::Timestamp::now().as_millisecond()) else {
            // Said, since `"PlaceToStart"` may have told its asker the
            // start would wait for this link.
            said!(
                "a start of {program} waited for room as long as it may wait for {machine}'s \
                 link, which dropped lately, so it is placed without waiting for it"
            );
            return;
        };
        let admits = self.admits().await;
        let placement = self.would_place(work, fence, screen, &admits);
        if !matches!(
            awaiting_redial(placement, Some(machine)),
            Placement::Placed { machine: awaited, .. } if awaited == machine
        ) {
            return;
        }
        let began = tokio::time::Instant::now();
        let until = began + left;
        while let Some(rest) = until.checked_duration_since(tokio::time::Instant::now())
            && !rest.is_zero()
        {
            // The last look comes at the end of the wait, not a whole
            // look past it.
            tokio::time::sleep(REDIAL_LOOKED_EVERY.min(rest)).await;
            match link_back(&self.others(), machine, self.asks.there(machine).is_some()) {
                Back::Unreachable => {}
                Back::Linked => {
                    said!(
                        "a start of {program} waited for {machine}'s link, which dropped \
                         lately, and it came back"
                    );
                    return;
                }
                Back::Gone => {
                    said!(
                        "a start of {program} waited for {machine}'s link, which dropped \
                         lately, and the machine is no longer known"
                    );
                    return;
                }
                Back::Stopped => {
                    said!(
                        "a start of {program} waited for {machine}'s link, which dropped \
                         lately, and the machine was stopped"
                    );
                    return;
                }
            }
        }
        said!(
            "a start of {program} waited {:.1}s for {machine}'s link, which dropped lately, \
             and it is still out of reach",
            began.elapsed().as_secs_f64()
        );
    }

    /// Every machine of the realm: this one measured now, then each other
    /// as its links last carried it, but for those that said they would
    /// leave and have.
    fn machines(&self) -> Vec<facts::Machine> {
        let mut all = vec![self.measure()];
        all.extend(self.others());
        all
    }

    /// Places `work` among the realm's machines, each weighed with the
    /// sessions on it and the starts placed there that its room doesn't
    /// yet show. A placement that `counts` says is a start is kept as one,
    /// under the same lock, so a burst of asks spreads rather than piling
    /// on whichever led. Each placement is kept in its log, where it keeps
    /// one, once the lock is let go. Work an agent asks, running in the fence `fence`, is refused
    /// every machine whose ground is looser than here, so nothing is carried
    /// to a machine that would refuse to run it once it got there; and an
    /// agent's run or held start, where `screen` says it is one, every machine whose fence
    /// runs no command, this one's as its launcher judges it and another's
    /// as it last said its fence, which refuses that run there; and a held
    /// start, every Mac ([`ground::lifts_fence`]). Those
    /// machines still count for what the realm reaches, and the record
    /// keeps why each was refused, so a replay refuses them too. A machine
    /// booked for one asker ([`Inner::booked`]) is weighed only where
    /// `admits` takes it.
    fn place(
        &self,
        work: &Work,
        counts: Counts,
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        admits: &Admits,
    ) -> Placement {
        self.decided(work, counts, fence, screen, admits)
            .0
            .placement
    }

    /// Where `work` is placed, as [`Shared::place`] places it, keeping it
    /// in the placements' log, how each machine was judged for it, and
    /// when, as the start it counts is kept ([`placement::Starts`]).
    fn decided(
        &self,
        work: &Work,
        counts: Counts,
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        admits: &Admits,
    ) -> (placement::Decision, jiff::Timestamp) {
        self.decided_passing(work, counts, (fence, screen, admits), &[])
    }

    /// Where `work` is placed, as [`Shared::decided`] says and keeps it,
    /// with each machine `passed` names refused besides, for why it
    /// says: one that already answered this start it couldn't begin it.
    fn decided_passing(
        &self,
        work: &Work,
        counts: Counts,
        (fence, screen, admits): (Option<crate::declared::Kind>, Screen, &Admits),
        passed: &[Miss],
    ) -> (placement::Decision, jiff::Timestamp) {
        let (record, now) = self.recorded(work, counts, (fence, screen, admits), passed);
        (record.decision, now)
    }

    /// The placement [`Shared::decided_passing`] answers, kept as it
    /// keeps it, whole: with every machine's facts as placing read
    /// them, so what is said of work sent nowhere is said of the very
    /// judgement that sent it there.
    fn recorded(
        &self,
        work: &Work,
        counts: Counts,
        (fence, screen, admits): (Option<crate::declared::Kind>, Screen, &Admits),
        passed: &[Miss],
    ) -> (placements::Record, jiff::Timestamp) {
        let (record, now) = self.weigh(work, counts, (fence, screen, admits), passed);
        if let Some(log) = &self.placements {
            let day = now.to_zoned(jiff::tz::TimeZone::system()).date();
            // An ask of where is kept once a minute, since every look
            // at where work would go is one, and so is an ask to start
            // that was placed nowhere, which its asker makes again each
            // minute while the machine it needs is gone; work placed to
            // run or to start is kept each time.
            let nowhere = !matches!(record.decision.placement, Placement::Placed { .. });
            let kept = if counts == Counts::Never || nowhere {
                log.keep(&record, day)
            } else {
                log.keep_each(&record, day)
            };
            if let Err(error) = kept {
                // A placement unkept costs the monitor one line, never
                // the work its place.
                said!("a placement wasn't kept: {error}");
            }
        }
        (record, now)
    }

    /// Where a run of `work` is placed, as [`Shared::decided`] places it,
    /// and the count of its cores against that machine, which lasts while
    /// what this answers is held: until the run ends, its asker stops
    /// waiting, or it fails to begin. One placed nowhere counts nothing,
    /// and is answered with why, and with what its refusal opens with,
    /// read of the machines as they were judged ([`taken_now`]).
    fn placed_to_run(
        &self,
        work: &Work,
        fence: Option<crate::declared::Kind>,
        admits: &Admits,
    ) -> Result<(String, Counted), Nowhere> {
        let ground = (fence, Screen::Run, admits);
        let (record, at) = self.recorded(work, Counts::Run, ground, &[]);
        let (misses, away) = match record.decision.placement {
            Placement::Placed { machine, .. } => {
                let counted = Counted {
                    inner: self.inner.clone(),
                    machine: machine.clone(),
                    at,
                };
                return Ok((machine, counted));
            }
            Placement::Pending { misses } => (misses, true),
            Placement::Refused { misses } => (misses, false),
        };
        let first = taken_now(&misses, &record.machines, at);
        Err(Nowhere {
            misses,
            away,
            first,
        })
    }

    /// Where `work` would be placed, as [`Shared::place`] judges it, with
    /// nothing kept in the placements' log: for a look ahead at a start
    /// the node is about to place, which the monitor would otherwise read
    /// as an ask of its own.
    fn would_place(
        &self,
        work: &Work,
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        admits: &Admits,
    ) -> Placement {
        self.would_decide(work, fence, screen, admits).placement
    }

    /// Where `work` would be placed, as [`Shared::would_place`] says it,
    /// and how each machine was judged for it.
    fn would_decide(
        &self,
        work: &Work,
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        admits: &Admits,
    ) -> placement::Decision {
        self.weigh(work, Counts::Never, (fence, screen, admits), &[])
            .0
            .decision
    }

    /// The placement of `work`, as [`Shared::place`] says it, and when it
    /// was weighed, counting the start `counts` says but keeping nothing.
    /// Each machine `passed` names is refused besides, for why it says.
    fn weigh(
        &self,
        work: &Work,
        counts: Counts,
        (fence, screen, admits): (Option<crate::declared::Kind>, Screen, &Admits),
        passed: &[Miss],
    ) -> (placements::Record, jiff::Timestamp) {
        // Measured before the lock is taken, since measuring reads this
        // machine and the store. This machine, first, is never booked.
        let mut machines = self.machines();
        // Rooms made for agents to share take agents' work naming none of
        // their workers; a granted session's starts go to one of the
        // person's own machines only where they name it.
        let rooms = self.book.agent_rooms();
        // Set both ways, so nothing a machine says of itself counts.
        for one in &mut machines {
            one.held_for = if rooms.contains(&one.name) {
                facts::HeldFor::Agents
            } else {
                facts::HeldFor::AsBooked
            };
        }
        let mut at = 0;
        machines.retain(|one| {
            at += 1;
            at == 1
                || self.admitted_among(&one.name, admits, &rooms, named_by_need(work, &one.name))
        });
        let mut refused = fence
            .map(|kind| {
                let here = crate::declared::read(&self.declared);
                let mut refused = ground::looser(kind, here.as_ref(), &self.machine, &machines);
                if screen != Screen::Ground {
                    // Told in the log, since a broken launcher sends an
                    // agent's runs and held starts elsewhere that would
                    // have gone here.
                    let launches =
                        crate::declared::launcher(&self.declared, kind, &self.runs.declarers)
                            .map(drop)
                            .inspect_err(|why| {
                                said!(
                                    "an agent's run or held start isn't placed here: {}",
                                    why.escape_debug()
                                );
                            });
                    refused.extend(ground::runs_nothing(
                        kind,
                        &self.machine,
                        launches,
                        &machines,
                    ));
                }
                if screen == Screen::Held {
                    refused.extend(ground::lifts_fence(kind, &machines));
                }
                refused
            })
            .unwrap_or_default();
        refused.extend(passed.iter().cloned());
        // This machine is measured first, so work asked on a worker stays
        // there unless it names another.
        let work = &placement::asked_on(work, &machines[0], &machines);
        let now = jiff::Timestamp::now();
        let (loads, decision, start, unkept) = {
            let mut inner = self.lock();
            let inner = &mut *inner;
            let sessions = inner.state.sessions();
            let loads = inner.starts.loads(&machines, running(&sessions), now);
            // Judged under the same lock as the starts it counts, so two
            // asks at once never both take a machine's last room.
            // A granted session's starts leave the person's own machines
            // their last session, so the person always has one to start.
            let keeping = if *admits == Admits::Granted {
                inner
                    .booked
                    .iter()
                    .filter(|(name, (_, booked))| {
                        booked.as_deref() == Some(made::PERSON) && !rooms.contains(*name)
                    })
                    .map(|(name, _)| name.clone())
                    .collect()
            } else {
                std::collections::BTreeSet::new()
            };
            // An ask of where naming cores, a run's need alone, asks
            // where a run would go, so it is weighed as that run is.
            let run = counts == Counts::Run || (counts == Counts::Never && names_cores(work));
            // The most sessions a machine holds guards its workers' homes,
            // which a run takes none of; its load still weighs it.
            if !run {
                refused.extend(placement::full_keeping(
                    &machines,
                    &holding(&sessions),
                    &loads,
                    &inner.promised,
                    &keeping,
                ));
            }
            let unkept = inner.kits.hear(&machines, now);
            // A run is no start kept, so it fills no room.
            // Judged by the clock the loads were read by, which what is
            // said of a refusal is read by too ([`taken_now`]).
            let decide = if run {
                placement::decide_run_as_of
            } else {
                placement::decide_newest_as_of
            };
            let decision = decide(work, &machines, &loads, &refused, &inner.kits, now);
            let counted = counts
                .counted(&decision.placement, &self.machine)
                .inspect(|machine| inner.starts.placed(machine, now))
                .is_some();
            ran(inner, counts, work, (&machines, &loads), &decision, now);
            // A start refused is recorded as a start all the same, as it
            // was asked one.
            (loads, decision, counted || counts == Counts::Always, unkept)
        };
        // Kept once the lock is let go, so a slow disk holds no one up.
        if let Some(unkept) = unkept {
            unkept.keep();
        }
        let record = placements::Record {
            at: now.to_string(),
            start,
            work: work.clone(),
            machines,
            loads,
            refused,
            decision,
        };
        (record, now)
    }

    /// The folders this node was started with, for a process running
    /// apart from it to read and write where it does: paths alone and
    /// nothing kept in them, so said to whoever asks, as they were worked
    /// out when it started ([`folders_said`]).
    ///
    /// # Errors
    ///
    /// When one couldn't be said whole or in a line, naming it.
    fn keeps(&self) -> Result<crate::wire::Keeps, String> {
        (*self.keeps).clone()
    }

    fn answer(&self, request: Request) -> Reply {
        match request {
            Request::Sessions => Ok(Response::Sessions(self.lock().state.sessions())),
            Request::Machine => Ok(Response::Machine(Box::new(self.measure()))),
            // A carry's hands read the realm through this, so it answers
            // each machine as a carry reads it.
            Request::Machines => Ok(Response::Machines(
                self.with_makes_marked(self.as_carried(self.as_heard(self.machines()))),
            )),
            Request::Builders => Ok(Response::Builders(self.builders.builders())),
            Request::Fared(_) => Err("how lines fared is answered by `fared`".to_owned()),
            Request::StartedBy(held) => {
                let sessions = self.lock().state.sessions();
                let starters = self.starts.starters().but_shared(claims(&sessions));
                Ok(Response::StartedBy(
                    held.into_iter()
                        .filter_map(|held| {
                            let by = starters.of(&self.machine, &held)?.to_owned();
                            Some((held, by))
                        })
                        .collect(),
                ))
            }
            Request::Place(_) | Request::PlaceToStart(_) => {
                Err("a placement is answered by `place_asked`".to_owned())
            }
            Request::Messages { groups, limit } => {
                Ok(Response::Messages(self.lock().state.recent(&groups, limit)))
            }
            Request::Send(draft) => self.send(&draft).map(|sent| Response::Sent(Box::new(sent))),
            Request::Flows => Ok(Response::Flows {
                to: self.flows.to.iter().cloned().collect(),
            }),
            Request::Cross(_) => Err("a crossing is answered by `take`".to_owned()),
            Request::Watch { .. } => Err("a watch is answered by `watch`".to_owned()),
            Request::Present => Err("being present is answered by `be_present`".to_owned()),
            Request::Start(_) => Err("a start is answered by `start`".to_owned()),
            Request::Takes(_) => {
                Err("whether a start is taken is answered by `would_take`".to_owned())
            }
            Request::Relayed { .. } => Err("a relayed start is answered by `relayed`".to_owned()),
            Request::Sprout(_) => Err("a sprout is answered by `sprout`".to_owned()),
            Request::Fork(_) => Err("a fork is answered by `fork`".to_owned()),
            Request::Places {} => Err("places are answered by `places`".to_owned()),
            Request::Hypha { .. } => Err("a quest's document is answered by `hypha`".to_owned()),
            Request::Keeps {} => self.keeps().map(|keeps| Response::Keeps(Box::new(keeps))),
            Request::Run(_) => Err("a run is answered by `run`".to_owned()),
            Request::Lend(_) | Request::LendBeside { .. } => {
                Err("a lend is answered by `lend`".to_owned())
            }
            Request::Hands { from, hands } => self.take_hands_asked(&from, hands),
            Request::Offers => Err("offers are answered by `offers`".to_owned()),
            Request::Steer { .. } => Err("a steer is answered by `steer`".to_owned()),
            Request::End { .. } => Err("an end is answered by `end`".to_owned()),
            Request::EndStart { .. } | Request::EndOrphan { .. } => {
                Err("a starter's end is answered by `end_start`".to_owned())
            }
            Request::Orchestrates { .. } => {
                Err("an orchestration is answered by `orchestrates`".to_owned())
            }
            Request::Orchestrating => {
                Err("an orchestration read is answered by `orchestrating`".to_owned())
            }
            Request::Free { .. } => Err("freeing a quest is answered by `frees`".to_owned()),
            Request::Starts { .. } => Err("starts are answered by `starts_asked`".to_owned()),
            Request::Rooms { .. } => Err("rooms are answered by `rooms_asked`".to_owned()),
            Request::Spawned { .. } => Err("a spawner is answered by `spawned`".to_owned()),
            Request::Update { .. } => Err("an update is answered by `update`".to_owned()),
            Request::Take { .. } => Err("a take is answered by `take_build`".to_owned()),
            Request::Carry { .. } => Err("carrying is answered by `carried`".to_owned()),
            Request::Health => Err("health is answered by `own_health::tell`".to_owned()),
            Request::Turn { .. } | Request::TurnTold { .. } => {
                Err("a turn is answered by `take_turn`".to_owned())
            }
            Request::Found { .. } => Err("what a receptor found is answered by `found`".to_owned()),
            Request::Sensed { .. } => Err("what a cell senses is answered by `sensed`".to_owned()),
            Request::RoomSenses {
                room,
                source,
                units,
                after,
                ..
            } => self.room_senses((&room, &source), &units, after),
            Request::SensedWithin { .. } => Err("a cell's wait is answered by `serve`".to_owned()),
        }
    }

    /// Takes `hands` as [`Self::take_hands`] does, asked over this node's
    /// socket: only from this node's own process, as a link it keeps in
    /// that process asks it, never from another client, which could name
    /// the machine this one borrows from and send every session's model
    /// calls, prompts and all, to an upstream of its choice. A link the
    /// other machine dialled hands it over the connection carrying its
    /// asks instead ([`link::carried::to_link`]). A refusal is said in
    /// the log once a run.
    fn take_hands_asked(&self, from: &str, hands: crate::lend::Hands) -> Result<Response, String> {
        static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let own = self
            .client
            .is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()));
        if !own {
            if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
                said!(
                    "mycelium: a client of this node's socket, not a link's end, handed it a \
                     lend in {from:?}'s name, which is refused"
                );
            }
            return Err(
                "a lend is handed this machine only by its link to the machine it borrows \
                 from, never by a client of its socket"
                    .to_owned(),
            );
        }
        self.take_hands(from, hands)
    }

    /// Tells what this machine was handed to lend itself how the
    /// machine it borrows from is seen, by whether one of this node's
    /// links reaches it, before anything is lent of it: the first
    /// telling stands ([`crate::lend::lender::Lender::sees`]). A node
    /// borrowing from none tells it nothing.
    fn sees_its_lender(&self) {
        let Some(lender) = self.lends_from.clone() else {
            return;
        };
        let (asks, from) = (self.asks.clone(), lender.clone());
        self.handed
            .sees(&lender, move || asks.there(&from).is_some());
    }

    /// Whether the client carrying a link's asks may hand this machine a
    /// lend over that connection, judged as a relayed start's end is
    /// ([`Self::end_start`]): anywhere no person works, since there only
    /// the node's own account reaches this socket and its sessions ask on
    /// the worker's, and where a person works only from the node's own
    /// process or the person's login, as an ssh login's link's end is.
    /// An agent's process could otherwise carry for the machine this one
    /// borrows from and plant a budget that outlives it.
    async fn carries_hands(&self) -> Result<(), String> {
        if self.processes.is_unattended() {
            return Ok(());
        }
        let (by, _) = self.judged().await?;
        if asker::relays(self.client, by) {
            return Ok(());
        }
        Err(format!(
            "{} takes a lend carried to it only from a link's end, and a person works here, \
             so this asker, judged {by}, hands it nothing",
            self.machine
        ))
    }

    /// Takes `hands` as [`Self::take_hands`] does, carried over a link's
    /// connection by a client [`Self::carries_hands`] judged as `carrier`
    /// says, refused where it isn't taken. A refusal is said in the log
    /// once a run.
    fn take_hands_carried(
        &self,
        from: &str,
        hands: crate::lend::Hands,
        carrier: &Result<(), String>,
    ) -> Result<Response, String> {
        static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if let Err(why) = carrier {
            if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
                said!("mycelium: a lend carried in {from:?}'s name is refused: {why}");
            }
            return Err(why.clone());
        }
        self.take_hands(from, hands)
    }

    /// Lends this machine's own sessions from now on as `hands` says, as
    /// the link reaching `from` carried it, where `from` is the machine
    /// this one borrows from; refused from any other. Only a link's end
    /// asks it ([`Self::take_hands_asked`]): a key and the budget it came
    /// with are taken together, and never said back. The tokens fed with
    /// them are written where this node is told to, and held nowhere.
    fn take_hands(&self, from: &str, mut hands: crate::lend::Hands) -> Result<Response, String> {
        if self.lends_from.as_deref() != Some(from) {
            // A machine that hands nothing here takes nothing back, so its
            // lender's end saying so as a link comes up is let pass unsaid.
            if hands.is_taken_back() {
                return Ok(Response::Handed);
            }
            return Err(format!(
                "{from} isn't the machine this one borrows from, so it hands nothing here"
            ));
        }
        let fed = std::mem::take(&mut hands.feeds);
        let hand = if hands.is_taken_back() {
            crate::lend::lender::feeds::Hand::TakenBack
        } else {
            crate::lend::lender::feeds::Hand::Feeds(&fed)
        };
        self.feeds_to.take(hand, jiff::Timestamp::now().as_second());
        let held = self.handed.lends();
        // What isn't a lend replaces what was handed with nothing, so it
        // fails closed, said once as it goes rather than each time after.
        if let Err(why) = self.handed.hand(hands) {
            if held {
                said!(
                    "mycelium: what {from} handed this machine isn't a lend, so it holds none \
                     and borrows each from {from}: {why}"
                );
            }
            return Err(why);
        }
        if !held {
            said!(
                "mycelium: {from} handed this machine a lend of its own, so its sessions' \
                 calls go straight up"
            );
        }
        Ok(Response::Handed)
    }

    /// What a link over `dial` carries starts with: this node's `node`
    /// socket, its held sessions and steer inboxes, and the way to ask its
    /// machine's node to start one there.
    fn starting<D: Dial + 'static>(&self, dial: &Arc<D>, node: &Path) -> Starting {
        // A link may lend a room beside this one what this machine was
        // handed before any session here borrows of it.
        self.sees_its_lender();
        Starting {
            node: node.to_owned(),
            held: self.held.clone(),
            asking: Some(Asking::Kept(self.asks.clone(), {
                let dial = dial.clone();
                Arc::new(move |machine: &str, words: &[String]| dial.joins(machine, words))
            })),
            steers: self.steers.clone(),
            parked: self.parked.clone(),
            health: Some(self.health.subscribe()),
            // It says this machine as the node measures it, so it is
            // given no sources of its own.
            sources: None,
            measure: Some({
                let node = self.clone();
                Arc::new(move || node.measure())
            }),
            // What it was handed to lend itself, where it lends by no
            // file: the link lends that to none but a room beside it.
            lender: (self.lender.clone()).or_else(|| Some(Arc::clone(&self.handed))),
            gates: self.gates.clone(),
            relays: self.relays == Relays::Stubs,
        }
    }

    /// What each provider's program offers, asked now, all at once.
    async fn offers(&self) -> Offers {
        let mut asking = JoinSet::new();
        for (order, program) in self.providers.iter().cloned().enumerate() {
            asking.spawn(async move {
                let said = offer::asked(&program).await;
                (order, program, said)
            });
        }
        let mut asked = asking.join_all().await;
        asked.sort_by_key(|(order, _, _)| *order);
        let mut offers = Offers {
            needs: vec![Need::Cloud],
            ..Offers::default()
        };
        for (_, program, said) in asked {
            match said {
                Ok(each) => offers.offers.extend(each),
                Err(why) => {
                    offers.unanswered.insert(program, why);
                }
            }
        }
        offers
    }

    /// Updates `machine` to its configuration's main: this one through its
    /// updater, saying each step in the node's log, and another through
    /// the link reaching it. Answers how the update ended.
    async fn update(&self, machine: &str) -> Reply {
        if machine != self.machine {
            return self.asks.update(machine).await;
        }
        let ending = crate::update::ask(&self.updater, |step| {
            said!("updating {machine}: {step}");
        })
        .await?;
        said!("updated {machine}: {ending}");
        Ok(Response::Updated(ending))
    }

    /// Has `machine` take the signed build `take` names, and logs who
    /// asked, as the kernel says, and how it ended
    /// ([`crate::take::told`]), since a take has a new build run on a
    /// machine; `from` is the machine a link's end says it asks for.
    async fn take_build(
        &self,
        machine: &str,
        take: crate::take::Take,
        from: Option<String>,
    ) -> Reply {
        use crate::take::told;
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        // A take a link's end hands on names this machine, and the
        // end judged who asked it. Whatever names another is a
        // process's word at this socket, `from` among it.
        let refused = self.refuses_a_take_of(machine);
        let asker = told::Asker::of((self.client, self.client_user), procs, from);
        said!("{}", told::asked(&asker, machine, &take));
        let reply = match refused {
            Some(why) => Err(why),
            None => self.has_take(machine, take.clone()).await,
        };
        said!("{}", told::ended(&asker, machine, &take, &reply));
        reply
    }

    /// The rooms beside this machine that `take`, which this node
    /// proved, is passed on to now, or why to none
    /// ([`crate::take::passed::whom`]): by what this machine declares,
    /// the machine kept as having made it, each other machine as its
    /// links last carried it, and those a link reaches now.
    fn rooms_beside(
        &self,
        take: &crate::take::Take,
    ) -> Result<Vec<String>, crate::take::passed::Unpassed> {
        let declared = self.declares();
        let maker = self.shares.as_deref().map_or(Ok(None), Places::maker);
        let here = crate::take::passed::Here {
            name: &self.machine,
            declared: declared.as_ref().map(Option::as_ref),
            maker: maker.map_err(|error| error.to_string()),
            built_for: (facts::SYSTEM, std::env::consts::ARCH),
        };
        crate::take::passed::whom(take, &here, &self.others(), &self.asks.reached())
    }

    /// What this machine declares of itself, read now: nothing where
    /// no declaration is there, and that it can't be read where one
    /// stands and doesn't read, which is no word that it declares
    /// nothing. It is read once, and why it can't be is what that one
    /// read said, so a node out of descriptors, which a process at
    /// its socket can bring about, still tells a file that stands
    /// from none, and a file that is whole on a second look is never
    /// said to give no declaration. Only a file that read and gave
    /// none is said so.
    fn declares(&self) -> Result<Option<crate::declared::Declared>, crate::take::passed::Unread> {
        let unread = |why: String| Err(crate::take::passed::Unread(why));
        let text = match fs::read(&self.declared) {
            Ok(text) => text,
            // A name that leads nowhere stands, and says nothing.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return match fs::symlink_metadata(&self.declared) {
                    Err(none) if none.kind() == io::ErrorKind::NotFound => Ok(None),
                    _ => unread(error.to_string()),
                };
            }
            Err(error) => return unread(error.to_string()),
        };
        match serde_json::from_slice(&text) {
            Ok(declared) => Ok(Some(declared)),
            Err(_) => unread("it stands, and a read of it gave no declaration".to_owned()),
        }
    }

    /// Why a take asked at this socket of `machine` is refused, where
    /// it is: this machine is held as a worker, and the store hasn't
    /// heard from this node's own link, since the node started, that
    /// `machine` is a worker of this one's ([`Store::is_worker`]). It
    /// is held as one where it declares itself one, and where what it
    /// declares stands and can't be read, which may be a worker's;
    /// only a declaration that isn't there holds nothing. Any other
    /// machine such a node reaches may be a room beside it, which
    /// takes a build of mycelium this one's node asks it
    /// ([`crate::take::passed`]) and can't tell the node's own
    /// passing from a take a process asked at its socket. It goes by
    /// no record of that machine, which a session may write or take
    /// away, so a machine the store holds no word of is asked nothing
    /// either. A take of this machine itself is its own to answer.
    ///
    /// Only this node's own dial of a worker it made lays that mark.
    /// A machine that dialled this one, and one this node dialled by
    /// a line of its SSH file, never has it, however long its link
    /// stands: the refusal tells such an asker of no wait that would
    /// never end, and names the two ways on that hold in each case.
    fn refuses_a_take_of(&self, machine: &str) -> Option<String> {
        if machine == self.machine || self.store.is_worker(machine) {
            return None;
        }
        let here = &self.machine;
        let held = match self.declares() {
            Ok(declared) => {
                if !declared.is_some_and(|said| said.is_worker()) {
                    return None;
                }
                format!("{here} declares itself a worker")
            }
            Err(crate::take::passed::Unread(why)) => format!(
                "{here} can't read what it declares at {}: {}; it may be that it is a worker",
                self.declared.display(),
                crate::take::told::plain(&why)
            ),
        };
        Some(format!(
            "{held}, and a worker asks another machine to take a build only where a link this \
             node dialled says that machine is a worker of this one's, which none says of \
             {machine} now: ask at {machine} itself, or at a machine that declares itself no \
             worker, which this holds to nothing"
        ))
    }

    /// Has `machine` take the signed build `take` names: this one itself
    /// ([`crate::take::here`]), and another through the link reaching it,
    /// answered by its `taken` fact once that says how the take ended
    /// ([`crate::take::asked::outcome`]). A path spelled as no store
    /// path is goes to neither: the far end of a link says what it is
    /// asked in a log this machine's dialler reads for words that say it
    /// was turned away, which such a path could hold.
    async fn has_take(&self, machine: &str, take: crate::take::Take) -> Reply {
        self.asks_take(machine, take).await.unwrap_or_else(Err)
    }

    /// As [`Self::has_take`] answers, or why the take never left this
    /// node where no link reaching `machine` took it, so that machine
    /// heard nothing of it.
    async fn asks_take(&self, machine: &str, take: crate::take::Take) -> Result<Reply, String> {
        if let Err(why) = crate::take::spelled(&take.path) {
            return Ok(Err(why));
        }
        if machine == self.machine {
            let taken = crate::take::here(&self.builds, &take).await;
            return Ok(taken.map(Response::Taken));
        }
        let taken = || {
            let known = self.known_machines();
            known
                .into_iter()
                .find(|one| one.name == machine)
                .and_then(|one| one.taken)
        };
        let (before, moved) = (taken(), self.said.machines.subscribe());
        let said = self.asks.take(machine, take.clone()).await;
        if let Err(Unsent { why, sent: false }) = said {
            return Err(why);
        }
        Ok(crate::take::asked::outcome((machine, &take), said, before, moved, taken).await)
    }

    /// Carries `quest` to machine `to` in one act, where the person's own
    /// login asks: from the one machine its sessions run on, by this
    /// node's carry steps when that's here, or through the link reaching
    /// it, vouched for as the person's. Answers where its sessions went.
    /// Before it asks another node, `to` is given a seat on the quest
    /// where this node serves it as a worker ([`Self::seat_for_asked`]).
    /// A seat given so to a machine given nothing of the quest is
    /// taken back where that node's answer says no session of the
    /// quest is there ([`asked_nowhere`]), and left where one may be.
    /// The asks of one carry out at once share the seat, so the last
    /// of them answered settles it, on what they all found
    /// ([`AskingSeat`]); the refusal answered says what became of it
    /// ([`Self::seat_after`]).
    async fn carry_back(&self, quest: &str, to: &str) -> Reply {
        let (client, processes) = (self.client, self.processes.clone());
        tokio::task::spawn_blocking(move || {
            asker::persons_own(client, &processes, "carry a quest")
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))??;
        let sessions = self.lock().state.sessions();
        let from = crate::carry::runs_on(&sessions, quest)?;
        if from != self.machine {
            // Counted before the seat is looked at, so no ask of the
            // carry answered meanwhile takes back the seat this finds.
            let asked = self.asking_seat(quest, to);
            let seated = self.seat_for_asked(quest, &from, to).await?;
            let asking = self.tell_asking((quest, &from, to));
            let carried = self.asks.carry(&from, quest, to, true).await;
            if let Ok(Ok(Response::Carried(answer))) = &carried {
                let carry = (quest, &from[..], to);
                self.keep_asked_carry(&sessions, answer, carry).await;
            }
            self.asking_over(asking);
            let landed = !asked_nowhere(&carried, quest, (&from, to));
            let carried = carried.map_err(String::from).and_then(|reply| reply);
            let found = (seated, landed, carried.is_err());
            let seat = self.seat_after(asked, (quest, &from, to), found).await;
            return match (carried, seat) {
                (Err(why), Some(seat)) => Err(format!("{why}; {seat}")),
                (carried, _) => carried,
            };
        }
        let shares = self
            .shares
            .clone()
            .ok_or_else(|| format!("{} shares no quests, so it carries none", self.machine))?;
        let (node, here) = (self.node.clone(), self.machine.clone());
        let (quest, to) = (quest.to_owned(), to.to_owned());
        tokio::task::spawn_blocking(move || {
            through::for_the_person(node, (*shares).clone(), (&quest, &here, &to))
        })
        .await
        .map_err(|error| format!("its carry stopped: {error}"))?
        .map(Response::Carried)
    }

    /// Gives machine `to` a seat on `quest` before a carry of it there
    /// is asked of `from`'s node ([`through::seat_for_asked`]), where
    /// this node shares quests and knows `to` as another machine of
    /// the realm. One it doesn't know is given nothing, since nothing
    /// here says it is a worker: where the node asked knows it and
    /// carries there all the same, what a session wrote there stays
    /// there until the quest is given to it by hand. Answers whether
    /// a seat was given where `to` was given nothing of the quest.
    async fn seat_for_asked(&self, quest: &str, from: &str, to: &str) -> Result<bool, String> {
        let Some(shares) = self.shares.clone() else {
            return Ok(false);
        };
        let Some(there) = self.others().into_iter().find(|one| one.name == to) else {
            return Ok(false);
        };
        let asked = (quest.to_owned(), from.to_owned());
        tokio::task::spawn_blocking(move || {
            through::seat_for_asked(&shares, (&asked.0, &asked.1), &there)
        })
        .await
        .map_err(|error| format!("its seat couldn't be given: {error}"))?
    }

    /// Counts an ask of a carry of `quest` to `to` that this node is
    /// about to make among those of that carry out ([`AskingSeat`]).
    fn asking_seat(&self, quest: &str, to: &str) -> AskingSeat {
        let carry = (quest.to_owned(), to.to_owned());
        let seats = self.seats_asked.lock();
        let mut seats = seats.unwrap_or_else(std::sync::PoisonError::into_inner);
        seats.entry(carry.clone()).or_default().out += 1;
        drop(seats);
        AskingSeat {
            seats: Arc::clone(&self.seats_asked),
            carry,
            over: false,
        }
    }

    /// Counts `asked`, an ask of a carry of `quest` to `to` made of
    /// `from`'s node, as answered ([`AskingSeat::over`]): whether it
    /// gave `to` the seat, whether a session of the quest may be
    /// there, and whether it was refused or never answered. One that
    /// was has the seat taken back or left as the asks of the carry
    /// found between them ([`through::seat_after`]), and answers
    /// which for the person; none where no ask out with it gave a
    /// seat, or it answered as done. The last of them answered,
    /// refused or not, takes the carry's mark as asked away
    /// ([`through::settled`]), where one answered gave the seat.
    async fn seat_after(
        &self,
        asked: AskingSeat,
        (quest, from, to): (&str, &str, &str),
        (gave, landed, refused): (bool, bool, bool),
    ) -> Option<String> {
        let shares = self.shares.clone();
        let carry = (quest.to_owned(), from.to_owned(), to.to_owned());
        tokio::task::spawn_blocking(move || {
            asked.over(gave, landed, |owed| {
                let (owed, shares) = (owed?, shares?);
                through::settled(&shares, (&carry.0, &carry.1), &carry.2, (owed, refused))
            })
        })
        .await
        .unwrap_or_else(|error| {
            Some(format!(
                "{to}'s seat on {quest} is left as it stands: {error}"
            ))
        })
    }

    /// Tells, with this node's carries, of the carry of `quest` from
    /// the machine `from` to `to` that it is about to ask `from`'s node
    /// to make, until that ask is over ([`Self::asking_over`]): timed
    /// now, as the person's, naming no session, since which go is that
    /// node's to answer, and not left. What is given back takes the
    /// line out of what is told as it is dropped, so an ask dropped as
    /// it waits is told no more from the next telling, and one never
    /// answered is told for a day at most.
    /// It is in the store before the ask is sent, so each link that
    /// tells this node's carries has it to say while that node
    /// carries, which is before that node answers; nothing orders the
    /// two on a wire. It is kept in neither file of this node's
    /// carries: a node stopped as it waits has no answer to keep
    /// either, and what it last told stands in the store only until
    /// its first telling once it starts again.
    fn tell_asking(&self, (quest, from, to): (&str, &str, &str)) -> AskingCarry {
        let line = serde_json::json!({
            "at": jiff::Timestamp::now().to_string(), "by": "person",
            "quest": quest, "from": from, "to": to, "left": false,
        });
        let asking = self.carries_asking.lock();
        let mut asking = asking.unwrap_or_else(std::sync::PoisonError::into_inner);
        asking.push(line.clone());
        drop(asking);
        self.tell_carries();
        AskingCarry {
            asking: Arc::clone(&self.carries_asking),
            line,
        }
    }

    /// Tells no more of the carry this node was `asking`
    /// ([`Self::tell_asking`]), as the node it asked has answered or
    /// the link to it has ended, whatever the answer kept: the lines
    /// of what left, where it kept any, are told from before this.
    fn asking_over(&self, asking: AskingCarry) {
        drop(asking);
        self.tell_carries();
    }

    /// Where this node keeps the carries it asked other machines' nodes
    /// to make: beside those ordered from here and apart from them,
    /// since settling lets go of trees here by those alone.
    fn asked_carries(&self) -> PathBuf {
        self.carries.with_file_name("carries-asked.jsonl")
    }

    /// The carries this node asked other machines' nodes to make since
    /// `since`, newest first; none where their file can't be read, the
    /// log saying so once until it reads again.
    fn asked_carries_read(&self, since: jiff::Timestamp) -> Vec<kept::Kept> {
        let file = self.asked_carries();
        let unread = format!(
            "the carries asked of other machines in {} can't be read",
            file.display()
        );
        match kept::read(&file, since) {
            Ok(asked) => {
                self.unreadable.read_again(&unread);
                asked
            }
            Err(error) => {
                let why = format!("{unread}, so none of them is told: {error}");
                if self.unreadable.first(&why) {
                    said!("{why}");
                }
                Vec::new()
            }
        }
    }

    /// Keeps a line of each session `answer`, what `from`'s node
    /// answered to the carry of `quest` to `to` this node asked of it,
    /// says went, as [`kept::asked`] takes it from `sessions`, those
    /// this node saw as it asked, letting go of those kept over a day
    /// ago ([`kept::keep_asked`]), which waits on a lock and the disk
    /// and so is made off the node's loop; and tells of them with its
    /// own carries, as left. The node of the machine a session ran on is
    /// the only one to keep its carry otherwise, and a worker's link
    /// tells none, so without this nothing this node tells of says a
    /// session it had a room carry has moved.
    async fn keep_asked_carry(
        &self,
        sessions: &[Session],
        answer: &serde_json::Value,
        (quest, from, to): (&str, &str, &str),
    ) {
        let lines = kept::asked(sessions, answer, (quest, from, to), jiff::Timestamp::now());
        let from = from.escape_debug();
        let named = answer.get("sessions").and_then(serde_json::Value::as_array);
        let named = named.map_or(0, Vec::len);
        if lines.len() < named {
            // Counted, never named: the answer is that machine's word.
            said!(
                "{} of the {named} sessions {from} answered it carried of {quest} keep no \
                 line of their own here: one is kept, once however often it is named, \
                 only of a session named by its address that this node saw living there \
                 in that quest as it asked, alone under that address and held under an \
                 id, the one its presence names, and of the first {} an answer names",
                named - lines.len(),
                kept::ASKED_EACH
            );
        }
        if lines.is_empty() {
            return;
        }
        let file = self.asked_carries();
        let kept = tokio::task::spawn_blocking(move || {
            kept::keep_asked(&file, &lines, shown_since()).map_err(|error| error.to_string())
        });
        let kept = kept.await.map_err(|error| error.to_string());
        if let Err(error) = kept.and_then(|kept| kept) {
            said!(
                "the carry of {quest} asked of {from} can't be kept, so its sessions aren't \
                 known to have moved: {error}"
            );
        }
        self.tell_carries();
    }

    /// Puts what the person says into the inbox of the session going by
    /// `address`, on the one machine it runs on: here, or through the link
    /// reaching that machine. A parked session counts as running there,
    /// since it reads its inbox as it wakes, and the person's words are
    /// left for it before the node there wakes it. A talk's file is opened here first,
    /// so the replies carried back land where the person's launcher reads
    /// them. Where the ask came marked `proven`, a carry it says the
    /// person asks may be told on that word ([`Self::told_by_its_link`]),
    /// and then only to a session here, as the carry that tells it
    /// found it. The log says so once it is told, or that it wasn't:
    /// it is the one record that this node took a link's word for the
    /// person.
    async fn steer(&self, address: &str, said: &serde_json::Value, proven: bool) -> Reply {
        if self.told_by_its_link(said, proven).await? {
            let here = self.machine.clone();
            let told = self.steer_seen(address, said, Some(&here), true).await;
            // Quoted, since its asker names it.
            match &told {
                Ok(_) => said!(
                    "a carry of {address:?} is told as the person's: this machine's end of \
                     a link says its key proved the machine the person asked on"
                ),
                Err(why) => said!(
                    "a carry of {address:?}, taken as the person's on the word of this \
                     machine's end of a link, wasn't told: {why}"
                ),
            }
            return told;
        }
        self.steer_where(address, said, None).await
    }

    /// Whether `said` is told as the person's on the word of the link's
    /// end that asks it, which marked its ask `proven` or didn't: only a
    /// carry said to be the person's, only where no person works, where
    /// this node tells every asker an agent's and so refuses the carry
    /// the person asked of this machine from another, and only of an
    /// asker that speaks for a link ([`link_end::speaks_for_a_link`]),
    /// which no session or fenced process here is, where sessions run
    /// as an account of their own (`starts_apart`, the one clause of
    /// [`Self::opens_nothing`] a carry is held to, since it opens
    /// nothing of the fence's), so none of them opens this socket to
    /// say a link proved what it didn't. The mark is the request's
    /// own, never a word inside what is said, which a session could be
    /// handed to pass on, and it carries nothing but where the carry
    /// goes: the person's words stay their own login's to say. And
    /// only a carry home ([`Self::carried_home`]), since a session
    /// carried to a room isn't shown to start there. Anything else is
    /// judged as it was ([`Self::steer_where`]).
    ///
    /// # Errors
    ///
    /// When such a carry isn't believed, as [`asker::may_say`] refuses
    /// it, saying besides whether it came marked, and which of these
    /// its mark missed.
    async fn told_by_its_link(
        &self,
        said: &serde_json::Value,
        proven: bool,
    ) -> Result<bool, String> {
        let act = said.get("act").and_then(serde_json::Value::as_str);
        let persons_carry = act == Some("carry") && steer::claims_the_person(said);
        if !persons_carry || !self.processes.is_unattended() {
            return Ok(false);
        }
        // An asker that can't be judged speaks for no link, and is
        // refused below as any other.
        let speaks = proven
            && self.judged_charging().await.is_ok_and(|(_, claims, _)| {
                let (client, began) = (self.client, self.client_started);
                link_end::speaks_for_a_link(client, began, &claims, &self.processes)
            });
        let bare = said.as_object().is_some_and(|fields| {
            (fields.keys()).all(|word| matches!(word.as_str(), "act" | "to" | "from"))
        });
        let home = self.carried_home(said);
        let missed = [
            (speaks, "of a link's end, and this asker isn't told as one"),
            (
                self.starts_apart,
                "where sessions run as an account of their own, and this machine's run as \
                 its node's",
            ),
            (bare, "of a carry that says where it goes and no more"),
            (
                home.is_some(),
                "of a carry bound for the machine that made this one, as its record names \
                 it, since a session carried to a room isn't shown to start there yet",
            ),
            (
                home == Some(true),
                "of a carry bound for a machine that says a person works there, and the \
                 one that made this one doesn't say so",
            ),
        ]
        .into_iter()
        .find_map(|(holds, only)| (!holds).then_some(only));
        let marked = match missed {
            _ if !proven => {
                "it came with no mark that a link proved the person asked it".to_owned()
            }
            Some(only) => {
                format!("it came marked as proven by a link, which is believed only {only}")
            }
            None => return Ok(true),
        };
        // Where no person works every asker claiming the person is
        // refused here; were one ever taken, it is judged as it was.
        match self.may_say(said).await {
            Ok(_) => Ok(false),
            Err(why) => Err(format!("{why}; {marked}")),
        }
    }

    /// Whether the carry `said` is bound for the machine that made this
    /// one, as its `made-by` record names it ([`Places::maker`]), and
    /// whether that machine says a person works there; nothing where it
    /// is bound anywhere else, or no such record is kept or read. A
    /// room reads a room beside it as a machine of the person's own,
    /// and each says what it will of who works there, so only the
    /// record of its making tells this one which machine is home.
    fn carried_home(&self, said: &serde_json::Value) -> Option<bool> {
        self.is_home(said.get("to").and_then(serde_json::Value::as_str)?)
    }

    /// As [`Self::carried_home`], of the machine `to`. Where no
    /// person works a record kept on the first word of an end that
    /// said it made this machine ([`Places::maker_said_first`]) names
    /// no home, nor does one whose mark can't be looked for: a room
    /// beside this one says that word as readily as its maker, and
    /// home is where a carry is told and arrives as the person's.
    fn is_home(&self, to: &str) -> Option<bool> {
        let places = self.shares.as_ref()?;
        let maker = places.maker().ok().flatten()?;
        // Read after the record, which is put in place after its mark.
        if self.processes.is_unattended() && !matches!(places.maker_said_first(), Ok(false)) {
            return None;
        }
        (maker == to).then(|| {
            (self.store.machines().iter())
                .any(|one| one.name == maker && one.attended == facts::Attended::ByAPerson)
        })
    }

    /// Whether who asks was seen to be the person's own login, where
    /// `said` claims the person ([`asker::may_say`]).
    async fn may_say(&self, said: &serde_json::Value) -> Result<bool, String> {
        // A Mac's `ps` takes tens of milliseconds, too long to hold the
        // node's other work up for.
        let (client, processes, asked) = (self.client, self.processes.clone(), said.clone());
        tokio::task::spawn_blocking(move || asker::may_say(client, &processes, &asked))
            .await
            .map_err(|error| format!("who asks couldn't be told: {error}"))?
    }

    /// Steers as [`Self::steer`] does, but where `only` names a machine,
    /// only into the inbox `address` has there, and only while a session
    /// goes by `address` there, whoever else goes by it elsewhere: once
    /// none does, it is refused, as what is said was meant for `only`
    /// alone. A carry is routed by its own rules, which `only` binds
    /// none of.
    async fn steer_where(
        &self,
        address: &str,
        said: &serde_json::Value,
        only: Option<&str>,
    ) -> Reply {
        match said.get("act").and_then(serde_json::Value::as_str) {
            Some(ordered::ACT) => return self.ordered_carry(address, said).await,
            Some(ordered::ITSELF) => return self.own_carry(address, said).await,
            _ => {}
        }
        let checked = self.may_say(said).await?;
        self.steer_seen(address, said, only, checked).await
    }

    /// Steers as [`Self::steer_where`] does what isn't a carry of the
    /// node's own routing, once who asks is judged: `checked` where the
    /// node saw the person's own login ask, or took a link's end's word
    /// that the person did ([`Self::told_by_its_link`]).
    async fn steer_seen(
        &self,
        address: &str,
        said: &serde_json::Value,
        only: Option<&str>,
        checked: bool,
    ) -> Reply {
        let mut steer = Steer::new(address, said)?;
        steer.checked = checked;
        // The person's words and acts are kept, and go with a talk, so
        // whether they were taken up and answered is its session's own
        // word; a park, which carries nothing else, is kept without one.
        let person = steer::claims_the_person(said) && !steer.only_wakes();
        if person && steer.may_talk() && steer.talk().is_none() {
            steer.body.insert("id".to_owned(), words::talk_id().into());
        }
        let address = steer.address.clone();
        // The markers and the holders' folders are read only where a
        // session here neither runs nor is parked by its presence, and
        // then once, to say where it runs; the wake reads its own look,
        // after the inbox and the carry are written ([`Self::steer_here`]).
        let looked = std::cell::OnceCell::new();
        let sessions: Vec<Session> = self
            .lock()
            .state
            .sessions()
            .into_iter()
            .filter(|session| session.address.eq_ignore_ascii_case(&address))
            .collect();
        let mut running: Vec<String> = sessions
            .iter()
            .filter(|session| {
                matches!(session.state, SessionState::Busy | SessionState::Idle)
                    || parked_presence(session)
                    || (session.machine == self.machine
                        && Self::marked_wake(
                            session,
                            &looked.get_or_init(|| self.looked(&sessions)).marked,
                        )
                        .is_some())
            })
            .map(|session| session.machine.clone())
            .collect();
        running.sort();
        running.dedup();
        let machine = steered_to(&address, &running, only, &sessions)?;
        // Only what a session elsewhere answers lands in its talk here,
        // so its words still go to it; one here is told nothing, since
        // the person would never see it take them up.
        let unopened = steer
            .talk()
            .and_then(|talk| steer::open_talk(&self.steers, &address, talk).err());
        if machine != self.machine {
            // The far end of a link puts a steer in the inbox there but
            // wakes nothing, so a wake carried would only be left unread.
            if steer.only_wakes() {
                return Err(format!(
                    "{address} runs on {machine}, and a wake reaches only here"
                ));
            }
            let steered = self.asks.steer(&machine, steer.clone()).await;
            if matches!(steered, Ok(Response::Steered { .. })) {
                // Said only once it is told, so the log never speaks of
                // an answer to words that didn't arrive.
                self.keep_told(&steer, &machine, unopened, person);
            }
            return steered;
        }
        if let Some(error) = unopened {
            return Err(format!("its talk didn't open here: {error}"));
        }
        self.keep_persons_carry(&steer, &sessions)?;
        self.steer_here(&steer, &sessions)?;
        self.keep_told(&steer, &machine, None, person);
        Ok(Response::Steered {
            machine,
            by: None,
            carries_on: false,
            carries_with: false,
        })
    }

    /// Ends the session held as `held` for good, on the one machine
    /// holding it: here, or through the link reaching that machine. The
    /// person's own login ends any, here or across a link. A session ends
    /// one only here, where both run, and only once this node's record of
    /// orchestrations proves it orchestrates the held one's quest, as an
    /// ordered carry is proved; a presence naming its orchestrator proves
    /// nothing, since a session writes its own. A session also ends the
    /// hold it runs in, where the kernel shows it asking from below that
    /// hold's program. The cell this node's book names as having asked the
    /// start ends it too, as its starter, as it ends one that landed on
    /// another machine ([`Self::end_away`]). Its presence leaves the
    /// sessions as its program's
    /// ends, and its hold's record goes with its holder. Where the cell
    /// this node's book names as the hold's starter has ended, its end
    /// passes to that cell's orchestrator, saying what of its tree in
    /// `tree` ([`Self::orphaned`]).
    async fn end(&self, held: &str, tree: Option<hold::end::Tree>) -> Reply {
        let (asker, asking) = self.ender().await?;
        let sessions = self.lock().state.sessions();
        let folder = self.held.clone();
        let holds = hold::held(&folder);
        if holds.iter().any(|one| one.id == held) {
            let mut ender = asker.to_string();
            if let (hold::end::Asker::Session(address), Some(asking)) = (&asker, &asking) {
                let its_own = self
                    .client
                    .is_some_and(|pid| runs_in(&holds, held, pid, &self.processes).is_ok());
                // A hold whose program parked before any session ran is
                // held by no session and for no quest, so nothing could
                // prove an orchestrator of it: its starter ends it, by
                // the book, as it would on another machine.
                let started = !its_own && self.started_here(held, address, &sessions);
                let proved = if its_own || started {
                    Ok(())
                } else {
                    self.orchestrates_held(held, address, asking, &sessions)
                        .await
                };
                if started {
                    ender = format!("{address}, whose start it is");
                }
                if let Err(why) = proved {
                    let known = ordered::Known {
                        session: asking,
                        address,
                    };
                    let starting = (held, &self.machine[..]);
                    // Its own word opens a refusal of the orphan's end,
                    // so a sweep still tells it apart, and why the
                    // asker's own orchestration wasn't proved follows.
                    let Some(orphaned) = self
                        .orphaned(starting, known, tree, &sessions)
                        .await
                        .map_err(|orphan| {
                            said!(
                                "{address} asked to end {held:?} as an orphan's, refused: {}",
                                orphan.escape_debug()
                            );
                            format!("{orphan} (and {why})")
                        })?
                    else {
                        return Err(why);
                    };
                    // Judged on the sessions as they stand past the
                    // records' reads above.
                    if let Err(why) = self.orphan_barred_here(held, &orphaned).await {
                        said!(
                            "asked to end {held:?} for {orphaned}, refused: {}",
                            why.escape_debug()
                        );
                        return Err(why);
                    }
                    ender = orphaned.to_string();
                }
            }
            let id = held.to_owned();
            let ending =
                tokio::task::spawn_blocking(move || hold::end::end(&folder, &id, hold::end::GRACE))
                    .await
                    .map_err(|error| format!("its end stopped: {error}"))?
                    .map_err(|error| format!("{held} didn't end: {error}"))?;
            said!("ended {held}, held here, for {ender}");
            return Ok(Response::Ended {
                machine: self.machine.clone(),
                held: held.to_owned(),
                ending,
            });
        }
        self.end_away(held, asker, (asking.as_deref(), tree), &sessions)
            .await
    }

    /// Why the end of `held` here, passed from the starter `orphaned`
    /// names as it has ended, isn't taken, if it isn't
    /// ([`orphan_barred`]). Its lane's jobs are read apart from the
    /// node's thread ([`Self::waiting_here_apart`]), between two looks
    /// at the sessions: the earlier as the node last judged them,
    /// taken before the jobs are read, the later of a judgement begun
    /// once they were ([`Self::judged_anew`]), which decides the end.
    /// A session held as `held` that came between the looks, or stands
    /// at the later otherwise than at the earlier ([`idle::turned`]),
    /// bars the end as at work, to be asked again: what it took up
    /// meanwhile the jobs' read may have missed. A presence that says
    /// when it last `changed` is told by that, held to this node's
    /// clock, and not by a beat of it. So a turn the node
    /// judged while the jobs were read bars it, and one the store was
    /// told of that no judgement had taken up; one the store's watch
    /// hasn't told it of by the later look may still be missed. A
    /// judgement that doesn't end within [`ORPHAN_JUDGED_WITHIN`] bars
    /// it too, as what the sessions do can't then be told.
    async fn orphan_barred_here(
        &self,
        held: &str,
        orphaned: &hold::end::Orphaned,
    ) -> Result<(), String> {
        let (machine, ender) = (&self.machine[..], &orphaned.ender);
        let before = self.lock().state.sessions();
        let working = self.waiting_here_apart(jiff::Timestamp::now()).await;
        if !self.judged_anew(ORPHAN_JUDGED_WITHIN).await {
            return Err(format!(
                "{ORPHAN_UNREACHABLE} the sessions on {machine} weren't judged again within \
                 {} s of {held}'s jobs being read, so whether a lane of it turned meanwhile \
                 can't be told, and it isn't ended for {ender}; ask again",
                ORPHAN_JUDGED_WITHIN.as_secs()
            ));
        }
        let now = self.lock().state.sessions();
        let inboxes = (self.steers.as_path(), working.as_ref());
        orphan_barred((held, machine), orphaned, &now, inboxes)?;
        let at = jiff::Timestamp::now();
        idle::turned(&before, &now, (held, machine), at).map_or(Ok(()), |turned| {
            Err(format!(
                "{ORPHAN_BUSY} {} came or changed in {held} since {machine} judged its \
                 sessions before reading its jobs, so it isn't ended for {ender}; ask again",
                turned.address
            ))
        })
    }

    /// Whether this node's book names `address` as the cell that asked
    /// the start held here as `held`: an agent's, since the book names no
    /// starter of the person's start, and no hold two of `sessions`
    /// claim, since the book can't say which of them it started.
    fn started_here(&self, held: &str, address: &str, sessions: &[Session]) -> bool {
        self.starts
            .starters()
            .but_shared(claims(sessions))
            .of(&self.machine, held)
            .is_some_and(|starter| starter.eq_ignore_ascii_case(address))
    }

    /// Ends the session held here as `held` for good, as the node of the
    /// linked machine `from` asks for `cell`, whose start that node's book
    /// says it is: only from this node's own process or the person's, as
    /// a link's end is, and only where this node's book let the start go
    /// ahead as relayed from `from` and landed here: an agent's, or the
    /// person's over a link its key proved, as [`Self::relayed_start`]
    /// books it, so no machine ends a start asked here, another
    /// machine's, or one relayed over a link no key proved (ISXEG8,
    /// 3305003f). It ends as the person's own end does, and each is said,
    /// with its hold, cell and relaying machine. Where `orphaned` says the
    /// cell has ended and its orchestrator asks in its place, it ends only
    /// as [`Self::orphan_barred_here`] lets it, and its quest and the
    /// orchestrator's word on its tree are said too.
    async fn end_start(
        &self,
        held: &str,
        from: &str,
        cell: &str,
        orphaned: Option<&hold::end::Orphaned>,
    ) -> Reply {
        let (by, _) = self.judged().await?;
        // Taken from the asker a start is booked relayed from
        // ([`Self::relayed_start`]): on a machine no person works on that
        // is any asker, since its sessions ask on the worker socket and
        // only the node's own account reaches this one, as the link's
        // end does; where they run as that account they may signal any
        // hold themselves, so taking their ask gains them nothing. Where a
        // person works, the node's own process and the person's login are
        // taken, as a link's end is, and a start one of them relayed is
        // found below only where a link's key proved the machine it was
        // booked from.
        if !(self.processes.is_unattended() || asker::relays(self.client, by)) {
            said!("{from:?} asked to end {held:?} for {cell:?}, refused: asked by {by}");
            return Err(format!(
                "{} takes a starter's end only where no person works, as from a link's end, \
                 and a person works here, so this asker, judged {by}, isn't taken",
                self.machine
            ));
        }
        let relayed = self.starts.relayed_from(held, &self.machine);
        if relayed.as_deref() != Some(from) {
            said!("{from:?} asked to end {held:?} for {cell:?}, refused: not its start");
            return Err(format!(
                "{} ends {held} for its starter only where it took it as a start \
                 relayed from {from}, and its book says no such start landed as it",
                self.machine
            ));
        }
        if let Some(orphaned) = orphaned {
            // The book here names no starter of a relayed start, since the
            // link's end asked for it, so who started it is the relaying
            // node's word, as for any end of its start above; but this
            // node sees its own sessions afresh, so a starter standing
            // here bars it.
            if let Err(why) = self.orphan_barred_here(held, orphaned).await {
                said!(
                    "{from:?} asked to end {held:?} for {orphaned}, refused: {}",
                    why.escape_debug()
                );
                return Err(why);
            }
        }
        let folder = self.held.clone();
        let id = held.to_owned();
        let ending =
            tokio::task::spawn_blocking(move || hold::end::end(&folder, &id, hold::end::GRACE))
                .await
                .map_err(|error| format!("its end stopped: {error}"))?
                .map_err(|error| {
                    said!("{from:?} asked to end {held:?} for {cell:?}, failed: {error}");
                    format!("{held} didn't end: {error}")
                })?;
        match orphaned {
            Some(orphaned) => {
                said!("ended {held:?}, held here, for {orphaned}, whose start {from:?} relayed");
            }
            None => {
                said!("ended {held:?}, held here, for {cell:?}, whose start {from:?} relayed");
            }
        }
        Ok(Response::Ended {
            machine: self.machine.clone(),
            held: held.to_owned(),
            ending,
        })
    }

    /// Proves `address`, asking from its session `asking`, orchestrates the
    /// session held here as `held`, by its ordered carry or the quests it
    /// ended, so an agent ends only a hold it orchestrates.
    async fn orchestrates_held(
        &self,
        held: &str,
        address: &str,
        asking: &str,
        sessions: &[Session],
    ) -> Result<(), String> {
        let target = sessions
            .iter()
            .find(|session| {
                session.machine == self.machine && session.held.as_deref() == Some(held)
            })
            .ok_or_else(|| {
                format!(
                    "no session here runs in {held}, so {address} isn't proved to \
                             orchestrate it: only the person ends it"
                )
            })?;
        let session = target
            .presence
            .get("session")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(&target.id);
        let asking_known = ordered::Known {
            session: asking,
            address,
        };
        let carried = ordered::Known {
            session,
            address: &target.address,
        };
        let mut open = self.records_of("quest");
        open.retain(ordered::open);
        let proved = if ordered::holds(session, &open) {
            self.ordered_by(asking_known, carried, sessions)
                .await
                .map(|_| ())
        } else {
            self.orchestrated_ended(asking_known, carried, &open, sessions)
                .await
        };
        proved.map_err(|why| {
            format!(
                "{address} isn't proved to orchestrate the session held as {held}, \
                             so it can't end it: {why}"
            )
        })
    }

    /// Ends `held`, held on no machine here, where a presence shows it or
    /// else where this node's book says it started it. A session asking,
    /// by its id in `asking`, that isn't the start's starter by the book
    /// ends it only where that starter has ended and it orchestrated the
    /// starter, saying what of its tree in `tree` ([`Self::orphaned`]).
    async fn end_away(
        &self,
        held: &str,
        asker: hold::end::Asker,
        (asking, tree): (Option<&str>, Option<hold::end::Tree>),
        sessions: &[Session],
    ) -> Reply {
        let mut machines: Vec<&str> = sessions
            .iter()
            .filter(|session| {
                session.machine != self.machine && session.held.as_deref() == Some(held)
            })
            .map(|session| session.machine.as_str())
            .collect();
        machines.sort_unstable();
        machines.dedup();
        // A hold no session runs in, as one whose pi quit, is shown by no
        // presence, so its end goes where this node's book says it
        // started it, which judges it there.
        let started = self.starts.landed_on(held);
        let mut by_book = false;
        if machines.is_empty()
            && let Some(machine) = started.as_deref().filter(|on| *on != self.machine)
        {
            machines.push(machine);
            by_book = true;
        }
        match machines.as_slice() {
            [] => Err(format!(
                "nothing is held as {held} here, nor on any machine in reach"
            )),
            // The book keeps every start it made, ended or not, so what
            // the machine answers is said as about where it started it,
            // which may hold it no longer.
            [machine] if by_book && matches!(asker, hold::end::Asker::Person) => {
                self.asks.end(machine, held, asker).await.map_err(|why| {
                    format!("{held} was started on {machine}, by this node's book: {why}")
                })
            }
            [machine] => match asker {
                hold::end::Asker::Person => self.asks.end(machine, held, asker).await,
                // The cell this node's book names as the start's own, as
                // proved asking here, ends it where it went, and the
                // machine holding it takes that only where it booked the
                // start as relayed from here. The book names no starter of
                // the person's start, so no cell ends one of theirs.
                hold::end::Asker::Session(address)
                    if self.starts.starters().of(machine, held) == Some(address.as_str()) =>
                {
                    said!("asking {machine} to end {held}, for {address}, whose start it is");
                    let as_starter = hold::end::Asker::Starter(address);
                    self.asks.end(machine, held, as_starter).await
                }
                hold::end::Asker::Session(address) => {
                    let refused = format!(
                        "{held} {} {machine}, and {address} didn't start it through this node, \
                         whose book names who did, nor is its end proved where both run: only \
                         the person or its starter ends it from here",
                        if by_book {
                            "was started, by this node's book, on"
                        } else {
                            "is held on"
                        }
                    );
                    let Some(asking) = asking else {
                        return Err(refused);
                    };
                    let known = ordered::Known {
                        session: asking,
                        address: &address,
                    };
                    let Some(orphaned) = self
                        .orphaned((held, machine), known, tree, sessions)
                        .await
                        .map_err(|orphan| format!("{orphan} (and {refused})"))?
                    else {
                        return Err(refused);
                    };
                    said!("asking {machine} to end {held}, for {orphaned}");
                    let ending = hold::end::Asker::Orphaned(orphaned);
                    self.asks.end(machine, held, ending).await
                }
                hold::end::Asker::Starter(address)
                | hold::end::Asker::Orphaned(hold::end::Orphaned { ender: address, .. }) => {
                    Err(format!(
                        "{held} is held on {machine}, and {address}'s end as its starter is \
                         judged only by the node that started it"
                    ))
                }
            },
            many => Err(format!(
                "{held} is held on {}, so it isn't ended",
                many.join(" and ")
            )),
        }
    }

    /// The end of `held`, which this node's book says a cell other than
    /// `asking` started on `machine`, passed to `asking` as that cell has
    /// ended, with the quest its work returns to and `tree`, what
    /// `asking` says of its tree. None where the book names no starter,
    /// or none alone, as for a hold two living sessions claim; names the
    /// asker; or names one standing on any machine by any address it
    /// goes by, or as a session its open quest attaches, since a session
    /// carried to another machine runs there under a new address; the
    /// end is then judged as ever. Refused
    /// where a session going by the starter is on a machine out of reach,
    /// since whether it has ended can't then be told; and where the
    /// starter has ended but `asking` isn't proved its own orchestrator
    /// ([`Self::orchestrated_starter`]), or says nothing of its tree.
    async fn orphaned(
        &self,
        (held, machine): (&str, &str),
        asking: ordered::Known<'_>,
        tree: Option<hold::end::Tree>,
        sessions: &[Session],
    ) -> Result<Option<hold::end::Orphaned>, String> {
        let starters = self.starts.starters().but_shared(claims(sessions));
        let Some(starter) = starters.of(machine, held).map(str::to_owned) else {
            return Ok(None);
        };
        let starter = starter.to_ascii_uppercase();
        let is_starter = |address: &str| address.eq_ignore_ascii_case(&starter);
        let mut open = self.records_of("quest");
        open.retain(ordered::open);
        let its_quests = ordered::all_going_by(&starter, &open);
        // The starter's own, by any address it goes by, or as a session
        // its open quest attaches under the address it was carried to.
        let its_own = |session: &Session| {
            session.goes_by(&starter)
                || its_quests
                    .iter()
                    .any(|quest| ordered::attached(quest, session_id(session)))
        };
        let standing = sessions
            .iter()
            .any(|session| stands(session) && its_own(session))
            || self
                .standing_addressed(sessions)
                .values()
                .flatten()
                .any(|address| is_starter(address));
        if is_starter(asking.address) || standing {
            return Ok(None);
        }
        // Proved first, so only its orchestrator hears that it must wait.
        let hypha = self
            .orchestrated_starter(&starter, asking, sessions)
            .await
            .map_err(|why| format!("{starter}, which started {held}, has ended, and {why}"))?;
        starter_in_sight((&starter, held), sessions, its_own)?;
        let ender = asking.address.to_ascii_uppercase();
        let tree = tree.ok_or_else(|| {
            format!(
                "{ORPHAN_NO_WORD} {starter}, which started {held}, has ended, so {ender} ends it \
                 as its orchestrator only saying how its tree stands: --tree \
                 handed-back|pushed|clean|drop"
            )
        })?;
        Ok(Some(hold::end::Orphaned {
            starter,
            ender,
            hypha,
            tree,
        }))
    }

    /// The quest the ended cell `starter` worked on, the one whose id ends
    /// in its address, where `asking` orchestrated it itself, each source
    /// checking the others as an ordered carry is proved. While the quest
    /// is open, this node's record of orchestrations must name `asking`
    /// as the first orchestrator above it, never one higher, and the
    /// quests' record must name that same orchestrator; once it ended,
    /// the harness's record of ended quests names the orchestrator. Either
    /// way `asking` must be that orchestrator itself
    /// ([`Self::is_orchestrator`]). Never as the asker says. Refused where
    /// more than one open quest goes by `starter`, since which is its own
    /// can't be told.
    async fn orchestrated_starter(
        &self,
        starter: &str,
        asking: ordered::Known<'_>,
        sessions: &[Session],
    ) -> Result<String, String> {
        let mut open = self.records_of("quest");
        open.retain(ordered::open);
        let record = self.orchestrations_standing(sessions).await?;
        let asker = asking.address;
        match ordered::all_going_by(starter, &open).as_slice() {
            [quest] => {
                let hypha = ordered::id(quest).to_owned();
                let order = record.chain(&hypha, asking).map_err(|_| {
                    format!(
                        "this node's record of orchestrations doesn't lead from {hypha} to {asker}"
                    )
                })?;
                match order.chain.as_slice() {
                    [_] => {}
                    [first, ..] => {
                        return Err(format!(
                            "{hypha} is orchestrated by {}, which ends it in {starter}'s place, \
                             not {asker} above it",
                            first.orchestrator
                        ));
                    }
                    [] => return Err(format!("no orchestrator of {hypha} is known")),
                }
                let named = quest
                    .get("orchestrator")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if !named.eq_ignore_ascii_case(&order.by) {
                    return Err(format!(
                        "this node's record of orchestrations says {} orchestrates {hypha}, but \
                         the quests' record says {}, so who ends it in {starter}'s place isn't \
                         believed",
                        order.by,
                        if named.is_empty() { "no one" } else { named }
                    ));
                }
                self.is_orchestrator(named, asking, (&open, &record), sessions)
                    .map_err(|why| format!("{hypha} is orchestrated by {named}, and {why}"))?;
                return Ok(hypha);
            }
            [] => {}
            many => {
                let ids: Vec<&str> = many.iter().map(|quest| ordered::id(quest)).collect();
                return Err(format!(
                    "{} all go by {starter}, so which is its own, and who orchestrates it, \
                     can't be told",
                    ids.join(" and ")
                ));
            }
        }
        let ended = self.records_of("ended-quest");
        let quest = match ordered::all_going_by(starter, &ended).as_slice() {
            [quest] => *quest,
            [] => {
                return Err(format!(
                    "no quest's record, open or ended, goes by {starter}, so its orchestrator \
                     can't be told"
                ));
            }
            many => {
                let ids: Vec<&str> = many.iter().map(|quest| ordered::id(quest)).collect();
                return Err(format!(
                    "no open quest goes by {starter}, and the ended {} all do, so which was \
                     its own, and who orchestrated it, can't be told",
                    ids.join(" and ")
                ));
            }
        };
        let hypha = ordered::id(quest).to_owned();
        let orchestrator = quest
            .get("orchestrator")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{hypha} ended naming no orchestrator"))?;
        self.is_orchestrator(orchestrator, asking, (&open, &record), sessions)
            .map_err(|why| format!("{hypha} ended orchestrated by {orchestrator}, and {why}"))?;
        Ok(hypha)
    }

    /// Whether `asking` is the orchestrator `orchestrator` itself, by
    /// every source that can say: `record`, this node's record of
    /// orchestrations, must say its session goes by `orchestrator` and
    /// heads the one quest among `open` going by it, whose record must
    /// attach that session; and the mesh must put that session in
    /// `orchestrator`'s group, as `sessions` here say. A session's claim
    /// to the record alone proves nothing, since any session makes one.
    fn is_orchestrator(
        &self,
        orchestrator: &str,
        asking: ordered::Known<'_>,
        (open, record): (&[serde_json::Value], &chain::Orchestrations),
        sessions: &[Session],
    ) -> Result<(), String> {
        let asker = asking.address;
        let heading = ordered::going_by(orchestrator, open)
            .map_err(|why| format!("{why}, so {orchestrator}'s own quest can't be told"))?;
        heads_as(orchestrator, asking, heading, record)?;
        let group = format!("#orchestration/{}", orchestrator.to_ascii_lowercase());
        if !grouped(sessions, &self.machine)
            .get(asking.session)
            .is_some_and(|groups| groups.contains(&group))
        {
            return Err(format!(
                "the mesh doesn't put {asker}'s asking session in {group}"
            ));
        }
        Ok(())
    }

    /// Who asks an end: the person, where their own login asks, else the
    /// session asking, by its address here, with its id.
    async fn ender(&self) -> Result<(hold::end::Asker, Option<String>), String> {
        let (client, processes) = (self.client, self.processes.clone());
        let person = tokio::task::spawn_blocking(move || {
            asker::persons_own(client, &processes, "end a held session as the person")
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))?;
        if person.is_ok() {
            return Ok((hold::end::Asker::Person, None));
        }
        let session = self.asking_session().await.map_err(|why| {
            format!(
                "only the person, the session a hold runs, its orchestrator or its starter \
                 ends a hold, and none asks: {why}"
            )
        })?;
        let sessions = self.lock().state.sessions();
        let address = self.address_of(&sessions, &session).to_owned();
        Ok((hold::end::Asker::Session(address), Some(session)))
    }

    /// Keeps a carry the person's own login asks of a session here, as an
    /// ordered one is kept, so the person sees it with the rest and the
    /// trees it leaves here are let go once it arrives: by the person, as
    /// this node saw who asked, never as the asker says, and with no why.
    /// It keeps the fence its session runs in as it is told
    /// ([`Self::carried_in`]), which its arrival then declares whether or
    /// not the session has ended by then. Its quest is the one the
    /// quests' record the node serves holds its session in, as an ordered
    /// carry's is, never the quest its presence claims. A carry to no
    /// other machine, or of a session no quest's record holds running
    /// here, is carried with nothing kept, since nothing settles a carry
    /// without its quest, and the log says why. Where it proved the
    /// person asks, the node remembers the fence of each session told
    /// so all the same, line or none ([`Self::remember_fences`]), so
    /// the start that brings one back declares what the ask before the
    /// carry judged. An asker it couldn't read has nothing remembered,
    /// as it has no line kept, and its arrival is strict once gone.
    fn keep_persons_carry(&self, steer: &Steer, sessions: &[Session]) -> Result<(), String> {
        let carries = steer.body.get("act").and_then(serde_json::Value::as_str) == Some("carry");
        if !carries {
            return Ok(());
        }
        if steer.checked {
            self.remember_fences(sessions);
        }
        let unkept = |why: &str| {
            said!(
                "a carry of {} asked as the person keeps no line, so nothing lets go of the \
                 trees it leaves here: {why}",
                steer.address
            );
            Ok(())
        };
        if !steer.checked {
            let said = serde_json::Value::Object(steer.body.clone());
            if !steer::claims_the_person(&said) {
                return Ok(());
            }
            return unkept("the process asking couldn't be told as the person's own login");
        }
        let to = steer.body.get("to").and_then(serde_json::Value::as_str);
        // A carry here is no carry, and settling it would let go of the
        // trees the session still works in.
        let Some(to) = to.filter(|to| *to != self.machine) else {
            return unkept("it names no other machine to go to");
        };
        let quests = self.served_quests();
        let Some((session, known, quest)) = self.kept_of_a_tell(sessions, &quests) else {
            return unkept("no quest's record holds a session of it running here");
        };
        let fence = self.carried_in(Some(session));
        let kept = serde_json::json!({
            "at": jiff::Timestamp::now().to_string(),
            "by": "person",
            "session": known.session,
            "address": known.address,
            "quest": quest,
            "from": self.machine,
            "to": to,
            // What the start bringing it back declares at least
            // ([`Self::brought_back_declaring`]).
            "fence": fence,
        });
        ordered::keep(&self.carries, &kept)
            .map_err(|error| format!("the carry couldn't be kept, so it isn't carried: {error}"))?;
        self.said.sessions_said();
        self.tell_carries();
        Ok(())
    }

    /// The quests' records the node serves, as a carry's quest is read
    /// of them; none where they can't be read.
    fn served_quests(&self) -> Vec<serde_json::Value> {
        self.served
            .records("quest")
            .map(|records| records.into_values().collect())
            .unwrap_or_default()
    }

    /// The session a carry told to the address `sessions` go by keeps
    /// a line of, with the quest it is kept in: the first of them told
    /// here that one quest's record holds, one line a tell however
    /// many go by that address.
    fn kept_of_a_tell<'a>(
        &self,
        sessions: &'a [Session],
        quests: &[serde_json::Value],
    ) -> Option<(&'a Session, ordered::Known<'a>, String)> {
        (sessions.iter())
            .filter(|session| self.told_here(session))
            .find_map(|session| {
                let (known, quest) = recorded_quest(session, quests)?;
                Some((session, known, quest))
            })
    }

    /// Whether a carry told now would keep the line
    /// [`Self::told_home_as_the_persons`] finds of `arrives`, as
    /// [`Self::keep_persons_carry`] keeps it. A carry tells each
    /// session here whose presence names its quest, by its address,
    /// and each tell keeps one line ([`Self::kept_of_a_tell`]): so
    /// some session told here names the quest `arrives` in, and the
    /// line a tell of its address keeps is of the session arriving,
    /// in that quest. A quest's own trees are held to any such line.
    fn tell_would_keep_the_persons(&self, arrives: &crate::carry::Arrives<'_>) -> bool {
        let own = arrives.session == arrives.quest;
        let quests = self.served_quests();
        let sessions = self.lock().state.sessions();
        let mut found = sessions.iter().filter(|session| {
            self.told_here(session) && session.quest.as_deref() == Some(arrives.quest)
        });
        found.any(|told| {
            let by_its_address: Vec<Session> = (sessions.iter())
                .filter(|one| one.address.eq_ignore_ascii_case(&told.address))
                .cloned()
                .collect();
            (self.kept_of_a_tell(&by_its_address, &quests)).is_some_and(|(_, known, quest)| {
                (own || known.session == arrives.session) && quest == arrives.quest
            })
        })
    }

    /// Whether `session` runs here, or is parked here by its presence,
    /// so a carry told its address is told it.
    fn told_here(&self, session: &Session) -> bool {
        session.machine == self.machine
            && (matches!(session.state, SessionState::Busy | SessionState::Idle)
                || parked_presence(session))
    }

    /// Remembers, for as long as this node runs, the fence each of
    /// `sessions` running here runs in as a carry is told it as the
    /// person ([`Self::carried_in`]): the node's own reading, never a
    /// word of the asker's. Its arrival declares that fence whether or
    /// not a line is kept for the carry and however soon the session
    /// has gone ([`Self::told_fence_of`]). What was remembered longer
    /// ago than a kept carry is looked at is forgotten, and isn't read.
    fn remember_fences(&self, sessions: &[Session]) {
        let now = jiff::Timestamp::now();
        let mut told = self
            .carried_fences
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        told.retain(|_, (at, _)| now.duration_since(*at) < settle::LOOKED_FOR);
        for session in sessions.iter().filter(|one| self.told_here(one)) {
            if let Some(id) = crate::carry::session_id(session) {
                told.insert(id.to_owned(), (now, self.carried_in(Some(session))));
            }
        }
    }

    /// The id of the session this connection's client asks for. Each
    /// session here claims its owner in its own presence, which proves
    /// nothing until the kernel and its host back it. They are read from
    /// the store, where each presence is its own, since the node's
    /// sessions keep one of any two that claim one id.
    async fn asking_session(&self) -> Result<String, String> {
        self.asking_session_among(&self.standing()).await
    }

    /// The session proved to ask, as [`Self::asking_session`] proves it,
    /// from these presences, so whoever reads its presence afterwards
    /// reads the one the proof ran over.
    async fn asking_session_among(&self, standing: &[store::Presence]) -> Result<String, String> {
        let claims: Vec<asker::Claim> = standing
            .iter()
            .filter_map(|presence| asker::Claim::of(&presence.session, &presence.body))
            .collect();
        let (client, processes, hosts, logs) = (
            self.client,
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
        );
        tokio::task::spawn_blocking(move || {
            let owners = asker::proved(&claims, &processes, &hosts, &logs)?;
            asker::session_of(client, &processes, &owners)
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))?
    }

    /// The quest `asked` runs for, kept in its record `started`: that of
    /// the `session` proved to ask it here, as pi's record of it says, or
    /// the one its node said where it was asked from another machine.
    async fn quest(
        &self,
        asked: &mut Run,
        session: Option<String>,
        started: &mut serde_json::Value,
    ) {
        if asked.from.is_none() {
            let proved = match session {
                Some(id) => {
                    let sessions = self.runs.trees.sessions.clone();
                    tokio::task::spawn_blocking(move || {
                        spares::quest_of(&id, &sessions)
                            .map(Some)
                            .ok_or_else(|| format!("pi keeps no quest for {id:?}"))
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("its quest couldn't be read: {error}")))
                }
                None => Ok(None),
            };
            asked.quest = proved.unwrap_or_else(|why| {
                self.untemporary(started, why, false);
                None
            });
        }
        if let Some(quest) = &asked.quest {
            started["quest"] = serde_json::json!(quest);
        }
    }

    /// The temporary folder a run `asked` here as `by` is told, kept in
    /// its record `started`. An agent's is its quest's scratch, as a
    /// session of that quest is told, which is how pi-fence knows the one
    /// scratch it may write; a person's keeps the node's own, as does an
    /// agent's refused one, said once. A run whose quest doesn't count
    /// here runs for none, whoever asked it, so its record keeps no quest;
    /// one whose check couldn't finish is taken as refused. `beside`
    /// says whether it was taken as a room beside's, whose quest
    /// counts on the word of the link's end that let it
    /// ([`counts_here`]).
    async fn temporary(
        &self,
        by: By,
        asked: &Run,
        beside: bool,
        started: &mut serde_json::Value,
    ) -> Option<PathBuf> {
        let quest = asked.quest.clone()?;
        let agent = matches!(by, By::Agent(_));
        let (scratch, shares, far) = (
            self.scratch.clone(),
            self.shares.clone(),
            asked.from.clone(),
        );
        let checked = quest.clone();
        let told = tokio::task::spawn_blocking(move || {
            let far = far.as_deref().map(|far| (far, beside));
            if agent {
                temporary_for(scratch.as_deref(), shares.as_deref(), far, &checked).map(Some)
            } else {
                counts_here(shares.as_deref(), far, &checked)
                    .map(|()| None)
                    .map_err(Untold::Quest)
            }
        })
        .await
        .unwrap_or_else(|error| {
            Err(Untold::Quest(format!(
                "{quest} couldn't be checked: {error}"
            )))
        });
        match told {
            Ok(Some(temporary)) => {
                started["temporary"] = serde_json::json!(temporary);
                Some(temporary)
            }
            Ok(None) => None,
            Err(Untold::Quest(why)) => {
                if let Some(kept) = started.as_object_mut() {
                    kept.remove("quest");
                }
                if agent {
                    self.untemporary(started, why, beside);
                }
                None
            }
            Err(Untold::Folder(why)) => {
                self.untemporary(started, why, beside);
                None
            }
        }
    }

    /// Keeps in a run's record `started` why an agent's run keeps the
    /// node's own temporary folder, said on stderr the first time; never
    /// said of one taken as a room `beside`'s, which keeps none and is
    /// refused saying why.
    fn untemporary(&self, started: &mut serde_json::Value, why: String, beside: bool) {
        if !beside && self.untold.first(&why) {
            said!("a run keeps the node's temporary folder: {why}");
        }
        started["untemporary"] = serde_json::Value::from(why);
    }

    /// The session whose work trees a run asked here may stand in, as
    /// [`asker::session_alone`] proves it from the presences here.
    async fn session_alone(&self) -> Result<String, String> {
        let claims = self.claims();
        let (client, processes, hosts, logs, spawners) = (
            (self.client, self.client_started),
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            Arc::clone(&self.spawners),
        );
        tokio::task::spawn_blocking(move || {
            let owners = asker::proved(&claims, &processes, &hosts, &logs)?;
            asker::session_alone(client, &processes, &owners, &claims, &hosts, &spawners)
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))?
    }

    /// Refuses a reopening of `session` relayed here unless it ended on
    /// this machine and nothing here brings it back already: an asking
    /// node lets an agent's reopening through without its asker's fence
    /// ([`reopening`]), so this node, which alone keeps its own ended
    /// sessions, must find it one of them, or an agent could start a
    /// fresh session on looser ground. One still live, parked with a
    /// holder a steer would wake ([`Self::parked_here`]), held by a holder
    /// here, carried away or waiting for its turn is coming back by
    /// itself, and a second pi on it would write over the first, so each
    /// is refused too, with why. A park whose holder has gone is not: it
    /// has nothing left to wake it, whatever its marker says. One that
    /// never ended here is held or coming back by that very id where a
    /// holder resumes it, as a carry's holder does before its pi writes
    /// its presence, or it was carried away from here or waits its turn
    /// here, and refused so; any other is said never to have ended
    /// here, which an asker past room reads as nothing begun and no log
    /// here ([`began_nothing_here`]). Ids it begins, and holders' words
    /// beginning it, are judged only of one that ended here, as pi opens
    /// that one by its id, and the never-ended refusal keeps pi from the
    /// rest.
    fn reopened_here(
        &self,
        session: &str,
        sessions: &[Session],
        seen: &Seen<'_>,
    ) -> Result<(), String> {
        let machine = &self.machine;
        if sessions
            .iter()
            .any(|one| one.id == session && one.machine == *machine)
        {
            self.unclaimed_here(session, sessions, seen)
        } else if seen
            .held
            .iter()
            .any(|held| hold::turn::resumes(&held.command, session))
        {
            Err(held_already(session, machine))
        } else if seen.coming_back.contains(session) {
            Err(coming_back_here(session, machine))
        } else {
            Err(format!(
                "no session {} ended on {machine}{NOTHING_REOPENED}",
                session.escape_debug()
            ))
        }
    }

    /// Refuses a start of `session` here where something brings it back
    /// already, as [`Self::reopened_here`] says, so no second pi writes
    /// over the first: it is still live, parked with a holder a steer
    /// would wake, held by a holder here, carried away or waiting for its
    /// turn. A session this machine never ran may still be held or
    /// coming back, as one carried here is. Each session
    /// [`Self::begun_by`] `session` is judged as though named, and a
    /// refusal of one names `session` as asked, never the id it begins,
    /// so it says no id. Whether one is refused at all still says that
    /// something here begins `session`, so the ids here are kept from an
    /// asker only by what each guess costs, never as secrets.
    fn unclaimed_here(
        &self,
        session: &str,
        sessions: &[Session],
        seen: &Seen<'_>,
    ) -> Result<(), String> {
        for id in &self.begun_by(session, sessions, seen) {
            self.unclaimed_as_named(id, session, sessions, seen)?;
        }
        self.unclaimed_as_named(session, session, sessions, seen)
    }

    /// The sessions pi would open for `session` here though it names none
    /// by that id: pi opens a session by an id it begins where none here
    /// has that id, as [`starts::begins_another`] says, so each session
    /// known on this machine, held or coming back whose id `session`
    /// begins, in order. Only ids are begun, never a word holding a `/`,
    /// since a holder's command may name its log by its path, which is
    /// this machine's and nothing to an asker.
    fn begun_by(
        &self,
        session: &str,
        sessions: &[Session],
        seen: &Seen<'_>,
    ) -> std::collections::BTreeSet<String> {
        let machine = &self.machine;
        if sessions
            .iter()
            .any(|one| one.id == session && one.machine == *machine)
        {
            return std::collections::BTreeSet::new();
        }
        sessions
            .iter()
            .filter(|one| one.machine == *machine)
            .map(|one| one.id.clone())
            .chain(seen.coming_back.iter().cloned())
            .chain(
                seen.held
                    .iter()
                    .flat_map(|held| hold::turn::sessions_named(&held.command)),
            )
            .filter(|id| id.len() > session.len() && id.starts_with(session) && !id.contains('/'))
            .collect()
    }

    /// Refuses a start of `session` here, by that very id, where
    /// [`Self::unclaimed_here`] says something brings it back already,
    /// saying it as `asked`.
    fn unclaimed_as_named(
        &self,
        session: &str,
        asked: &str,
        sessions: &[Session],
        seen: &Seen<'_>,
    ) -> Result<(), String> {
        let shown = asked.escape_debug();
        let machine = &self.machine;
        let one = sessions
            .iter()
            .find(|one| one.id == session && one.machine == *machine);
        // Read as the holder reads its own resumes, so `--session=<id>`,
        // `--session-id`, a shell's script or a log's path name it too.
        // A holder naming a word that begins it, which no session here
        // has as its id, holds it too, since that holder's pi may have
        // opened it by that word, or may yet.
        let held = seen.held.iter().any(|held| {
            hold::turn::resumes(&held.command, session)
                || hold::turn::words_named(&held.command).iter().any(|word| {
                    word.len() < session.len()
                        && session.starts_with(word.as_str())
                        && !word.contains('/')
                        && !sessions
                            .iter()
                            .any(|one| one.id == *word && one.machine == *machine)
                })
        });
        if one.is_some_and(|one| one.state != SessionState::Ended) {
            Err(format!("{shown} is still live on {machine}{NOT_REOPENED}"))
        } else if one.is_some_and(|one| self.parked_here(one, seen.looked)) {
            Err(format!(
                "{shown} is parked on {machine}, and its holder wakes it{NOT_REOPENED}"
            ))
        } else if held {
            Err(held_already(asked, machine))
        } else if seen.coming_back.contains(session) {
            Err(coming_back_here(asked, machine))
        } else {
            Ok(())
        }
    }

    /// Takes a pi host's word, the host being the process at the other
    /// end, that its child `spawner` serves `session`, as
    /// [`asker::Spawners::register`] takes it. A refusal is said on the
    /// node's stderr too, since a host refused may be a command trying:
    /// once for each reason, its digits aside, and again an hour on, as
    /// [`asker::Spawners::first_refusal`] keeps them, so new speakers say
    /// nothing more. The session the host named leads the line, cut
    /// short and escaped, since anyone may name one; a reason may name a
    /// session too, the one a process was said to serve before.
    async fn spawned(&self, spawner: (i32, u64), session: String) -> Reply {
        // A session's id is far shorter; one longer is refused before
        // anything is weighed.
        const LONGEST: usize = 256;
        // How much of the session it named a refusal says.
        const SAID_SESSION_CHARS: usize = 64;
        if session.len() > LONGEST {
            return Err(format!("a session is named in at most {LONGEST} bytes"));
        }
        let claims = self.claims();
        let (host, processes, hosts, logs, spawners) = (
            (self.client, self.client_started),
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            Arc::clone(&self.spawners),
        );
        let said: String = session
            .chars()
            .take(SAID_SESSION_CHARS)
            .flat_map(char::escape_debug)
            .collect();
        let registered = tokio::task::spawn_blocking(move || {
            // What it says names sessions any presence may name, so it
            // is left out of the reason.
            let owners = asker::proved(&claims, &processes, &hosts, &logs).map_err(|_| {
                "who owns the sessions here can't be told, so no spawner is told".to_owned()
            })?;
            spawners.register(host, spawner, &session, &processes, &owners, &claims)
        })
        .await
        .map_err(|error| format!("the spawner couldn't be told: {error}"))?;
        if let Err(why) = &registered {
            // No reason names the session asked for, which a speaker
            // chooses, so speakers that come and go each say no more.
            if self.spawners.first_refusal(why, std::time::Instant::now()) {
                let why: String = why.chars().flat_map(char::escape_debug).collect();
                said!("mycelium: a spawner for {said} isn't taken: {why}");
            }
        }
        registered.map(|()| Response::Spawned)
    }

    /// The fence `session` shows it runs in, by its owner's process,
    /// proved from the presences here as [`Self::asking_session`] proves
    /// who asks.
    async fn shown_fence(&self, session: &str) -> Result<crate::declared::Kind, String> {
        let claims = self.claims();
        let (processes, hosts, logs, session) = (
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            session.to_owned(),
        );
        tokio::task::spawn_blocking(move || {
            asker::shown_fence(&claims, &processes, &hosts, &logs, &session)
        })
        .await
        .map_err(|error| format!("the fence it runs in couldn't be told: {error}"))?
    }

    /// What the presences of the sessions standing here claim of who owns
    /// each.
    fn claims(&self) -> Vec<asker::Claim> {
        self.standing()
            .iter()
            .filter_map(|presence| asker::Claim::of(&presence.session, &presence.body))
            .collect()
    }

    /// Keeps the strictest fence each session here shows, looking again
    /// as their presences change, at most every [`FENCES_SEEN_EVERY`], so
    /// a fence shown only while a command runs, or switched on after a
    /// session began, still counts when it is carried. Tells the sessions'
    /// watches when one rose.
    async fn see_fences(self) {
        let mut told = self.said.sessions.subscribe();
        // The gathering's own, so a session either look raises is said
        // once between them.
        let began = Arc::clone(&self.sensing.began);
        loop {
            let looked = tokio::time::Instant::now();
            let (claims, processes, hosts, logs, began) = (
                self.claims(),
                self.processes.clone(),
                self.hosts.clone(),
                self.logs.clone(),
                Arc::clone(&began),
            );
            let shown = tokio::task::spawn_blocking(move || {
                asker::shown_fences(&claims, &processes, &hosts, &logs, &began)
            })
            .await
            .unwrap_or_default();
            if self.fences.raise(&shown) {
                self.said.sessions_said();
                told.mark_unchanged();
            }
            if told.changed().await.is_err() {
                return;
            }
            tokio::time::sleep_until(looked + FENCES_SEEN_EVERY).await;
        }
    }

    /// Looks each `eases.every` at what this machine would do to ease
    /// itself (`carry::easing`), keeping each choice in `eases.folder`;
    /// it makes the carries it chooses where `eases.carries` says so,
    /// asks the harness to park the sessions it chooses to sleep where
    /// `eases.sleeps` names a folder, taking each back once the machine
    /// has been clear of its memory limit for five minutes, and otherwise does none
    /// of it. It begins once the carries kept here, which say what moved
    /// lately, and its own lines of the last two days can be read, saying
    /// why while they can't, and says then how many sessions it carries
    /// away in a day at most ([`eases_said`]). Held to the file
    /// `onto_file`, it carries only onto the machines that names
    /// ([`EasesOnto`]).
    async fn ease(self, eases: Eases, onto_file: Option<PathBuf>) {
        let mut onto = EasesOnto {
            workers: eases.onto.clone(),
            file: onto_file,
            said: None,
        };
        let mut easing = None;
        let mut sampler = easing::Sampler::default();
        let mut unread = None;
        // What it asked to park; whatever an earlier node asked no longer
        // stands, since what made it ask isn't known to hold now, and
        // what of it can't be taken back now is taken back later.
        let mut parking = None;
        if let Some(folder) = eases.sleeps.clone() {
            let sweeping = folder.clone();
            let taken = tokio::task::spawn_blocking(move || sleep::withdraw_all(&sweeping))
                .await
                .map_err(|error| io::Error::other(error.to_string()))
                .and_then(|taken| taken);
            let (taken, left) = taken.unwrap_or_else(|error| {
                said!("the asks to park an earlier node left can't be taken back: {error}");
                (0, std::collections::BTreeSet::new())
            });
            if taken > 0 || !left.is_empty() {
                said!(
                    "took back {taken} asks to park an earlier node left in {}, {} left to \
                     take back",
                    folder.display(),
                    left.len()
                );
            }
            parking = Some(sleep::Parking::new(folder, left));
        }
        let mut every = ticking(eases.every);
        loop {
            every.tick().await;
            let now = jiff::Timestamp::now();
            let (workers, only) = onto.looked().await;
            if easing.is_none() {
                let (folder, machine) = (eases.folder.clone(), self.machine.clone());
                let own_lines = tokio::task::spawn_blocking(move || {
                    easing::eased_lately(&folder, &machine, now)
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()));
                match self
                    .carried_lately(now)
                    .await
                    .and_then(|kept| Ok((kept, own_lines?)))
                {
                    Ok((kept, own_lines)) => {
                        let mut after = Easing::after(&kept, own_lines, eases.daily);
                        // From what its looks hold, so the log says the
                        // count they run on, not the one it was told.
                        said!("{}", eases_said(after.carries_a_day(), eases.carries));
                        if parking.is_some() {
                            after.acts_on_sleep();
                        }
                        easing = Some(after);
                    }
                    Err(why) if unread.as_ref() == Some(&why) => continue,
                    Err(why) => {
                        let line = serde_json::json!({
                            "at": now.to_string(), "would": true, "choice": "nothing", "why": why,
                        });
                        unread = Some(why);
                        self.keep_easing(&eases.folder, now, line).await;
                        continue;
                    }
                }
            }
            let Some(easing) = easing.as_mut() else {
                continue;
            };
            let (line, back) = self
                .look_to_ease(
                    easing,
                    (&workers, only.as_ref()),
                    std::mem::take(&mut sampler),
                    now,
                )
                .await;
            sampler = back;
            if !easing.still_short()
                && let Some(held) = parking.take_if(|held| !held.is_empty())
            {
                let (back, woken) = Self::unpark(held).await;
                easing.woken(&woken);
                parking = Some(back);
            }
            if let Some(line) = line {
                let mut line = self.act_to_ease(eases.carries, line).await;
                // Its record is kept before the session is told, so one
                // refused then would stand ordered, on its way, till stuck.
                if let Some(chosen) = easing::chosen(&line)
                    && line.get("refused").is_some()
                {
                    easing.refused(&chosen.session, jiff::Timestamp::now());
                }
                if let Some(parking) = &mut parking {
                    self.sleep_to_ease(&mut line, parking, easing, now).await;
                }
                self.keep_easing(&eases.folder, now, line).await;
            }
        }
    }

    /// Asks the harness, in `parking`'s folder, to park the sessions a
    /// sleep `line` chose, saying on it which were asked and why each
    /// other wasn't, noting those asked in `parking`, and telling
    /// `easing` how many were asked and which to choose again, whose
    /// asks couldn't be written. Each is noted as its file is written,
    /// with `parking` lent to the writing, so an ask the node stops
    /// beside is still taken back as `parking` drops.
    async fn sleep_to_ease(
        &self,
        line: &mut serde_json::Value,
        parking: &mut sleep::Parking,
        easing: &mut Easing,
        now: jiff::Timestamp,
    ) {
        let Some(chosen) = sleep::chosen(line) else {
            return;
        };
        let sessions = self.lock().state.sessions();
        let why = format!("{} is over its limits", self.machine);
        let asks = sleep::asks(&self.machine, &sessions, &chosen);
        let folder = parking.folder().to_owned();
        let unasked = chosen.clone();
        let mut lent = std::mem::replace(
            parking,
            sleep::Parking::new(folder.clone(), std::collections::BTreeSet::new()),
        );
        // Each ask written, by its record's id to its own, or why not and,
        // where only writing it failed, whose it was, to choose again.
        let tried = tokio::task::spawn_blocking(move || {
            let tried = asks
                .into_iter()
                .map(|ask| {
                    let (record, own) = ask.map_err(|why| (None, why))?;
                    match sleep::ask(&folder, &own, now, &why) {
                        Ok(()) => {
                            lent.asked(record.clone(), &own);
                            Ok((record, own))
                        }
                        // A file of its name that isn't an ask stays so,
                        // so asking again would only be refused again.
                        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                            Err((None, format!("{own} can't be asked to park ({error})")))
                        }
                        Err(error) => {
                            let why = format!("{own} can't be asked to park ({error})");
                            Err((Some(record), why))
                        }
                    }
                })
                .collect::<Vec<_>>();
            (lent, tried)
        })
        .await;
        let tried = match tried {
            Ok((back, tried)) => {
                *parking = back;
                tried
            }
            // Only a panic ends it so, and dropping what was lent took
            // back what it had asked.
            Err(error) => {
                let why = format!("none could be asked to park ({error})");
                unasked
                    .into_iter()
                    .map(|id| Err((Some(id), why.clone())))
                    .collect()
            }
        };
        let mut asked = BTreeMap::new();
        let (mut refused, mut retry) = (Vec::new(), Vec::new());
        for one in tried {
            match one {
                Ok((record, own)) => {
                    asked.insert(record, own);
                }
                Err((again, why)) => {
                    retry.extend(again);
                    refused.push(why);
                }
            }
        }
        easing.slept(asked.len(), &retry, now);
        sleep::acted(line, &asked, &refused);
    }

    /// Takes back the asks `parking` holds, answering it with those that
    /// couldn't be, to take back at the next look, and the sessions whose
    /// asks are gone, by their record's id.
    async fn unpark(
        mut parking: sleep::Parking,
    ) -> (sleep::Parking, std::collections::BTreeSet<String>) {
        let folder = parking.folder().to_owned();
        tokio::task::spawn_blocking(move || {
            let woken = parking.withdraw();
            (parking, woken)
        })
        .await
        .unwrap_or_else(|error| {
            // Only a panic ends it so, and dropping it took back what it
            // could.
            said!("the asks to park can't be taken back: {error}");
            (
                sleep::Parking::new(folder, std::collections::BTreeSet::new()),
                std::collections::BTreeSet::new(),
            )
        })
    }

    /// `line`, a look's choice, once its carry is made where `carries`
    /// says to, saying how that went; a carry refused still counts as
    /// made, as the look counted it.
    async fn act_to_ease(&self, carries: bool, mut line: serde_json::Value) -> serde_json::Value {
        if carries && let Some(chosen) = easing::chosen(&line) {
            let done = self.carry_to_ease(&chosen, line.get("reading")).await;
            easing::acted(&mut line, &done);
        }
        line
    }

    /// The carries kept here within a day of `now`, or why they can't be
    /// read.
    async fn carried_lately(&self, now: jiff::Timestamp) -> Result<Vec<kept::Kept>, String> {
        let carries = self.carries.clone();
        tokio::task::spawn_blocking(move || kept::read(&carries, now - ease::PIN))
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()))
            .map_err(|error| {
                format!("the carries kept here can't be read ({error}), so what moved lately can't be told")
            })
    }

    /// The fence each of `here` runs in, as a carry would judge it, so a
    /// look never chooses one the carry refuses for its fence: one
    /// claiming none, or looser than it was seen in, has none.
    fn fences_as_carried(&self, here: &[&Session]) -> BTreeMap<String, crate::declared::Kind> {
        here.iter()
            .filter_map(|session| {
                let id = easing::id(session);
                let claimed = session
                    .presence
                    .get("fence")
                    .and_then(|kind| serde_json::from_value(kind.clone()).ok());
                let shown = self.fences.strictest(id).ok()?;
                Some((id.to_owned(), ground::judged_as_carried(claimed, shown)?))
            })
            .collect()
    }

    /// What this machine would do now to ease itself, as `easing` says
    /// it, with `sampler` back, having counted its sessions' processes.
    async fn look_to_ease(
        &self,
        easing: &mut Easing,
        (onto, only): (
            &std::collections::BTreeSet<String>,
            Option<&std::collections::BTreeSet<String>>,
        ),
        mut sampler: easing::Sampler,
        now: jiff::Timestamp,
    ) -> (Option<serde_json::Value>, easing::Sampler) {
        // Whether this machine is over is judged only from what its kernel
        // says, never from a record a session can write.
        let felt = match self.processes.kernel() {
            Processes::Folder(procs) => room::felt(procs, &now.to_string()),
            Processes::Listed | Processes::Unattended(_) => None,
        };
        let mut machines = easing::felt_here(self.as_carried(self.machines()), &self.machine, felt);
        let (sessions, loads) = {
            let mut inner = self.lock();
            let inner = &mut *inner;
            let sessions = inner.state.sessions();
            let loads = inner.starts.loads(&machines, running(&sessions), now);
            (sessions, loads)
        };
        let here: Vec<&Session> = sessions
            .iter()
            .filter(|session| session.machine == self.machine)
            .collect();
        let fences = self.fences_as_carried(&here);
        let ids: std::collections::BTreeSet<String> = here
            .iter()
            .map(|session| easing::id(session).to_owned())
            .collect();
        // A session a host runs shares the host's process, which says
        // nothing of the session's own use.
        let pids: BTreeMap<String, i32> = here
            .iter()
            .filter(|session| session.host.is_none())
            .filter_map(|session| {
                let pid = session.presence.pointer("/owner/pid")?.as_i64()?;
                Some((session.id.clone(), i32::try_from(pid).ok()?))
            })
            .collect();
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.clone()),
            Processes::Listed | Processes::Unattended(_) => None,
        };
        let (store, logs) = (self.store.clone(), self.logs.clone());
        let (orchestrations, carries) = (self.orchestrations.clone(), self.carries.clone());
        // A node serving no quests' record, or one it hasn't read whole,
        // can't tell who orchestrates.
        let quests: Result<Vec<serde_json::Value>, String> = self
            .served
            .records_whole("quest")
            .unwrap_or_else(|| Err("this node serves no quests' record".to_owned()))
            .map(|quests| quests.into_values().collect());
        let machine = self.machine.clone();
        let node = self.clone();
        let read = tokio::task::spawn_blocking(move || {
            let easing::Records {
                orchestrators,
                kept_eases,
            } = easing::records(
                &orchestrations,
                quests.as_deref().map_err(Clone::clone),
                &carries,
                &machine,
                now,
            );
            let holdings = store.holdings();
            let queued = place::queue()
                .map(|queue| room::queued_by(&queue, now.as_second()))
                .unwrap_or_default();
            let sizes = easing::sizes(&logs, &ids);
            let holds = procs
                .map(|procs| sampler.take(&procs, &pids, now))
                .unwrap_or_default();
            // Here too, off the node's thread, as it reads the carries and
            // their handovers.
            let on_way = node.easing_on_way(now);
            let looked = (holdings, queued, sizes, orchestrators);
            (looked, holds, kept_eases, on_way, sampler)
        })
        .await;
        let Ok((looked, holds, kept_eases, on_way, sampler)) = read else {
            return (None, easing::Sampler::default());
        };
        let (holdings, queued, sizes, orchestrators) = looked;
        let looked = easing::Looked {
            sessions: &sessions,
            fences: &fences,
            holdings: &holdings,
            queued: &queued,
            sizes: &sizes,
            orchestrators: orchestrators.as_ref().ok(),
            boot: self.boot.id.as_deref(),
            began: self.boot.began,
            now,
        };
        let cells = easing::cells(&self.machine, &looked);
        let reading = crate::balance::read(&machines, &sessions, now);
        // Read whole, so what is kept of the look says the realm as it
        // is; only where a carry may go is narrowed.
        if let Some(only) = only {
            machines.retain(|one| one.name == self.machine || only.contains(&one.name));
        }
        let here = ease::Here::of(&self.machine, &machines, &loads, onto);
        easing.doubt(orchestrators.err());
        easing.on_way(on_way, now);
        let line = easing.look(&here, reading, cells, &holds, kept_eases, now);
        (line, sampler)
    }

    /// Keeps `line`, said `now`, in `folder`, saying so where it can't.
    async fn keep_easing(&self, folder: &Path, now: jiff::Timestamp, line: serde_json::Value) {
        let folder = folder.to_owned();
        let kept = tokio::task::spawn_blocking(move || {
            easing::keep(&folder, now, &line, easing::DAY_HOLDS)
        })
        .await
        .map_err(|error| error.to_string())
        .and_then(|kept| kept.map_err(|error| error.to_string()));
        if let Err(error) = kept {
            said!("what this machine would do to ease itself isn't kept: {error}");
        }
    }

    /// The presences of this machine's sessions that run, or wait parked
    /// to run again.
    fn standing(&self) -> Vec<store::Presence> {
        self.store
            .presences()
            .into_iter()
            .filter(|presence| presence.elsewhere.is_none())
            .filter(|presence| {
                presence.lives
                    || presence
                        .body
                        .get("state")
                        .and_then(serde_json::Value::as_str)
                        == Some("parked")
            })
            .collect()
    }

    /// Changes the record of orchestrations as `change` says and keeps it,
    /// holding it so two changes at once never undo each other; refused,
    /// changing nothing, where `change` refuses. What became of each
    /// claim `change` let lapse is said once the record is kept, so a
    /// claim that moved or went has a line of its own in the node's log.
    async fn rerecord(
        &self,
        change: impl FnOnce(&mut chain::Orchestrations) -> Result<Vec<chain::Lapsed>, String>
        + Send
        + 'static,
    ) -> Reply {
        let (file, claiming) = (self.orchestrations.clone(), self.claiming.clone());
        let unreadable = Arc::clone(&self.unreadable);
        tokio::task::spawn_blocking(move || {
            let _claiming = claiming
                .lock()
                .map_err(|_| "the record of orchestrations was left half kept".to_owned())?;
            let mut record = chain::Orchestrations::read(&file).map_err(|error| {
                format!("the record of orchestrations can't be read, so none is changed: {error}")
            })?;
            let lapsed = change(&mut record)?;
            record.keep(&file).map_err(|error| {
                format!("the record of orchestrations couldn't be kept: {error}")
            })?;
            said_lapsed(&lapsed, true, &unreadable);
            Ok(Response::Orchestrated)
        })
        .await
        .map_err(|error| format!("the orchestration couldn't be recorded: {error}"))?
    }

    /// The address the session `asker` goes by here, or its id where none
    /// is known.
    fn address_of<'a>(&self, sessions: &'a [Session], asker: &'a str) -> &'a str {
        self.known_address(sessions, asker).unwrap_or(asker)
    }

    /// The address the session `session` goes by here, where one is known.
    fn known_address<'a>(&self, sessions: &'a [Session], session: &str) -> Option<&'a str> {
        sessions
            .iter()
            .find(|known| {
                known.machine == self.machine
                    && known
                        .presence
                        .get("session")
                        .and_then(serde_json::Value::as_str)
                        == Some(session)
            })
            .map(|known| known.address.as_str())
    }

    /// This machine's sessions that run or wait parked, each with the
    /// address it goes by here where one is known, as a lapse of the
    /// record of orchestrations hands their claims on
    /// ([`chain::Orchestrations::lapse`]).
    fn standing_addressed(&self, sessions: &[Session]) -> BTreeMap<String, Option<String>> {
        self.standing()
            .into_iter()
            .map(|presence| {
                let address = self
                    .known_address(sessions, &presence.session)
                    .map(str::to_owned);
                (presence.session, address)
            })
            .collect()
    }

    /// Records what the session asking orchestrates, as the kernel and
    /// pi's records prove which session asks, or forgets it, where it
    /// names nothing (`carry::chain`). What a session claimed lapses once
    /// it neither runs nor waits parked, passing to the standing session
    /// whose log continues it ([`chain::Orchestrations::lapse`]); one that
    /// still stands keeps it, so a fork of it takes nothing of its.
    async fn orchestrates(&self, heads: Option<String>, quests: Vec<String>) -> Reply {
        let asker = self.asking_session().await?;
        let sessions = self.lock().state.sessions();
        let address = self.address_of(&sessions, &asker).to_owned();
        let standing = self.standing_addressed(&sessions);
        let (logs, unreadable) = (self.logs.clone(), Arc::clone(&self.unreadable));
        self.rerecord(move |record| {
            let lapsed = record.lapse(&standing, || continuing(&logs, &unreadable, logged));
            match heads {
                None if quests.is_empty() => {
                    record.release(&asker);
                    Ok(())
                }
                None => Err("an orchestrator names the quest it heads".to_owned()),
                Some(heads) => {
                    let known = ordered::Known {
                        session: &asker,
                        address: &address,
                    };
                    record.claim(known, &heads, &quests, jiff::Timestamp::now())
                }
            }
            .map(|()| lapsed)
        })
        .await
    }

    /// What the session asking orchestrates by this node's record, as
    /// the kernel and pi's records prove which session asks, changing
    /// nothing. A claim lapsed as [`Self::orchestrates`] would lapse it
    /// is shown as none, and one it would hand on is shown as its new
    /// session's, though the record keeps it as it was until the next
    /// change.
    async fn orchestrating(&self) -> Reply {
        let asker = self.asking_session().await?;
        let sessions = self.lock().state.sessions();
        let standing = self.standing_addressed(&sessions);
        let (file, logs) = (self.orchestrations.clone(), self.logs.clone());
        let unreadable = Arc::clone(&self.unreadable);
        let record = tokio::task::spawn_blocking(move || {
            let mut record = chain::Orchestrations::read(&file)?;
            let lapsed = record.lapse(&standing, || continuing(&logs, &unreadable, logged));
            said_lapsed(&lapsed, false, &unreadable);
            io::Result::Ok(record)
        })
        .await
        .map_err(|error| format!("the record of orchestrations couldn't be read: {error}"))?
        .map_err(|error| format!("the record of orchestrations can't be read: {error}"))?;
        let claim = record.sessions.get(&asker);
        Ok(Response::Orchestrating {
            heads: claim.map(|claim| claim.heads.clone()),
            quests: claim
                .map(|claim| claim.quests.iter().cloned().collect())
                .unwrap_or_default(),
        })
    }

    /// Stops, resumes or lists agents' starts, where the person's own
    /// login asks: a list too, since it names the person's own folders.
    async fn starts_asked(&self, act: crate::wire::StartsAct) -> Reply {
        use crate::wire::StartsAct;
        let (client, processes) = (self.client, self.processes.clone());
        tokio::task::spawn_blocking(move || {
            asker::persons_own(client, &processes, "stop, resume or list agents' starts")
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))??;
        match act {
            StartsAct::Stop => self.starts.stop(),
            StartsAct::Resume => self.starts.resume(),
            StartsAct::List => Ok(()),
        }
        .map_err(|error| format!("the starts' stop couldn't be changed: {error}"))?;
        let newest = self
            .starts
            .newest(STARTS_LISTED)
            .iter()
            .filter_map(|start| serde_json::to_value(start).ok())
            .collect();
        Ok(Response::Starts {
            stopped: self.starts.stopped(),
            newest,
        })
    }

    /// Names `machine` a room for agents to share, or takes it out, or
    /// only says which machines are, as `act` asks, for whoever asks, as
    /// [`Self::rooms_asked_by`] judges it.
    async fn rooms_asked(&self, act: crate::wire::RoomsAct, machine: Option<String>) -> Reply {
        // A session the person granted makes as the person, but names a
        // room only as itself, so it opens no other agent's machine.
        let who = if matches!(act, crate::wire::RoomsAct::List) {
            String::new()
        } else {
            let asker = self.asker_of_a_make().await;
            asker.granted.unwrap_or(asker.told)
        };
        self.rooms_asked_by(act, machine, &who).await
    }

    /// As [`Self::rooms_asked`], asked by `who`, as [`Self::asker_of_a_make`]
    /// tells it, a granted session by its own address. This node writes
    /// `agent-rooms` as asked, and names a machine
    /// a room only where its own book holds it standing, made by this
    /// realm's node for a proven agent, and only for that agent or the
    /// person: never one made for the person, whose own sessions run
    /// there, nor one another node made or nobody did, since naming one
    /// lets every agent's work go there, and never another agent's, since
    /// its booking kept others' work out of the home its make wrote. A
    /// machine released is taken out ([`Book::released`]), so a name never
    /// outlives what it was judged on. Taking one out sends work back to
    /// the machines it would go to anyway, so anyone may.
    async fn rooms_asked_by(
        &self,
        act: crate::wire::RoomsAct,
        machine: Option<String>,
        who: &str,
    ) -> Rep