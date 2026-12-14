//! The realm as a room's session reads it, where it can't open the node's
//! own socket: every session, machine and builder, where work would go,
//! how a room's take went, the records a read of the cells lists, the
//! words its node holds of the mesh ([`WORDS`], and the latest
//! messages), and what a need reads to find who works on a thing
//! ([`NEEDS`]), each as the node's own socket answers it (Joel, 4
//! December: every cloud machine does everything) but for what a
//! feeding leaves, which no hold is handed ([`fed`]). They start, end and
//! steer nothing, and ask no other machine for a word.
//!
//! Who reads is never what the ask says. The kernel names the asking
//! process, the node's record of its holds names the one it runs in, and
//! the fence that hold started in is the node's own word, written beside
//! the hold as it started ([`crate::hold::say_fenced`]). That word is
//! the node's alone only where its sessions run as an account of their
//! own and no other account may change the folder of holds or any
//! above it, so only there is it heeded. A hold in the strict fence,
//! which reads strangers' text, one whose session has told the node it
//! runs strict since ([`latch`]), one the node said no fence of, and any
//! hold where sessions run as the node's account read as before: their
//! own machine's cells alone ([`super::cells`]), since what a strict
//! session reads a stranger may be told (WCJQSG f0b41a8a, for Joel; his
//! to reverse). Every fence on a room runs as the one account, so code a
//! strict hold gets a fenced hold's program to run reads as that hold
//! does: that is shut where the fences are, never here.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::io::{AsyncWriteExt as _, BufReader, Interest, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{Semaphore, SemaphorePermit, watch};

use super::super::{
    BUILDER, Counts, Shared, Vouched, as_line, cell, formed, hub, team, tie, woven, write,
};
use super::own;
use crate::daemon;
use crate::declared::Kind;
use crate::group::Pattern;
use crate::placement::Work;
use crate::store::Store;
use crate::wire::{Answer, By, Reply, Request};
use crate::{forage, receptor, unanswered};

mod fed;
mod places;

use fed::handed;

/// The kinds a read of the cells lists, as `mycelium cells` asks them of
/// a node's own socket: no other kind is held here.
const LISTED: [&str; 7] = [
    team::KIND,
    "session",
    "machine",
    receptor::KIND,
    BUILDER,
    formed::KIND,
    woven::KIND,
];

/// The kinds that hold words of the mesh, listed beside those, as
/// `mycelium unanswered` and `mycelium forage` ask them of a node's own
/// socket: who waits on whom and how each question opens, and what each
/// of this machine's cells works on, read from this machine's store. A
/// seat on a room has no other socket to ask (8 December 2026), and its
/// hold reads every session and quest of the room already.
const WORDS: [&str; 2] = [unanswered::KIND, forage::KIND];

/// The kinds a need reads, listed beside those, as a session's harness
/// asks them of a node's own socket to find who works on a thing: the
/// realm's cells, the ties between them and the hubs of the subjects
/// they declare. A need asked from a room went nowhere without them (8
/// December 2026), and none holds what its hold doesn't read here
/// already: a cell is made of the teams, sessions, machines,
/// receptors, builders and networks listed above and of which
/// sessions are parked here, a hub of the subjects those sessions
/// declare, and a tie says who talked with whom, when, how and in
/// which groups, never the words, which the latest messages give it.
/// What a feeding leaves is left out of both ([`fed`]). Each is
/// what this node holds: the cells are the realm's and the hubs those
/// of the subjects a room is told, which is each session's but one on
/// a quest kept home, each ordered by how much its cells talked, one
/// living elsewhere as its machine says (`Shared::talk_said`), and
/// the ties are those the messages in this machine's store make, so
/// its own cells' ties are whole and a tie between two cells
/// elsewhere is seldom here.
const NEEDS: [&str; 3] = [cell::KIND, tie::KIND, hub::KIND];

/// Whether a read through this socket lists `kind`.
fn listed(kind: &str) -> bool {
    LISTED.contains(&kind) || WORDS.contains(&kind) || NEEDS.contains(&kind)
}

/// What refusing a strict hold is for, said in the line that refuses
/// it: it reads strangers' text, which may tell it to say what it read.
const STRICT_FOR: &str = "what a strict session reads, a stranger's text may ask it to say";

/// What ends the line that refuses a strict hold a read: what its
/// session can do, and that the answer is the other's to decide, so
/// it reads as no way round the fence. A read that is answered
/// ([`super::cells`]) and the node's log say the line without it.
pub(super) const STRICT_ENDS: &str = ". The strict fence refuses this read: say what the work \
                                      needs to the cell that started this session, or to the \
                                      person where none did; what comes back is theirs to decide";

/// A read as the node's own socket takes it, a line each, so a client of
/// that socket reads through this one unchanged.
#[derive(Debug, Deserialize)]
pub(super) enum Wire {
    /// Every session the node knows of, on this machine and others.
    Sessions,
    /// What every machine of the realm is.
    Machines,
    /// Whether the person is at the machine that made this one, as
    /// that machine last said it.
    HereMark,
    /// The builders its machines lend, which `mycelium machines` says
    /// beside them.
    Builders,
    /// Which machine of the realm this work should go to, counting
    /// nothing.
    Place(Work),
    /// How the take of the build `machine` runs went, as that machine
    /// says it ([`Shared::stood`]): whoever judges whether a build is
    /// good for every room runs on any of them (KP0L6A 4b166023).
    Stood {
        /// The machine asked of, this one or one a link reaches.
        machine: String,
    },
    /// The networks its node was started to guard, which a seat's
    /// command judges a machine by as one beside the node does.
    Guarded {},
    /// The latest messages this node holds to the groups `groups`
    /// hears, oldest first, as `mycelium messages` asks them: every
    /// seat's, whole, but those a receptor said ([`fed::latest`]),
    /// where the watch of this socket sends a session its own groups'
    /// alone, since that watch serves a strict hold too and this is
    /// asked by one that reads the realm.
    Messages {
        /// Which groups.
        groups: Pattern,
        /// At most this many.
        limit: usize,
    },
}

impl Wire {
    /// What it reads, for the line the node's log says of a
    /// connection that opens with it; none for how a take went,
    /// which is said by a line of its own that names the room
    /// ([`stood_in_turn`]), so such a connection says no line that
    /// names none beside it.
    const fn reads(&self) -> Option<&'static str> {
        match self {
            Self::Sessions => Some("the realm's sessions"),
            Self::Machines => Some("the realm's machines"),
            Self::HereMark => Some("whether the person is at the machine that made this one"),
            Self::Builders => Some("the realm's builders"),
            Self::Guarded {} => Some("the networks its node guards"),
            Self::Place(_) => Some("where work would go"),
            Self::Messages { .. } => Some("the latest messages its node holds"),
            Self::Stood { .. } => None,
        }
    }
}

/// What opens a connection that reads the realm.
pub(super) enum First {
    /// One read, and any after it.
    Wire(Wire),
    /// The daemon interface's hello, which a read of the cells opens with.
    Hello(daemon::Ask),
}

impl First {
    /// The read `line` opens with, if it opens with one.
    pub(super) fn of(line: &str) -> Option<Self> {
        if let Ok(read) = serde_json::from_str(line) {
            return Some(Self::Wire(read));
        }
        match daemon::read(line) {
            Ok(
                hello @ daemon::Ask {
                    what: daemon::What::Hello,
                    ..
                },
            ) => Some(Self::Hello(hello)),
            _ => None,
        }
    }
}

/// The process that asks, as the kernel named it when its connection
/// opened, and when it started, read as the node took the connection
/// up, since the kernel hands no start with the name: a number is taken
/// again once its process ends, so only the two together name the
/// process that connected.
pub(super) type Asker = (i32, Option<u64>);

/// The hold the process `asker` names runs in and the fence the node
/// started it in, where it reads the realm; or why it reads its own
/// machine's cells alone, in one line, which the node's log is told
/// too. It is judged once, as its connection's first line is read, and
/// reads for as long as that connection stays, a watch included, so a
/// connection a fenced hold's own program hands on still reads.
pub(super) fn reader<S: Store>(shared: &Shared<S>, asker: Asker) -> Result<(String, Kind), String> {
    let judged = judged(shared, asker);
    if let Err(why) = &judged {
        let why = why.strip_suffix(STRICT_ENDS).unwrap_or(why);
        told(format!("a worker's session was refused the realm: {why}"));
    }
    judged
}

/// [`reader`], saying nothing to the node's log.
fn judged<S: Store>(shared: &Shared<S>, (pid, started): Asker) -> Result<(String, Kind), String> {
    let held = own::hold_of(&shared.held, pid, &shared.processes)?;
    let alone = "so it reads its own machine's cells alone";
    if !shared.starts_apart {
        return Err(format!(
            "this node's sessions run as its own account, which may write what says {held}'s \
             fence, {alone}; the realm is read on the node's own socket"
        ));
    }
    let said = match nodes_word(shared, &held) {
        Ok(said) => said,
        Err(why) => {
            // Where and how is the node's to know: a strict hold is told
            // none of its paths.
            told(format!(
                "what says {held}'s fence isn't this node's word alone: {why}"
            ));
            return Err(format!(
                "what says {held}'s fence here can't be read as this node's word alone, {alone}"
            ));
        }
    };
    let kind = match said {
        Some(kind) if kind < Kind::Strict => kind,
        Some(_) => {
            return Err(format!(
                "{held} runs in the strict fence, {alone}: {STRICT_FOR}{STRICT_ENDS}"
            ));
        }
        None => {
            return Err(format!(
                "this node said no fence it started {held} in, as of one held before it said \
                 them or one whose start it was stopped in, {alone}"
            ));
        }
    };
    // The process judged is the one that connected only where it started
    // when that one did: read again now that all else is judged, as the
    // node's own socket does, so one that took a dead asker's number
    // after any of it was read is refused too.
    if started.is_none() || super::super::started_at(Some(pid), &shared.processes) != started {
        return Err(format!(
            "the process that asked can't be told from one that took its number since, {alone}"
        ));
    }
    Ok((held, kind))
}

/// The fence this node said it started `held` in, where what says it
/// in the folder of holds is this node's word alone, or why it isn't:
/// the folder, each folder and link on the way to it from the root, and
/// the file where there is one, each belong to this account or one
/// trusted to declare this machine's fences, and let no other write, as
/// what a machine declares is sealed ([`crate::declared::sealed`]). A
/// session's account that could write there, or swap a folder above,
/// could say any fence for its own hold. The file is judged as it is
/// opened to be read ([`crate::hold::fenced_by`]), never by its path
/// and then opened again.
pub(super) fn nodes_word<S>(shared: &Shared<S>, held: &str) -> Result<Option<Kind>, String> {
    let mut trusted = shared.runs.declarers.clone();
    trusted.push(rustix::process::geteuid().as_raw());
    crate::declared::sealed(&shared.held, &trusted)?;
    crate::hold::fenced_by(&shared.held, held, &trusted)
}

/// Says strict of the hold the process `asker` names runs in, from then
/// on, where the presence `body` it sends says its session runs strict,
/// or names a fence this node can't read, as the node's other judges
/// take one: a session may switch its fence on after its pi began, in a
/// hold started looser. No word, as a session from before fences were
/// said sends none, is no claim. The node's word then holds whether or
/// not that presence is still here when a read is judged, nothing the
/// session says later loosens it ([`crate::hold::say_fenced`]), and a
/// connection that reads already reads no more ([`still`]).
pub(super) fn latch<S: Store>(shared: &Shared<S>, (pid, started): Asker, body: &Value) {
    let loose = match body.get("fence") {
        None | Some(Value::Null) => true,
        Some(said) => matches!(said.as_str(), Some("none" | "fence")),
    };
    // Heeded only where sessions run apart, so said only there.
    if loose || !shared.starts_apart {
        return;
    }
    // A process shown to have taken the number since names a hold that
    // isn't the sender's; one whose start can't be read is still held to
    // what was said.
    let now = super::super::started_at(Some(pid), &shared.processes);
    if started.is_some() && now.is_some() && now != started {
        return;
    }
    let Ok(held) = own::hold_of(&shared.held, pid, &shared.processes) else {
        return;
    };
    // Said again with each presence, and written the once.
    if crate::hold::fenced_in(&shared.held, &held) == Some(Kind::Strict) {
        return;
    }
    told(
        match crate::hold::say_fenced(&shared.held, &held, Kind::Strict) {
            Ok(()) => format!(
                "{held}'s session says it runs strict, so {held} reads its own machine's cells \
             alone from now on"
            ),
            Err(error) => format!(
                "{held}'s session says it runs strict, which couldn't be said beside its hold: \
             {error}"
            ),
        },
    );
}

/// Whether the node still says `held` runs in `kind`, as it did when a
/// connection of its was judged: what is said only tightens, so a
/// session there that has said strict since ends what a connection
/// opened before it reads.
pub(super) fn still<S>(shared: &Shared<S>, held: &str, kind: Kind) -> bool {
    crate::hold::fenced_in(&shared.held, held) == Some(kind)
}

/// The most lines [`told`] remembers having said, for the worker's
/// account and for each hold ([`told_of`]).
const TOLD_MOST: usize = 64;

/// How long [`told`] leaves a line unsaid once it has said it.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// Says `line` on the node's log unless it said the same within the
/// last minute and still remembers it, so a read asked every two
/// seconds, as a watch of the cells asks this machine's cells and the
/// realm's (`mycelium cells -w`), says which hold reads once a minute
/// and not at each ask. A read of the sessions or the machines is said
/// once for its connection.
pub(super) fn told(line: String) {
    static SAID: Mutex<VecDeque<(String, Instant)>> = Mutex::new(VecDeque::new());
    let mut recent = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    recent.retain(|(_, at)| at.elapsed() < TOLD_AGAIN);
    if recent.iter().any(|(said, _)| *said == line) {
        return;
    }
    said!("{line}");
    if recent.len() == TOLD_MOST {
        recent.pop_front();
    }
    recent.push_back((line, Instant::now()));
}

/// What [`told_of`] remembers having said for one hold.
#[derive(Default)]
struct Told {
    /// Each line said within the last minute, and when.
    said: VecDeque<(String, Instant)>,
    /// When it last said that lines of this hold's were left unsaid.
    left: Option<Instant>,
}

/// Says `line`, of the hold `held`, on the node's log as [`told`]
/// does, out of a memory that is the hold's own: a line of how a
/// room's take went names a room of the hold's choosing, so one hold
/// can have as many lines as rooms a link here reaches, and in a
/// memory every reader shared it pushed the others' lines out, each
/// to be said again at its next ask. A hold that has had
/// [`TOLD_MOST`] lines said within the minute has the next left
/// unsaid, which the log says once a minute by the hold alone, so no
/// hold fills the log by what it asks. A hold whose lines have all
/// lapsed is remembered no longer.
fn told_of(held: &str, line: String) {
    static SAID: Mutex<BTreeMap<String, Told>> = Mutex::new(BTreeMap::new());
    let mut holds = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let lapsed = |at: &Instant| at.elapsed() >= TOLD_AGAIN;
    holds.retain(|_, told| {
        told.said.retain(|(_, at)| !lapsed(at));
        told.left = told.left.filter(|at| !lapsed(at));
        !told.said.is_empty() || told.left.is_some()
    });
    let told = holds.entry(held.to_owned()).or_default();
    if told.said.iter().any(|(said, _)| *said == line) {
        return;
    }
    if told.said.len() == TOLD_MOST {
        if told.left.is_none() {
            said!(
                "the worker's session in {held} has had {TOLD_MOST} lines of how a take \
                 went said within a minute, and more of its are left unsaid until one \
                 lapses"
            );
            told.left = Some(Instant::now());
        }
        return;
    }
    said!("{line}");
    told.said.push_back((line, Instant::now()));
}

/// How many reads of the sessions or the machines are in the making at
/// once across every connection here. Each is made on a thread the
/// node's other blocking work shares, for a process of the sessions'
/// account, so a burst of them takes turns rather than a thread each,
/// as the gets and lists a read of the cells asks do.
const READS_AT_ONCE: usize = 4;

/// The turns [`READS_AT_ONCE`] gives out.
pub(super) static TURNS: Semaphore = Semaphore::const_new(READS_AT_ONCE);

/// What a reader has sent since its last ask, heard while that ask
/// waited its turn.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum Next {
    /// Nothing, as far as has been heard.
    #[default]
    Unheard,
    /// Its next ask, kept until this one is answered.
    Asked(String),
    /// No more: it ended its sending and reads on, or sent a line that
    /// is no text, after which nothing of its is heard.
    Ended,
}

/// A turn of `turns` for the reader on `lines`, or none once it has
/// hung up, which leaves its place to the next. It is listened to while
/// it waits, and what it sends then is kept in `next`, in the one place
/// it waits in throughout. One that only ended its sending, which
/// `writing` tells apart, still waits its turn; so does one that has
/// sent its next ask, whose hanging up after that goes unheard until
/// its answer is written; and so does one still there whose next line
/// is no text, which ends what is heard of it as it did when read
/// after the answer.
pub(super) async fn turn<'turns>(
    turns: &'turns Semaphore,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    writing: &OwnedWriteHalf,
    next: &mut Next,
) -> Option<SemaphorePermit<'turns>> {
    // Asked for the once: a place asked for anew at each thing heard
    // would stand behind every reader that came after.
    let mut place = std::pin::pin!(turns.acquire());
    while *next == Next::Unheard {
        tokio::select! {
            // Heard first, so a reader gone by the time a turn is free
            // takes none.
            biased;
            heard = lines.next_line() => match heard {
                Ok(Some(line)) => *next = Next::Asked(line),
                Ok(None) if reads_on(writing).await => *next = Next::Ended,
                Err(error)
                    if error.kind() == std::io::ErrorKind::InvalidData
                        && reads_on(writing).await =>
                {
                    *next = Next::Ended;
                }
                Ok(None) | Err(_) => return None,
            },
            turn = &mut place => return turn.ok(),
        }
    }
    place.await.ok()
}

/// Whether the far end of `writing` still reads what is written to it,
/// having ended its own sending and no more.
async fn reads_on(writing: &OwnedWriteHalf) -> bool {
    writing
        .ready(Interest::WRITABLE)
        .await
        .is_ok_and(|ready| !ready.is_write_closed())
}

/// The line that answers `request`, made apart in its turn of
/// [`TURNS`]; none where its reader hung up waiting for one ([`turn`]).
async fn in_turn<S: Store>(
    node: &Shared<S>,
    request: Request,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    writing: &OwnedWriteHalf,
    next: &mut Next,
) -> Option<std::io::Result<Vec<u8>>> {
    let _turn = turn(&TURNS, lines, writing, next).await?;
    Some(node.line_apart(request).await)
}

/// The line that says how the take of the build `machine` runs went,
/// as the node's own socket answers it ([`Shared::stood`]); none
/// where its reader hung up waiting its turn ([`turn`]). The node's
/// own machine is read from what it kept, in a turn of [`TURNS`] as
/// the sessions are, so it waits on no other room. One no link
/// reaches now is refused at once, in the words the node's own
/// socket has for it, plain and cut as they are there
/// ([`crate::node::stood::plain`]), and waits on nothing: its name
/// is the seat's own choosing, so it is kept nowhere, and the log
/// says that its hold asked of such a machine and never which.
/// Another is asked over its link in that room's own turn
/// ([`places::taken`]), or refused where the hold has two in hand or the
/// room four, which the log says by its hold and that room, and of
/// a room's four by the holds they are in hand for, which the seat
/// isn't told; and
/// only for a reader still there in the hold `reads` names, still
/// reading the realm once the turn is had: one that sent a line more
/// and hung up, or whose session said strict as it waited, has no
/// link asked for it. The log says which hold reads how which room's
/// take went, a name a link here holds, and nothing it is answered;
/// each of its lines is said once a minute while the hold's own
/// memory holds it ([`told_of`]).
/// It changes nothing here or there, and the node passes on another
/// machine's answer whole or not at all, so a session reads no word
/// of it the node's own socket wouldn't say.
async fn stood_in_turn<S: Store>(
    node: &Shared<S>,
    (held, kind): (&str, Kind),
    machine: &str,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    writing: &OwnedWriteHalf,
    next: &mut Next,
) -> Option<std::io::Result<Vec<u8>>> {
    let named = || format!("the worker's session in {held} reads how {machine}'s take went");
    if machine == node.machine {
        told_of(held, named());
        let _turn = turn(&TURNS, lines, writing, next).await?;
        return Some(as_line(&Answer::from(node.stood(machine).await)));
    }
    if node.asks.there(machine).is_none() {
        told_of(
            held,
            format!(
                "the worker's session in {held} asks how a take went of a machine no link \
                 reaches"
            ),
        );
        let unreached = crate::node::stood::plain(&format!("no link reaches {machine} now"));
        return Some(as_line(&Reply::Err(unreached)));
    }
    let place = match places::taken(machine, held) {
        Ok(place) => place,
        Err(why) => return Some(as_line(&Reply::Err(why))),
    };
    told_of(held, named());
    let _turn = turn(&place.turn, lines, writing, next).await?;
    // Looked at again now the turn is had: a reader heard to send its
    // next line is listened to no more while it waits, so one gone
    // since would have a room asked for nobody.
    if !reads_on(writing).await {
        return None;
    }
    if !still(node, held, kind) {
        return Some(as_line(&strict_since(held)));
    }
    Some(as_line(&Answer::from(node.stood(machine).await)))
}

/// What a connection that read hears once its hold's session has said
/// strict.
pub(super) fn strict_since(held: &str) -> Reply {
    Reply::Err(format!(
        "{held} runs in the strict fence, as its session has said since this connection \
         opened, so it reads its own machine's cells alone{STRICT_ENDS}"
    ))
}

/// Answers the read `first` opens with, and each after it on `lines`,
/// for the process `asker` names, until it hangs up or asks anything else; one that
/// may not read the realm is refused once and hung up on. The sessions
/// and the machines are made in their turn ([`in_turn`]), how a room's
/// take went is asked in its own ([`stood_in_turn`]), and nothing
/// made is sent to a hold that has said strict since ([`still`]).
pub(super) async fn keep<S: Store>(
    first: First,
    shared: &Shared<S>,
    asker: Asker,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let (held, kind) = match reader(shared, asker) {
        Ok(reader) => reader,
        Err(why) => {
            // A client that hung up already hears nothing either way.
            let _ = match first {
                First::Wire(_) => write(&mut writing, &Reply::Err(why)).await,
                First::Hello(hello) => {
                    let refusal = daemon::Refusal::Refused(why);
                    write(&mut writing, &daemon::refused(&hello.id, &refusal)).await
                }
            };
            return;
        }
    };
    let mut read = match first {
        First::Hello(hello) => {
            // Which hold reads, never what it read.
            told(format!(
                "the worker's session in {held} reads the realm's cells"
            ));
            let listed = Arc::new(Listed(shared.clone(), held, kind));
            return daemon::speak(listed, hello, lines, writing).await;
        }
        First::Wire(read) => read,
    };
    // Asked as the node, vouched for as the hold's fence, since no client
    // of the node's own socket asks: a placement is held to the machines
    // an agent in that fence may run on.
    let mut node = shared.clone();
    node.client = None;
    node.client_started = None;
    // A read keeps nothing: a placement asked here isn't one the
    // placements' log tells its monitor of.
    node.placements = None;
    // Which hold reads and what it first read, once for the connection,
    // never a line for each ask; an ask of a take has its own line.
    if let Some(reads) = read.reads() {
        told(format!("the worker's session in {held} reads {reads}"));
    }
    node.vouched = Some(Arc::new(Vouched {
        by: By::Agent(kind),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let mut next = Next::Unheard;
    loop {
        // The sessions and the machines are made, and written as
        // JSON, apart from the thread this runs on, which every link's
        // hearing and sending shares, as the node's own socket answers
        // them ([`Shared::line_apart`]): a room's sessions ask here
        // alone.
        let line = match read {
            Wire::Sessions => {
                in_turn(&node, Request::Sessions, &mut lines, &writing, &mut next).await
            }
            Wire::Machines => {
                in_turn(&node, Request::Machines, &mut lines, &writing, &mut next).await
            }
            // Less what a receptor said ([`fed::latest`]).
            Wire::Messages { groups, limit } => {
                match turn(&TURNS, &mut lines, &writing, &mut next).await {
                    Some(_turn) => Some(fed::latest(&node, groups, limit).await),
                    None => None,
                }
            }
            Wire::Builders => Some(as_line(&node.answer(Request::Builders))),
            Wire::HereMark => Some(as_line(&node.answer(Request::HereMark))),
            Wire::Guarded {} => Some(as_line(&node.answer(Request::Guarded {}))),
            Wire::Place(work) => Some(as_line(&node.place_asked(&work, Counts::Never).await)),
            Wire::Stood { machine } => {
                let reads = (held.as_str(), kind);
                stood_in_turn(&node, reads, &machine, &mut lines, &writing, &mut next).await
            }
        };
        let Some(Ok(line)) = line else {
            return;
        };
        // Asked again now the answer is made: its hold's session may
        // have said strict while it was, apart from this thread.
        if !still(shared, &held, kind) {
            let _ = write(&mut writing, &strict_since(&held)).await;
            return;
        }
        if writing.write_all(&line).await.is_err() {
            return;
        }
        let line = match std::mem::take(&mut next) {
            Next::Asked(line) => line,
            Next::Ended => return,
            Next::Unheard => match lines.next_line().await {
                Ok(Some(line)) => line,
                Ok(None) | Err(_) => return,
            },
        };
        read = match serde_json::from_str(&line) {
            Ok(_) if !still(shared, &held, kind) => {
                let _ = write(&mut writing, &strict_since(&held)).await;
                return;
            }
            Ok(read) => read,
            Err(error) => {
                let refused = Reply::Err(format!("not a read of the realm: {error}"));
                let _ = write(&mut writing, &refused).await;
                return;
            }
        };
    }
}

/// The node as a read of the cells lists it, for the hold named, in the
/// fence it was judged in: the kinds in [`LISTED`], [`WORDS`] and
/// [`NEEDS`], each as the node holds it for as long as the hold is [`still`] said to
/// run so, and nothing steered. It shares no build with the node's other watches,
/// which would send a watch records without asking whether its hold
/// still reads.
struct Listed<S>(Shared<S>, String, Kind);

impl<S> Listed<S> {
    /// Whether `kind` is one its hold reads, now.
    fn reads(&self, kind: &str) -> bool {
        if !listed(kind) || !still(&self.0, &self.1, self.2) {
            return false;
        }
        if WORDS.contains(&kind) || NEEDS.contains(&kind) {
            // Which hold reads which kind, never what it held.
            let held = &self.1;
            told(format!(
                "the worker's session in {held} reads its node's {kind} records"
            ));
        }
        true
    }
}

impl<S: Store> daemon::Holds for Listed<S> {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        let mut kinds = self.0.kinds();
        kinds.retain(|kind, _| listed(kind));
        kinds
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, daemon::Record>> {
        handed(
            kind,
            self.reads(kind).then(|| self.0.records(kind)).flatten(),
        )
    }

    fn read_records(&self, kind: &str) -> Option<BTreeMap<String, daemon::Record>> {
        let read = self.reads(kind).then(|| self.0.read_records(kind));
        handed(kind, read.flatten())
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        self.reads(kind).then(|| self.0.told(kind)).flatten()
    }

    /// That the node answers, and nothing of its sources, which name
    /// kinds, files and failures beyond what is listed here.
    fn health(&self) -> Map<String, Value> {
        let mut health = self.0.health();
        health.retain(|said, _| ["version", "domain", "state"].contains(&said.as_str()));
        health
    }

    fn deep(&self, kind: &str) -> Vec<&'static str> {
        self.0.deep(kind)
    }

    fn newest_first(&self, kind: &str) -> bool {
        self.0.newest_first(kind)
    }

    fn readies(&self, kind: &str) -> bool {
        listed(kind) && self.0.readies(kind)
    }

    fn ready(&self, kind: &str) {
        if listed(kind) {
            self.0.ready(kind);
        }
    }
}

/// Why nothing is steered, updated or carried through the worker socket.
const READS_ALONE: &str = "the worker socket reads the realm and steers, updates and carries \
                           nothing";

impl<S: Store> daemon::Steers for Listed<S> {
    fn steer(
        &self,
        _address: &str,
        _said: &Value,
    ) -> impl Future<Output = Result<String, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }

    fn update(&self, _machine: &str) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }

    fn carry(
        &self,
        _quest: &str,
        _to: &str,
        _why: Option<&str>,
    ) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }
}
