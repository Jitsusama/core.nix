//! The node gathering what its own cells want told of outside sources
//! (`sense`), and holding the cover of it for a receptor to read.
//!
//! Long because its tests, more than half of it, walk each way a cell
//! could be told of more than its fence allows, or say more than its
//! bound, beside the rule that stops it.
//!
//! A cell says its senses in its presence, which is its own writing, so
//! the node takes none of it on that word: each sense is read within the
//! grammar's bounds, and its unit must be one the person's sealed table
//! opens to a cell fenced as this one is (`--senses`). The fence a cell
//! is judged by ([`fenced`]) is the strictest of what its presence
//! claims, what its process shows at this gathering and the strictest
//! it was ever seen in; where any of the three can't be told, it is
//! judged as strictly fenced, and its refusals say which. A refusal
//! says the fence is what refuses only where it is, a row opening the
//! unit to a looser cell; a unit no row holds is shut to every cell,
//! most often by how it is spelt, and its refusal names the row nearest
//! it among those open to a cell fenced as its own is judged, and to
//! every cell for a reader not known to be it ([`shut_to`]). The look is
//! made again at every gathering, so a presence that names a session
//! another process owns, or one two presences claim, is never judged by
//! an earlier look; a fence it shows is raised into the node's record
//! of fences seen, as the node's own look every two seconds is, and
//! the fence each process began in is remembered between looks, since
//! a process's environment never changes. On a machine whose sessions
//! run as another account than the node the look tells nothing of
//! them, so there one it leaves out is told by the hold the node took
//! its presence in ([`Shared::seats_fenced`]): a word read at each
//! gathering, and never raised into the fences seen.
//!
//! A look leaves a session out for a moment as it starts or loads
//! again, its presence naming a process not yet proved. So a sense
//! that only such a look shuts, one the fence its cell claims and was
//! seen in would open, isn't refused at once: it is lowered if it was
//! taken, held by no cell and judged again each second, and refused
//! only once the look has left its cell out for an
//! [`UNSHOWN_AT_MOST`].
//!
//! What is judged and what is looked at are one reading of the store:
//! the presences it read as this machine's own. The senses judged are
//! those of the very presence a claim was made from, so a file that
//! says it runs here, or one the node's state still holds after its
//! file went, is never judged by a look made of another. Only a session
//! running on this machine is gathered: a cell elsewhere is its own
//! node's, and one that ended holds nothing. One parked here that
//! was sensing is gathered as running while its park stands, its
//! holder or host running, at the fence it was last judged at
//! ([`Shared::parked_held`]), so a record of its own moving wakes it
//! ([`rousing`]). Where two
//! presences name one session the look tells the fence of no cell, so
//! every cell but one a hold tells is judged as strictly fenced while
//! both stand, and no hold tells either of the two; each of the two is
//! kept apart, so neither takes the other's place in what is open to
//! every cell.
//!
//! What the cells are taken to want is held as its cover alone, under
//! the kind [`KIND`]: the units a receptor must read, naming no cell.
//! The kind is the node's own socket's, never the worker socket's, so no
//! fenced or room lane reads what other cells want. Each sense taken,
//! lowered or refused is said once in the node's log with its asker,
//! whose address is its own word, so it is said escaped and cut to
//! [`LONGEST_SAID`] bytes.
//!
//! What senses say is bounded ([`Pace`]): a cell's may add
//! [`MOST_SAID`] lines to the log in any minute, and all cells'
//! together [`MOST_SAID_ALL`], however many presences are laid. A
//! sense newly taken or refused past either isn't taken until there
//! is room, so what is taken is always what was said. A lowering is
//! never so held, since it may be the fence's doing: it is made at
//! once, and where there is no room to say each, one line a gathering
//! says how many went. A cell's bound is counted by the session its
//! presence names, its own word, so it holds between cells that write
//! their own presence and no further; the bound across all cells is
//! the one that holds whoever writes, and a writer that spends it
//! makes others' new senses wait their turn, never their lowering:
//! room under it goes to the cell that has waited longest, whatever
//! its session is named, and to none after it until it is taken.
//!
//! The node reads no source and holds no credential here. It gathers as
//! the sessions change and at most once a [`GATHERED_EVERY`]. The node
//! runs on one thread, so its loop is held only to keep what was
//! gathered: the reading of the presences, the look at their processes
//! and the judging run on a thread of their own, and no look is made
//! where no cell says a sense or no unit is open. A reading of the
//! store that came up short (`store::Reading::whole`) says nothing of
//! the cells it left out, so nothing is judged from it and the
//! gathering stops. A gathering that stops there changes nothing
//! held, and is made again each second; that is said at the first to
//! stop and not again until one is kept, and once they have stopped
//! for a minute every sense is lowered, since nothing then says a
//! cell may still sense. A gathering is
//! woken as the node tells its sessions changed, which it does from
//! its own reading of the store, so one follows each change the node
//! itself saw. A presence is read from a file of at most 8 MiB
//! (`store::folder`), parsed once each time it changes, and gathering
//! walks its `wanting` list whole but reads only the first 32 wants of
//! the kind (`sense::asked`), so what one cell can cost a gathering is
//! bounded by that file, and what it can hold by the grammar.

mod parked;
mod rousing;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::{Notify, watch};

use super::sensed::{Tied, Tray};
use super::{Shared, asker};
use crate::daemon;
use crate::declared::Kind;
use crate::receptor;
use crate::record::{Session, State};
use crate::sense::{self, Asked, Open, Refused, Unit, Wanted, changes};
use crate::store::{self, Store};
use rousing::Rousings;

/// The kind of record that is one unit of the cover: what a receptor of
/// this machine is to read.
pub(super) const KIND: &str = sense::WANTED;

/// The least time between two gatherings: presences change many times a
/// second, and a sense said shows within this of the node reading it.
const GATHERED_EVERY: Duration = Duration::from_secs(1);

/// The most lines one cell's senses may add to the node's log in any
/// [`SAID_WITHIN`]: all a cell may say, taken and lowered, three times
/// over.
const MOST_SAID: usize = 96;

/// The most lines all cells' senses together may add to the node's log
/// in any [`SAID_WITHIN`]: ten cells' worth, whatever number of cells
/// say them.
const MOST_SAID_ALL: usize = 960;

/// How long the lines senses say are counted over, in milliseconds.
const SAID_WITHIN: i64 = 60_000;

// A cell newly says at most twice the senses it may hold in one
// gathering (`sense::asked` reads that many), and what it newly says
// is taken whole or not at all: so its own bound and the machine's
// must each have room for that, or a cell could never be taken.
const _: () = assert!(MOST_SAID >= 2 * sense::MOST && MOST_SAID_ALL >= MOST_SAID);

/// The most of a session's name its lines are counted by, in bytes: a
/// presence names its session in its own words, at any length, and
/// what is counted of it is kept a minute past the presence.
const LONGEST_COUNTED: usize = 128;

/// How long what is held stands while gatherings stop, in milliseconds:
/// past it every sense is lowered, so no cell goes on sensing what a
/// gathering might have shut to it.
const STOOD_AT_MOST: i64 = 60_000;

/// How long a sense shut only by a look that didn't tell its cell's
/// fence waits before it is refused, in milliseconds: a session that
/// starts or loads again is left out of the look for a moment.
const UNSHOWN_AT_MOST: i64 = 30_000;

/// The most said of why a gathering stopped, in bytes once escaped.
pub(super) const LONGEST_WHY: usize = 200;

/// The most units a room keeps as shut to it by the machine that made
/// it ([`Sensing::shut_by_maker`]): as many as one ask of a source
/// names.
const SHUT_BY_MAKER_MOST: usize = crate::link::SENSES_MOST;

/// How long after the machine that made a room last said a unit is
/// shut, at the soonest, that it is asked of the unit again while a
/// cell here is refused it ([`Sensing::asked_again`]): its table, or
/// its judgement of this room's fences, may have moved since without
/// its starting again, as when its own fences were at fault for a
/// time.
pub(super) const SHUT_ASKED_AGAIN: Duration = Duration::from_secs(10 * 60);

/// How much longer than [`SHUT_ASKED_AGAIN`] it may be, drawn at each
/// word ([`shut_due`]).
const SHUT_DRAWN_OVER: Duration = Duration::from_secs(5 * 60);

/// A unit the machine that made a room says is shut to the cells
/// there held as strictly as `fence` ([`Sensing::shut_by_maker`]).
struct Shut {
    /// The loosest fence it was said to be shut at.
    fence: Kind,
    /// The machine that said so.
    maker: String,
    /// When it is asked of again, drawn as it last said so.
    due: tokio::time::Instant,
}

/// When units the machine that made a room says now are shut are
/// asked of again: [`SHUT_ASKED_AGAIN`] on and up to
/// [`SHUT_DRAWN_OVER`] more, drawn evenly once a word, as every retry
/// toward a room draws its waits, so rooms it refused in one instant,
/// as when it started again, ask of it apart. A count beside the
/// clock's nanoseconds keeps two draws in one tick apart.
fn shut_due(said: tokio::time::Instant) -> tokio::time::Instant {
    static DRAWN: AtomicU32 = AtomicU32::new(0);
    let nanos = jiff::Timestamp::now().subsec_nanosecond().unsigned_abs();
    let nth = DRAWN
        .fetch_add(1, Ordering::Relaxed)
        .wrapping_mul(0x9e37_79b9);
    let drawn = super::maker_reads::mixed(nanos ^ nth) % 1000;
    said + SHUT_ASKED_AGAIN + SHUT_DRAWN_OVER * drawn / 1000
}

/// Why a gathering stopped where the store's reading of the presences
/// wasn't whole: a cell it left out may stand as it did.
const SHORT: &str = "its reading of the presences came up short";

/// What a gathering judged: what each cell is taken to sense, by its
/// session, or why it stopped before it judged any.
pub(super) type Judged = Result<BTreeMap<String, Cell>, &'static str>;

/// How much senses may say in the node's log.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pace {
    /// The most lines one cell's senses may say within `within`.
    pub most: usize,
    /// The most lines all cells' senses may say within `within`.
    pub all: usize,
    /// How long lines are counted over, in milliseconds.
    pub within: i64,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            most: MOST_SAID,
            all: MOST_SAID_ALL,
            within: SAID_WITHIN,
        }
    }
}

/// The most of a cell's address said in a line, in bytes once escaped.
/// An address the mesh gives is six letters and digits; one longer is
/// its cell's own writing.
const LONGEST_SAID: usize = 16;

/// The fence a cell is judged by for what it may sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fence {
    /// The strictest the node can tell it runs in.
    Told(Kind),
    /// None the node can tell, so it is judged as strictly fenced: why
    /// it can't be told.
    Untold(&'static str),
    /// None the node can tell, since the look alone didn't tell it
    /// ([`UNSHOWN`]), so it is judged as strictly fenced: the strictest
    /// of what its presence claims and what it was seen in, which a
    /// look that tells can only raise.
    Unshown(Kind),
}

/// Why a fence is untold where a presence names one that is none.
const UNREAD_CLAIM: &str = "its presence names as its fence a word no fence goes by";

/// Why a fence is untold where the look left its session out: who owns
/// it isn't proved, another presence claims a session here twice, the
/// machine can't say when a process started, or what runs below its
/// process couldn't all be read and it shows no fence otherwise.
const UNSHOWN: &str = "the look at this machine's processes didn't tell it";

/// Why a fence is untold where the record of fences seen can't be read.
const UNSEEN: &str = "what was kept of the fences seen here can't be read";

/// What who isn't let sense `unit` is told to do of it: a unit is
/// opened by the file this node is started with alone, never by an ask
/// nor by the person's hand, so its cell says so to its orchestrator.
fn opened_by(unit: &Unit) -> String {
    format!(
        "no ask of a cell opens it; a unit is opened in this node's table of senses, a file it \
         is started with, and that isn't the person's to do by hand: tell your orchestrator, \
         as a finding, naming {unit}"
    )
}

impl Fence {
    /// The fence its cell is held to.
    fn kind(self) -> Kind {
        self.told().unwrap_or(Kind::Strict)
    }

    /// The fence it is told to run in, or why none is told.
    fn told(self) -> Result<Kind, &'static str> {
        match self {
            Self::Told(kind) => Ok(kind),
            Self::Untold(why) => Err(why),
            Self::Unshown(_) => Err(UNSHOWN),
        }
    }
}

/// The fence the cell of `presence` is judged by: the strictest of what
/// its presence claims, what its process has `shown` at this look and
/// the strictest it was ever `seen` in. A claim can only raise it, being
/// the cell's own word, and one that can't be read is no fence told.
/// Untold too where the look didn't tell its process, or what was seen
/// of it can't be read: a cell never seen fenced reads as unfenced in
/// what was seen, so that alone never opens anything. The first of the
/// three that can't be told is the why. Where the look alone didn't
/// tell, what the other two say is kept with it ([`Fence::Unshown`]):
/// a look that tells may yet open what they would.
pub(super) fn fenced(presence: &Value, shown: Option<Kind>, seen: Option<Kind>) -> Fence {
    let claimed = match presence.get("fence") {
        None | Some(Value::Null) => Some(Kind::None),
        Some(claim) => serde_json::from_value::<Kind>(claim.clone()).ok(),
    };
    let Some(claimed) = claimed else {
        return Fence::Untold(UNREAD_CLAIM);
    };
    let Some(shown) = shown else {
        return seen.map_or(Fence::Untold(UNSHOWN), |seen| {
            Fence::Unshown(claimed.max(seen))
        });
    };
    let Some(seen) = seen else {
        return Fence::Untold(UNSEEN);
    };
    Fence::Told(claimed.max(shown).max(seen))
}

/// What one cell is taken to sense, and what of its saying isn't taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Cell {
    /// Its address, as its presence says it: its own word.
    pub address: String,
    /// The senses taken, each of a unit open to it.
    pub taken: Vec<Wanted>,
    /// Those not taken, each with why.
    pub refused: Vec<Refused>,
    /// Those neither taken nor refused yet, each with why it would be
    /// refused: shut only by a look that didn't tell this cell's
    /// fence, where the fence it claims and was seen in would open
    /// them. They wait on a look that tells ([`look_waited`]).
    pub unshown: Vec<Refused>,
    /// The fence it was held to as its senses were judged: the
    /// strictest where none could be told.
    pub fence: Kind,
    /// Why its fence couldn't be told, where it couldn't, so a refusal
    /// says that and not that it runs strict ([`Fence::told`]).
    pub untold: Option<&'static str>,
}

impl Default for Cell {
    /// One that says nothing, held as strictly fenced as any.
    fn default() -> Self {
        Self {
            address: String::new(),
            taken: Vec::new(),
            refused: Vec::new(),
            unshown: Vec::new(),
            fence: Kind::Strict,
            untold: None,
        }
    }
}

/// Whether `session` is one whose senses `here` gathers: one running on
/// this machine.
fn gathered_here(session: &Session, here: &str) -> bool {
    session.machine == here && matches!(session.state, State::Busy | State::Idle)
}

/// The sessions on `here` that `standing` describes, a store's reading
/// of the presences: each the store read as this machine's own that
/// says any want. One the store read as another machine's is left out
/// whatever machine its own words name, since no claim is made from it
/// and so no look is of it. They come in an order of their own,
/// whatever order the store read them in: by the session each names,
/// then its address, then its presence whole. Two presences may name
/// one session, and which comes first decides how each is kept
/// ([`keyed`]), so it must not move between two readings of the same
/// files.
pub(super) fn standing_here(standing: &[store::Presence], here: &str) -> Vec<Session> {
    let mut sessions: Vec<Session> = standing
        .iter()
        .filter(|presence| presence.elsewhere.is_none())
        .filter(|presence| {
            let wanting = presence.body.get("wanting").and_then(Value::as_array);
            wanting.is_some_and(|wanting| !wanting.is_empty())
        })
        .filter_map(|presence| crate::mesh::session(presence, here))
        .collect();
    sessions.sort_by(|one, other| {
        (&one.id, &one.address)
            .cmp(&(&other.id, &other.address))
            .then_with(|| one.presence.to_string().cmp(&other.presence.to_string()))
    });
    sessions
}

/// `cells`, each kept by the session it names. Where two presences name
/// one session, the second is kept by that and its place among them
/// (`SESSION#2`), so neither takes the other's place: the look tells
/// the fence of neither, and each still senses what is open to every
/// cell.
fn keyed(cells: impl IntoIterator<Item = (String, Cell)>) -> BTreeMap<String, Cell> {
    let mut keyed = BTreeMap::new();
    for (session, cell) in cells {
        let (mut key, mut place) = (session.clone(), 1);
        while keyed.contains_key(&key) {
            place += 1;
            key = format!("{session}#{place}");
        }
        keyed.insert(key, cell);
    }
    keyed
}

/// The sessions among `sessions` running on `here` that say any sense,
/// each with what it says.
pub(super) fn sensing<'a>(sessions: &'a [Session], here: &str) -> Vec<(&'a Session, Asked)> {
    sessions
        .iter()
        .filter(|session| gathered_here(session, here))
        .map(|session| (session, sense::asked(&session.presence)))
        .filter(|(_, asked)| !(asked.taken.is_empty() && asked.refused.is_empty()))
        .collect()
}

/// What the cell at `address`, judged by `fence`, is taken to sense of
/// what it `asked`: each sense whose unit `open` opens to a cell so
/// fenced. A sense of any other unit is refused by its id, saying so,
/// as is one that its source can never answer, a change
/// ([`changes::answers`]) or a unit of a source the table says
/// ([`Sources::answers`](crate::sense::Sources::answers)), so no cell
/// waits on it. Only a sense the look alone shuts waits
/// ([`Cell::unshown`]), whether or not its source could answer it:
/// refused at once, when it is refused would tell a cell the look
/// left out what a source it isn't yet let into could answer.
pub(super) fn taken_by(asked: Asked, address: &str, open: &Open, fence: Fence) -> Cell {
    let mut cell = Cell {
        address: address.to_owned(),
        taken: Vec::new(),
        refused: asked.refused,
        unshown: Vec::new(),
        fence: fence.kind(),
        untold: fence.told().err(),
    };
    for wanted in asked.taken {
        let unit = wanted.sense.unit();
        if open.opens(unit, fence.kind()) {
            match unanswered(&wanted, open) {
                None => cell.taken.push(wanted),
                Some(why) => cell.refused.push(Refused {
                    id: wanted.id,
                    why,
                    named: None,
                }),
            }
            continue;
        }
        let (why, named) = shut_to(unit, open, fence);
        let waits = matches!(fence, Fence::Unshown(known) if open.opens(unit, known));
        let refused = Refused {
            id: wanted.id,
            why,
            named,
        };
        if waits {
            cell.unshown.push(refused);
        } else {
            cell.refused.push(refused);
        }
    }
    cell
}

/// Why `unit`, which `open` opens to no cell judged by `fence`, isn't
/// open to one: as its own cell reads it and, where that holds what
/// only its cell may read, as any other reader of the refusal does.
///
/// Where a row opens the unit to a looser cell, the fence is what
/// shuts it and is said, so its cell learns of a unit it named itself
/// that a looser cell may sense it, and nothing of any other. Where no
/// row holds it, it is shut to every cell, most often by being spelt
/// another way than its row, and the refusal says so: it names the row
/// nearest it among those open to a cell fenced as this one is judged
/// ([`Open::nearest`]), saying that fence so a cell judged stricter
/// than it runs sees why a nearer row wasn't named, or says that no
/// row like it is open to such a cell.
///
/// A refusal is read by more than its cell: a session told only by the
/// name its process gives reads it, and is held to what every cell may
/// sense. So where the row was chosen among those of a looser fence,
/// the words for such a reader are made again from the rows open to
/// every cell, and no reader is handed a row shut to a stricter cell
/// than the one that could be asking.
fn shut_to(unit: &Unit, open: &Open, fence: Fence) -> (String, Option<String>) {
    if open.names(unit) {
        let why = match fence.told() {
            Ok(kind) => {
                format!(
                    "{unit} isn't open on this machine to a cell that runs {kind}: the fence is \
                     why, and no ask of a cell under it lifts that, nor is it the person's to do \
                     by hand: tell your orchestrator, as a finding, that a cell that runs {kind} \
                     wants {unit}"
                )
            }
            Err(untold) => format!(
                "{unit} isn't open on this machine to a cell whose fence can't be told: \
                 {untold}; it is held to what is open to every cell, and no ask of such a cell \
                 tells its fence, nor is it the person's to do by hand: tell your orchestrator, \
                 as a finding, that a cell whose fence can't be told wants {unit}"
            ),
        };
        return (why, None);
    }
    let near = |fence: Kind, judged: &str| match open.nearest(unit, fence) {
        Some(row) => format!(
            "{unit} isn't open on this machine to any cell: the nearest unit open to {judged} \
             is {row}"
        ),
        None => format!(
            "{unit} isn't open on this machine to any cell, and no unit of {} like it is open \
             to {judged}: {}",
            unit.source(),
            opened_by(unit)
        ),
    };
    let judged = match fence.told() {
        Ok(kind) => format!("a cell that runs {kind}"),
        Err(untold) => format!("a cell whose fence can't be told ({untold})"),
    };
    let named = (fence.kind() != Kind::Strict).then(|| near(Kind::Strict, "every cell"));
    (near(fence.kind(), &judged), named)
}

/// Why the source of what `wanted` senses can never answer it, where
/// it is a source this node knows the fields of: its own, or one the
/// table `open` says.
fn unanswered(wanted: &Wanted, open: &Open) -> Option<String> {
    let sense = &wanted.sense;
    if sense.unit().source() == changes::SOURCE {
        return changes::answers(sense).err();
    }
    open.sources().answers(sense)?.err()
}

/// What each cell among `sessions` running on `here` is taken to sense,
/// by its session: each judged against `open` by its fence ([`fenced`]),
/// from what the look at this gathering has `shown` of each session and
/// the strictest each was ever `seen` in. A session either leaves out is
/// one it couldn't tell.
pub(super) fn gathered(
    sessions: &[Session],
    here: &str,
    open: &Open,
    shown: &BTreeMap<String, Kind>,
    seen: &BTreeMap<String, Kind>,
) -> BTreeMap<String, Cell> {
    let judged = sensing(sessions, here).into_iter().map(|(session, asked)| {
        let fence = fenced(
            &session.presence,
            shown.get(&session.id).copied(),
            seen.get(&session.id).copied(),
        );
        let cell = taken_by(asked, &session.address, open, fence);
        (session.id.clone(), cell)
    });
    keyed(judged)
}

/// What each of `sessions` is refused where no unit is open, with no
/// look made: every sense, saying that and nothing of its fence, which
/// was never in question.
pub(super) fn shut(sessions: &[Session], here: &str) -> BTreeMap<String, Cell> {
    let refused = sensing(sessions, here).into_iter().map(|(session, asked)| {
        let mut cell = Cell {
            address: session.address.clone(),
            taken: Vec::new(),
            refused: asked.refused,
            unshown: Vec::new(),
            fence: Kind::Strict,
            untold: None,
        };
        for wanted in asked.taken {
            let unit = wanted.sense.unit();
            let why = format!(
                "{unit} isn't open on this machine, where no unit is open: {}",
                opened_by(unit)
            );
            cell.refused.push(Refused {
                id: wanted.id,
                why,
                named: None,
            });
        }
        (session.id.clone(), cell)
    });
    keyed(refused)
}

/// What a room asks its maker to read of one source for it
/// ([`Sensing::asked_of_maker`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ToMaker {
    /// Each unit, lowest first.
    pub units: Vec<String>,
    /// The fence each is asked at.
    pub fences: BTreeMap<String, Kind>,
}

/// What the cells of this machine are taken to sense, as last gathered.
pub(super) struct Sensing {
    /// The file the person's table of open units is read from.
    file: Option<PathBuf>,
    held: Mutex<Held>,
    /// Told as the cover changes.
    told: watch::Sender<u64>,
    /// The fence each process began in and what was said of each
    /// session raised, kept between the looks of this gathering and of
    /// the node's own every two seconds (`asker::shown_fences`), so the
    /// two say a raised session once between them.
    pub(super) began: Arc<asker::Began>,
    /// How much senses may say.
    pace: Pace,
    /// What each cell is told of what it senses.
    pub(super) tray: Tray,
    /// Which cells each source's receptor fed of late, as ties say.
    pub(super) tied: Tied,
    /// Why what the tray rested as wasn't taken up again, where it
    /// wasn't, said as gathering starts.
    unrested: Option<String>,
    /// Told as what a receptor's record says is wanted of it may have
    /// moved: the cover, or whether the node knows it at all.
    counted: watch::Sender<u64>,
    /// The receptors said left out, of sources this node keeps none
    /// of, so each is said once for as long as it stays.
    left_out: Mutex<BTreeSet<receptor::Source>>,
    /// Told as the node comes to serve more receptors than it did, its
    /// table read, so those it holds are judged again at once.
    serves_more: Arc<Notify>,
    /// Each unit the machine that made this room says is shut to the
    /// cells here held as strictly as a fence, by the unit as written:
    /// the loosest such fence, that machine's name and when it last
    /// said so.
    shut_by_maker: Mutex<BTreeMap<String, Shut>>,
    /// Each unit a cell was refused at the last gathering as its
    /// maker shut it, with the strictest fence of those refused it.
    refused_last: Mutex<BTreeMap<String, Kind>>,
    /// Told as the machine that made this room says again that a
    /// unit kept as shut is shut, so when it is next asked of again
    /// is read anew ([`Self::shut_said_again`]).
    shut_said: Notify,
    /// Each unit each cell here sensed at the last gathering, by its
    /// session, so a cell that comes to sense a unit anew is told.
    sensed_last: Mutex<BTreeSet<(String, String)>>,
    /// The cells parked here whose senses are kept, which a record of
    /// their own moving wakes.
    rousings: Rousings,
}

#[derive(Default)]
struct Held {
    /// Each sensing cell, by its session.
    cells: BTreeMap<String, Cell>,
    /// The cover of every sense taken, each unit with when it was first
    /// in it, in milliseconds since the epoch.
    cover: BTreeMap<Unit, i64>,
    /// Each unit a room asks of ([`Tray::asked_by_rooms`]) as last
    /// taken, with when it was first asked of, in milliseconds since
    /// the epoch: read for the room beside the cover.
    roomed: BTreeMap<Unit, i64>,
    /// What each session's senses have added to the log of late. No
    /// more lines are held here than in `all`, which counts each too.
    paced: BTreeMap<String, Said>,
    /// What every cell's senses have added to the log of late.
    all: Said,
    /// Since when each session standing has waited for room to say
    /// what it newly senses, in milliseconds since the epoch.
    waits: BTreeMap<String, i64>,
    /// Each session some of whose senses wait on a look that tells
    /// its fence.
    looks: BTreeMap<String, Look>,
    /// Whether a cell waits on all cells' room for its senses' lines.
    crowded: bool,
    /// Whether a cell's change of senses waits to be taken, or a sense
    /// waits on a look that tells.
    behind: bool,
    /// When gatherings began to stop, where the last one did.
    stopped: Option<i64>,
    /// Whether the cover is what a gathering found: not before the
    /// first is kept, nor once they have stopped for a
    /// [`STOOD_AT_MOST`], when what cells want is no longer known.
    gathered: bool,
}

/// The lines some senses have added to the node's log within the time
/// they are counted over.
#[derive(Default)]
struct Said {
    /// When each was said, in milliseconds since the epoch.
    at: VecDeque<i64>,
    /// When it was last said that no more are taken, if within that
    /// time.
    told: Option<i64>,
}

impl Said {
    /// Forgets what was said `within` or longer before `now`. What was
    /// said after `now`, as lines are once a clock is set back, is
    /// counted as said now: so the bound holds across the step, and
    /// nothing is held for longer than `within` after it.
    fn turn(&mut self, now: i64, within: i64) {
        let counted = |at: i64| now.saturating_sub(at) < within;
        for at in &mut self.at {
            *at = (*at).min(now);
        }
        self.at.retain(|at| counted(*at));
        self.told = self
            .told
            .map(|told| told.min(now))
            .filter(|told| counted(*told));
    }

    /// How many more lines may be said where `most` may.
    fn room(&self, most: usize) -> usize {
        most.saturating_sub(self.at.len())
    }

    /// Counts `lines` said at `now`.
    fn count(&mut self, now: i64, lines: usize) {
        self.at.extend(std::iter::repeat_n(now, lines));
    }

    /// Whether nothing is counted and nothing was told.
    fn idle(&self) -> bool {
        self.at.is_empty() && self.told.is_none()
    }
}

impl Held {
    /// Takes `units` as what rooms ask of as of `now`, each keeping
    /// when it was first asked of; whether that moved.
    fn rooms_ask(&mut self, units: BTreeSet<Unit>, now: i64) -> bool {
        let roomed: BTreeMap<Unit, i64> = units
            .into_iter()
            .map(|unit| {
                let since = self.roomed.get(&unit).copied().unwrap_or(now);
                (unit, since)
            })
            .collect();
        let moved = !roomed.keys().eq(self.roomed.keys());
        self.roomed = roomed;
        moved
    }

    /// What receptors are asked to read: the cover, and each unit a
    /// room asks of beside it, with when each was first in either.
    fn read(&self) -> impl Iterator<Item = (&Unit, &i64)> {
        let roomed = self.roomed.iter();
        let beside = roomed.filter(|(unit, _)| !self.cover.contains_key(*unit));
        self.cover.iter().chain(beside)
    }

    /// The line to say of each session of `on_look` whose wait isn't
    /// yet said, as of `now`, each counted against its cell's bound
    /// and all cells' as a sense's line is ([`Pace`]). None is said
    /// while a cell waits on all cells' room, so no session that
    /// begins to wait takes room ahead of one. A line held back so,
    /// or by having no room, is said at the first gathering it may
    /// be, or never where the wait ends first: that ends within an
    /// [`UNSHOWN_AT_MOST`], in lines of its own. So each line says
    /// what is left of its wait as it is said, which is all of it
    /// only where the line isn't held back. That is how long until
    /// the senses are refused: the lines that say they are wait on
    /// room as any do, so they may come later, and a line once said
    /// isn't said again where a clock steps after it.
    fn look_said(&mut self, on_look: &[LookedFor], pace: Pace, now: i64) -> Vec<String> {
        let mut lines = Vec::new();
        if self.crowded {
            return lines;
        }
        for waits in on_look.iter().filter(|waits| waits.unsaid) {
            let counted_by = counted_by(&waits.session).to_owned();
            let said = self.paced.entry(counted_by).or_default();
            if said.room(pace.most).min(self.all.room(pace.all)) == 0 {
                continue;
            }
            said.count(now, 1);
            self.all.count(now, 1);
            if let Some(look) = self.looks.get_mut(&waits.session) {
                look.said = true;
            }
            lines.push(format!(
                "mycelium: the look at this machine's processes didn't tell the fence of {}, \
                 with {} waiting on it, refused in {} unless a look tells it first",
                named(&waits.address),
                counted(waits.senses, "sense"),
                counted(seconds_left(waits.left), "second")
            ));
        }
        lines
    }
}

/// A session some of whose senses wait on a look that tells its fence.
struct LookedFor {
    /// The session, as its cell is kept by.
    session: String,
    /// Its cell's address, its own word.
    address: String,
    /// How many of its senses wait.
    senses: usize,
    /// How long they still have to wait, in milliseconds.
    left: i64,
    /// Whether the log has yet to say that they wait.
    unsaid: bool,
}

/// A look that hasn't told the fence of a session some of whose senses
/// wait on it.
struct Look {
    /// Since when it hasn't, in milliseconds since the epoch: before
    /// any clock once those senses are refused.
    since: i64,
    /// Whether the log has said that they wait.
    said: bool,
}

/// Settles what of `cells` waits on a look that didn't tell its cell's
/// fence ([`Cell::unshown`]), as of `now`, and answers the sessions
/// left waiting. Since when the look has left each session out is
/// counted in `looks`, from the first gathering at which it did:
/// within an [`UNSHOWN_AT_MOST`] of that, what waits is left out of
/// its cell, neither taken nor refused; past it, each is refused, so
/// no cell waits for longer on a look that never tells, and they stay
/// refused while the look leaves it out, whatever the clock does. A
/// session none of whose senses wait is forgotten, so a look that
/// tells and then stops is waited on anew.
fn look_waited(
    cells: &mut BTreeMap<String, Cell>,
    looks: &mut BTreeMap<String, Look>,
    now: i64,
) -> Vec<LookedFor> {
    looks.retain(|session, _| {
        cells
            .get(session)
            .is_some_and(|cell| !cell.unshown.is_empty())
    });
    let mut waiting = Vec::new();
    for (session, cell) in cells.iter_mut() {
        let unshown = std::mem::take(&mut cell.unshown);
        if unshown.is_empty() {
            continue;
        }
        // A wait dated after now, as after a clock is set back, began
        // now.
        let look = looks.entry(session.clone()).or_insert(Look {
            since: now,
            said: false,
        });
        look.since = look.since.min(now);
        if now.saturating_sub(look.since) >= UNSHOWN_AT_MOST {
            // Dated before any clock, so one set back takes back no
            // refusal.
            look.since = i64::MIN;
            cell.refused.extend(unshown);
            continue;
        }
        waiting.push(LookedFor {
            session: session.clone(),
            address: cell.address.clone(),
            senses: unshown.len(),
            left: UNSHOWN_AT_MOST - now.saturating_sub(look.since),
            unsaid: !look.said,
        });
    }
    cells.retain(|_, cell| !cell.taken.is_empty() || !cell.refused.is_empty());
    waiting
}

/// Each sense a gathering judged a cell of `cells` to want, by its
/// session and its want's id: those taken and those that wait on a
/// look that tells the cell's fence. A sense among them that no cell
/// comes to hold, lowered while it waits, keeps its record set aside
/// ([`Tray::stand_asked`](super::sensed::Tray::stand_asked)).
fn judged_wanted(cells: &BTreeMap<String, Cell>) -> BTreeSet<(String, String)> {
    let wanted = |(session, cell): (&String, &Cell)| {
        let taken = cell.taken.iter().map(|wanted| &wanted.id);
        let unshown = cell.unshown.iter().map(|refused| &refused.id);
        let keyed = |id: &String| (session.clone(), id.clone());
        taken.chain(unshown).map(keyed).collect::<Vec<_>>()
    };
    cells.iter().flat_map(wanted).collect()
}

/// The lines saying what moved of one cell's senses.
#[derive(Default)]
struct Moved {
    /// Each sense no longer taken as it was.
    lowered: Vec<String>,
    /// Each sense newly taken, then each newly refused.
    raised: Vec<String>,
}

impl Sensing {
    /// Nothing gathered yet, the table of open units to be read from
    /// `file`.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self {
            file,
            held: Mutex::default(),
            told: watch::Sender::new(0),
            began: Arc::default(),
            pace: Pace::default(),
            tray: Tray::at(None).0,
            tied: Tied::default(),
            unrested: None,
            counted: watch::Sender::new(0),
            left_out: Mutex::default(),
            serves_more: Arc::default(),
            shut_by_maker: Mutex::default(),
            refused_last: Mutex::default(),
            shut_said: Notify::new(),
            sensed_last: Mutex::default(),
            rousings: Rousings::default(),
        }
    }

    /// Takes the table read as the node started, `open`: the tray is
    /// opened to it, and whoever judges the node's receptors is told,
    /// since from here on it serves those of the sources the table
    /// says ([`Self::keeps`]). The tray is opened before the telling,
    /// so a judging the telling starts reads the table; and the
    /// telling is kept for one who isn't yet waiting, as the keeper
    /// of a node that reads its table while its folder is first
    /// judged isn't.
    pub(super) fn opened(&self, open: &Open) {
        self.tray.opened(open);
        self.serves_more.notify_one();
    }

    /// Whether the table read as the node started has been taken
    /// ([`Self::opened`]), whatever it said.
    pub(super) fn table_read(&self) -> bool {
        self.tray.is_opened()
    }

    /// What is told as the node comes to serve more receptors, its
    /// table read ([`Self::opened`]).
    pub(super) fn serves_more(&self) -> Arc<Notify> {
        Arc::clone(&self.serves_more)
    }

    /// As it is, its tray taken up as it rested in `folder`, the
    /// receptors' folder, and resting there from now on.
    pub(super) fn resting_in(mut self, folder: Option<&Path>) -> Self {
        (self.tray, self.unrested) = Tray::at(folder);
        self
    }

    /// As [`Self::at`], its senses saying as much as `pace` allows.
    #[cfg(test)]
    fn paced(file: Option<PathBuf>, pace: Pace) -> Self {
        Self {
            pace,
            ..Self::at(file)
        }
    }

    /// Told as the cover changes.
    pub(super) fn told(&self) -> watch::Receiver<u64> {
        self.told.subscribe()
    }

    /// Told as what [`Self::wanted_of`] says may have moved.
    pub(super) fn counted(&self) -> watch::Receiver<u64> {
        self.counted.subscribe()
    }

    /// Takes what this node's rooms ask of as of `now` into what its
    /// receptors are asked to read ([`Self::records`]), telling the
    /// cover's watchers where that moved. A room reads no source, so
    /// a unit only a room asks of is read here or never.
    pub(super) fn rooms_asked(&self, now: i64) {
        let units = self.tray.asked_by_rooms();
        let moved = self.lock().rooms_ask(units, now);
        self.tell(moved, moved);
    }

    /// What a room asks the machine that made it to read for it, by
    /// source: each unit its cells sense, lowest first, with the
    /// strictest fence of the cells that sense it, which is the
    /// node's own judgement and never a cell's word. At most
    /// [`SENSES_MOST`](crate::link::SENSES_MOST) units a source, the
    /// lowest, since that end takes no more in one ask. Beside them,
    /// each unit asked of again ([`Self::asked_again`]), at the
    /// strictest fence of the cells refused it.
    pub(super) fn asked_of_maker(&self) -> BTreeMap<String, ToMaker> {
        let mut fences: BTreeMap<Unit, Kind> = BTreeMap::new();
        let mut ask = |unit: &Unit, at: Kind| {
            let fence = fences.entry(unit.clone()).or_insert(at);
            *fence = (*fence).max(at);
        };
        let held = self.lock();
        for cell in held.cells.values() {
            for wanted in &cell.taken {
                ask(wanted.sense.unit(), cell.fence);
            }
        }
        drop(held);
        for (unit, fence) in self.asked_again() {
            ask(&unit, fence);
        }
        let mut asked: BTreeMap<String, ToMaker> = BTreeMap::new();
        for (unit, fence) in fences {
            let to = asked.entry(unit.source().to_owned()).or_default();
            if to.units.len() < crate::link::SENSES_MOST {
                to.units.push(unit.to_string());
                to.fences.insert(unit.to_string(), fence);
            }
        }
        asked
    }

    /// Keeps that `maker`, the machine that made this room, says each
    /// of `shut` is shut to a cell held as strictly as `fences` says it
    /// was asked at, so each cell here so held is refused it from the
    /// next gathering on ([`Self::refused_by_maker`]): whether that
    /// moved what is kept. Only a unit `fences` names, one this room
    /// asked of, is kept, at the loosest fence it was shut at, till a
    /// cell here comes to sense it anew or that machine answers again
    /// after asks of it failed or a new link reaches it
    /// ([`Self::let_go_of_maker`]), or answers an ask of it without
    /// saying so ([`Self::opened_by_maker`]), as it is asked
    /// [`SHUT_ASKED_AGAIN`] or a little longer after it last said so
    /// ([`shut_due`]); one said again is kept as said now. At most
    /// [`SHUT_BY_MAKER_MOST`] are, and one past them is asked of again
    /// as cells sense it. What the tray held of one newly kept is let
    /// go of ([`Tray::let_go_of_shut`]): it is no newer than the word.
    pub(super) fn shut_by_maker(
        &self,
        maker: &str,
        shut: &[String],
        fences: &BTreeMap<String, Kind>,
    ) -> bool {
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (mut moved, mut again, mut newly) = (false, false, Vec::new());
        let due = shut_due(tokio::time::Instant::now());
        for unit in shut {
            let Some(&fence) = fences.get(unit) else {
                continue;
            };
            let room = kept.len() < SHUT_BY_MAKER_MOST;
            let maker = maker.to_owned();
            match kept.get_mut(unit) {
                Some(held) if held.fence <= fence => {
                    held.due = due;
                    again = true;
                    continue;
                }
                Some(held) => *held = Shut { fence, maker, due },
                None if room => {
                    kept.insert(unit.clone(), Shut { fence, maker, due });
                }
                None => continue,
            }
            newly.extend(Unit::parse(unit));
            moved = true;
        }
        drop(kept);
        if again {
            self.shut_said.notify_one();
        }
        self.tray.let_go_of_shut(&newly);
        moved
    }

    /// `cells` with each sense refused whose unit the machine that
    /// made this room says is shut to a cell held as strictly as its
    /// cell is ([`Self::shut_by_maker`]), saying that machine and
    /// the fence. Its cell is told that a looser cell may sense it
    /// there, and nothing of any other unit. A unit a cell senses that
    /// it didn't at the last gathering is let go of first, so it is
    /// asked of that machine again, as often as cells here come to
    /// sense it. Anew is the gathering's word, not the cell's ask: a
    /// sense said all along is new where the last gathering took it
    /// from no cell, as where it found none sensing or no unit open.
    fn refused_by_maker(&self, cells: &mut BTreeMap<String, Cell>) {
        let sensed: BTreeSet<(String, String)> = cells
            .iter()
            .flat_map(|(session, cell)| {
                let units = cell.taken.iter().map(|wanted| wanted.sense.unit());
                units.map(|unit| (session.clone(), unit.to_string()))
            })
            .collect();
        let mut last = (self.sensed_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for (_, unit) in sensed.difference(&last) {
            kept.remove(unit);
        }
        *last = sensed;
        drop(last);
        let mut refused: BTreeMap<String, Kind> = BTreeMap::new();
        if kept.is_empty() {
            drop(kept);
            self.refused_last_are(refused);
            return;
        }
        for cell in cells.values_mut() {
            let fence = cell.fence;
            let judged = match cell.untold {
                Some(untold) => format!("a cell whose fence can't be told ({untold})"),
                None => format!("a cell that runs {fence}"),
            };
            let shut = |wanted: &Wanted| {
                let unit = wanted.sense.unit().to_string();
                let held = kept.get(&unit).filter(|held| fence >= held.fence)?;
                let maker = &held.maker;
                let why = format!(
                    "{unit} isn't open on {maker}, the machine that made this room and \
                     reads it for it, to {judged}: no ask of a cell here opens it, nor is it \
                     the person's to do by hand: tell your orchestrator, as a finding, that \
                     {judged} on this room wants {unit}"
                );
                Some((unit, why))
            };
            let mut taken = Vec::new();
            for wanted in std::mem::take(&mut cell.taken) {
                match shut(&wanted) {
                    Some((unit, why)) => {
                        let at = refused.entry(unit).or_insert(fence);
                        *at = (*at).max(fence);
                        cell.refused.push(Refused {
                            id: wanted.id,
                            why,
                            named: None,
                        });
                    }
                    None => taken.push(wanted),
                }
            }
            cell.taken = taken;
        }
        drop(kept);
        self.refused_last_are(refused);
    }

    /// Keeps `refused` as what cells were refused at the last
    /// gathering as the machine that made this room shut it.
    fn refused_last_are(&self, refused: BTreeMap<String, Kind>) {
        *(self.refused_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = refused;
    }

    /// Each unit a cell here was refused at the last gathering as the
    /// machine that made this room said it is shut
    /// ([`Self::refused_by_maker`]), where it last said so
    /// [`SHUT_ASKED_AGAIN`] or longer ago, as drawn then
    /// ([`shut_due`]), with the strictest fence of
    /// the cells refused it: that machine is asked of each again, so
    /// one it opens since is told ([`Self::opened_by_maker`]). Its
    /// cells stay refused till then, so none is told twice.
    pub(super) fn asked_again(&self) -> Vec<(Unit, Kind)> {
        let now = tokio::time::Instant::now();
        let refused = (self.refused_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        refused
            .into_iter()
            .filter(|(unit, _)| kept.get(unit).is_some_and(|held| held.due <= now))
            .filter_map(|(unit, fence)| Some((Unit::parse(&unit).ok()?, fence)))
            .collect()
    }

    /// Waits till the machine that made this room says again that a
    /// unit kept as shut is shut ([`Self::shut_by_maker`]), which
    /// moves when it is next asked of again
    /// ([`Self::shut_asked_again_at`]) and wakes nothing else.
    pub(super) async fn shut_said_again(&self) {
        self.shut_said.notified().await;
    }

    /// When the next unit kept as shut comes to be asked of again
    /// ([`Self::asked_again`]): the soonest after now, none where
    /// none is to come, so one already asked of again wakes nothing.
    pub(super) fn shut_asked_again_at(&self) -> Option<tokio::time::Instant> {
        let now = tokio::time::Instant::now();
        let kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        kept.values()
            .map(|held| held.due)
            .filter(|due| *due > now)
            .min()
    }

    /// Lets go of each of `units` that `maker` was kept as saying is
    /// shut ([`Self::shut_by_maker`]) as it answers an ask of it
    /// without saying so, asked at `fences`: how many were let go, so
    /// each cell refused it senses it again from the next gathering.
    /// Only one asked at its kept fence or stricter is, so an answer
    /// to a looser cell's ask opens nothing to a stricter one.
    pub(super) fn opened_by_maker(
        &self,
        maker: &str,
        units: &[String],
        fences: &BTreeMap<String, Kind>,
    ) -> usize {
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was = kept.len();
        for unit in units {
            let opened = kept.get(unit).is_some_and(|held| {
                held.maker == maker && fences.get(unit).is_some_and(|at| *at >= held.fence)
            });
            if opened {
                kept.remove(unit);
            }
        }
        was - kept.len()
    }

    /// Lets go of each unit `maker` was kept as saying is shut
    /// ([`Self::shut_by_maker`]), as it answers again after asks of it
    /// failed or a new link reaches it, since it may have read its
    /// table anew as it started, or judge this room's fences anew:
    /// how many were let go, each to be asked of once more.
    pub(super) fn let_go_of_maker(&self, maker: &str) -> usize {
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was = kept.len();
        kept.retain(|_, held| held.maker != maker);
        was - kept.len()
    }

    /// What receptors are asked to read as the daemon interface holds
    /// it: the cover and what rooms ask of beside it
    /// ([`Self::rooms_asked`]), a record a unit, saying the unit and
    /// nothing of who wants it.
    pub(super) fn records(&self) -> BTreeMap<String, Value> {
        self.lock()
            .read()
            .map(|(unit, since)| {
                let unit = unit.to_string();
                let record = daemon::record(KIND, &unit, *since, json!({"unit": unit}));
                (daemon::key(KIND, &unit), record)
            })
            .collect()
    }

    /// Whether a gathering is to be made again though no presence moved:
    /// a cell's change of senses waits to be taken, having said all it
    /// may for now, a sense waits on a look that tells its cell's
    /// fence, or the last gathering stopped.
    fn behind(&self) -> bool {
        self.lock().behind
    }

    /// Marks that a gathering stopped at `now` before it judged
    /// anything, as `why` tells it, and is to be made again; the lines
    /// to say of it. What is held stands as it was, since a gathering
    /// that judged nothing says nothing of what cells sense: that is
    /// said at the first of the gatherings that stop one after another,
    /// with `why` escaped and cut to [`LONGEST_WHY`] bytes, and not
    /// again until one is kept. Once they have stopped for a
    /// [`STOOD_AT_MOST`] every sense is lowered, which is said once, so
    /// a cell whose fence rose meanwhile doesn't go on sensing; and
    /// from then no count is said of what cells want, with or without
    /// a sense to lower, since none is known until a gathering is kept.
    pub(super) fn stopped(&self, why: &str, now: i64) -> Vec<String> {
        let mut held = self.lock();
        held.behind = true;
        let Some(since) = held.stopped else {
            held.stopped = Some(now);
            return vec![format!(
                "mycelium: a gathering of senses stopped, so they stand as they were for up \
                 to a minute: {}",
                cut(why, LONGEST_WHY)
            )];
        };
        if (0..STOOD_AT_MOST).contains(&now.saturating_sub(since)) {
            return Vec::new();
        }
        let counted = std::mem::take(&mut held.gathered);
        let sensing = !held.cells.is_empty();
        held.cells.clear();
        held.looks.clear();
        let rested = if sensing {
            self.tray.stand(&held.cells, now)
        } else {
            self.tray.aside_let_go();
            None
        };
        let covered = !held.cover.is_empty();
        held.cover.clear();
        drop(held);
        self.tell(covered, counted);
        if !sensing {
            return Vec::new();
        }
        let lowered = "mycelium: gatherings of senses have stopped for a minute, so every sense \
                       is lowered until one is made";
        std::iter::once(lowered.to_owned()).chain(rested).collect()
    }

    /// Holds `cells`, each by its session, as what is sensed at `now`
    /// (milliseconds since the epoch), telling the cover's watchers
    /// where it changed; the lines to say of it: each sense lowered and
    /// each newly taken or refused, with its asker.
    ///
    /// Each line is counted against its cell's bound and against all
    /// cells' ([`Pace`]), over the time before `now` that they are
    /// counted in. A lowering is always made, and where there is no
    /// room to say each sense lowered, one line says how many went at
    /// this gathering, of how many cells. What a cell newly senses, or
    /// is newly refused, is taken whole or not at all: where there is
    /// no room to say it, it isn't taken, and until there is the cell
    /// holds only what it both sensed and senses. That is said once in
    /// that time: of the cell where its own bound is what lacks, and
    /// else of the machine, with how much waits. Room under the
    /// machine's bound goes to the cell that has waited longest, and to
    /// none after it until it is taken, so no cell waits for more than
    /// a turn of each other cell whatever its session is named.
    ///
    /// A sense that waits on a look that tells its cell's fence is
    /// left out first ([`look_waited`]), so it is lowered where it was
    /// taken and nothing is said of it but that it waits
    /// ([`Held::look_said`]): once, at the first gathering with room
    /// for the line, or not at all where the wait ends before one.
    /// While any waits, a gathering is made again.
    pub(super) fn keep(&self, mut cells: BTreeMap<String, Cell>, now: i64) -> Vec<String> {
        let mut held = self.lock();
        let asked = judged_wanted(&cells);
        let on_look = look_waited(&mut cells, &mut held.looks, now);
        let (mut lines, changed, counted) = self.keep_settled(&mut held, cells, &asked, now);
        let roomed = held.rooms_ask(self.tray.asked_by_rooms(), now);
        held.behind |= !on_look.is_empty();
        lines.extend(held.look_said(&on_look, self.pace, now));
        drop(held);
        self.tell(changed || roomed, counted || roomed);
        lines
    }

    /// [`Self::keep`] of `cells` once what waits on a look is left out
    /// of them, in what is `held`: the lines to say, whether the cover
    /// changed, and whether what receptors' records count may have
    /// moved.
    fn keep_settled(
        &self,
        held: &mut Held,
        mut cells: BTreeMap<String, Cell>,
        asked: &BTreeSet<(String, String)>,
        now: i64,
    ) -> (Vec<String>, bool, bool) {
        let pace = self.pace;
        let Held {
            cells: was,
            cover,
            paced,
            all,
            waits,
            behind,
            stopped,
            gathered,
            crowded,
            ..
        } = held;
        *stopped = None;
        let first = !std::mem::replace(gathered, true);
        all.turn(now, pace.within);
        for said in paced.values_mut() {
            said.turn(now, pace.within);
        }
        let sessions: BTreeSet<String> = was.keys().chain(cells.keys()).cloned().collect();
        let mut lines = Vec::new();
        // Every lowering first, since none is held: what it says takes
        // room ahead of anything newly taken.
        let (mut unsaid, mut unsaid_of) = (0, 0);
        let mut raising = Vec::new();
        for session in sessions {
            let Moved { lowered, raised } = moved(was.get(&session), cells.get(&session));
            if !lowered.is_empty() {
                let said = paced.entry(counted_by(&session).to_owned()).or_default();
                if lowered.len() <= said.room(pace.most).min(all.room(pace.all)) {
                    said.count(now, lowered.len());
                    all.count(now, lowered.len());
                    lines.extend(lowered);
                } else {
                    unsaid += lowered.len();
                    unsaid_of += 1;
                }
            }
            if !raised.is_empty() {
                // A wait dated after now, as after a clock is set back,
                // began now.
                let since = waits.get(&session).map_or(now, |since| (*since).min(now));
                raising.push((since, session, raised));
            }
        }
        if unsaid > 0 {
            lines.push(format!(
                "mycelium: {} of {} lowered with no line each, since senses have said all they \
                 may in a minute",
                counted(unsaid, "sense"),
                counted(unsaid_of, "cell")
            ));
        }
        // Then what is newly said, longest waiting first.
        raising.sort();
        waits.clear();
        let (mut waiting, mut waiting_of) = (0, 0);
        for (since, session, raised) in raising {
            let (before, after) = (was.get(&session), cells.get(&session));
            let said = paced.entry(counted_by(&session).to_owned()).or_default();
            let own = said.room(pace.most);
            // Once a cell waits on the machine's room, none after it
            // takes any: or small changes would pass a large one for
            // as long as they kept coming.
            if raised.len() <= own && waiting == 0 && raised.len() <= all.room(pace.all) {
                said.count(now, raised.len());
                all.count(now, raised.len());
                lines.extend(raised);
                continue;
            }
            if raised.len() > own {
                if said.told.is_none() {
                    said.told = Some(now);
                    let who = after.or(before).map_or("", |cell| &cell.address[..]);
                    lines.push(format!(
                        "mycelium: the senses of {} have said all a cell's may in a minute, \
                         so no more of them are taken until there is room",
                        named(who)
                    ));
                }
            } else {
                waiting += raised.len();
                waiting_of += 1;
            }
            match stood(before, after) {
                Some(stands) => cells.insert(session.clone(), stands),
                None => cells.remove(&session),
            };
            waits.insert(session, since);
        }
        *behind = !waits.is_empty();
        *crowded = waiting > 0;
        if waiting > 0 && all.told.is_none() {
            all.told = Some(now);
            lines.push(format!(
                "mycelium: the senses of this machine's cells have said all they may in a \
                 minute, so {} of {} wait until there is room",
                counted(waiting, "sense"),
                counted(waiting_of, "cell")
            ));
        }
        paced.retain(|_, said| !said.idle());
        let covered = covering(&cells, cover, now);
        let changed = covered != *cover;
        *cover = covered;
        *was = cells;
        lines.extend(self.tray.stand_asked(was, asked, now));
        (lines, changed, changed || first)
    }

    /// Tells the cover's watchers where it `changed`, and those of
    /// what receptors' records count where what is `counted` moved:
    /// with the cover, and as a count comes to be known.
    fn tell(&self, changed: bool, counted: bool) {
        if changed {
            self.told.send_modify(|said| *said += 1);
        }
        if counted {
            self.counted.send_modify(|said| *said += 1);
        }
    }

    /// Whether this node serves a receptor of `source`: of each of the
    /// seven that count for a person, of `changes`, and of a source
    /// the table read as the node started says, not until it has read
    /// it.
    pub(super) fn keeps(&self, source: &receptor::Source) -> bool {
        match source {
            receptor::Source::Said(name) => {
                name.as_str() == changes::SOURCE || self.tray.says(name.as_str())
            }
            _ => true,
        }
    }

    /// What to say of the receptors `held` that this node serves none
    /// of ([`Self::keeps`]): a line each, once for as long as it is
    /// held, and none until the table is read, before which nothing is
    /// left out for good. A reader started for a source its node's
    /// table doesn't say would else run unseen, its rounds made and
    /// its cell nowhere.
    pub(super) fn left_out<'a>(
        &self,
        held: impl Iterator<Item = &'a receptor::Source>,
    ) -> Vec<String> {
        if !self.tray.is_opened() {
            return Vec::new();
        }
        let out: BTreeSet<receptor::Source> =
            held.filter(|source| !self.keeps(source)).copied().collect();
        let mut said = self.left_out.lock().unwrap_or_else(PoisonError::into_inner);
        let lines = out
            .difference(&said)
            .map(|source| {
                format!(
                    "mycelium: a receptor says the source {}, which the table of senses read \
                     here doesn't say, so it is in no record, cell or network",
                    source.name()
                )
            })
            .collect();
        *said = out;
        lines
    }

    /// How many units of the cover, and of what rooms ask of beside
    /// it, are of `source`, for its receptor's record to say: what
    /// cells of this machine and its rooms want of it, counted here
    /// and never said by the receptor. None where the node knows
    /// no count, which isn't that no cell wants it: of a source no
    /// sense is read for, being neither `changes` nor one the table
    /// read as the node started says, as most of the seven that count
    /// for a person are; before a gathering is kept; and once
    /// gatherings have stopped for a [`STOOD_AT_MOST`].
    pub(super) fn wanted_of(&self, source: &receptor::Source) -> Option<usize> {
        let name = source.name();
        if name != changes::SOURCE && !self.tray.says(name) {
            return None;
        }
        let held = self.lock();
        held.gathered.then(|| {
            held.read()
                .filter(|(unit, _)| unit.source() == name)
                .count()
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What a cell's own word reads as in a line of the node's: escaped, so
/// it can't be made to look like another line. A quote opens no line,
/// so it stays as written.
fn escaped(word: &str) -> String {
    let mut said = String::with_capacity(word.len());
    for letter in word.chars() {
        if matches!(letter, '\'' | '"') {
            said.push(letter);
        } else {
            said.extend(letter.escape_debug());
        }
    }
    said
}

/// A cell's `address` as a line of the node's names it: escaped, and cut
/// to [`LONGEST_SAID`] bytes with `...` after, so a cell can't make a
/// line long by what it calls itself.
fn named(address: &str) -> String {
    cut(address, LONGEST_SAID)
}

/// `word` as a line of the node's says it where it may be long:
/// escaped, and cut to `most` bytes with `...` after.
pub(super) fn cut(word: &str, most: usize) -> String {
    let mut said = String::new();
    for letter in word.chars() {
        let next = escaped(letter.encode_utf8(&mut [0; 4]));
        if said.len() + next.len() > most {
            said.push_str("...");
            break;
        }
        said.push_str(&next);
    }
    said
}

/// The cover of every sense `cells` hold taken, each unit with when it
/// was first in it: as `cover` held it, or `now`.
fn covering(
    cells: &BTreeMap<String, Cell>,
    cover: &BTreeMap<Unit, i64>,
    now: i64,
) -> BTreeMap<Unit, i64> {
    let units: Vec<&Unit> = cells
        .values()
        .flat_map(|cell| cell.taken.iter().map(|wanted| wanted.sense.unit()))
        .collect();
    sense::cover(units)
        .into_iter()
        .map(|unit| {
            let since = cover.get(&unit).copied().unwrap_or(now);
            (unit, since)
        })
        .collect()
}

/// What the lines of `session` are counted by: its name, or the first
/// [`LONGEST_COUNTED`] bytes of one longer, so sessions named alike
/// that far are counted as one.
fn counted_by(session: &str) -> &str {
    let mut end = session.len().min(LONGEST_COUNTED);
    while !session.is_char_boundary(end) {
        end -= 1;
    }
    &session[..end]
}

/// `left`, in milliseconds, as the whole seconds a line says: the
/// next one up, so no wait is said shorter than it is.
fn seconds_left(left: i64) -> usize {
    usize::try_from(left).unwrap_or(0).div_ceil(1_000)
}

/// `count` of the thing `of` names, as a line says it: `1 sense`, `3
/// senses`.
fn counted(count: usize, of: &str) -> String {
    let more = if count == 1 { "" } else { "s" };
    format!("{count} {of}{more}")
}

/// What a cell holds while senses it newly says wait to be taken: what
/// it sensed `before` and senses `after`, taken and refused, under the
/// address it has now. None where that is nothing.
fn stood(before: Option<&Cell>, after: Option<&Cell>) -> Option<Cell> {
    let (before, after) = before.zip(after)?;
    let mut stands = before.clone();
    stands.address.clone_from(&after.address);
    stands.taken.retain(|wanted| after.taken.contains(wanted));
    stands
        .refused
        .retain(|refused| after.refused.contains(refused));
    (!stands.taken.is_empty() || !stands.refused.is_empty()).then_some(stands)
}

/// The lines saying what moved of one cell's senses from `before` to
/// `after`, either none where its session wasn't or isn't sensing: each
/// sense no longer taken as it was, each newly taken, and each newly
/// refused, with its cell's address and its want's id. A sense said
/// anew under an id is one lowered and one taken.
fn moved(before: Option<&Cell>, after: Option<&Cell>) -> Moved {
    let none = Cell::default();
    let who = named(&after.or(before).unwrap_or(&none).address);
    let (before, after) = (before.unwrap_or(&none), after.unwrap_or(&none));
    let mut lines = Moved::default();
    for wanted in &before.taken {
        if !after.taken.contains(wanted) {
            lines.lowered.push(format!(
                "mycelium: {who} no longer senses {} ({})",
                wanted.sense.unit(),
                escaped(&wanted.id)
            ));
        }
    }
    for wanted in &after.taken {
        if !before.taken.contains(wanted) {
            lines.raised.push(format!(
                "mycelium: {who} senses {} ({})",
                wanted.sense.unit(),
                escaped(&wanted.id)
            ));
        }
    }
    for refused in &after.refused {
        if !before.refused.contains(refused) {
            lines.raised.push(format!(
                "mycelium: a sense of {who} ({}) isn't taken: {}",
                escaped(&refused.id),
                escaped(&refused.why)
            ));
        }
    }
    lines
}

/// The sessions two or more of `standing` name, each by the session
/// its own words say, as a cell is kept by ([`standing_here`]),
/// whatever name the store keeps it under and whether or not it says
/// a want: one that says none still names a session another may
/// name, and neither is then the one its hold's word is of.
fn named_twice(standing: &[store::Presence]) -> BTreeSet<&str> {
    let mut once = BTreeSet::new();
    standing
        .iter()
        .filter_map(|presence| presence.body.get("session")?.as_str())
        .filter(|session| !once.insert(*session))
        .collect()
}

/// Whether `presence` is of a session of this machine that runs, or
/// waits parked to run again: one a claim is made from, as the node's
/// own look makes them.
fn stands_here(presence: &store::Presence) -> bool {
    let parked = || presence.body.get("state").and_then(Value::as_str) == Some("parked");
    presence.elsewhere.is_none() && (presence.lives || parked())
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Gathers what the cells of this machine sense as their presences
    /// change, at most once a [`GATHERED_EVERY`], until the node ends;
    /// and again each [`GATHERED_EVERY`] while a cell's change waits to
    /// be taken. The table of open units is read once, as the node
    /// starts, and why it wasn't taken is said then.
    pub(super) async fn gather_senses(self) {
        let (open, why) = Open::read(self.sensing.file.as_deref(), &self.runs.declarers);
        if let Some(why) = why {
            said!("mycelium: {why}");
        }
        self.sensing.opened(&open);
        // A receptor held of a source the table says is served from
        // here on, and one that isn't held yet once they are judged
        // again, which the opening has asked for.
        self.said.receptors_moved();
        if let Some(why) = &self.sensing.unrested {
            said!("mycelium: {why}");
        }
        let mut told = self.said.sessions.subscribe();
        let gathering = async {
            loop {
                let gathered = tokio::time::Instant::now();
                self.gather_senses_once(&open).await;
                if !self.sensing.behind() && told.changed().await.is_err() {
                    return;
                }
                tokio::time::sleep_until(gathered + GATHERED_EVERY).await;
            }
        };
        // The cells it holds as parked are woken beside it, and end
        // with it.
        tokio::select! {
            () = gathering => {}
            () = self.clone().wake_for_moves() => {}
        }
    }

    /// One gathering: each running cell of this machine that says a
    /// sense, judged against `open` by its fence, then held, with what
    /// moved said in the log. The reading, the look and the judging run
    /// on a thread of their own ([`Self::senses_judged`]).
    pub(super) async fn gather_senses_once(&self, open: &Open) {
        let (shared, table) = (self.clone(), open.clone());
        let now = jiff::Timestamp::now().as_millisecond();
        self.keep_judged(now, move || shared.senses_judged(&table))
            .await;
    }

    /// Keeps as of `now` what `judge` gathers on a thread of its own,
    /// saying what moved; where it stops there, by its own word or by
    /// falling over, what is held is left as [`Sensing::stopped`] says.
    pub(super) async fn keep_judged(
        &self,
        now: i64,
        judge: impl FnOnce() -> Judged + Send + 'static,
    ) {
        let counted = self.sensing.counted();
        let lines = match tokio::task::spawn_blocking(judge).await {
            Ok(Ok(cells)) => self.sensing.keep(cells, now),
            Ok(Err(why)) => self.sensing.stopped(why, now),
            Err(error) => self.sensing.stopped(&error.to_string(), now),
        };
        for line in lines {
            said!("{line}");
        }
        // Each receptor's record says how many units are wanted of it,
        // so the records moved where that did; the receptors' files
        // didn't, so neither signalling nor feeding is woken.
        if counted.has_changed().unwrap_or(false) {
            self.said.wanted_moved();
        }
        self.rest_tray().await;
    }

    /// What each cell of this machine is taken to sense, by its session,
    /// from one reading of the store, asked for as one away from the
    /// node's thread: the presences it read as this
    /// machine's own are the ones judged and the ones the claims are
    /// made from, so no cell is judged by a look made of another's
    /// presence. A reading that came up short is judged not at all,
    /// since a cell it left out would read as gone: the gathering
    /// stops, saying so. The look is made once for them all, and only
    /// where a cell says a sense and a unit is open; what it shows is
    /// raised into the fences seen before they are read, so a fence
    /// shown now still counts at the next gathering. Whatever it
    /// judges, what its cells sense is kept as the last gathering's
    /// ([`Sensing::refused_by_maker`]), so a cell that comes back
    /// after one where it sensed nothing is a cell sensing anew. It
    /// reads files and processes, so it runs off the node's thread.
    fn senses_judged(&self, open: &Open) -> Judged {
        let reading = self.store.reading_away();
        if !reading.whole {
            return Err(SHORT);
        }
        let standing: Vec<store::Presence> = reading
            .presences
            .iter()
            .filter(|presence| stands_here(presence))
            .cloned()
            .collect();
        let mut cells = self.cells_judged(open, &standing);
        self.sensing.refused_by_maker(&mut cells);
        Ok(cells)
    }

    /// What each cell of `standing` that is this machine's is taken
    /// to sense under `open`, before its maker's word is heard: none
    /// where no cell senses, each refused where no unit is open, and
    /// otherwise as the look made here shows its fence, or, for one
    /// the look tells nothing of, as the hold it is seated in tells
    /// it where this node's sessions run as an account of their own
    /// ([`Self::seats_fenced`]), but one whose session two of
    /// `standing` name ([`named_twice`]). One parked is judged by the
    /// fence it was seen in while it ran ([`Self::parked_held`]).
    fn cells_judged(&self, open: &Open, standing: &[store::Presence]) -> BTreeMap<String, Cell> {
        let (sessions, parked) = self.parked_held(standing_here(standing, &self.machine));
        if sensing(&sessions, &self.machine).is_empty() {
            return BTreeMap::new();
        }
        if open.opens_nothing() {
            return shut(&sessions, &self.machine);
        }
        let claims: Vec<asker::Claim> = standing
            .iter()
            .filter_map(|presence| asker::Claim::of(&presence.session, &presence.body))
            .collect();
        let began = &self.sensing.began;
        let mut shown =
            asker::shown_fences(&claims, &self.processes, &self.hosts, &self.logs, began);
        if self.fences.raise(&shown) {
            self.said.sessions_said();
        }
        // A parked cell has no process to look at, so the fence it
        // was seen in stands, after the raise, which it can't move.
        shown.extend(parked);
        // After the raise: a hold's word is no fence a session was
        // seen in, so it moves nothing a carry is held to. No hold
        // tells a session two presences name, as the look tells
        // neither: the second is none of the first's hold.
        let twice = named_twice(standing);
        let untold: Vec<&str> = (sensing(&sessions, &self.machine).iter())
            .map(|(session, _)| session.id.as_str())
            .filter(|session| !shown.contains_key(*session) && !twice.contains(session))
            .collect();
        shown.extend(self.seats_fenced(untold));
        let seen: BTreeMap<String, Kind> = sessions
            .iter()
            .filter_map(|session| {
                let seen = self.fences.strictest(&session.id).ok()?;
                Some((session.id.clone(), seen))
            })
            .collect();
        gathered(&sessions, &self.machine, open, &shown, &seen)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::link::membership::{Membership as _, Realm};
    use crate::node::asker::Proof;
    use crate::store::memory::Memory;

    const TERN: &str = "changes/git.example/jsama/tern";
    const SKIFF: &str = "changes/git.example/jsama/skiff";

    /// A table opening tern to every cell and skiff to the unfenced, in
    /// a file under `folder` this account alone can write.
    fn table_in(folder: &Path) -> PathBuf {
        let file = folder.join("senses.json");
        let text = json!({"open": [TERN], "unfenced": [SKIFF]}).to_string();
        fs::write(&file, text).expect("written");
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
        file
    }

    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    /// The table of [`table_in`], read.
    fn open() -> Open {
        let folder = tempfile::tempdir().expect("a folder");
        let (open, why) = Open::read(Some(&table_in(folder.path())), &declarers());
        assert_eq!(why, None, "the table is taken");
        open
    }

    /// The session `address` on `machine` in `state`, sensing each of
    /// `said` by an id of its place among them.
    fn cell(address: &str, machine: &str, state: &str, said: &[&str]) -> Session {
        let wanting: Vec<Value> = said
            .iter()
            .enumerate()
            .map(|(at, said)| {
                json!({"id": format!("sense@{at}"), "kind": "sense", "since": "0", "said": said})
            })
            .collect();
        serde_json::from_value(json!({
            "id": address.to_ascii_lowercase(),
            "address": address,
            "machine": machine,
            "state": state,
            "at": "2026-12-04T19:00:00Z",
            "groups": [],
            "presence": {"wanting": wanting},
        }))
        .expect("a session")
    }

    /// What the cell `address` on skiff, told to run fenced as `fence`,
    /// is taken to sense of `said`.
    fn taken(address: &str, said: &[&str], fence: Kind) -> Cell {
        let session = cell(address, "skiff", "idle", said);
        let asked = sense::asked(&session.presence);
        taken_by(asked, address, &open(), Fence::Told(fence))
    }

    fn units(cell: &Cell) -> Vec<String> {
        cell.taken
            .iter()
            .map(|wanted| wanted.sense.unit().to_string())
            .collect()
    }

    /// The senses `said`, each a want by an id of its place among them.
    fn wanting(said: &[&str]) -> Vec<Value> {
        said.iter()
            .enumerate()
            .map(|(at, said)| {
                json!({"id": format!("sense@{at}"), "kind": "sense", "since": "0", "said": said})
            })
            .collect()
    }

    /// The presence of the session `address`, as its pi writes it:
    /// owned by the process `owner`, by its id and when it started,
    /// where it names one, and sensing each of `said`.
    fn presence(address: &str, owner: Option<(i32, u64)>, said: &[&str]) -> Value {
        json!({
            "session": address.to_ascii_lowercase(),
            "addresses": [address],
            "at": "2026-12-04T19:00:00Z",
            "owner": owner.map(|(pid, ticks)| json!({"pid": pid, "startTicks": ticks})),
            "wanting": wanting(said),
        })
    }

    /// Writes under `dir`, in the stand-in for /proc a [`sensing_node`]
    /// there looks at, that the pi `owner`, by its id and when it
    /// started, began in the environment `environ` and holds the log of
    /// `session` open: all a look needs to prove it owns that session.
    fn runs_pi(dir: &Path, owner: (i32, u64), session: &str, environ: &str) {
        let (pid, ticks) = owner;
        let process = dir.join("proc").join(pid.to_string());
        fs::create_dir_all(process.join("fd")).expect("its folder is made");
        let group = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice/\
                     mycelium-pi-f3d9.scope\n";
        let zeros = "0 ".repeat(17);
        for (file, holds) in [
            ("status", "Name:\tpi\nPPid:\t1\n".to_owned()),
            ("cgroup", group.to_owned()),
            ("stat", format!("{pid} (pi) S 1 {zeros}{ticks} 0 0\n")),
            ("environ", environ.to_owned()),
        ] {
            fs::write(process.join(file), holds).expect("it is written");
        }
        let logs = dir.join("logs").join("--home-jsama--");
        fs::create_dir_all(&logs).expect("pi's logs are made");
        let log = logs.join(format!("2026-11-15T12-00-00-000Z_{session}.jsonl"));
        fs::write(
            &log,
            format!("{{\"type\":\"session\",\"id\":\"{session}\"}}\n"),
        )
        .expect("its log is written");
        let log = fs::canonicalize(log).expect("its real path");
        std::os::unix::fs::symlink(log, process.join("fd").join("3")).expect("held open");
    }

    /// Writes under `dir`, where a [`sensing_node`] there reads them,
    /// that the pi `owner` is the host `key`, holding `session` alone
    /// and naming it unfenced in its record, as the harness writes one,
    /// with the agent fence's bubblewrap running below it as process
    /// `bubblewrap`.
    fn hosts_above_a_bubblewrap(
        dir: &Path,
        owner: (i32, u64),
        key: &str,
        session: &str,
        bubblewrap: i32,
    ) {
        let (pid, ticks) = owner;
        runs_pi(dir, owner, session, "HOME=/home/jsama\0");
        let hosts = dir.join("hosts");
        fs::create_dir_all(&hosts).expect("the hosts' folder is made");
        fs::set_permissions(&hosts, fs::Permissions::from_mode(0o700)).expect("its own");
        let record = hosts.join(format!("{pid}-{ticks}.json"));
        let holds = json!({
            "key": key,
            "owner": {"pid": pid, "startedAt": 1, "startTicks": ticks},
            "sessions": [{"id": session, "state": "running", "fence": "none"}],
        });
        fs::write(&record, holds.to_string()).expect("its record is written");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("its own");
        let below = dir.join("proc").join(bubblewrap.to_string());
        fs::create_dir_all(&below).expect("its folder is made");
        fs::write(
            below.join("status"),
            format!("Name:\tbwrap\nPPid:\t{pid}\n"),
        )
        .expect("it is written");
    }

    /// The node's own look, as it makes one every two seconds of the
    /// presences standing here, once it is seen that the last gathering
    /// judged each cell it tells no looser than it does, by the fence
    /// kept as seen.
    fn own_look_judged_no_looser(shared: &Shared<Memory>) -> BTreeMap<String, Kind> {
        let own = asker::shown_fences(
            &shared.claims(),
            &shared.processes,
            &shared.hosts,
            &shared.logs,
            &asker::Began::default(),
        );
        for (session, shown) in &own {
            assert!(
                shared
                    .fences
                    .strictest(session)
                    .is_ok_and(|judged| judged >= *shown),
                "the gathering judged {session} no looser than the node's own look, by a \
                 fence kept as seen: {shown}"
            );
        }
        own
    }

    /// A node on skiff reading its table of open units from `dir`, and
    /// looking at the processes and pi's logs that [`runs_pi`] writes
    /// there: none, until it does.
    fn sensing_node(dir: &Path) -> Shared<Memory> {
        sensing_node_keeping(dir, None)
    }

    /// [`sensing_node`], judging the receptors of the folder `receptors`
    /// where it names one.
    fn sensing_node_keeping(dir: &Path, receptors: Option<PathBuf>) -> Shared<Memory> {
        let mut given = crate::node::tests::bare(dir.join("steer"), None);
        given.receptors = receptors;
        given.senses = Some(table_in(dir));
        given.runs.declarers = declarers();
        given.processes = crate::node::Processes::Folder(dir.join("proc"));
        given.logs = dir.join("logs");
        given.hosts = dir.join("hosts");
        given.parked = dir.join("parked");
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
        let node = (membership.hello(), dir.join("node"));
        let mut shared = Shared::of(Memory::default(), node, given, to_dial).0;
        // Kept under `dir`, which exists: a fence that rose and couldn't
        // be kept would leave every cell's fence untold from then on.
        shared.fences = Arc::new(crate::node::fences::Seen::at(dir.join("fences.json")));
        shared
    }

    #[test]
    fn only_a_cell_running_on_this_machine_is_gathered() {
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &[TERN]),
            cell("BBBBBB", "skiff", "busy", &[TERN]),
            cell("CCCCCC", "tern", "idle", &[TERN]),
            cell("DDDDDD", "skiff", "ended", &[TERN]),
            cell("EEEEEE", "skiff", "idle", &[]),
        ];
        let gathered: Vec<&str> = sensing(&sessions, "skiff")
            .iter()
            .map(|(session, _)| &session.address[..])
            .collect();
        assert_eq!(
            gathered,
            ["AAAAAA", "BBBBBB"],
            "not a cell elsewhere, one that ended, or one sensing nothing"
        );
    }

    #[test]
    fn a_sense_is_taken_only_of_a_unit_open_to_its_cells_fence() {
        let both = [&format!("{TERN}/12 on=checks")[..], &format!("{SKIFF}/3")];
        let unfenced = taken("AAAAAA", &both, Kind::None);
        assert_eq!(
            units(&unfenced),
            [format!("{TERN}/12"), format!("{SKIFF}/3")],
            "an unfenced cell senses what is open to it"
        );
        assert!(unfenced.refused.is_empty(), "and is refused nothing");
        for fence in [Kind::Fence, Kind::Strict] {
            let fenced = taken("AAAAAA", &both, fence);
            assert_eq!(units(&fenced), [format!("{TERN}/12")], "{fence}");
            assert_eq!(
                fenced.refused,
                [Refused {
                    id: "sense@1".to_owned(),
                    why: format!(
                        "{SKIFF}/3 isn't open on this machine to a cell that runs {fence}: the \
                         fence is why, and no ask of a cell under it lifts that, nor is it the \
                         person's to do by hand: tell your orchestrator, as a finding, that a cell \
                         that runs {fence} wants {SKIFF}/3"
                    ),
                    named: None,
                }],
                "a unit shut to its fence is refused by its id, saying so"
            );
        }
        let malformed = taken("AAAAAA", &["changes"], Kind::None);
        assert_eq!(
            (malformed.taken.len(), malformed.refused.len()),
            (0, 1),
            "and a sense the grammar refuses stays refused"
        );
    }

    /// The cell whose one sense `said` isn't taken, judged by `fence`,
    /// and the table it was judged by, which opens two repositories to
    /// every cell, the refs of one to a cell not strictly fenced and a
    /// depot's repository to a cell in no fence.
    fn refused(said: &str, fence: Fence) -> (Cell, Open) {
        let rows = json!({
            "open": [TERN, "changes/git.example/jsama/kestrel"],
            "fenced": ["refs/git.example/jsama/tern"],
            "unfenced": ["changes/depot/jsama/skiff"],
        });
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("senses.json");
        fs::write(&file, rows.to_string()).expect("written");
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o700))
            .expect("its folder shut");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
        let (open, why) = Open::read(Some(&file), &declarers());
        assert_eq!(why, None, "the table is taken");
        let session = cell("AAAAAA", "skiff", "idle", &[said]);
        let judged = taken_by(sense::asked(&session.presence), "AAAAAA", &open, fence);
        assert!(judged.taken.is_empty(), "{said} isn't taken");
        assert_eq!(judged.refused.len(), 1, "{said} is refused once");
        (judged, open)
    }

    /// Why the one sense `said` isn't taken of a cell judged by `fence`,
    /// by the table of [`refused`], as that cell reads it.
    fn refusal(said: &str, fence: Fence) -> String {
        refused(said, fence).0.refused[0].why.clone()
    }

    #[test]
    fn a_refusal_says_whether_its_cells_fence_or_no_row_at_all_shuts_the_unit() {
        for (said, fence, why, what) in [
            (
                "changes/depot/jsama/skiff/7",
                Fence::Told(Kind::Fence),
                "to a cell that runs fenced: the fence is why, and no ask of a cell under it lifts \
                 that, nor is it the person's to do by hand: tell your orchestrator, as a finding, \
                 that a cell that runs fenced wants changes/depot/jsama/skiff/7",
                "a unit a row opens to a looser cell is shut by the fence, which is named",
            ),
            (
                "refs/git.example/jsama/tern/main",
                Fence::Told(Kind::Strict),
                "to a cell that runs strictly fenced: the fence is why, and no ask of a cell under \
                 it lifts that, nor is it the person's to do by hand: tell your orchestrator, as a \
                 finding, that a cell that runs strictly fenced wants \
                 refs/git.example/jsama/tern/main",
                "as it is to a strictly fenced cell",
            ),
            (
                "refs/git.example/jsama/tern/main",
                Fence::Untold(UNSEEN),
                "to a cell whose fence can't be told: what was kept of the fences seen here \
                 can't be read; it is held to what is open to every cell, and no ask of such a \
                 cell tells its fence, nor is it the person's to do by hand: tell your \
                 orchestrator, as a finding, that a cell whose fence can't be told wants \
                 refs/git.example/jsama/tern/main",
                "and to one whose fence can't be told, with why",
            ),
            (
                "changes/depot.example/jsama/skiff/7",
                Fence::Told(Kind::None),
                "to any cell: the nearest unit open to a cell that runs unfenced is \
                 changes/depot/jsama/skiff",
                "a unit no row holds is shut to every cell, by its spelling, and the fence \
                 is named only as whose rows were looked among",
            ),
            (
                "changes/git.example/jsama/Tern/12",
                Fence::Untold(UNSHOWN),
                "to any cell: the nearest unit open to a cell whose fence can't be told (the \
                 look at this machine's processes didn't tell it) is \
                 changes/git.example/jsama/tern",
                "and a cell whose fence can't be told is still told so, with why",
            ),
            (
                "changes/depot.example/jsama/skiff/7",
                Fence::Untold(UNSHOWN),
                "to any cell: the nearest unit open to a cell whose fence can't be told (the \
                 look at this machine's processes didn't tell it) is \
                 changes/git.example/jsama/tern",
                "which is held to the rows open to every cell, so it is shown no looser \
                 cell's row though one is nearer",
            ),
        ] {
            assert_eq!(
                refusal(said, fence),
                format!("{said} isn't open on this machine {why}"),
                "{what}"
            );
        }
    }

    #[test]
    fn a_refusal_of_a_unit_no_row_holds_names_the_nearest_row_open_to_its_cell() {
        let nearest = |said: &str, fence: Kind| {
            let why = refusal(said, Fence::Told(fence));
            let opening = format!("{said} isn't open on this machine to any cell");
            why.strip_prefix(&opening[..])
                .unwrap_or_else(|| panic!("{said} is shut to every cell: {why}"))
                .to_owned()
        };
        assert_eq!(
            nearest("changes/depot.example/jsama/skiff/7", Kind::None),
            ": the nearest unit open to a cell that runs unfenced is changes/depot/jsama/skiff",
            "the row that agrees with it in the most places, so a misspelt host shows its mend"
        );
        assert_eq!(
            nearest("changes/depot.example/jsama/kestrel/1", Kind::None),
            ": the nearest unit open to a cell that runs unfenced is \
             changes/git.example/jsama/kestrel",
            "places agreeing count before how a part opens: two places agree with this row, \
             and one with the depot's, whose host opens as the unit's does"
        );
        assert_eq!(
            nearest("changes/depot.example/jsama/skiff/7", Kind::Fence),
            ": the nearest unit open to a cell that runs fenced is \
             changes/git.example/jsama/tern",
            "never a row its cell's fence shuts, which would say what is open to another"
        );
        assert_eq!(
            nearest("changes/git.example/jsama/kestral/3", Kind::Strict),
            ": the nearest unit open to a cell that runs strictly fenced is \
             changes/git.example/jsama/kestrel",
            "among rows agreeing in as many places, the one whose first part to differ opens \
             most alike, whatever the table's order"
        );
        assert_eq!(
            nearest("changes/git.example/jsama/Kestrel/3", Kind::Strict),
            ": the nearest unit open to a cell that runs strictly fenced is \
             changes/git.example/jsama/kestrel",
            "a part spelt in another case opens as its row's does, so the row it means is \
             named and not the table's first"
        );
        assert_eq!(
            nearest("changes/git.example/jsama", Kind::Strict),
            ": the nearest unit open to a cell that runs strictly fenced is \
             changes/git.example/jsama/tern",
            "and among those alike in that too, the first in the table's order: a unit \
             above a row is shown the row"
        );
        assert_eq!(
            nearest("changes/harbour/crew/dinghy/1", Kind::None),
            ", and no unit of changes like it is open to a cell that runs unfenced: no ask of a \
             cell opens it; a unit is opened in this node's table of senses, a file it is started \
             with, and that isn't the person's to do by hand: tell your orchestrator, as a \
             finding, naming changes/harbour/crew/dinghy/1",
            "a row that agrees with it in no place and opens unlike it is no mend, and none \
             is offered as one"
        );
        assert_eq!(
            nearest("refs/git.example/jsama/skiff/main", Kind::Strict),
            ", and no unit of refs like it is open to a cell that runs strictly fenced: no ask of \
             a cell opens it; a unit is opened in this node's table of senses, a file it is \
             started with, and that isn't the person's to do by hand: tell your orchestrator, as a \
             finding, naming refs/git.example/jsama/skiff/main",
            "where no row of its source is open to its cell, that is said, of that cell alone"
        );
        assert_eq!(
            nearest("tides/harbour/3", Kind::None),
            ", and no unit of tides like it is open to a cell that runs unfenced: no ask of a cell \
             opens it; a unit is opened in this node's table of senses, a file it is started with, \
             and that isn't the person's to do by hand: tell your orchestrator, as a finding, \
             naming tides/harbour/3",
            "as it is of a source the table names nowhere"
        );
    }

    #[test]
    fn a_refusal_read_by_a_session_only_named_names_no_row_shut_to_a_stricter_cell() {
        let said = "changes/depot.example/jsama/skiff/7";
        let (judged, open) = refused(said, Fence::Told(Kind::None));
        let tray = Tray::at(None).0;
        tray.opened(&open);
        tray.stand(&BTreeMap::from([("aaaaaa".to_owned(), judged)]), 1_000);
        let why = |proof: Proof| {
            let records = tray.of("aaaaaa", "AAAAAA", 0, proof);
            assert_eq!(records.len(), 1, "the refusal is read: {records:?}");
            records[0]["why"].as_str().expect("why").to_owned()
        };
        assert_eq!(
            why(Proof::Alone),
            format!(
                "{said} isn't open on this machine to any cell: the nearest unit open to a \
                 cell that runs unfenced is changes/depot/jsama/skiff"
            ),
            "the session proved to ask reads the row nearest among those open to its cell"
        );
        assert_eq!(
            why(Proof::Named),
            format!(
                "{said} isn't open on this machine to any cell: the nearest unit open to \
                 every cell is changes/git.example/jsama/tern"
            ),
            "one only named, which may be a stricter cell's command, is told the refusal \
             and the row nearest among those open to every cell, never a looser cell's"
        );
        // Where the cell is held to the rows open to every cell, the
        // two read alike, so nothing is kept apart for one only named.
        let (strict, open) = refused(said, Fence::Told(Kind::Strict));
        tray.opened(&open);
        tray.stand(&BTreeMap::from([("aaaaaa".to_owned(), strict)]), 2_000);
        assert_eq!(
            why(Proof::Named),
            why(Proof::Alone),
            "a strictly fenced cell's refusal names only what every cell may read"
        );
    }

    #[test]
    fn the_cover_of_what_cells_sense_holds_each_unit_once_naming_no_cell() {
        let sensing = Sensing::at(None);
        let told = sensing.told();
        let cells = BTreeMap::from([
            (
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[&format!("{TERN}/12")], Kind::None),
            ),
            (
                "bbbbbb".to_owned(),
                taken("BBBBBB", &[TERN, &format!("{SKIFF}/3")], Kind::None),
            ),
            (
                "cccccc".to_owned(),
                taken("CCCCCC", &[&format!("{TERN}/12 on=checks")], Kind::None),
            ),
        ]);
        sensing.keep(cells.clone(), 7);
        let records = sensing.records();
        assert_eq!(
            records.keys().collect::<Vec<_>>(),
            [
                &format!("wanted:{SKIFF}/3"),
                &format!("wanted:{TERN}"),
                &format!("wanted:{TERN}/12"),
            ],
            "a unit two cells want is read once, and a change wanted by its number is \
             read by it though its repository is wanted whole: that is read as its open \
             changes, so it says nothing of one that ended"
        );
        assert_eq!(
            records[&format!("wanted:{TERN}")],
            json!({"key": format!("wanted:{TERN}"), "kind": "wanted", "heard": 7, "unit": TERN}),
            "a record says its unit and nothing of who wants it"
        );
        assert!(told.has_changed().expect("held"), "its watchers are told");
        let mut told = sensing.told();
        told.mark_unchanged();
        sensing.keep(cells, 9);
        assert!(
            !told.has_changed().expect("held"),
            "and aren't told again while the cover stands"
        );
        assert_eq!(
            sensing.records()[&format!("wanted:{TERN}")]["heard"],
            7,
            "a unit still wanted keeps when it was first"
        );
        sensing.keep(BTreeMap::new(), 11);
        assert_eq!(sensing.records(), BTreeMap::new(), "none wanted, none held");
    }

    #[test]
    fn each_sense_taken_lowered_or_refused_is_said_once_with_its_asker() {
        let sensing = Sensing::at(None);
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let cells = |said: &[&str]| {
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", said, Kind::Strict))])
        };
        assert_eq!(
            sensing.keep(cells(&both), 1),
            [
                format!("mycelium: AAAAAA senses {TERN}/12 (sense@0)"),
                format!(
                    "mycelium: a sense of AAAAAA (sense@1) isn't taken: {SKIFF}/3 isn't open on \
                     this machine to a cell that runs strictly fenced: the fence is why, and no \
                     ask of a cell under it lifts that, nor is it the person's to do by hand: tell \
                     your orchestrator, as a finding, that a cell that runs strictly fenced wants \
                     {SKIFF}/3"
                ),
            ],
            "each sense is said with who asked it"
        );
        assert_eq!(
            sensing.keep(cells(&both), 2),
            [""; 0],
            "and said once while it stands"
        );
        assert_eq!(
            sensing.keep(BTreeMap::new(), 3),
            [format!(
                "mycelium: AAAAAA no longer senses {TERN}/12 (sense@0)"
            )],
            "a sense its cell lowered, or whose cell ended, is said gone"
        );
    }

    #[test]
    fn a_cells_own_words_are_said_escaped() {
        let sensing = Sensing::at(None);
        let address = "AAAAAA\nmycelium: BBBBBB senses all";
        let cells = BTreeMap::from([(
            "aaaaaa".to_owned(),
            taken(address, &[&format!("{TERN}/12")], Kind::None),
        )]);
        assert_eq!(
            sensing.keep(cells, 1),
            [format!(
                "mycelium: AAAAAA\\nmycelium... senses {TERN}/12 (sense@0)"
            )],
            "an address is its cell's word, so it can't open a line of its own"
        );
    }

    #[test]
    fn a_cell_is_judged_by_the_strictest_fence_that_can_be_told() {
        let (none, fence, strict) = (Some(Kind::None), Some(Kind::Fence), Some(Kind::Strict));
        let unclaimed = json!({});
        for (presence, shown, seen, judged, what) in [
            (
                &unclaimed,
                none,
                none,
                Fence::Told(Kind::None),
                "shown and seen unfenced",
            ),
            (
                &unclaimed,
                None,
                none,
                Fence::Unshown(Kind::None),
                "a process the look didn't tell, with what else is told of it",
            ),
            (
                &json!({"fence": "fence"}),
                None,
                none,
                Fence::Unshown(Kind::Fence),
                "the stricter of its claim and what was seen",
            ),
            (
                &unclaimed,
                None,
                None,
                Fence::Untold(UNSHOWN),
                "a process the look didn't tell, and nothing seen of it told",
            ),
            (
                &unclaimed,
                none,
                None,
                Fence::Untold(UNSEEN),
                "what was seen of it not told",
            ),
            (
                &unclaimed,
                none,
                fence,
                Fence::Told(Kind::Fence),
                "once seen fenced",
            ),
            (
                &unclaimed,
                fence,
                none,
                Fence::Told(Kind::Fence),
                "shown fenced now",
            ),
            (
                &unclaimed,
                strict,
                fence,
                Fence::Told(Kind::Strict),
                "the stricter of the two",
            ),
            (
                &json!({"fence": "none"}),
                fence,
                fence,
                Fence::Told(Kind::Fence),
                "a claim of less",
            ),
            (
                &json!({"fence": "strict"}),
                none,
                none,
                Fence::Told(Kind::Strict),
                "a claim of more",
            ),
            (
                &json!({"fence": null}),
                none,
                none,
                Fence::Told(Kind::None),
                "no claim",
            ),
            (
                &json!({"fence": "moat"}),
                none,
                none,
                Fence::Untold(UNREAD_CLAIM),
                "a claim of no fence known",
            ),
            (
                &json!({"fence": 7}),
                none,
                none,
                Fence::Untold(UNREAD_CLAIM),
                "a claim that is no word",
            ),
        ] {
            assert_eq!(fenced(presence, shown, seen), judged, "{what}");
        }
    }

    // The table above holds no row of a cell the look didn't tell
    // that claims nothing and was once seen fenced.
    #[test]
    fn a_cell_the_look_doesnt_tell_is_judged_by_what_was_seen_of_it() {
        assert_eq!(
            fenced(&json!({}), None, Some(Kind::Fence)),
            Fence::Unshown(Kind::Fence),
            "whichever of its claim and what was seen is the stricter"
        );
    }

    #[test]
    fn a_cell_the_look_doesnt_tell_senses_only_what_is_open_to_every_cell() {
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &both),
            cell("BBBBBB", "skiff", "idle", &both),
            cell("CCCCCC", "skiff", "busy", &both),
            cell("DDDDDD", "skiff", "idle", &both),
            cell("EEEEEE", "tern", "idle", &both),
        ];
        let told = |sessions: &[(&str, Kind)]| -> BTreeMap<String, Kind> {
            sessions
                .iter()
                .map(|(session, kind)| ((*session).to_owned(), *kind))
                .collect()
        };
        // The look tells every session but `bbbbbb`, which it never
        // looked at; what was seen leaves out `dddddd`, and has `cccccc`
        // fenced once though it shows none now.
        let shown = told(&[
            ("aaaaaa", Kind::None),
            ("cccccc", Kind::None),
            ("dddddd", Kind::None),
            ("eeeeee", Kind::None),
        ]);
        let seen = told(&[
            ("aaaaaa", Kind::None),
            ("bbbbbb", Kind::None),
            ("cccccc", Kind::Fence),
            ("eeeeee", Kind::None),
        ]);
        let cells = gathered(&sessions, "skiff", &open(), &shown, &seen);
        let sensed: Vec<(&str, Vec<String>)> = cells
            .iter()
            .map(|(session, cell)| (&session[..], units(cell)))
            .collect();
        assert_eq!(
            sensed,
            [
                ("aaaaaa", vec![format!("{TERN}/12"), format!("{SKIFF}/3")]),
                ("bbbbbb", vec![format!("{TERN}/12")]),
                ("cccccc", vec![format!("{TERN}/12")]),
                ("dddddd", vec![format!("{TERN}/12")]),
            ],
            "only a cell shown and seen unfenced senses what is open to the unfenced alone"
        );
        assert_eq!(
            cells["bbbbbb"].unshown,
            [Refused {
                id: "sense@1".to_owned(),
                why: format!(
                    "{SKIFF}/3 isn't open on this machine to a cell whose fence can't be told: \
                     the look at this machine's processes didn't tell it; it is held to what \
                     is open to every cell, and no ask of such a cell tells its fence, nor is \
                     it the person's to do by hand: tell your orchestrator, as a finding, that \
                     a cell whose fence can't be told wants {SKIFF}/3"
                ),
                named: None,
            }],
            "what the look alone shuts to a cell never looked at waits, with why it \
             would be refused"
        );
        assert_eq!(
            cells["aaaaaa"].address, "AAAAAA",
            "a cell keeps its address"
        );
    }

    // A session loading again is left out of the look for a moment:
    // its presence names a process the look can't yet prove. A sense
    // refused at once for that stood refused in its cell's records,
    // though the same sense was taken seconds on.
    #[test]
    fn a_sense_shut_only_by_a_look_that_didnt_tell_waits_to_be_refused() {
        let said = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
        let unfenced = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let judged = |shown: &BTreeMap<String, Kind>| {
            gathered(&sessions, "skiff", &open(), shown, &unfenced)
        };
        let untold = BTreeMap::new();
        let waits = "mycelium: the look at this machine's processes didn't tell the fence of \
                     AAAAAA, with 1 sense waiting on it, refused in 30 seconds unless a look \
                     tells it first";

        let sensing = Sensing::at(None);
        assert_eq!(
            sensing.keep(judged(&untold), 1_000),
            [
                format!("mycelium: AAAAAA senses {TERN}/12 (sense@0)"),
                waits.to_owned(),
            ],
            "what is open to every cell is taken, and what only the look shuts waits"
        );
        assert!(
            sensing.behind(),
            "it is judged again though no presence moves"
        );
        assert_eq!(
            sensing.keep(judged(&untold), 30_999),
            [""; 0],
            "and stands unrefused while the look may yet tell"
        );
        assert_eq!(
            sensing.keep(judged(&unfenced), 31_000),
            [format!("mycelium: AAAAAA senses {SKIFF}/3 (sense@1)")],
            "told within the bound, it is taken and was never said refused"
        );
        assert!(!sensing.behind(), "and nothing waits any longer");
        assert_eq!(
            sensing.keep(judged(&untold), 32_000),
            [
                format!("mycelium: AAAAAA no longer senses {SKIFF}/3 (sense@1)"),
                waits.to_owned(),
            ],
            "a look that stops telling lowers it at once, and it waits anew"
        );

        let sensing = Sensing::at(None);
        sensing.keep(judged(&untold), 1_000);
        assert_eq!(
            sensing.keep(judged(&untold), 31_000),
            [format!(
                "mycelium: a sense of AAAAAA (sense@1) isn't taken: {SKIFF}/3 isn't open on \
                 this machine to a cell whose fence can't be told: the look at this machine's \
                 processes didn't tell it; it is held to what is open to every cell, and no ask of \
                 such a cell tells its fence, nor is it the person's to do by hand: tell your \
                 orchestrator, as a finding, that a cell whose fence can't be told wants {SKIFF}/3"
            )],
            "left out for half a minute, it is refused in the words it was before"
        );
        assert!(!sensing.behind(), "and no longer waits");
        assert_eq!(
            sensing.keep(judged(&unfenced), 40_000),
            [format!("mycelium: AAAAAA senses {SKIFF}/3 (sense@1)")],
            "and is taken whenever the look tells"
        );
    }

    /// What AAAAAA's cell reads of all it senses, asking on past the
    /// node's count as a reader that has what it was shown does.
    fn read_on(sensing: &Sensing) -> Vec<Value> {
        let shown = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        let past = sensing.tray.seq();
        let on = sensing.tray.of("aaaaaa", "AAAAAA", past, Proof::Alone);
        assert_eq!(on, [json!(null); 0], "nothing is past the node's count");
        shown
    }

    /// Has a receptor say at `now` that the change `unit` holds
    /// `draft`; how many changes that moved.
    fn said_draft(sensing: &Sensing, unit: &str, draft: &str, now: i64) -> usize {
        let line = json!({"unit": unit, "fields": {"draft": draft}});
        let found = sensing.tray.found("changes", &[line], now);
        found.map_or(0, |found| found.moved)
    }

    /// A node of skiff's whose cells AAAAAA and BBBBBB each sense the
    /// change `unit`, open to an unfenced cell alone, and what a
    /// gathering judges where the look shows the fences of `shown`.
    fn two_sensing(unit: &str) -> (Sensing, impl Fn(&[&str]) -> BTreeMap<String, Cell>) {
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &[unit]),
            cell("BBBBBB", "skiff", "idle", &[unit]),
        ];
        let unfenced = |sessions: &[&str]| -> BTreeMap<String, Kind> {
            let fenced = |session: &&str| ((*session).to_owned(), Kind::None);
            sessions.iter().map(fenced).collect()
        };
        let judged = move |shown: &[&str]| {
            let seen = unfenced(&["aaaaaa", "bbbbbb"]);
            gathered(&sessions, "skiff", &open(), &unfenced(shown), &seen)
        };
        let sensing = Sensing::at(None);
        sensing.opened(&open());
        (sensing, judged)
    }

    // A look leaves a session out for some seconds each time it loads
    // again. Its senses were lowered and their records let go, so
    // each was newly taken as the look told again: a record at a new
    // count, word to a cell that waits, of nothing that moved.
    #[test]
    fn a_sense_lowered_while_a_look_leaves_its_cell_out_keeps_its_record_as_it_stood() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let read = || read_on(&sensing);
        let (stood, count) = (read(), sensing.tray.seq());
        assert_eq!(stood.len(), 1, "its record is read: {stood:?}");
        sensing.keep(judged(&[]), 3_000);
        assert_eq!(
            read(),
            [json!(null); 0],
            "while the look leaves its cell out, the cell reads nothing of the sense"
        );
        sensing.keep(judged(&["aaaaaa"]), 15_000);
        assert_eq!(
            (read(), sensing.tray.seq()),
            (stood, count),
            "the look tells twelve seconds on: the record stands as it stood, at its count, \
             and the node has counted nothing"
        );
    }

    // Pins of what stands. A move a receptor says while the look
    // leaves a cell out is kept from that cell by nothing: where
    // only its own sense held the unit the line is kept by none, and
    // is told as the receptor next says it; where another cell's
    // sense held it, the sense is newly taken and told how the unit
    // stands now. And a sense refused at the half minute is newly
    // taken when a look tells after.
    #[test]
    fn a_move_said_while_a_look_leaves_its_cell_out_is_told_as_it_is_next_said() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let read = || sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        let count = sensing.tray.seq();
        sensing.keep(judged(&[]), 3_000);
        assert_eq!(
            said_draft(&sensing, &three, "yes", 4_000),
            0,
            "no sense holds the unit meanwhile, so the line is kept by none"
        );
        sensing.keep(judged(&["aaaaaa"]), 15_000);
        assert_eq!(said_draft(&sensing, &three, "yes", 16_000), 1);
        let told = &read()[0]["told"][0];
        assert_eq!(
            (&told["fields"]["draft"], &told["changed"]),
            (&json!("yes"), &json!(["draft"])),
            "said again once the look told, the move is told with the field that moved"
        );
        assert!(
            sensing.tray.seq() > count,
            "at a count past what its cell read"
        );
    }

    #[test]
    fn a_sense_lowered_by_a_look_is_newly_taken_where_its_unit_moved_meanwhile() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let read = || sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        let stood = read()[0]["seq"].as_u64();
        sensing.keep(judged(&["bbbbbb"]), 3_000);
        assert_eq!(
            said_draft(&sensing, &three, "yes", 4_000),
            1,
            "the other cell's sense holds the unit, so its move is kept"
        );
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 15_000);
        let record = &read()[0];
        let told = &record["told"][0];
        assert_eq!(
            (&told["fields"]["draft"], &told["changed"]),
            (&json!("yes"), &json!([])),
            "it is told how the unit stands now, with nothing marked as moved"
        );
        assert!(
            record["seq"].as_u64() > stood,
            "in a record newly taken, at a count past what its cell read: {record}"
        );
    }

    #[test]
    fn a_sense_refused_at_the_half_minute_is_newly_taken_when_a_look_tells_after() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let read = || sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        let stood = read()[0]["seq"].as_u64();
        sensing.keep(judged(&[]), 3_000);
        sensing.keep(judged(&[]), 33_000);
        assert_eq!(
            read()[0]["state"],
            json!("refused"),
            "left out for half a minute, the sense is refused"
        );
        sensing.keep(judged(&["aaaaaa"]), 40_000);
        let record = &read()[0];
        assert_eq!(record["state"], json!("taken"));
        assert!(
            record["seq"].as_u64() > stood,
            "taken after it was refused, its record is a new one: {record}"
        );
    }

    /// What a gathering judges of AAAAAA alone as it says each sense
    /// of `said`, where the look shows its fence or leaves it out.
    fn looked(said: &[&str], shown: bool) -> BTreeMap<String, Cell> {
        let sessions = [cell("AAAAAA", "skiff", "idle", said)];
        let fenced = |shown: bool| -> BTreeMap<String, Kind> {
            let unfenced = ("aaaaaa".to_owned(), Kind::None);
            shown.then_some(unfenced).into_iter().collect()
        };
        gathered(&sessions, "skiff", &open(), &fenced(shown), &fenced(true))
    }

    /// A node's sensing whose one cell AAAAAA was told once of the
    /// change `unit` and then left out by a look, and the node's
    /// count as that began.
    fn left_out(unit: &str) -> (Sensing, u64) {
        let sensing = Sensing::at(None);
        sensing.opened(&open());
        sensing.keep(looked(&[unit], true), 1_000);
        assert_eq!(said_draft(&sensing, unit, "no", 2_000), 1);
        let count = sensing.tray.seq();
        sensing.keep(looked(&[unit], false), 3_000);
        (sensing, count)
    }

    /// Whether AAAAAA's one record was taken after the count `count`.
    fn taken_after(sensing: &Sensing, count: u64) -> bool {
        let read = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        assert_eq!(read.len(), 1, "its one record is read: {read:?}");
        read[0]["seq"].as_u64().is_some_and(|seq| seq > count)
    }

    // More pins of what stands: each sense here is newly taken once
    // the look tells again, as any was before a record could wait
    // for its sense, since it is no longer the sense the record was
    // of, or was let go meanwhile.
    #[test]
    fn a_sense_said_in_other_words_while_a_look_leaves_its_cell_out_is_newly_taken() {
        let three = format!("{SKIFF}/3");
        let (sensing, count) = left_out(&three);
        sensing.keep(looked(&[&format!("{three} on=draft")], true), 15_000);
        assert!(
            taken_after(&sensing, count),
            "the want's id is the same and its words are not: told afresh, at a new count"
        );
    }

    #[test]
    fn a_sense_let_go_while_a_look_leaves_its_cell_out_is_newly_taken_when_said_again() {
        let three = format!("{SKIFF}/3");
        let (sensing, count) = left_out(&three);
        sensing.keep(looked(&[], true), 15_000);
        let read = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
        assert_eq!(
            read,
            [json!(null); 0],
            "a sense said no longer has no record"
        );
        sensing.keep(looked(&[&three], true), 16_000);
        assert!(
            taken_after(&sensing, count),
            "its cell said it no longer and then again: told afresh, at a new count"
        );
        let (sensing, count) = left_out(&three);
        sensing.keep(BTreeMap::new(), 15_000);
        sensing.keep(looked(&[&three], true), 16_000);
        assert!(
            taken_after(&sensing, count),
            "its cell went and came back: told afresh, at a new count"
        );
    }

    #[test]
    fn a_sense_whose_gatherings_stopped_while_a_look_left_its_cell_out_is_newly_taken() {
        let three = format!("{SKIFF}/3");
        let (sensing, count) = left_out(&three);
        let _ = sensing.stopped("a reading came up short", 4_000);
        let _ = sensing.stopped("a reading came up short", 4_000 + STOOD_AT_MOST);
        sensing.keep(looked(&[&three], true), 70_000);
        assert!(
            taken_after(&sensing, count),
            "a node whose gatherings stopped for a minute holds no record: told afresh"
        );
    }

    // A record that stands again while another leaves moves neither
    // the node's count nor how many records it holds, and rests all
    // the same: a node that starts after takes it up as it stood.
    #[test]
    fn a_record_that_stands_again_as_another_leaves_rests_as_it_stands() {
        let dir = tempfile::tempdir().expect("a folder");
        let three = format!("{SKIFF}/3");
        let (_, judged) = two_sensing(&three);
        let resting = || {
            let sensing = Sensing::at(None).resting_in(Some(&dir.path().join("receptors")));
            sensing.opened(&open());
            sensing
        };
        let sensing = resting();
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let (stood, count) = (read_on(&sensing), sensing.tray.seq());
        assert_eq!(stood.len(), 1, "its record is read: {stood:?}");
        sensing.keep(judged(&["bbbbbb"]), 3_000);
        sensing.tray.rest().expect("it rests");
        sensing.keep(judged(&["aaaaaa"]), 4_000);
        assert_eq!(sensing.tray.seq(), count, "it stands again at its count");
        sensing.tray.rest().expect("it rests");
        let again = resting();
        again.keep(judged(&["aaaaaa"]), 5_000);
        assert_eq!(
            read_on(&again),
            stood,
            "the look told of AAAAAA again as it left BBBBBB out, and the node started after: \
             AAAAAA's record rested as it stood then"
        );
    }

    // A cell that began to wait while the look left it out, after a
    // count its record is past, is woken as the look tells again: a
    // record may then be read that it never read.
    #[tokio::test(start_paused = true)]
    async fn a_wait_begun_while_a_look_leaves_its_cell_out_is_answered_as_the_look_tells() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let three = format!("{SKIFF}/3");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&three]), true);
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        shared.sensing.opened(&open());
        shared.sensing.keep(looked(&[&three], true), 1_000);
        assert_eq!(said_draft(&shared.sensing, &three, "no", 2_000), 1);
        shared.sensing.keep(looked(&[&three], false), 3_000);
        let waiting = {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), 0, 30).await })
        };
        settled().await;
        assert!(
            !waiting.is_finished(),
            "while the look leaves its cell out, a wait reads nothing of the sense"
        );
        shared.sensing.keep(looked(&[&three], true), 15_000);
        let answered = tokio::time::timeout(Duration::from_secs(1), waiting).await;
        let Ok(Ok(Ok(Response::Sensed(told)))) = answered else {
            panic!("the wait is answered as the look tells again: {answered:?}");
        };
        assert_eq!(told[0]["told"][0]["unit"], json!(three));
    }

    /// A node's sensing whose one cell AAAAAA senses a change of
    /// tern's, open to every cell, and one of skiff's, open to an
    /// unfenced cell alone, each said once; with the two units.
    fn both_sensed() -> (Sensing, [String; 2]) {
        let units = [format!("{TERN}/12"), format!("{SKIFF}/3")];
        let sensing = Sensing::at(None);
        sensing.opened(&open());
        sensing.keep(looked(&[&units[0], &units[1]], true), 1_000);
        assert_eq!(said_draft(&sensing, &units[0], "no", 1_500), 1);
        assert_eq!(said_draft(&sensing, &units[1], "no", 2_000), 1);
        (sensing, units)
    }

    /// The count each record AAAAAA reads after `after` moved at, by
    /// the id its want goes by.
    fn counts(sensing: &Sensing, after: u64) -> Vec<(String, u64)> {
        let count = |record: &Value| {
            let want = record["want"].as_str().unwrap_or_default().to_owned();
            (want, record["seq"].as_u64().unwrap_or_default())
        };
        let read = sensing.tray.of("aaaaaa", "AAAAAA", after, Proof::Alone);
        read.iter().map(count).collect()
    }

    // Pins of what stands. A cell left out by the look still reads
    // its senses of what is open to every cell. A record set aside
    // that its cell read stands again as it stood; one it had not
    // read stands again at the node's next count.
    #[test]
    fn a_record_its_cell_read_stands_again_though_the_cell_reads_on_meanwhile() {
        let (sensing, [twelve, three]) = both_sensed();
        let said = [twelve.as_str(), three.as_str()];
        let stood = counts(&sensing, 0);
        let after = stood[1].1;
        sensing.keep(looked(&said, false), 3_000);
        assert_eq!(said_draft(&sensing, &twelve, "yes", 4_000), 1);
        let moved = counts(&sensing, after);
        assert_eq!(
            moved,
            [("sense@0".to_owned(), after + 1)],
            "left out, it reads on: the change open to every cell moved"
        );
        for now in [4_500, 6_000] {
            sensing.keep(looked(&said, false), now);
        }
        sensing.keep(looked(&said, true), 15_000);
        assert_eq!(
            (counts(&sensing, 0), sensing.tray.seq()),
            (vec![moved[0].clone(), stood[1].clone()], after + 1),
            "it read the record set aside before, so that stands again at its count"
        );
    }

    #[test]
    fn a_record_its_cell_never_read_stands_again_at_the_nodes_next_count() {
        let (sensing, [twelve, three]) = both_sensed();
        let said = [twelve.as_str(), three.as_str()];
        let count = sensing.tray.seq();
        sensing.keep(looked(&said, false), 3_000);
        let shown = counts(&sensing, 0);
        assert_eq!(
            shown,
            [("sense@0".to_owned(), count - 1)],
            "left out, it reads from the first: the one record it is shown is under the other"
        );
        sensing.keep(looked(&said, true), 15_000);
        assert_eq!(
            (counts(&sensing, shown[0].1), sensing.tray.seq()),
            (vec![("sense@1".to_owned(), count + 1)], count + 1),
            "it reads on from what it was shown, and reads the record that stands again, \
             which it had not read: at the node's next count"
        );
    }

    // A cell that reads on by count never reads a record under the
    // count it was shown. A record set aside stood again at its own
    // count all the same, so a move its cell had not read as the
    // look left it out, passed by a read made meanwhile, was never
    // told, where it was told before a record could wait for its
    // sense.
    #[test]
    fn a_record_a_read_passed_while_the_look_left_its_cell_out_is_told_past_that_read() {
        let (sensing, [twelve, three]) = both_sensed();
        let said = [twelve.as_str(), three.as_str()];
        let after = sensing.tray.seq();
        assert_eq!(counts(&sensing, 0).len(), 2, "it reads both");
        assert_eq!(said_draft(&sensing, &three, "yes", 2_500), 1);
        sensing.keep(looked(&said, false), 3_000);
        assert_eq!(said_draft(&sensing, &twelve, "yes", 4_000), 1);
        let shown = counts(&sensing, after);
        assert_eq!(
            shown,
            [("sense@0".to_owned(), after + 2)],
            "left out, it reads on and is shown a count past the move it has not read"
        );
        sensing.keep(looked(&said, true), 15_000);
        let read = sensing
            .tray
            .of("aaaaaa", "AAAAAA", shown[0].1, Proof::Alone);
        assert_eq!(
            read.len(),
            1,
            "it reads the record that read passed: {read:?}"
        );
        assert_eq!(
            (&read[0]["want"], &read[0]["told"][0]["fields"]["draft"]),
            (&json!("sense@1"), &json!("yes")),
            "and so is told how the change it had not read of stands"
        );
    }

    // And a record waits through each gathering of the wait, one a
    // second, as it stood when it was set aside: a move beneath it
    // at any of them has its sense newly taken.
    #[test]
    fn a_move_beneath_a_record_set_aside_some_gatherings_before_has_its_sense_newly_taken() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let stood = sensing.tray.seq();
        for now in [3_000, 4_000] {
            sensing.keep(judged(&["bbbbbb"]), now);
        }
        assert_eq!(said_draft(&sensing, &three, "yes", 4_500), 1);
        sensing.keep(judged(&["bbbbbb"]), 5_000);
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 15_000);
        let read = sensing.tray.of("aaaaaa", "AAAAAA", stood, Proof::Alone);
        assert_eq!(read.len(), 1, "it reads the sense as newly taken: {read:?}");
        assert_eq!(read[0]["told"][0]["fields"]["draft"], json!("yes"));
    }

    // A sense its source can never answer waits on a look as any
    // other the look alone shuts does. Refused at once, when it is
    // refused would tell a cell the look left out what a source it
    // isn't yet let into could answer, in the look's words where the
    // source's own are said a moment on.
    #[test]
    fn a_sense_its_source_cant_answer_waits_on_a_look_as_any_other() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = table_in(folder.path());
        let text = json!({
            "open": [TERN],
            "unfenced": [SKIFF, "threads/harbour"],
            "sources": {"threads": {
                "units": [[["harbour"], ["rooms"], "id"]],
                "fields": {"latest": "stamp", "replies": "count"},
            }},
        });
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &declarers());
        assert_eq!(why, None, "a table saying a source is taken");
        let said = [
            &format!("{SKIFF}/3")[..],
            "threads/harbour/rooms/C0123ABCD on=latest",
            "threads/harbour/rooms/C0123ABCD on=title",
        ];
        let session = cell("AAAAAA", "skiff", "idle", &said);
        let judged = |fence| taken_by(sense::asked(&session.presence), "AAAAAA", &open, fence);
        let ids = |refused: &[Refused]| -> Vec<String> {
            refused.iter().map(|refused| refused.id.clone()).collect()
        };

        let all = || -> Vec<String> { (0..3).map(|at| format!("sense@{at}")).collect() };

        let cell = judged(Fence::Unshown(Kind::None));
        assert_eq!(
            (ids(&cell.unshown), ids(&cell.refused)),
            (all(), Vec::new()),
            "each the look alone shuts waits, the one its source can't answer among them"
        );
        let cell = judged(Fence::Unshown(Kind::Fence));
        assert_eq!(
            (ids(&cell.unshown), ids(&cell.refused)),
            (Vec::new(), all()),
            "none the fence its cell claims or was seen in shuts does"
        );
        let cell = judged(Fence::Told(Kind::None));
        assert_eq!(
            (cell.taken.len(), ids(&cell.refused)),
            (2, vec!["sense@2".to_owned()]),
            "and once the look tells, only its source's word refuses one"
        );
        assert!(
            !cell.refused[0].why.contains("fence"),
            "which says nothing of a fence: {}",
            cell.refused[0].why
        );
    }

    // A cell over its own bound holds no other cell's line back, so
    // neither does it a look's.
    #[test]
    fn a_cell_over_its_own_bound_holds_back_no_look_line() {
        let said = [&format!("{SKIFF}/3")[..]];
        let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
        let seen = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let pace = Pace {
            most: 2,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let three: Vec<String> = (1..=3).map(|change| format!("{TERN}/{change}")).collect();
        let mut cells = gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
        cells.extend(one("cell00", &three));
        let lines = sensing.keep(cells, 1);
        assert_eq!(
            lines.len(),
            2,
            "the line of a cell's own bound, then the look's: {lines:?}"
        );
        assert_eq!(
            lines[1],
            look_left("AAAAAA", "30 seconds"),
            "which no cell waiting on its own bound holds back"
        );
    }

    // A wait is counted on the wall clock, which a machine may set
    // back: a wait dated after now began now, so it ends within the
    // bound of then, and a refusal once said is neither taken back
    // nor said again.
    #[test]
    fn a_clock_set_back_holds_no_look_wait_and_takes_back_no_refusal() {
        let said = [&format!("{SKIFF}/3")[..]];
        let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
        let unfenced = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let untold = BTreeMap::new();
        let judged = || gathered(&sessions, "skiff", &open(), &untold, &unfenced);
        let refusal = format!(
            "mycelium: a sense of AAAAAA (sense@0) isn't taken: {SKIFF}/3 isn't open on this \
             machine to a cell whose fence can't be told: the look at this machine's \
             processes didn't tell it; it is held to what is open to every cell, and no ask of \
             such a cell tells its fence, nor is it the person's to do by hand: tell your \
             orchestrator, as a finding, that a cell whose fence can't be told wants {SKIFF}/3"
        );

        let (mut cells, mut looks) = (judged(), BTreeMap::new());
        let waiting = look_waited(&mut cells, &mut looks, 50_000);
        assert_eq!(waiting.len(), 1, "its one session waits on the look");
        assert!(
            cells.is_empty(),
            "and a cell whose every sense waits holds nothing: {cells:?}"
        );

        let sensing = Sensing::at(None);
        sensing.keep(judged(), 50_000);
        assert_eq!(
            sensing.keep(judged(), 1_000),
            [""; 0],
            "set back, it waits on"
        );
        assert_eq!(
            sensing.keep(judged(), 30_999),
            [""; 0],
            "for the bound from when the clock was set back"
        );
        assert_eq!(sensing.keep(judged(), 31_000), [refusal], "and no longer");
        assert_eq!(
            sensing.keep(judged(), 2_000),
            [""; 0],
            "a clock set back again says nothing of a sense refused"
        );
        assert!(!sensing.behind(), "which waits on no look anew");
        assert_eq!(
            sensing.keep(judged(), 40_000),
            [""; 0],
            "so it is never said refused a second time"
        );
    }

    // The line saying a look didn't tell takes room as a sense's line
    // does, so it takes none while a cell waits on that room: or
    // sessions beginning to wait would hold a larger change back for
    // as long as they kept coming. Held back, it is said once no
    // cell waits on the room.
    #[test]
    fn a_look_line_takes_no_room_ahead_of_a_cell_that_waits_on_it() {
        let said = [&format!("{SKIFF}/3")[..]];
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &said),
            cell("BBBBBB", "skiff", "idle", &said),
        ];
        let seen = BTreeMap::from([
            ("aaaaaa".to_owned(), Kind::None),
            ("bbbbbb".to_owned(), Kind::None),
        ]);
        let pace = Pace {
            all: 5,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let three: Vec<String> = (1..=3).map(|change| format!("{TERN}/{change}")).collect();
        let judged = || {
            let mut cells = gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
            cells.extend(one("cell01", &three));
            cells.extend(one("cell00", &three));
            cells
        };

        let lines = sensing.keep(one("cell01", &three), 0);
        assert_eq!(
            lines.len(),
            3,
            "three of the room's five are said: {lines:?}"
        );
        assert_eq!(
            sensing.keep(judged(), 1),
            [machine_waits("3 senses of 1 cell")],
            "a cell waits on the machine's room, so no look's line takes any"
        );
        assert_eq!(sensing.keep(judged(), 2), [""; 0], "nor while it waits on");
        let lines = sensing.keep(judged(), 1_001);
        assert_eq!(
            lines.len(),
            5,
            "the cell that waited is taken first, with room: {lines:?}"
        );
        assert_eq!(
            lines[3..],
            [
                look_left("AAAAAA", "29 seconds"),
                look_left("BBBBBB", "29 seconds")
            ],
            "then each look's line held back is said, as no cell waits on the room"
        );
        assert_eq!(sensing.keep(judged(), 1_002), [""; 0], "each once");
    }

    // Where the room is spent as a look's wait begins, its line is
    // said once there is room, while the wait lasts.
    #[test]
    fn a_look_line_with_no_room_is_said_once_there_is_some() {
        let said = [&format!("{SKIFF}/3")[..]];
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &said),
            cell("BBBBBB", "skiff", "idle", &said),
        ];
        let seen = BTreeMap::from([
            ("aaaaaa".to_owned(), Kind::None),
            ("bbbbbb".to_owned(), Kind::None),
        ]);
        let judged = || gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
        let pace = Pace {
            all: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        assert_eq!(
            sensing.keep(judged(), 1),
            [look_left("AAAAAA", "30 seconds")],
            "the room's one line is the first session's"
        );
        assert_eq!(
            sensing.keep(judged(), 2),
            [""; 0],
            "so the second's has none"
        );
        assert_eq!(
            sensing.keep(judged(), 1_001),
            [look_left("BBBBBB", "29 seconds")],
            "and is said once there is room, as its senses still wait"
        );
        assert_eq!(sensing.keep(judged(), 2_001), [""; 0], "each once");
    }

    // A cell that waited on the machine's room and is gone waits on
    // it no longer, so it holds no look's line back: the room's wait
    // is over at a gathering that raises nothing, not only at one
    // that takes the cell that waited.
    #[test]
    fn a_cell_gone_from_the_rooms_wait_holds_back_no_look_line() {
        let said = [&format!("{SKIFF}/3")[..]];
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &said),
            cell("BBBBBB", "skiff", "idle", &said),
        ];
        let seen = BTreeMap::from([
            ("aaaaaa".to_owned(), Kind::None),
            ("bbbbbb".to_owned(), Kind::None),
        ]);
        let pace = Pace {
            all: 5,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let three: Vec<String> = (1..=3).map(|change| format!("{TERN}/{change}")).collect();
        let judged = |waiting: bool| {
            let mut cells = gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
            cells.extend(one("cell01", &three));
            if waiting {
                cells.extend(one("cell00", &three));
            }
            cells
        };

        sensing.keep(one("cell01", &three), 0);
        assert_eq!(
            sensing.keep(judged(true), 1),
            [machine_waits("3 senses of 1 cell")],
            "a cell waits on the machine's room, so no look's line takes any"
        );
        let lines = sensing.keep(judged(false), 2);
        assert!(
            looks_untold(&lines, &["AAAAAA", "BBBBBB"]),
            "the cell that waited is gone, so each look's line takes the room left: {lines:?}"
        );
        assert_eq!(sensing.keep(judged(false), 3), [""; 0], "each once");
    }

    // A look's line is counted against its own cell's bound as a
    // sense's line is: held back while the cell has said all it may,
    // then said, and counted, once the cell has room.
    #[test]
    fn a_look_line_waits_on_its_own_cells_bound_and_counts_against_it() {
        let (twelve, thirteen) = (format!("{TERN}/12"), format!("{TERN}/13"));
        let three = format!("{SKIFF}/3");
        let seen = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let judged = |said: &[&str]| {
            let sessions = [cell("AAAAAA", "skiff", "idle", said)];
            gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen)
        };
        let pace = Pace {
            most: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        assert_eq!(
            sensing.keep(judged(&[&twelve, &three]), 1),
            [format!("mycelium: AAAAAA senses {twelve} (sense@0)")],
            "the cell's one line is its sense's, so the look's has no room"
        );
        assert_eq!(
            sensing.keep(judged(&[&twelve, &three]), 2),
            [""; 0],
            "nor while its cell has none"
        );
        let lines = sensing.keep(judged(&[&twelve, &three]), 1_001);
        assert!(
            looks_untold(&lines, &["AAAAAA"]),
            "and is said once its cell has room: {lines:?}"
        );
        assert_eq!(
            sensing.keep(judged(&[&twelve, &three, &thirteen]), 1_002),
            [NO_MORE],
            "which it takes, so a sense said next waits on the cell's bound"
        );
    }

    // A look's line is counted under the key its cell's senses are,
    // its session cut to the longest counted, so a session named
    // past that gets no bound of its own for the line.
    #[test]
    fn a_look_line_is_counted_under_the_key_its_cells_senses_are() {
        let twelve = format!("{TERN}/12");
        let three = format!("{SKIFF}/3");
        let address = "A".repeat(200);
        let seen = BTreeMap::from([(address.to_ascii_lowercase(), Kind::None)]);
        let sessions = [cell(&address, "skiff", "idle", &[&twelve, &three])];
        let judged = || gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
        let said = format!("{}...", "A".repeat(16));
        let pace = Pace {
            most: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        assert_eq!(
            sensing.keep(judged(), 1),
            [format!("mycelium: {said} senses {twelve} (sense@0)")],
            "the cell's one line is its sense's, so the look's has no room"
        );
        let lines = sensing.keep(judged(), 1_001);
        assert!(
            looks_untold(&lines, &[&said]),
            "and is said once the cell has room: {lines:?}"
        );
    }

    // The half minute a sense waits on a look runs from the first
    // gathering at which the look left its session out, not from the
    // line that says so, which may come later.
    #[test]
    fn a_look_wait_runs_from_its_start_and_not_from_its_line() {
        let twelve = format!("{TERN}/12");
        let three = format!("{SKIFF}/3");
        let seen = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let sessions = [cell("AAAAAA", "skiff", "idle", &[&twelve, &three])];
        let judged = || gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
        let pace = Pace {
            most: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        sensing.keep(judged(), 1);
        let lines = sensing.keep(judged(), 1_001);
        assert!(
            looks_untold(&lines, &["AAAAAA"]),
            "the line is said a second into the wait, once its cell has room: {lines:?}"
        );
        assert_eq!(
            sensing.keep(judged(), 30_000),
            [""; 0],
            "a moment short of half a minute from the wait's start, it waits"
        );
        assert_eq!(
            sensing.keep(judged(), 30_001),
            [format!(
                "mycelium: a sense of AAAAAA (sense@1) isn't taken: {SKIFF}/3 isn't open on \
                 this machine to a cell whose fence can't be told: the look at this machine's \
                 processes didn't tell it; it is held to what is open to every cell, and no ask of \
                 such a cell tells its fence, nor is it the person's to do by hand: tell your \
                 orchestrator, as a finding, that a cell whose fence can't be told wants {SKIFF}/3"
            )],
            "and half a minute from that start it is refused, whenever the line was said"
        );
    }

    /// Whether `lines` are those said of looks that didn't tell the
    /// fences of `addresses`, one each in that order, each with one
    /// sense waiting, whatever a line says of the wait itself.
    fn looks_untold(lines: &[String], addresses: &[&str]) -> bool {
        let opens = |address: &&str| {
            format!(
                "mycelium: the look at this machine's processes didn't tell the fence of \
                 {address}, with 1 sense waiting on it, "
            )
        };
        lines.len() == addresses.len()
            && lines
                .iter()
                .zip(addresses)
                .all(|(line, address)| line.starts_with(&opens(address)))
    }

    // The line says how long is left of the wait as it is said, in
    // whole seconds counted up, so a reader needn't know when the
    // wait began to know when it ends, and no wait is said shorter
    // than it is. The wait ends sooner where a look tells first.
    #[test]
    fn a_look_line_says_what_is_left_of_its_wait() {
        let twelve = format!("{TERN}/12");
        let three = format!("{SKIFF}/3");
        let seen = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let sessions = [cell("AAAAAA", "skiff", "idle", &[&twelve, &three])];
        let judged = || gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);

        let sensing = Sensing::at(None);
        assert_eq!(
            sensing.keep(judged(), 1_000)[1..],
            [look_left("AAAAAA", "30 seconds")],
            "said as the wait begins, the whole half minute is left"
        );
        // Held back for its cell's room, which its sense's line took as
        // the wait began at 1, the line is said `within` after that.
        let held_back = [
            (1_000, "29 seconds"),
            (1_899, "29 seconds"),
            (29_000, "1 second"),
            (29_699, "1 second"),
        ];
        for (within, seconds) in held_back {
            let pace = Pace {
                most: 1,
                within,
                ..Pace::default()
            };
            let sensing = Sensing::paced(None, pace);
            sensing.keep(judged(), 1);
            assert_eq!(
                sensing.keep(judged(), within + 1),
                [look_left("AAAAAA", seconds)],
                "said {within} ms into the wait, what is left then, counted up to a second"
            );
        }
    }

    // A wait dated after now, as after a clock is set back, began
    // now, so a line held back across the step says what is left of
    // the wait from the step.
    #[test]
    fn a_look_line_held_back_across_a_clock_set_back_counts_from_the_step() {
        let twelve = format!("{TERN}/12");
        let three = format!("{SKIFF}/3");
        let seen = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
        let sessions = [cell("AAAAAA", "skiff", "idle", &[&twelve, &three])];
        let judged = || gathered(&sessions, "skiff", &open(), &BTreeMap::new(), &seen);
        let pace = Pace {
            most: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        sensing.keep(judged(), 10_000);
        assert_eq!(
            sensing.keep(judged(), 5_000),
            [""; 0],
            "set back, the cell's one line counts as said now, so the look's has no room"
        );
        assert_eq!(
            sensing.keep(judged(), 6_000),
            [look_left("AAAAAA", "29 seconds")],
            "and with room a second on, the wait is a second old"
        );
    }

    /// The line said of a look that didn't tell the fence of
    /// `address`, one of whose senses waits on it with `left` of its
    /// wait to go, as the line says a time.
    fn look_left(address: &str, left: &str) -> String {
        format!(
            "mycelium: the look at this machine's processes didn't tell the fence of \
             {address}, with 1 sense waiting on it, refused in {left} unless a look tells \
             it first"
        )
    }

    #[test]
    fn a_sense_said_anew_under_its_id_is_said_lowered_and_taken() {
        let sensing = Sensing::at(None);
        let cells = |said: &[&str]| {
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", said, Kind::None))])
        };
        let (twelve, thirteen) = (format!("{TERN}/12"), format!("{TERN}/13"));
        sensing.keep(cells(&[&twelve, &format!("{SKIFF}/3")]), 1);
        assert_eq!(
            sensing.keep(cells(&[&thirteen, &format!("{SKIFF}/3")]), 2),
            [
                format!("mycelium: AAAAAA no longer senses {twelve} (sense@0)"),
                format!("mycelium: AAAAAA senses {thirteen} (sense@0)"),
            ],
            "the sense its id named before is said gone, the other standing unsaid"
        );
        assert_eq!(
            sensing.keep(cells(&[&thirteen]), 3),
            [format!(
                "mycelium: AAAAAA no longer senses {SKIFF}/3 (sense@1)"
            )],
            "and one sense lowered of two is said gone while its cell stays"
        );
        assert_eq!(
            sensing.records().keys().collect::<Vec<_>>(),
            [&format!("wanted:{thirteen}")],
            "the cover holding what stands"
        );
    }

    #[test]
    fn a_cells_address_is_said_no_longer_than_its_bound() {
        let sensing = Sensing::at(None);
        let address = "A".repeat(10_000);
        let cells = BTreeMap::from([(
            "aaaaaa".to_owned(),
            taken(&address, &[&format!("{TERN}/12")], Kind::None),
        )]);
        assert_eq!(
            sensing.keep(cells, 1),
            [format!(
                "mycelium: {}... senses {TERN}/12 (sense@0)",
                "A".repeat(16)
            )],
            "an address is its cell's word, so it can't make a line long"
        );
    }

    /// One cell, of the session `session`, sensing each of `said`
    /// unfenced.
    fn one(session: &str, said: &[String]) -> BTreeMap<String, Cell> {
        let said: Vec<&str> = said.iter().map(|said| &said[..]).collect();
        let address = session.to_ascii_uppercase();
        BTreeMap::from([(session.to_owned(), taken(&address, &said, Kind::None))])
    }

    /// The units held in the cover, as their records' keys.
    fn covered(sensing: &Sensing) -> Vec<String> {
        sensing.records().into_keys().collect()
    }

    const NO_MORE: &str = "mycelium: the senses of AAAAAA have said all a cell's may in a \
                           minute, so no more of them are taken until there is room";

    /// The one line said where the machine's bound is what lacks, of
    /// `what` waiting.
    fn machine_waits(what: &str) -> String {
        format!(
            "mycelium: the senses of this machine's cells have said all they may in a \
             minute, so {what} wait until there is room"
        )
    }

    /// The one line said of `what` lowered where there was no room to
    /// say each.
    fn lowered_unsaid(what: &str) -> String {
        format!(
            "mycelium: {what} lowered with no line each, since senses have said all they may \
             in a minute"
        )
    }

    #[test]
    fn a_cell_says_its_bound_in_any_minute_and_no_sense_more() {
        let sensing = Sensing::at(None);
        let change = |at: i64| one("aaaaaa", &[format!("{TERN}/{at}")]);
        let began = 1_000_000;
        // A change a second: a sense taken, then each second one lowered
        // and one taken, 95 lines by the 48th second.
        let mut said = Vec::new();
        for second in 0..48 {
            let lines = sensing.keep(change(second), began + second * 1_000);
            said.extend(lines.iter().map(|_| second));
            assert!(!sensing.behind(), "nothing waits while there is room");
        }
        assert_eq!(said.len(), 95, "each change said in full: {said:?}");
        assert_eq!(
            sensing.keep(change(48), began + 48_000),
            [
                format!("mycelium: AAAAAA no longer senses {TERN}/47 (sense@0)"),
                NO_MORE.to_owned(),
            ],
            "the 96th line is said, and the sense that would be the 97th isn't taken"
        );
        assert_eq!(covered(&sensing), [""; 0], "so the cell holds neither");
        assert!(sensing.behind(), "and its change waits to be taken");
        assert_eq!(
            sensing.keep(change(48), began + 59_999),
            [""; 0],
            "which is said once, and nothing more while no line leaves the minute"
        );
        assert_eq!(
            sensing.keep(change(48), began + 60_000),
            [format!("mycelium: AAAAAA senses {TERN}/48 (sense@0)")],
            "the first line a minute old, there is room for one"
        );
        assert!(!sensing.behind(), "after which nothing waits");
        assert_eq!(
            sensing.keep(change(49), began + 60_001),
            [lowered_unsaid("1 sense of 1 cell")],
            "and no more: the minute is any minute, not one that starts over at its turn"
        );
        // Another cell's senses are its own to say.
        assert_eq!(
            sensing.keep(
                [change(49), one("bbbbbb", &[SKIFF.to_owned()])]
                    .into_iter()
                    .flatten()
                    .collect(),
                began + 60_002
            ),
            [format!("mycelium: BBBBBB senses {SKIFF} (sense@0)")],
            "a cell's bound is its own, so another's sense is taken while it waits"
        );
    }

    #[test]
    fn a_cell_past_its_bound_is_still_lowered_at_once() {
        let pace = Pace {
            most: 3,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let (twelve, thirteen) = (format!("{TERN}/12"), format!("{TERN}/13"));
        let both = [twelve.clone(), format!("{SKIFF}/3"), thirteen.clone()];
        assert_eq!(sensing.keep(one("aaaaaa", &both), 1).len(), 3);
        // Its fence rises, which shuts skiff to it, and it says a sense
        // more: the first is the node's doing and the second its own.
        let strict = |said: &[&str]| {
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", said, Kind::Strict))])
        };
        let raised = strict(&[
            &twelve,
            &format!("{SKIFF}/3"),
            &thirteen,
            &format!("{TERN}/14"),
        ]);
        assert_eq!(
            sensing.keep(raised, 2),
            [lowered_unsaid("1 sense of 1 cell"), NO_MORE.to_owned()],
            "what its fence shuts is lowered though there is no room to say which"
        );
        assert_eq!(
            covered(&sensing),
            [format!("wanted:{twelve}"), format!("wanted:{thirteen}")],
            "at once, while what it newly says, taken or refused, waits"
        );
        assert_eq!(
            sensing.keep(BTreeMap::new(), 3),
            [lowered_unsaid("2 senses of 1 cell")],
            "and a cell that goes is gone at once"
        );
        assert_eq!(
            covered(&sensing),
            [""; 0],
            "the cover holding nothing of it"
        );
        assert!(!sensing.behind(), "and nothing waits on a lowering");
    }

    #[test]
    fn all_cells_together_say_no_more_than_the_machines_bound() {
        let pace = Pace {
            all: 10,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let cells = |sessions: std::ops::Range<usize>, unit: &str| -> BTreeMap<String, Cell> {
            sessions
                .flat_map(|session| one(&format!("cell{session:02}"), &[unit.to_owned()]))
                .collect()
        };
        let lines = sensing.keep(cells(0..25, TERN), 1);
        assert_eq!(
            lines.len(),
            11,
            "ten senses are said and one line that no more are: {lines:?}"
        );
        assert_eq!(
            lines.last(),
            Some(&machine_waits("15 senses of 15 cells")),
            "which names no cell, since no one cell's bound is what lacks"
        );
        assert!(sensing.behind(), "the rest wait to be taken");
        assert_eq!(
            sensing.keep(cells(0..25, TERN), 2),
            [""; 0],
            "however many cells wait, it is said once in the minute"
        );
        assert_eq!(
            sensing.keep(cells(20..25, TERN), 3),
            [lowered_unsaid("10 senses of 10 cells")],
            "and cells going while it is spent are lowered in one line"
        );
        assert_eq!(covered(&sensing), [""; 0], "none of them standing");
    }

    #[test]
    fn a_clock_set_back_holds_no_cell_past_its_minute() {
        let pace = Pace {
            most: 2,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let now = 10_000_000;
        let units = |most: usize| -> Vec<String> {
            (0..most).map(|unit| format!("{TERN}/{unit}")).collect()
        };
        assert_eq!(sensing.keep(one("aaaaaa", &units(2)), now).len(), 2);
        assert_eq!(sensing.keep(one("aaaaaa", &units(3)), now + 1), [NO_MORE]);
        // The clock is set back an hour: what was said is counted as
        // said then, so the bound still holds across the step.
        let back = now - 3_600_000;
        assert_eq!(
            sensing.keep(one("aaaaaa", &units(3)), back),
            [""; 0],
            "its bound is still spent, and that was said already"
        );
        assert_eq!(
            sensing.keep(one("aaaaaa", &units(3)), back + 59_999),
            [""; 0],
            "for the minute after the step"
        );
        assert_eq!(
            sensing.keep(one("aaaaaa", &units(3)), back + 60_000),
            [format!("mycelium: AAAAAA senses {TERN}/2 (sense@2)")],
            "and no longer: its sense is taken, not held for the hour the clock lost"
        );
    }

    /// Cells of the sessions `sessions` names by number, each sensing
    /// one change of tern of its own, unfenced.
    fn each(sessions: std::ops::Range<usize>) -> BTreeMap<String, Cell> {
        sessions
            .flat_map(|session| one(&format!("cell{session:04}"), &[format!("{TERN}/{session}")]))
            .collect()
    }

    // Our round on the change (F1, F6, F13): the machine's bound was
    // held only at ten lines newly taken in one instant. Nothing failed
    // if it never freed, if a lowering said cost it nothing, or if the
    // bound a node starts with were any other.
    #[test]
    fn the_machines_bound_frees_as_its_lines_leave_the_minute() {
        let pace = Pace {
            all: 10,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        assert_eq!(sensing.keep(each(0..5), 1).len(), 5, "five taken");
        assert_eq!(
            sensing.keep(BTreeMap::new(), 2).len(),
            5,
            "and each said lowered, which the machine's bound counts too"
        );
        assert_eq!(
            sensing.keep(each(5..6), 3),
            [machine_waits("1 sense of 1 cell")],
            "ten lines said, an eleventh waits"
        );
        assert_eq!(covered(&sensing), [""; 0], "its sense not taken");
        assert_eq!(
            sensing.keep(each(5..6), 1_000),
            [""; 0],
            "while no line has left the minute"
        );
        assert_eq!(
            sensing.keep(each(5..6), 1_001),
            [format!("mycelium: CELL0005 senses {TERN}/5 (sense@0)")],
            "the first five a minute old, there is room"
        );
        assert!(!sensing.behind(), "and nothing waits");
        let lines = sensing.keep(each(5..17), 1_003);
        assert_eq!(
            lines.len(),
            10,
            "the lowerings a minute old too, nine more fit: {lines:?}"
        );
        assert_eq!(
            lines.last(),
            Some(&machine_waits("2 senses of 2 cells")),
            "and it is said again that the rest wait, the last telling having left the minute"
        );
    }

    #[test]
    fn a_thousand_cells_say_the_machines_bound_and_one_line_more() {
        // The flood the security seat's probe made: a thousand
        // presences, here against the bounds a node starts with.
        let sensing = Sensing::at(None);
        let lines = sensing.keep(each(0..1_000), 1);
        assert_eq!(lines.len(), 961, "960 senses and one line that 40 wait");
        assert_eq!(lines.last(), Some(&machine_waits("40 senses of 40 cells")));
        assert_eq!(
            covered(&sensing).len(),
            960,
            "what was said is what is taken"
        );
        assert_eq!(
            sensing.keep(each(0..1_000), 30_000),
            [""; 0],
            "and nothing more for the minute, whatever number wait"
        );
    }

    // Our round on the change (F7): a refusal that waited was set up
    // and never seen said, so one taken without a line would have
    // passed.
    #[test]
    fn a_refusal_that_waits_is_said_once_there_is_room_and_not_again() {
        let pace = Pace {
            most: 3,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let (twelve, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
        let fourteen = format!("{TERN}/14");
        let unfenced = one("aaaaaa", &[twelve.clone(), skiff.clone(), fourteen.clone()]);
        assert_eq!(sensing.keep(unfenced, 1).len(), 3, "its bound spent");
        // Its fence rises, which shuts skiff to it: the sense is
        // lowered at once and its refusal waits for room.
        let strict = || {
            let said = [&twelve[..], &skiff, &fourteen];
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", &said, Kind::Strict))])
        };
        assert_eq!(
            sensing.keep(strict(), 2),
            [lowered_unsaid("1 sense of 1 cell"), NO_MORE.to_owned()]
        );
        let lines = sensing.keep(strict(), 1_001);
        assert_eq!(lines.len(), 1, "the refusal alone waited: {lines:?}");
        assert!(
            lines[0].starts_with("mycelium: a sense of AAAAAA (sense@1) isn't taken: "),
            "and is said once there is room: {lines:?}"
        );
        assert_eq!(sensing.keep(strict(), 1_002), [""; 0], "and not again");
        assert!(!sensing.behind(), "nothing waiting after it");
    }

    // Our round on the change (F4, F5, F13, F16): what bounds the
    // node's memory of who said what was two lines no test read.
    #[test]
    fn nothing_is_kept_of_a_session_once_its_lines_leave_the_minute() {
        let pace = Pace {
            most: 1,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let counted = || sensing.lock().paced.len();
        assert_eq!(sensing.keep(each(0..50), 1).len(), 50);
        assert_eq!(counted(), 50, "a count for each session that said a line");
        // One of them says a sense more, which waits and is told.
        let more = [format!("{TERN}/0"), format!("{TERN}/50")];
        let told = sensing.keep(one("cell0000", &more), 2);
        assert_eq!(told.len(), 2, "49 lowered in one line, one told: {told:?}");
        assert_eq!(
            sensing.keep(one("cell0000", &more), 1_001).len(),
            1,
            "its sense taken a minute on"
        );
        assert_eq!(counted(), 1, "and the sessions that went forgotten");
        assert_eq!(sensing.keep(one("cell0000", &more), 2_001), [""; 0]);
        assert_eq!(
            counted(),
            0,
            "as the last is, its line and its telling a minute old"
        );
        assert_eq!(
            sensing.keep(BTreeMap::new(), 2_002),
            [lowered_unsaid("2 senses of 1 cell")]
        );
        // A session's name is its presence's own word, of any length:
        // it is counted by its first 128 bytes.
        let long = |last: &str| format!("{}{last}", "s".repeat(128));
        let lines = sensing.keep(one(&long("a"), &[format!("{TERN}/1")]), 3_000);
        assert_eq!(lines.len(), 1, "one named at length says its line");
        let both: BTreeMap<String, Cell> = [long("a"), long("b")]
            .iter()
            .flat_map(|session| one(session, &[format!("{TERN}/1")]))
            .collect();
        let lines = sensing.keep(both, 3_001);
        assert_eq!(
            lines.len(),
            1,
            "one named alike that far shares its bound: {lines:?}"
        );
        assert!(lines[0].contains("have said all a cell's may"), "{lines:?}");
        assert!(
            sensing
                .lock()
                .paced
                .keys()
                .all(|session| session.len() <= 128),
            "and no more of a name is kept"
        );
    }

    // Our round on the change (F2, F12, F21): room under the machine's
    // bound went to cells in the order of their sessions' names, which
    // a presence chooses, and small changes passed a large one for as
    // long as they kept coming.
    #[test]
    fn room_under_the_machines_bound_goes_to_the_cell_that_waited_longest() {
        let pace = Pace {
            all: 4,
            within: 1_000,
            ..Pace::default()
        };
        let sensing = Sensing::paced(None, pace);
        let cells = |sessions: &[(&str, usize)]| -> BTreeMap<String, Cell> {
            // Each sense is of a change by a number of its own: the
            // place of its session, then its own.
            sessions
                .iter()
                .enumerate()
                .flat_map(|(at, (session, senses))| {
                    let said: Vec<String> = (0..*senses)
                        .map(|sense| format!("{TERN}/{}{sense}", at + 1))
                        .collect();
                    one(session, &said)
                })
                .collect()
        };
        assert_eq!(sensing.keep(cells(&[("aaa1", 1), ("aaa2", 1)]), 1).len(), 2);
        let four = [("aaa1", 1), ("aaa2", 1), ("aaa3", 1), ("aaa4", 1)];
        assert_eq!(sensing.keep(cells(&four), 500).len(), 2, "the bound spent");
        // A cell whose session sorts last says three senses, then one
        // that sorts before it says one.
        let with = |more: &[(&str, usize)]| cells(&[&four[..], more].concat());
        assert_eq!(
            sensing.keep(with(&[("zzzz", 3)]), 600),
            [machine_waits("3 senses of 1 cell")]
        );
        let all = with(&[("zzzz", 3), ("aaa5", 1)]);
        assert_eq!(sensing.keep(all.clone(), 700), [""; 0], "both wait");
        // Two lines leave the minute: room for the one sense, not the
        // three, which have waited longer.
        assert_eq!(
            sensing.keep(all.clone(), 1_001),
            [""; 0],
            "no cell after the one that waited longest takes the room it waits for"
        );
        assert_eq!(covered(&sensing).len(), 4, "so neither is taken yet");
        let lines = sensing.keep(all, 1_500);
        assert_eq!(
            lines,
            [
                format!("mycelium: ZZZZ senses {TERN}/50 (sense@0)"),
                format!("mycelium: ZZZZ senses {TERN}/51 (sense@1)"),
                format!("mycelium: ZZZZ senses {TERN}/52 (sense@2)"),
                format!("mycelium: AAA5 senses {TERN}/60 (sense@0)"),
            ],
            "with room for both, the longest waiting is taken first"
        );
        assert!(!sensing.behind(), "and nothing waits");
    }

    /// `body` as a store reads it: a presence of this machine's own, or
    /// of the machine `elsewhere`, whose process `lives` or doesn't.
    fn read_as(body: Value, elsewhere: Option<&str>, lives: bool) -> store::Presence {
        store::Presence {
            session: body["session"].as_str().expect("its session").to_owned(),
            body: Arc::new(body),
            elsewhere: elsewhere.map(str::to_owned),
            lives,
            unreachable_since: None,
        }
    }

    #[test]
    fn only_a_presence_the_store_read_as_this_machines_own_is_judged() {
        // BBBBBB's file says in its own words that it runs on skiff,
        // which a store reads as another machine's presence: no claim
        // is made from it, so no look is of it.
        let mut forged = presence("BBBBBB", None, &[SKIFF]);
        forged["machine"] = json!("skiff");
        let standing = [
            read_as(presence("AAAAAA", None, &[TERN]), None, true),
            read_as(forged, Some("skiff"), true),
            read_as(presence("CCCCCC", None, &[TERN]), None, false),
            read_as(presence("DDDDDD", None, &[]), None, true),
        ];
        let sessions = standing_here(&standing, "skiff");
        let sensed: Vec<&str> = sensing(&sessions, "skiff")
            .iter()
            .map(|(session, _)| &session.address[..])
            .collect();
        assert_eq!(
            sensed,
            ["AAAAAA"],
            "not one read as another machine's though it names this one, one whose process \
             is gone, or one that says no want"
        );
    }

    #[test]
    fn a_gathering_that_stops_changes_nothing_held_and_is_made_again() {
        let sensing = Sensing::at(None);
        let cells =
            || BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", &[TERN], Kind::None))]);
        sensing.keep(cells(), 1_000);
        let held = sensing.records();
        assert!(!sensing.behind(), "nothing waits once a gathering is kept");
        assert_eq!(
            sensing.stopped("task 7 panicked\nwith a second line", 1_500),
            [
                "mycelium: a gathering of senses stopped, so they stand as they were for up to \
              a minute: task 7 panicked\\nwith a second line"
            ],
            "it is said, with why, as one line"
        );
        assert_eq!(sensing.records(), held, "what was held stands");
        assert!(sensing.behind(), "and the gathering is to be made again");
        assert_eq!(
            sensing.keep(cells(), 2_000),
            [""; 0],
            "the next gathering finds every sense as it was, and says nothing"
        );
        assert!(!sensing.behind(), "after which nothing waits");
    }

    #[test]
    fn a_sense_its_source_can_never_answer_is_refused_so_no_cell_waits_on_it() {
        let said = [
            &format!("{TERN}/12 on=checks")[..],
            &format!("{TERN}/12 title=words"),
            &format!("{TERN}/more"),
            &format!("{TERN}/12 checks=green"),
            &format!("{TERN} review=asked"),
        ];
        let cell = taken("AAAAAA", &said, Kind::None);
        assert_eq!(
            units(&cell),
            [format!("{TERN}/12"), TERN.to_owned()],
            "a sense of a change, or of all a repository's, that names its fields is taken"
        );
        let refused: Vec<(&str, &str)> = cell
            .refused
            .iter()
            .map(|refused| (&refused.id[..], &refused.why[..]))
            .collect();
        assert_eq!(
            refused,
            [
                ("sense@1", "changes has no field title"),
                (
                    "sense@2",
                    "a change of changes goes by a number, changes/HOST/OWNER/NAME/NUMBER"
                ),
                (
                    "sense@3",
                    "the field checks holds one of none, pending, passing, failing, and its \
                     term names none it could"
                ),
            ],
            "one naming a field or a value the source has none of, or a change by no number, \
             is refused by its id, saying why"
        );
    }

    #[test]
    fn a_sense_of_a_source_the_table_says_is_held_to_what_that_source_answers() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = table_in(folder.path());
        let text = json!({
            "open": [TERN, "threads/harbour", "vault/pages"],
            "sources": {"threads": {
                "units": [[["harbour"], ["rooms"], "id"]],
                "fields": {"latest": "stamp", "replies": "count"},
            }},
        });
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &declarers());
        assert_eq!(why, None, "a table saying a source is taken");
        let said = [
            "threads/harbour/rooms/C0123ABCD on=latest",
            "threads/harbour/rooms/general",
            "threads/harbour/rooms/C0123ABCD on=title",
            "threads/harbour/rooms/C0123ABCD replies=many",
            "threads/harbour",
            "vault/pages/12 on=title",
        ];
        let session = cell("AAAAAA", "skiff", "idle", &said);
        let asked = sense::asked(&session.presence);
        let cell = taken_by(asked, "AAAAAA", &open, Fence::Told(Kind::Strict));
        assert_eq!(
            units(&cell),
            [
                "threads/harbour/rooms/C0123ABCD",
                "threads/harbour",
                "vault/pages/12"
            ],
            "one its source could answer is taken, as is one of a source nothing is known of"
        );
        let refused: Vec<(&str, &str)> = cell
            .refused
            .iter()
            .map(|refused| (&refused.id[..], &refused.why[..]))
            .collect();
        assert_eq!(
            refused,
            [
                (
                    "sense@1",
                    "threads holds no such unit: this machine's table says how its units are \
                     shaped"
                ),
                ("sense@2", "threads has no field title"),
                (
                    "sense@3",
                    "the field replies of threads holds a count, and its term names none it \
                     could"
                ),
            ],
            "and one a said source can never answer is refused by its id, saying why"
        );
    }

    #[tokio::test]
    async fn a_cell_reads_what_it_is_told_and_no_other_session_does() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let (one, other) = ((58, 500), (62, 900));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
        let (tern, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
        store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&skiff]), true);
        shared.gather_senses_once(&open).await;
        // The pi that owns AAAAAA's session asks.
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("the session that is the cell reads its senses: {read:?}");
        };
        let said: Vec<&Value> = records.iter().map(|record| &record["said"]).collect();
        assert_eq!(said, [&json!(tern)], "its own, and no other cell's");
        let after = records[0]["seq"].as_u64().expect("a count");
        assert_eq!(
            shared.sensed("AAAAAA".to_owned(), after).await,
            Ok(Response::Sensed(Vec::new())),
            "and nothing that hasn't moved since the count it read"
        );
        let unheld = |read: crate::wire::Reply| match read {
            Ok(Response::Unheld(why)) => why,
            other => panic!("told it holds none: {other:?}"),
        };
        assert_eq!(
            unheld(shared.sensed("BBBBBB".to_owned(), 0).await),
            "the session that asks isn't the cell it names: a session reads what its own cell \
             senses, and the same ask naming its own, `mycelium --realm work sensed --cell \
             AAAAAA`, reads it",
            "an address is no secret, so naming another's reads nothing of it, and it is \
             told the address its own presence stands at"
        );
        // A pi whose session stands here and senses nothing.
        let third = (66, 700);
        runs_pi(dir.path(), third, "cccccc", "HOME=/home/jsama\0");
        store.start_here("cccccc", presence("CCCCCC", Some(third), &[]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(third.0), Some(third.1));
        assert_eq!(
            unheld(shared.sensed("AAAAAA".to_owned(), 0).await),
            "the session that asks isn't the cell it names, and no cell of this machine that \
             senses is that session, so no read here works for it, nor is it the person's to \
             do by hand: tell your orchestrator, as a finding, that this session stands as no \
             cell here that senses",
            "one whose session no cell that senses stands as is told no call"
        );
        // A pi whose session lists a name that is no address, so its
        // cell goes by the session's own id, which holds a letter no
        // address does.
        let fourth = (68, 800);
        runs_pi(dir.path(), fourth, "dddd-dddd", "HOME=/home/jsama\0");
        let mut unshaped = presence("DDDDDD", Some(fourth), &[&tern]);
        unshaped["session"] = json!("dddd-dddd");
        unshaped["addresses"] = json!(["two words"]);
        store.start_here("dddd-dddd", unshaped, true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(fourth.0), Some(fourth.1));
        assert_eq!(
            unheld(shared.sensed("AAAAAA".to_owned(), 0).await),
            "the session that asks isn't the cell it names, and its own cell goes by no address \
             a call can carry, so no call here names it, nor is it the person's to do by hand: \
             tell your orchestrator, as a finding, that this session's cell goes by no address",
            "one whose cell goes by no address is told no call, and none of its own letters"
        );
        (shared.client, shared.client_started) = (Some(4), None);
        let stranger = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
        assert!(stranger.contains("no session"), "{stranger}");
        (shared.client, shared.client_started) = (None, None);
        unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
    }

    /// Writes under `dir`, in the stand-in for /proc a [`sensing_node`]
    /// there looks at, that process `pid` is no pi and was started by
    /// the machine itself in `unit` of the person's account.
    fn runs_in(dir: &Path, pid: i32, unit: &str) {
        let process = dir.join("proc").join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(process.join("status"), "Name:\tmycelium\nPPid:\t1\n").expect("its status");
        let group = format!("0::/user.slice/user-1000.slice/user@1000.service/{unit}\n");
        fs::write(process.join("cgroup"), group).expect("its group");
    }

    /// A unit a terminal of the person's own login runs in.
    const TERMINAL: &str = "app.slice/terminal.scope";

    #[tokio::test]
    async fn the_persons_own_login_reads_any_cells_tray_and_no_agent_does() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let (one, other) = ((58, 500), (62, 900));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
        let (tern, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
        store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&skiff]), true);
        shared.gather_senses_once(&open).await;
        let said = |read: crate::wire::Reply| -> Vec<Value> {
            let Ok(Response::Sensed(records)) = read else {
                panic!("the person's own login reads a cell's tray: {read:?}");
            };
            records
                .iter()
                .map(|record| record["said"].clone())
                .collect()
        };
        // A terminal of the person's, which is no session of any cell.
        runs_in(dir.path(), 70, TERMINAL);
        (shared.client, shared.client_started) = (Some(70), None);
        assert_eq!(
            said(shared.sensed("AAAAAA".to_owned(), 0).await),
            [json!(tern)],
            "the person looks at what a cell of this machine is told"
        );
        assert_eq!(
            said(shared.sensed("BBBBBB".to_owned(), 0).await),
            [json!(skiff)],
            "each cell's by its address, of a unit open to some fences only too"
        );
        let read = shared.sensing.tray.seq();
        assert_eq!(
            said(shared.sensed("BBBBBB".to_owned(), read).await),
            [json!(null); 0],
            "after a count, as a cell reads its own"
        );
        let unheld = |read: crate::wire::Reply| match read {
            Ok(Response::Unheld(why)) => why,
            other => panic!("told it holds none: {other:?}"),
        };
        assert_eq!(
            unheld(shared.sensed("CCCCCC".to_owned(), 0).await),
            "no cell of this machine senses by that address: `mycelium --realm work cells --all` \
             lists each cell by its address, and the same ask naming one of this machine's reads \
             what it senses",
            "the person naming an address no cell here senses by is told where they're listed"
        );
        // A unit an agent started lands among the agents' own.
        runs_in(dir.path(), 71, "jobs.slice/jobs-work.slice/look.service");
        (shared.client, shared.client_started) = (Some(71), None);
        let agent = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
        assert!(agent.contains("no session"), "{agent}");
        // On a machine no person works on, every asker is an agent's.
        shared.processes = Arc::new((*shared.processes).clone().unattended());
        (shared.client, shared.client_started) = (Some(70), None);
        let unattended = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
        assert!(unattended.contains("no session"), "{unattended}");
    }

    // Council 000001 of #934 (F1, F8): the person is told as a run's
    // asker is, fence marks and all. A fenced agent's command that
    // left its pi's line stands in the person's own unit below no pi,
    // and would else read every cell's tray, of units shut to its
    // fence too.
    #[tokio::test]
    async fn a_fenced_process_that_left_its_pi_reads_no_cells_tray_as_the_person() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let tern = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
        shared.gather_senses_once(&open).await;
        // Two shells in a terminal's unit, started by the machine
        // itself, alike but that one is barred from gaining
        // privileges, as a fence bars what it runs.
        for (shell, marks) in [(70, ""), (72, "NoNewPrivs:\t1\n")] {
            runs_in(dir.path(), shell, TERMINAL);
            let status = dir
                .path()
                .join("proc")
                .join(shell.to_string())
                .join("status");
            fs::write(status, format!("Name:\tsh\nPPid:\t1\n{marks}")).expect("its status");
        }
        (shared.client, shared.client_started) = (Some(70), None);
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("a shell that bears no fence's marks is the person's: {read:?}");
        };
        assert_eq!(records.len(), 1, "and reads the cell's tray: {records:?}");
        (shared.client, shared.client_started) = (Some(72), None);
        for read in [
            shared.sensed("AAAAAA".to_owned(), 0).await,
            shared.sensed_within("AAAAAA".to_owned(), 0, 30).await,
        ] {
            let Ok(Response::Unheld(why)) = read else {
                panic!("a fenced process is no person's login: {read:?}");
            };
            assert!(why.contains("no session"), "{why}");
        }
    }

    // The round on that mend (council-20261205T075813394-000002, F1,
    // F4, F6, F8): a session's claim above the asker is the mend's
    // other half, and must be what refuses here. Two shells stand
    // alike in a terminal's unit, below no pi and bearing no fence's
    // marks, each under a process of that unit; a session's presence
    // claims the one's parent and nothing claims the other's.
    #[tokio::test]
    async fn a_process_below_one_a_session_claims_reads_no_cells_tray_as_the_person() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let (tern, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
        // A session that says a process of the terminal's unit owns it,
        // which nothing proves: a presence is its session's own word.
        store.start_here(
            "cccccc",
            presence("CCCCCC", Some((74, 700)), &[&skiff]),
            true,
        );
        shared.gather_senses_once(&open).await;
        for (shell, parent) in [(75, 74), (77, 76)] {
            runs_in(dir.path(), parent, TERMINAL);
            runs_in(dir.path(), shell, TERMINAL);
            let status = dir
                .path()
                .join("proc")
                .join(shell.to_string())
                .join("status");
            fs::write(status, format!("Name:\tsh\nPPid:\t{parent}\n")).expect("its status");
        }
        (shared.client, shared.client_started) = (Some(77), None);
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("a shell no session claims is the person's: {read:?}");
        };
        assert_eq!(records.len(), 1, "and reads the cell's tray: {records:?}");
        (shared.client, shared.client_started) = (Some(75), None);
        for read in [
            shared.sensed("AAAAAA".to_owned(), 0).await,
            shared.sensed_within("AAAAAA".to_owned(), 0, 30).await,
        ] {
            assert!(
                matches!(read, Ok(Response::Unheld(_))),
                "the same shell below a process a session claims is no person's: {read:?}"
            );
        }
    }

    // The same council (F2, F9, F17, F21, F22): the person's waits are
    // counted a cell, so an address no cell here senses by is told so
    // at once, and can neither wait an hour for nothing nor be a count
    // of its own for every string asked.
    #[tokio::test(start_paused = true)]
    async fn the_person_is_told_at_once_of_an_address_no_cell_here_senses_by() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let tern = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
        shared.gather_senses_once(&open).await;
        runs_in(dir.path(), 70, TERMINAL);
        (shared.client, shared.client_started) = (Some(70), None);
        for mistyped in ["AAAAAB", "aaaaaa", ""] {
            let read = shared.sensed(mistyped.to_owned(), 0).await;
            let Ok(Response::Unheld(why)) = read else {
                panic!("{mistyped:?} is no cell here, which is said: {read:?}");
            };
            assert!(why.contains("no cell of this machine senses by"), "{why}");
            let waiting = shared.sensed_within(mistyped.to_owned(), 0, 3600);
            let waited = tokio::time::timeout(Duration::from_secs(1), waiting).await;
            assert!(
                matches!(waited, Ok(Ok(Response::Unheld(_)))),
                "and a wait on it is answered at once, holding no place: {waited:?}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_persons_waits_on_a_cells_tray_are_counted_apart_from_the_cells_own() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_in(dir.path(), 70, TERMINAL);
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        let read = shared.sensing.tray.seq();
        let wait = |shared: &Shared<Memory>| {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), read, 30).await })
        };
        let mut person = shared.clone();
        (person.client, person.client_started) = (Some(70), None);
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let mut waits: Vec<_> = (0..4).map(|_| wait(&person)).collect();
        settled().await;
        assert!(
            waits.iter().all(|waiting| !waiting.is_finished()),
            "the person's look waits for the cell's record to move, as the cell's own does"
        );
        let fifth = tokio::time::timeout(Duration::from_secs(1), wait(&person)).await;
        let Ok(Ok(Err(why))) = fifth else {
            panic!("one ask more than the person may wait by on a cell is refused: {fifth:?}");
        };
        assert!(why.contains("wait already"), "{why}");
        waits.push(wait(&shared));
        settled().await;
        assert!(
            waits.iter().all(|waiting| !waiting.is_finished()),
            "and the person's waits take none of the places the cell waits by"
        );
        let line = json!({"unit": mine, "fields": {"draft": "no"}});
        let found = shared.sensing.tray.found("changes", &[line], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        for waiting in waits {
            let answered = tokio::time::timeout(Duration::from_secs(1), waiting).await;
            let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
                panic!("each wait is answered as the record moves: {answered:?}");
            };
            assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
        }
    }

    // In a running node the ask that says a reader has what it was
    // shown is a wait that finds nothing past its count and sits: its
    // look as it arrives is what marks the record read.
    #[tokio::test(start_paused = true)]
    async fn a_wait_that_finds_nothing_says_its_cell_has_what_it_was_shown() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let receptors = Some(dir.path().join("receptors"));
        let mut shared = sensing_node_keeping(dir.path(), receptors);
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("the cell reads its senses: {read:?}");
        };
        let after = records[0]["seq"].as_u64().expect("a count");
        let rests_read = || {
            shared.sensing.tray.rest().expect("it rests");
            let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
            let rested: Value = serde_json::from_slice(&rested).expect("an object");
            rested["records"][0]["read"].clone()
        };
        assert_eq!(
            rests_read(),
            json!(false),
            "what rests holds the record as one shown and not yet read"
        );
        let waiting = {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
        };
        settled().await;
        assert!(!waiting.is_finished(), "nothing moved past its count");
        assert_eq!(
            rests_read(),
            json!(true),
            "the wait's look as it came marked the record read, which then rests so"
        );
        waiting.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn a_cell_that_waits_is_answered_once_a_record_of_its_own_moves() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let (one, other) = ((58, 500), (62, 900));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
        let (mine, theirs) = (format!("{TERN}/12"), format!("{TERN}/13"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&theirs]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("the cell reads its senses: {read:?}");
        };
        let after = records[0]["seq"].as_u64().expect("a count");
        let says = |unit: &str, at: i64| {
            let line = json!({"unit": unit, "fields": {"draft": "no"}});
            let found = shared.sensing.tray.found("changes", &[line], at);
            assert_eq!(found.map(|found| found.moved), Ok(1));
        };
        let waiting = {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
        };
        settled().await;
        // Another cell's record moves while it waits, which wakes it to
        // look and tells it nothing.
        says(&theirs, 2_000);
        settled().await;
        assert!(
            !waiting.is_finished(),
            "a wait isn't answered by another cell's record moving"
        );
        says(&mine, 3_000);
        let within = Duration::from_secs(20);
        let answered = tokio::time::timeout(within, waiting).await;
        let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
            panic!("the wait is answered as its own record moves: {answered:?}");
        };
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
        let after = moved[0]["seq"].as_u64().expect("a count");
        for (asked, waited) in [(1, 1), (u32::MAX, 60 * 60)] {
            let began = tokio::time::Instant::now();
            assert_eq!(
                shared
                    .sensed_within("AAAAAA".to_owned(), after, asked)
                    .await,
                Ok(Response::Sensed(Vec::new())),
                "a wait nothing ends is answered with none"
            );
            assert_eq!(
                began.elapsed().as_secs(),
                waited,
                "once the time it asked for has passed, or an hour where it asked for more"
            );
        }
        let unheld = shared.sensed_within("BBBBBB".to_owned(), 0, 30).await;
        assert!(
            matches!(unheld, Ok(Response::Unheld(_))),
            "an asker that isn't the cell is told so at once: {unheld:?}"
        );
    }

    // A row of 11 December 2026: a room's cell was told its sense was
    // taken, the machine that made the room shut its unit a second
    // on, and the cell, waiting, heard nothing of it.
    #[tokio::test(start_paused = true)]
    async fn a_wait_is_answered_once_the_maker_shuts_a_unit_it_took() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("the cell reads its senses: {read:?}");
        };
        assert_eq!(records.len(), 1, "it reads its one sense: {records:?}");
        assert_eq!(records[0]["state"], json!("taken"), "it is told taken");
        let after = records[0]["seq"].as_u64().expect("a count");
        let waiting = {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
        };
        settled().await;
        assert!(!waiting.is_finished(), "nothing moved past its count");

        let loosest = BTreeMap::from([(mine.clone(), Kind::None)]);
        let shut = std::slice::from_ref(&mine);
        assert!(
            shared.sensing.shut_by_maker("osprey", shut, &loosest),
            "the maker's word is kept"
        );
        settled().await;
        assert!(
            !waiting.is_finished(),
            "the maker's word is the node's to judge at its next gathering"
        );
        shared.gather_senses_once(&open).await;

        // The 20 s bound sits inside the wait's own 30, so a wait that
        // ends with no word is cut here and said as this panic.
        let answered = tokio::time::timeout(Duration::from_secs(20), waiting).await;
        let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
            panic!("the wait is answered as its sense is refused: {answered:?}");
        };
        // The whole list is held, so a wait that also said the taken
        // record again, or anything more of the sense, would fail.
        let states: Vec<&Value> = moved.iter().map(|record| &record["state"]).collect();
        assert_eq!(
            states,
            [&json!("refused")],
            "a sense told taken and then refused is said refused to the cell that waits"
        );
    }

    // A row of 10 December 2026: a cell's senses were let go and
    // taken again in one second while it waited, and its wait heard
    // nothing of what moved in the hour after.
    #[tokio::test(start_paused = true)]
    async fn a_wait_hears_what_moves_after_its_cells_senses_are_taken_again() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let one = (58, 500);
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensed("AAAAAA".to_owned(), 0).await;
        let Ok(Response::Sensed(records)) = read else {
            panic!("the cell reads its senses: {read:?}");
        };
        let after = records[0]["seq"].as_u64().expect("a count");
        let wait = |after: u64| {
            let shared = shared.clone();
            tokio::spawn(
                async move { shared.sensed_within("AAAAAA".to_owned(), after, 3600).await },
            )
        };
        let mut waiting = wait(after);
        settled().await;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[]), true);
        shared.gather_senses_once(&open).await;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        settled().await;
        if waiting.is_finished() {
            // Its record taken anew may answer it, telling nothing
            // moved; its cell then waits again past it, as a cell does.
            let answered = waiting.await.expect("the wait ran");
            let Ok(Response::Sensed(anew)) = answered else {
                panic!("the wait is answered with records: {answered:?}");
            };
            let seqs = anew.iter().filter_map(|record| record["seq"].as_u64());
            waiting = wait(seqs.max().unwrap_or(after));
            settled().await;
        }
        assert!(!waiting.is_finished(), "nothing has moved yet");
        let line = json!({"unit": mine, "fields": {"draft": "no"}});
        let found = shared.sensing.tray.found("changes", &[line], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        let answered = tokio::time::timeout(Duration::from_secs(20), waiting).await;
        let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
            panic!("the wait is answered as its record moves: {answered:?}");
        };
        assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
    }

    #[tokio::test(start_paused = true)]
    async fn a_wait_open_as_a_node_starts_again_is_answered_only_past_its_count() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let receptors = dir.path().join("receptors");
        let (one, mine) = ((58, 500), format!("{TERN}/12"));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        let started = || {
            let shared = sensing_node_keeping(dir.path(), Some(receptors.clone()));
            let store = &shared.store;
            store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
            shared
        };
        let shared = started();
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        shared.gather_senses_once(&open).await;
        let before = shared.sensing.tray.seq();
        let line = json!({"unit": mine, "fields": {"draft": "no"}});
        // Said as of now, as a gathering reads the clock, so the
        // change is still held when the node that starts gathers.
        let now = jiff::Timestamp::now().as_millisecond();
        let found = shared.sensing.tray.found("changes", &[line], now);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        let told = shared.sensing.tray.seq();
        assert!(told > before, "the cell's record moved");
        let read = shared
            .sensing
            .tray
            .of("aaaaaa", "AAAAAA", before, Proof::Alone);
        assert_eq!(read.len(), 1, "which the cell read");
        let on = shared
            .sensing
            .tray
            .of("aaaaaa", "AAAAAA", told, Proof::Alone);
        assert_eq!(on, [json!(null); 0], "and it asked on past it");
        shared.sensing.tray.rest().expect("it rests");

        // The node starts again, and the cell asks before its sense
        // is gathered: once having read the move, and once behind it.
        let mut again = started();
        (again.client, again.client_started) = (Some(one.0), Some(one.1));
        let wait = |after: u64| {
            let shared = again.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
        };
        let (behind, read) = (wait(before), wait(told));
        settled().await;
        assert!(
            !behind.is_finished() && !read.is_finished(),
            "no sense of the cell's is held yet, so both wait"
        );
        again.gather_senses_once(&open).await;
        let answered = tokio::time::timeout(Duration::from_secs(1), behind).await;
        let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
            panic!("a wait behind its record is answered as the record is held: {answered:?}");
        };
        assert_eq!(
            (&moved[0]["seq"], &moved[0]["told"][0]["unit"]),
            (&json!(told), &json!(mine)),
            "at the count it moved at, told of its change as it was: {moved:?}"
        );
        settled().await;
        assert!(
            !read.is_finished(),
            "and a wait that read the record is told nothing by the node's start"
        );
    }

    #[test]
    fn a_node_says_once_how_the_records_that_rested_went() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("receptors");
        let sensing = Sensing::at(None).resting_in(Some(&folder));
        let held = |address: &str, said: &str| {
            let cell = taken(address, &[said], Kind::None);
            (address.to_ascii_lowercase(), cell)
        };
        let (twelve, all) = (format!("{TERN}/12"), TERN.to_owned());
        let six = [
            held("AAAAAA", &twelve),
            held("BBBBBB", &all),
            held("CCCCCC", &twelve),
            held("DDDDDD", &twelve),
            held("EEEEEE", &twelve),
            held("FFFFFF", &all),
        ];
        sensing.keep(BTreeMap::from(six.clone()), 1_000);
        sensing.tray.rest().expect("it rests");

        let again = Sensing::at(None).resting_in(Some(&folder));
        let of_rested = |lines: Vec<String>| -> Vec<String> {
            let rested = |line: &String| line.contains("rested as this node started");
            lines.into_iter().filter(rested).collect()
        };
        // Three say their sense again, two another sense, and one
        // none, so no two of the line's counts are alike.
        let [first, _, _, fourth, fifth, _] = six.clone();
        let other = |address| held(address, &twelve);
        let five = [first, other("BBBBBB"), fourth, fifth, other("FFFFFF")];
        let said = BTreeMap::from(five);
        assert_eq!(
            of_rested(again.keep(said.clone(), 61_000)),
            [""; 0],
            "nothing while a record still waits for its sense"
        );
        assert_eq!(
            of_rested(again.keep(said.clone(), 61_000 + 10 * 60 * 1000)),
            [
                "mycelium: records of what cells sense that rested as this node started: 6, of \
              them taken up as rested 3, newly taken 2, let go untaken 1, not ones a node \
              rests 0"
            ],
            "how each went, once none waits"
        );
        assert_eq!(
            of_rested(again.keep(said, 61_000 + 11 * 60 * 1000)),
            [""; 0],
            "once"
        );
    }

    /// Lets every task run until each waits on something. The clock is
    /// paused, so it moves only once none has work left, and then no
    /// further than this.
    async fn settled() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_waits_by_a_few_asks_at_once_and_a_wait_left_is_counted_no_longer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let (one, other) = ((58, 500), (62, 900));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
        let (mine, theirs) = (format!("{TERN}/12"), format!("{TERN}/13"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&theirs]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        // It has read all there is, so each of its asks waits.
        let read = shared.sensing.tray.seq();
        let wait = |shared: &Shared<Memory>, cell: &'static str| {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within(cell.to_owned(), read, 30).await })
        };
        let refused = |fifth: tokio::task::JoinHandle<crate::wire::Reply>| async {
            match tokio::time::timeout(Duration::from_secs(1), fifth).await {
                Ok(Ok(Err(why))) => why,
                other => panic!("one ask more than a session may wait by is refused: {other:?}"),
            }
        };
        let mut waits: Vec<_> = (0..4).map(|_| wait(&shared, "AAAAAA")).collect();
        settled().await;
        assert!(
            waits.iter().all(|waiting| !waiting.is_finished()),
            "four asks of one session wait at once"
        );
        let why = refused(wait(&shared, "AAAAAA")).await;
        assert!(why.contains("wait already"), "{why}");
        let mut theirs = shared.clone();
        (theirs.client, theirs.client_started) = (Some(other.0), Some(other.1));
        let another = wait(&theirs, "BBBBBB");
        settled().await;
        assert!(
            !another.is_finished(),
            "the count is each session's own, so another's ask still waits"
        );
        // One asker leaves, which gives back its one place and no more.
        waits.pop().expect("a wait").abort();
        settled().await;
        waits.push(wait(&shared, "AAAAAA"));
        settled().await;
        assert!(
            waits.iter().all(|waiting| !waiting.is_finished()),
            "a wait whose asker left is counted no longer"
        );
        let why = refused(wait(&shared, "AAAAAA")).await;
        assert!(why.contains("wait already"), "{why}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_wait_is_told_nothing_of_a_cell_that_takes_its_address_after_it() {
        use crate::wire::Response;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let (one, other) = ((58, 500), (62, 900));
        runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir.path(), other, "cccccc", "HOME=/home/jsama\0");
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
        let read = shared.sensing.tray.seq();
        let waiting = {
            let shared = shared.clone();
            tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), read, 30).await })
        };
        settled().await;
        // Its session ends, and another's takes the address and senses
        // the same change, which then moves.
        let mut taken = presence("AAAAAA", Some(other), &[&mine]);
        taken["session"] = json!("cccccc");
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), false);
        store.start_here("cccccc", taken, true);
        shared.gather_senses_once(&open).await;
        let line = json!({"unit": mine, "fields": {"draft": "no"}});
        let found = shared.sensing.tray.found("changes", &[line], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        let mut theirs = shared.clone();
        (theirs.client, theirs.client_started) = (Some(other.0), Some(other.1));
        let told = theirs.sensed("AAAAAA".to_owned(), read).await;
        let Ok(Response::Sensed(told)) = told else {
            panic!("the cell that took the address reads its own: {told:?}");
        };
        assert_eq!(told.len(), 1, "which is told the change moved");
        settled().await;
        assert!(
            !waiting.is_finished(),
            "the wait was proved for the session before, so it is told nothing of it"
        );
        let answered = tokio::time::timeout(Duration::from_secs(31), waiting).await;
        assert!(
            matches!(&answered, Ok(Ok(Ok(Response::Sensed(none)))) if none.is_empty()),
            "and ends with none once its time has passed: {answered:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_holds_a_wait_open_until_a_record_moves_or_its_asker_hangs_up() {
        use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
        use tokio::net::UnixStream;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        // The node is told who asks by the socket, which here is this
        // test's own process.
        let me = (i32::try_from(std::process::id()).expect("a process"), 500);
        runs_pi(dir.path(), me, "aaaaaa", "HOME=/home/jsama\0");
        let mine = format!("{TERN}/12");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(me), &[&mine]), true);
        shared.gather_senses_once(&open).await;
        let asked = |after: u64| {
            let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
            let served = tokio::spawn(crate::node::serve(nodes, shared.clone()));
            let (reading, mut writing) = ours.into_split();
            let ask = json!({"SensedWithin": {"cell": "AAAAAA", "after": after, "within": 30}});
            async move {
                let ask = format!("{ask}\n");
                writing.write_all(ask.as_bytes()).await.expect("it asks");
                (BufReader::new(reading).lines(), writing, served)
            }
        };
        let soon = Duration::from_secs(1);
        let read = shared.sensing.tray.seq();
        let (mut answers, asking, served) = asked(read).await;
        let early = tokio::time::timeout(soon, answers.next_line()).await;
        assert!(
            early.is_err(),
            "nothing is answered while nothing moved: {early:?}"
        );
        let line = json!({"unit": mine, "fields": {"draft": "no"}});
        let found = shared.sensing.tray.found("changes", &[line], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        let answer = tokio::time::timeout(soon, answers.next_line()).await;
        let Ok(Ok(Some(answer))) = answer else {
            panic!("the wait is answered as the record moves: {answer:?}");
        };
        let answer: Value = serde_json::from_str(&answer).expect("an answer");
        let record = &answer["Ok"]["Sensed"][0];
        assert_eq!(record["told"][0]["unit"], json!(mine));
        let read = record["seq"].as_u64().expect("a count");
        let (answers_again, asking_again, served_again) = asked(read).await;
        settled().await;
        assert!(
            !served_again.is_finished(),
            "an ask after that count waits as the first did"
        );
        // Its asker hangs up long before the time it asked for.
        drop((answers, asking, answers_again, asking_again));
        for served in [served, served_again] {
            let ended = tokio::time::timeout(soon, served).await;
            assert!(
                matches!(ended, Ok(Ok(()))),
                "an asker that is answered or hangs up is served no longer: {ended:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_node_judges_each_cell_by_the_look_at_its_own_presences_process() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // By its real path, as a host's record is read only from a
        // folder reached through no link.
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let (unfenced, fenced) = ((58, 500), (62, 900));
        runs_pi(dir, unfenced, "aaaaaa", "HOME=/home/jsama\0");
        runs_pi(dir, fenced, "bbbbbb", "PI_SANDBOX=fence\0");
        // A cell in a pi host that began unfenced and names it unfenced,
        // with the agent fence's bubblewrap below the host: its own
        // presence and its host's record both say none, and only the
        // process below says otherwise.
        let hosted = (70, 700);
        hosts_above_a_bubblewrap(dir, hosted, "work-background", "cccccc", 71);
        let mut below = presence("CCCCCC", Some(hosted), &both);
        below["owner"]["host"] = json!("work-background");
        below["fence"] = json!("none");
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(unfenced), &both), true);
        store.start_here("bbbbbb", presence("BBBBBB", Some(fenced), &both), true);
        store.start_here("cccccc", below, true);
        // What the node's state still holds under a session's id is not
        // what is judged: only the presence the look's claim is made of.
        let stale = cell("AAAAAA", "skiff", "idle", &[&format!("{SKIFF}/99")]);
        shared.lock().state.set_sessions(vec![stale]);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{SKIFF}/3"), format!("wanted:{TERN}/12")],
            "a cell whose process shows no fence senses what is open to the unfenced, and \
             nothing is taken of a session the store doesn't hold"
        );
        let refused = format!(
            "mycelium: a sense of BBBBBB (sense@1) isn't taken: {SKIFF}/3 isn't open on this \
             machine to a cell that runs fenced: the fence is why, and no ask of a cell under it \
             lifts that, nor is it the person's to do by hand: tell your orchestrator, as a \
             finding, that a cell that runs fenced wants {SKIFF}/3"
        );
        assert!(
            crate::lines::said().contains(&refused),
            "a cell whose process began fenced is refused it: {:?}",
            crate::lines::said()
        );
        assert_eq!(
            (
                shared.fences.strictest("aaaaaa"),
                shared.fences.strictest("bbbbbb")
            ),
            (Ok(Kind::None), Ok(Kind::Fence)),
            "and the fence the look showed is kept as seen, for the next gathering"
        );
        let below = format!(
            "mycelium: a sense of CCCCCC (sense@1) isn't taken: {SKIFF}/3 isn't open on this \
             machine to a cell that runs fenced: the fence is why, and no ask of a cell under it \
             lifts that, nor is it the person's to do by hand: tell your orchestrator, as a \
             finding, that a cell that runs fenced wants {SKIFF}/3"
        );
        assert!(
            crate::lines::said().contains(&below),
            "a cell in a pi host with a bubblewrap below it is refused it too, whatever \
             its presence and its host's record name: {:?}",
            crate::lines::said()
        );
        assert_eq!(
            own_look_judged_no_looser(&shared),
            BTreeMap::from([
                ("aaaaaa".to_owned(), Kind::None),
                ("bbbbbb".to_owned(), Kind::Fence),
                ("cccccc".to_owned(), Kind::Fence),
            ]),
            "the node's own look tells each of the three, none stricter than it was judged"
        );
        // A second presence naming AAAAAA's session, filed under another.
        let mut forged = presence("EVIL", None, &[&format!("{SKIFF}/7")]);
        forged["session"] = json!("aaaaaa");
        store.start_here("zzzzzz", forged, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/12")],
            "while two presences name one session the look tells no cell's fence, so each \
             senses only what is open to every cell"
        );
        let untold = "mycelium: the look at this machine's processes didn't tell the fence of \
                      EVIL, with 1 sense waiting on it, refused in 30 seconds unless a look \
                      tells it first"
            .to_owned();
        assert!(
            crate::lines::said().contains(&untold),
            "and the one that named it is taken nothing of while the look doesn't tell: {:?}",
            crate::lines::said()
        );
    }

    /// The presence of the cell `address` parked by the pi host keyed
    /// `key`, as the harness rewrites one at its park: its process,
    /// `owner`, gone, its senses `said` kept, and its wake file the
    /// one the host keeps for it under `dir`, as the park's marker
    /// in the node's folder of them says. The wake file.
    fn parked_by_host(dir: &Path, address: &str, key: &str, said: &[&str]) -> (Value, PathBuf) {
        let session = address.to_ascii_lowercase();
        let mut folder = dir.to_owned();
        for part in ["host-engine", key, &session] {
            folder.push(part);
            fs::create_dir_all(&folder).expect("its folder is made");
            fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its own");
        }
        let wake = folder.join("wake");
        let parked = dir.join("parked");
        fs::create_dir_all(&parked).expect("the parks' folder is made");
        fs::set_permissions(&parked, fs::Permissions::from_mode(0o700)).expect("its own");
        let marker = json!({"session": session, "addresses": [address], "wake": wake});
        fs::write(parked.join(format!("{session}.json")), marker.to_string())
            .expect("its marker is written");
        let mut body = presence(address, Some((73, 730)), said);
        body["owner"]["host"] = json!(key);
        body["fence"] = json!("none");
        body["state"] = json!("parked");
        body["wake"] = json!(wake);
        (body, wake)
    }

    // A cell a pi host parked between its turns let go of every sense
    // as its process ended, and took them again as it woke, so no
    // record could wake it and it polled by its timer instead.
    #[tokio::test]
    async fn a_parked_cell_keeps_its_senses_at_its_fence_while_its_host_runs() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let host = (70, 700);
        hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
        let mut running = presence("CCCCCC", Some(host), &both);
        running["owner"]["host"] = json!("work-background");
        running["fence"] = json!("none");
        shared.store.start_here("cccccc", running, true);
        shared.gather_senses_once(&open).await;
        let fenced = [format!("wanted:{TERN}/12")];
        assert_eq!(
            covered(&shared.sensing),
            fenced,
            "running, it is seen fenced"
        );

        let (parked, _) = parked_by_host(dir, "CCCCCC", "work-background", &both);
        shared.store.start_here("cccccc", parked, false);
        // Parked under the same host, but never seen running here.
        let (unseen, _) = parked_by_host(dir, "DDDDDD", "work-background", &[TERN]);
        shared.store.start_here("dddddd", unseen, false);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            fenced,
            "parked while its host runs, it senses what it did at the fence it was seen \
             in, and one never seen running senses nothing"
        );
        let untold = "mycelium: the look at this machine's processes didn't tell the fence of \
                      CCCCCC";
        assert!(
            !crate::lines::said()
                .iter()
                .any(|line| line.starts_with(untold)),
            "no look is waited on for a cell with no process: {:?}",
            crate::lines::said()
        );

        fs::remove_dir_all(dir.join("proc").join("70")).expect("its host ends");
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [""; 0],
            "once its host is gone, nothing it said stands"
        );
    }

    // A parked cell kept its senses, but nothing woke it as a record
    // of one moved, so it still polled by its timer.
    #[tokio::test(start_paused = true)]
    async fn a_parked_cell_is_woken_once_a_while_for_what_it_senses() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let mine = format!("{TERN}/12");
        let host = (70, 700);
        hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
        let mut running = presence("CCCCCC", Some(host), &[&mine]);
        running["owner"]["host"] = json!("work-background");
        running["fence"] = json!("none");
        shared.store.start_here("cccccc", running, true);
        shared.gather_senses_once(&open).await;
        let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", &[&mine]);
        shared.store.start_here("cccccc", parked, false);
        shared.gather_senses_once(&open).await;
        let gathering = tokio::spawn(shared.clone().gather_senses());
        tokio::time::sleep(Duration::from_secs(1)).await;
        let asked = |shared: &Shared<Memory>| -> Vec<(String, Value)> {
            let store = &shared.store;
            let ids = store.message_ids(0).into_iter();
            ids.map(|id| (id.clone(), store.message(&id).expect("it is in the store")))
                .filter(|(_, said)| said["intent"] == "question" && said["to"][0] == "@CCCCCC")
                .collect()
        };
        assert_eq!(asked(&shared).len(), 0, "nothing moved, nothing asks");

        let moved = |draft: &str| json!({"unit": mine, "fields": {"draft": draft}});
        let found = shared.sensing.tray.found("changes", &[moved("no")], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        tokio::time::sleep(Duration::from_secs(31)).await;
        let first = asked(&shared);
        assert_eq!(first.len(), 1, "a record of its own moving asks it once");
        let (id, first) = &first[0];
        assert!(
            (first["from"].as_str()).is_some_and(|from| from.starts_with("mycelium@")),
            "from the node itself: {first}"
        );
        assert!(
            (first["text"].as_str()).is_some_and(|text| text.contains(&mine)),
            "naming what moved: {first}"
        );
        let said: Value =
            serde_json::from_slice(&fs::read(&wake).expect("it is woken")).expect("a wake");
        assert_eq!(said["session"], "cccccc");
        assert_eq!(said["messageId"], json!(id), "for that question");

        let found = shared
            .sensing
            .tray
            .found("changes", &[moved("yes")], 40_000);
        assert_eq!(found.map(|found| found.moved), Ok(1));
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert_eq!(
            asked(&shared).len(),
            1,
            "no cell is woken twice in two minutes"
        );
        tokio::time::sleep(Duration::from_secs(90)).await;
        assert_eq!(
            asked(&shared).len(),
            2,
            "what moved since is asked once the two minutes are out"
        );
        gathering.abort();
    }

    /// The node under `dir` gathering the senses of the cell `CCCCCC`,
    /// parked under its running host while it senses tern's 12: the
    /// gathering, which runs until it is let go, and the cell's wake
    /// file. `addresses` are what its park's marker says it answers
    /// to.
    async fn gathering_for_a_parked_cell(
        dir: &Path,
        shared: &Shared<Memory>,
        addresses: &[&str],
    ) -> (tokio::task::JoinHandle<()>, PathBuf) {
        let mine = format!("{TERN}/12");
        gathering_for_a_cell_parked_sensing(dir, shared, addresses, &[&mine]).await
    }

    /// As [`gathering_for_a_parked_cell`], the cell sensing each of
    /// `senses` in their order.
    async fn gathering_for_a_cell_parked_sensing(
        dir: &Path,
        shared: &Shared<Memory>,
        addresses: &[&str],
        senses: &[&str],
    ) -> (tokio::task::JoinHandle<()>, PathBuf) {
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let host = (70, 700);
        hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
        let mut running = presence("CCCCCC", Some(host), senses);
        running["owner"]["host"] = json!("work-background");
        running["fence"] = json!("none");
        shared.store.start_here("cccccc", running, true);
        shared.gather_senses_once(&open).await;
        let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", senses);
        let marker = json!({"session": "cccccc", "addresses": addresses, "wake": wake});
        fs::write(dir.join("parked").join("cccccc.json"), marker.to_string())
            .expect("its marker is written");
        shared.store.start_here("cccccc", parked, false);
        shared.gather_senses_once(&open).await;
        let gathering = tokio::spawn(shared.clone().gather_senses());
        tokio::time::sleep(Duration::from_secs(1)).await;
        (gathering, wake)
    }

    /// Each question `shared`'s store holds to `to`, by its id.
    fn questions_to(shared: &Shared<Memory>, to: &str) -> Vec<(String, Value)> {
        let store = &shared.store;
        let ids = store.message_ids(0).into_iter();
        ids.map(|id| (id.clone(), store.message(&id).expect("it is in the store")))
            .filter(|(_, said)| said["intent"] == "question" && said["to"][0] == to)
            .collect()
    }

    // A record a room's lane moved woke a parked cell sensing it, and a
    // wake is a turn, though any lane may say what a change holds.
    #[tokio::test(start_paused = true)]
    async fn a_parked_cell_is_woken_by_no_move_a_lane_said() {
        use crate::wire::Response;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["CCCCCC"]).await;
        let moved = |draft: &str| json!({"unit": format!("{TERN}/12"), "fields": {"draft": draft}});

        let said = shared
            .lanes_found("changes".to_owned(), vec![moved("no")])
            .await;
        assert!(
            matches!(said, Ok(Response::Found { moved: 1, .. })),
            "the lane's word moves the record: {said:?}"
        );
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert_eq!(
            questions_to(&shared, "@CCCCCC").len(),
            0,
            "a move a lane said asks nothing"
        );
        assert!(!wake.exists(), "and wakes nothing");

        let found = shared.sensing.tray.found("changes", &[moved("yes")], 2_000);
        assert_eq!(
            found.map(|found| found.moved),
            Ok(1),
            "the node's own word moves it again"
        );
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert_eq!(
            questions_to(&shared, "@CCCCCC").len(),
            1,
            "a move the node's own reader said asks it once"
        );
        assert!(wake.exists(), "and wakes it");
        gathering.abort();
    }

    // The node asked the address the cell's presence said, while it woke
    // the park, so a presence naming another cell's address had that
    // other cell asked of what this one senses.
    #[tokio::test(start_paused = true)]
    async fn a_parked_cell_is_asked_only_at_an_address_its_park_answers_to() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["EEEEEE"]).await;
        let moved = json!({"unit": format!("{TERN}/12"), "fields": {"draft": "no"}});

        let found = shared.sensing.tray.found("changes", &[moved], 2_000);
        assert_eq!(found.map(|found| found.moved), Ok(1), "its record moves");
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert_eq!(
            questions_to(&shared, "@CCCCCC").len(),
            0,
            "the address its presence says, which its park doesn't answer to, \
             is asked nothing"
        );
        let asked = questions_to(&shared, "@EEEEEE");
        assert_eq!(asked.len(), 1, "the address its park answers to is asked");
        let said: Value =
            serde_json::from_slice(&fs::read(&wake).expect("it is woken")).expect("a wake");
        assert_eq!(said["messageId"], json!(asked[0].0), "for that question");
        gathering.abort();
    }

    // Where a room's lane said a move first, the node's own reader
    // saying the same found nothing moved, so the parked cell sensing
    // it was never woken for that move at all.
    #[tokio::test(start_paused = true)]
    async fn a_parked_cell_is_woken_once_its_own_reader_says_what_a_lane_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let (gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["CCCCCC"]).await;
        let moved = json!({"unit": format!("{TERN}/12"), "fields": {"draft": "no"}});

        let said = shared
            .lanes_found("changes".to_owned(), vec![moved.clone()])
            .await;
        assert!(said.is_ok(), "the lane's word is taken: {said:?}");
        tokio::time::sleep(Duration::from_secs(31)).await;
        let unasked = questions_to(&shared, "@CCCCCC");
        assert!(
            unasked.is_empty(),
            "a lane's word alone asked it: {unasked:?}"
        );

        let found = shared.sensing.tray.found("changes", &[moved], 2_000);
        assert_eq!(
            found.map(|found| found.same),
            Ok(1),
            "the node's own reader finds what the lane said"
        );
        tokio::time::sleep(Duration::from_secs(31)).await;
        let asked = questions_to(&shared, "@CCCCCC");
        assert_eq!(
            asked.len(),
            1,
            "the node's own word of the lane's move asked it {} times",
            asked.len()
        );
        assert!(wake.exists(), "the node's own word of it woke nothing");
        gathering.abort();
    }

    // The node's own word finding a unit as it stood roused a record
    // that moved since by a lane alone, where another of the node's
    // records took that unit's last move after it.
    #[tokio::test(start_paused = true)]
    async fn a_unit_the_node_finds_unmoved_wakes_nothing_a_lane_moved() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its real path");
        let dir = dir.as_path();
        let shared = sensing_node(dir);
        let mine = format!("{TERN}/12");
        let senses = [TERN, mine.as_str()];
        let (gathering, _) =
            gathering_for_a_cell_parked_sensing(dir, &shared, &["CCCCCC"], &senses).await;
        let said = |pull: u32| json!({"unit": format!("{TERN}/{pull}"), "fields": {"draft": "no"}});
        let tray = &shared.sensing.tray;
        // Said now, as a lane's word is: one said long before it is let
        // go as the lane's word is taken.
        let now = || jiff::Timestamp::now().as_millisecond();

        let found = tray.found("changes", &[said(12)], now());
        assert_eq!(
            found.map(|found| found.moved),
            Ok(1),
            "its own word moves it"
        );
        // Past the most a wake is drawn off by.
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert_eq!(
            questions_to(&shared, "@CCCCCC").len(),
            1,
            "and asks it once"
        );

        let lane = shared
            .lanes_found("changes".to_owned(), vec![said(13)])
            .await;
        assert!(lane.is_ok(), "a lane moves another unit: {lane:?}");
        let found = tray.found("changes", &[said(12)], now());
        assert_eq!(found.map(|found| found.same), Ok(1), "the first stands");
        // Past the least between two wakes, and the most one is drawn
        // off by.
        tokio::time::sleep(Duration::from_secs(151)).await;
        let asked = questions_to(&shared, "@CCCCCC");
        assert_eq!(
            asked.len(),
            1,
            "a lane's move alone asked it again: {asked:?}"
        );
        gathering.abort();
    }

    /// The node under `dir` once it has gathered the senses of the one
    /// cell `address`, whose pi `owner` began in `environ` naming no
    /// fence and says a sense of tern, open to every cell, and one of
    /// skiff, open to the unfenced alone, after `fenced` wrote what
    /// else its stand-in for /proc tells.
    async fn gathered_of_one(
        dir: &Path,
        address: &str,
        owner: (i32, u64),
        environ: &str,
        fenced: impl FnOnce(&Path),
    ) -> Shared<Memory> {
        let shared = sensing_node(dir);
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let session = address.to_ascii_lowercase();
        runs_pi(dir, owner, &session, environ);
        fenced(&dir.join("proc"));
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let body = presence(address, Some(owner), &both);
        shared.store.start_here(&session, body, true);
        shared.gather_senses_once(&open).await;
        shared
    }

    /// Holds that the one cell `address` of [`gathered_of_one`] was
    /// judged strictly fenced: it senses what is open to every cell, is
    /// refused what is open to the unfenced alone, and is kept as seen
    /// so.
    fn judged_strictly_fenced(shared: &Shared<Memory>, address: &str) {
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/12")],
            "it senses only what is open to every cell"
        );
        let refused = format!(
            "mycelium: a sense of {address} (sense@1) isn't taken: {SKIFF}/3 isn't open on this \
             machine to a cell that runs strictly fenced: the fence is why, and no ask of a cell \
             under it lifts that, nor is it the person's to do by hand: tell your orchestrator, as \
             a finding, that a cell that runs strictly fenced wants {SKIFF}/3"
        );
        assert!(
            crate::lines::said().contains(&refused),
            "and is refused what is open to the unfenced alone: {:?}",
            crate::lines::said()
        );
        assert_eq!(
            shared.fences.strictest(&address.to_ascii_lowercase()),
            Ok(Kind::Strict),
            "told the strictest, which is kept as seen"
        );
    }

    #[tokio::test]
    async fn a_pi_that_runs_inside_a_fence_is_judged_strictly_fenced_whatever_it_names() {
        // A pi started inside the agent fence's bubblewrap below a pi
        // host: barred from gaining privileges as the fence sets, with
        // its environment and its presence naming no fence, nothing
        // below it, and no session above it to say which fence it is.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let owner = (82, 820);
        let fenced = |procs: &Path| {
            let said = |pid: i32, holds: &str| {
                let process = procs.join(pid.to_string());
                fs::create_dir_all(&process).expect("its folder is made");
                fs::write(process.join("status"), holds).expect("it is written");
            };
            said(82, "Name:\tpi\nPPid:\t81\nNoNewPrivs:\t1\n");
            said(81, "Name:\tbwrap\nPPid:\t80\n");
            said(80, "Name:\tpi-host\nPPid:\t1\n");
        };
        let shared =
            gathered_of_one(dir.path(), "DDDDDD", owner, "HOME=/home/jsama\0", fenced).await;
        judged_strictly_fenced(&shared, "DDDDDD");
    }

    #[tokio::test]
    async fn a_room_lanes_pi_is_judged_strictly_fenced_though_its_lane_names_a_looser_level() {
        // A lane on a room: its pi sees mounts of its own, and the level
        // its environment names is the lane's own word, of an account
        // every lane there shares, so it is told no more for a looser one.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let owner = (90, 900);
        let fenced = |procs: &Path| {
            for (process, mounts) in [("self", "mnt:[4026531832]"), ("90", "mnt:[4026532895]")] {
                let ns = procs.join(process).join("ns");
                fs::create_dir_all(&ns).expect("its folder is made");
                std::os::unix::fs::symlink(mounts, ns.join("mnt")).expect("its mounts are told");
            }
        };
        let environ = "PI_ROOM_LEVEL=fence\0";
        let shared = gathered_of_one(dir.path(), "EEEEEE", owner, environ, fenced).await;
        judged_strictly_fenced(&shared, "EEEEEE");
    }

    #[tokio::test]
    async fn a_node_with_no_unit_open_refuses_every_sense_without_a_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let owner = (58, 500);
        runs_pi(dir.path(), owner, "aaaaaa", "PI_SANDBOX=fence\0");
        let body = presence("AAAAAA", Some(owner), &[TERN]);
        shared.store.start_here("aaaaaa", body, true);
        shared.gather_senses_once(&Open::shut()).await;
        assert_eq!(covered(&shared.sensing), [""; 0], "nothing is taken");
        assert_eq!(
            crate::lines::said(),
            [format!(
                "mycelium: a sense of AAAAAA (sense@0) isn't taken: {TERN} isn't open on this \
                 machine, where no unit is open: no ask of a cell opens it; a unit is opened in \
                 this node's table of senses, a file it is started with, and that isn't the \
                 person's to do by hand: tell your orchestrator, as a finding, naming {TERN}"
            )],
            "each sense is refused, saying no unit is open"
        );
        assert_eq!(
            shared.fences.strictest("aaaaaa"),
            Ok(Kind::None),
            "and no look was made: the fence its process began in was never seen"
        );
    }

    #[tokio::test]
    async fn a_table_that_says_a_source_and_opens_no_unit_refuses_every_sense_without_a_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let file = shared.sensing.file.clone().expect("the node's table");
        let text = json!({"sources": {"threads": {
            "units": [[["harbour"], ["rooms"], "id"]],
            "fields": {"latest": "stamp"},
        }}});
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &shared.runs.declarers);
        assert_eq!(
            why, None,
            "a table that says a source and opens none is taken"
        );
        assert!(open.sources().says("threads"), "and says its source");
        let owner = (58, 500);
        runs_pi(dir.path(), owner, "aaaaaa", "PI_SANDBOX=fence\0");
        let room = "threads/harbour/rooms/C0123ABCD";
        let body = presence("AAAAAA", Some(owner), &[room]);
        shared.store.start_here("aaaaaa", body, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(covered(&shared.sensing), [""; 0], "nothing is taken");
        assert_eq!(
            crate::lines::said(),
            [format!(
                "mycelium: a sense of AAAAAA (sense@0) isn't taken: {room} isn't open on this \
                 machine, where no unit is open: no ask of a cell opens it; a unit is opened in \
                 this node's table of senses, a file it is started with, and that isn't the \
                 person's to do by hand: tell your orchestrator, as a finding, naming {room}"
            )],
            "each sense is refused as under a table that says nothing"
        );
        assert_eq!(
            shared.fences.strictest("aaaaaa"),
            Ok(Kind::None),
            "and no look was made, a source said opening nothing"
        );
    }

    #[tokio::test]
    async fn a_shut_unit_is_let_go_as_its_cell_comes_back_across_a_gathering_that_ends_early() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let owner = (58, 500);
        runs_pi(dir.path(), owner, "aaaaaa", "PI_SANDBOX=fence\0");
        let senses = |said: &[&str]| {
            let body = presence("AAAAAA", Some(owner), said);
            shared.store.start_here("aaaaaa", body, true);
        };
        let open = open();
        let shut = [TERN.to_owned()];
        let loose = BTreeMap::from([(TERN.to_owned(), Kind::None)]);
        let wanted = [format!("wanted:{TERN}")];
        senses(&[TERN]);
        shared.gather_senses_once(&open).await;
        assert_eq!(covered(&shared.sensing), wanted, "the gathering asked");
        assert!(shared.sensing.shut_by_maker("osprey", &shut, &loose));
        shared.gather_senses_once(&open).await;
        assert_eq!(covered(&shared.sensing), [""; 0], "kept, it is refused");
        senses(&[]);
        shared.gather_senses_once(&open).await;
        senses(&[TERN]);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            wanted,
            "a cell sensing it again after a gathering where none sensed lets it go"
        );
        assert!(shared.sensing.shut_by_maker("osprey", &shut, &loose));
        shared.gather_senses_once(&open).await;
        assert_eq!(covered(&shared.sensing), [""; 0], "kept again");
        shared.gather_senses_once(&Open::shut()).await;
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            wanted,
            "as does one after a gathering where no unit was open"
        );
    }

    /// Holds, as the node's own, a receptor of each of `sources` that
    /// reads and has brought nothing in.
    fn receptors_of(shared: &Shared<Memory>, sources: &[&str]) {
        let mut held = shared.receptors.lock().expect("the receptors");
        for name in sources {
            let record = receptor_of(name);
            held.insert(record.source, record);
        }
    }

    /// A receptor of the source `name` names, kept by this process, that
    /// reads and has brought nothing in.
    fn receptor_of(name: &str) -> receptor::Record {
        let now: jiff::Timestamp = "2026-12-04T19:00:00Z".parse().expect("a time");
        receptor::Record {
            source: receptor::Source::of(name).expect("a receptor's source"),
            realm: "work".to_owned(),
            state: receptor::State::Quiet,
            since: now,
            read_at: now,
            every: 60,
            pid: std::process::id(),
            started: None,
            counts: receptor::Counts::default(),
        }
    }

    /// How many units each receptor the node serves says are wanted of
    /// it, by its record's key.
    fn wanted_of_each(shared: &Shared<Memory>) -> Vec<(String, Value)> {
        daemon::Holds::records(shared, receptor::KIND)
            .expect("the node holds the kind")
            .into_iter()
            .map(|(key, record)| (key, record.value()["wanted"].clone()))
            .collect()
    }

    #[tokio::test]
    async fn a_receptors_record_says_how_many_units_cells_want_of_it_and_none_where_none_do() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        receptors_of(&shared, &["changes", "slack"]);
        let says = |key: &str, wanted: Value| (key.to_owned(), wanted);
        assert_eq!(
            wanted_of_each(&shared),
            [
                says("receptor:changes", Value::Null),
                says("receptor:slack", Value::Null)
            ],
            "until its cells' senses are gathered a node says no count, knowing none"
        );
        let mut told = daemon::Holds::told(&shared, receptor::KIND).expect("its watchers");
        let files = shared.said.receptors.subscribe();
        told.mark_unchanged();
        shared.gather_senses_once(&open).await;
        assert_eq!(
            wanted_of_each(&shared),
            [
                says("receptor:changes", json!(0)),
                says("receptor:slack", Value::Null)
            ],
            "once they are, a receptor no cell wants says so in its own record, and one of a \
             source no cell's sense is read for says no count"
        );
        assert_eq!(
            told.has_changed().ok(),
            Some(true),
            "the records' watchers are told once the count is known"
        );
        told.mark_unchanged();
        shared.gather_senses_once(&open).await;
        assert_eq!(
            told.has_changed().ok(),
            Some(false),
            "and a gathering that moved nothing tells nobody"
        );
        let both = [&format!("{TERN}/12")[..], &format!("{TERN}/7")];
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", None, &both), true);
        store.start_here("bbbbbb", presence("BBBBBB", None, &both[..1]), true);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            wanted_of_each(&shared),
            [
                says("receptor:changes", json!(2)),
                says("receptor:slack", Value::Null)
            ],
            "each unit of the cover is counted once for its source's receptor, however many \
             cells want it, and for no other"
        );
        assert_eq!(
            told.has_changed().ok(),
            Some(true),
            "and the records' watchers are told as the cover moves"
        );
        assert_eq!(
            files.has_changed().ok(),
            Some(false),
            "which wakes neither the signalling nor the feeding, both waiting on the \
             receptors' files alone"
        );
    }

    #[tokio::test]
    async fn a_node_says_no_count_once_its_gatherings_have_stopped_for_a_minute() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        receptors_of(&shared, &["changes"]);
        let says = |wanted: Value| [("receptor:changes".to_owned(), wanted)];
        let falls = || -> Judged { Err("its reading of the presences came up short") };
        let began = 5_000_000;
        // With no cell sensing, and then with one: a count of none is
        // as little known as any other once gatherings have stopped.
        for wanted in [0, 1] {
            shared.gather_senses_once(&open).await;
            assert_eq!(wanted_of_each(&shared), says(json!(wanted)));
            let told = daemon::Holds::told(&shared, receptor::KIND).expect("its watchers");
            shared.keep_judged(began, falls).await;
            shared.keep_judged(began + 59_999, falls).await;
            assert_eq!(
                (wanted_of_each(&shared), told.has_changed().ok()),
                (says(json!(wanted)).to_vec(), Some(false)),
                "within the minute the count stands as it was, and nobody is told"
            );
            shared.keep_judged(began + 60_000, falls).await;
            assert_eq!(
                (wanted_of_each(&shared), told.has_changed().ok()),
                (says(Value::Null).to_vec(), Some(true)),
                "past it the node says no count rather than one it no longer knows, and the \
                 records' watchers are told"
            );
            let unit = format!("{TERN}/12");
            let body = presence("AAAAAA", None, &[&unit]);
            shared.store.start_here("aaaaaa", body, true);
        }
        shared.gather_senses_once(&open).await;
        assert_eq!(
            wanted_of_each(&shared),
            says(json!(1)),
            "and a gathering made says it again"
        );
    }

    #[tokio::test]
    async fn one_of_the_seven_says_a_count_only_where_the_table_says_its_source() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let file = shared.sensing.file.clone().expect("the node's table");
        let text = json!({
            "open": [TERN, "slack/harbour"],
            "sources": {"slack": {
                "units": [[["harbour"], ["rooms"], "id"]],
                "fields": {"latest": "stamp"},
            }},
        });
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &shared.runs.declarers);
        assert_eq!(why, None, "a table may say a source one of the seven is of");
        shared.sensing.tray.opened(&open);
        receptors_of(&shared, &["mail", "slack"]);
        let room = "slack/harbour/rooms/C0123ABCD";
        let body = presence("AAAAAA", None, &[room]);
        shared.store.start_here("aaaaaa", body, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(covered(&shared.sensing), [format!("wanted:{room}")]);
        assert_eq!(
            wanted_of_each(&shared),
            [
                ("receptor:mail".to_owned(), Value::Null),
                ("receptor:slack".to_owned(), json!(1)),
            ],
            "the receptor of a source the table says is the one cells' senses are read by, so \
             it says their count; one whose source no sense is read for says none, which \
             isn't that no cell wants it"
        );
    }

    #[tokio::test]
    async fn a_receptor_left_out_is_said_once_the_table_is_read_and_again_only_if_it_returns() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        receptors_of(&shared, &["changes", "pigeons"]);
        let served = || -> Vec<String> {
            wanted_of_each(&shared)
                .into_iter()
                .map(|each| each.0)
                .collect()
        };
        assert_eq!(served(), ["receptor:changes"]);
        assert_eq!(
            crate::lines::said(),
            [""; 0],
            "until the table is read nothing is known to be left out for good"
        );
        shared.sensing.tray.opened(&open);
        let left_out = "mycelium: a receptor says the source pigeons, which the table of senses \
                        read here doesn't say, so it is in no record, cell or network";
        served();
        assert_eq!(served(), ["receptor:changes"]);
        assert_eq!(
            crate::lines::said(),
            [left_out],
            "then it is said, once however often the records are served"
        );
        let pigeons = receptor::Source::of("pigeons").expect("a receptor's source");
        shared
            .receptors
            .lock()
            .expect("the receptors")
            .remove(&pigeons);
        served();
        receptors_of(&shared, &["pigeons"]);
        served();
        assert_eq!(
            crate::lines::said(),
            [left_out, left_out],
            "and one that went and came back is said anew"
        );
    }

    /// The lines said of what the bound on a node's receptors cuts.
    fn cuts_said() -> Vec<String> {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains("more than the 17 a node holds"))
            .collect()
    }

    #[tokio::test]
    async fn a_receptor_the_table_says_is_held_whatever_files_are_named_ahead_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("receptors");
        // As many files as a node holds receptors of the sources a table
        // could say, each of a name ahead of the one this table says and
        // of a source it doesn't; the one it says is written last. They
        // are there before the node is, as those a changed table or
        // stopped readers left behind, so nothing written wakes it:
        // true where a watch says nothing of what came before it, as
        // Linux's doesn't.
        let most = sense::sources::MOST_SOURCES + 1;
        let ahead = ('a'..='z').map(|letter| format!("pigeon{letter}"));
        for name in ahead.take(most).chain(["threads".to_owned()]) {
            receptor::write(&folder, "work", receptor_of(&name), &receptor::Here).expect("written");
        }
        let shared = sensing_node_keeping(dir.path(), Some(folder.clone()));
        let file = shared.sensing.file.clone().expect("the node's table");
        let text = json!({
            "open": [TERN, "threads/harbour"],
            "sources": {"threads": {
                "units": [[["harbour"], ["rooms"], "id"]],
                "fields": {"latest": "stamp"},
            }},
        });
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &shared.runs.declarers);
        assert_eq!(why, None, "a table saying the source is taken");
        let mut told = daemon::Holds::told(&shared, receptor::KIND).expect("its watchers");
        let threads = receptor::Source::of("threads").expect("a receptor's source");
        let held = || {
            let held = shared.receptors.lock().expect("the receptors");
            (held.len(), held.contains_key(&threads))
        };
        // As a node that starts over such a folder: it judges its
        // receptors before it has read its table, so the one the table
        // says is past the most it holds.
        while held().0 < most {
            let heard = tokio::time::timeout(Duration::from_secs(5), told.changed()).await;
            assert!(
                matches!(heard, Ok(Ok(()))),
                "the folder is judged: {heard:?}"
            );
        }
        assert_eq!(
            held(),
            (most, false),
            "its table unread, the node holds the first by name, as many as it could serve"
        );
        // Nothing is written from here on, the tray having nothing to
        // rest, and no round of judging falls due within the wait, so
        // only the table's reading can have the receptors judged again.
        // The keeper waits by now, so this telling finds it waiting.
        let gathering = tokio::spawn(shared.clone().gather_senses());
        let served = || {
            wanted_of_each(&shared)
                .iter()
                .any(|(key, _)| key == "receptor:threads")
        };
        while !served() {
            let heard = tokio::time::timeout(Duration::from_secs(5), told.changed()).await;
            assert!(
                matches!(heard, Ok(Ok(()))),
                "a receptor the node comes to serve as it reads its table is held as it \
                 does, and so served, however many files of sources the table doesn't say \
                 are named ahead of it: {heard:?}"
            );
        }
        assert_eq!(
            held(),
            (most, true),
            "and no more are held for it than a node could ever serve"
        );
        // By its own name, and never that of the one it came to serve.
        let cut = "mycelium: 18 receptors of changes and of sources a table could say are \
                   written here, more than the 17 a node holds, so 1 the table doesn't say \
                   is left out with no line of its own: pigeonq";
        assert_eq!(
            cuts_said(),
            [cut],
            "what it leaves out is said once its table is read"
        );
        gathering.abort();
        // The order a node starts in: its table read before its keeper
        // first waits. What a keeper tells with is run after a judging
        // and before it waits again, so a table read there is a telling
        // nothing waits for yet, which must be kept for it.
        let sensing = Arc::new(Sensing::at(None));
        let kept = receptor::Held::default();
        let (tells, mut told) = tokio::sync::mpsc::unbounded_channel();
        let (serving, asked, reading) = (sensing.clone(), sensing.clone(), sensing.clone());
        let keeping = tokio::spawn(receptor::keep(
            folder,
            "work".to_owned(),
            Arc::clone(&kept),
            move |source| serving.keeps(source),
            move || asked.table_read(),
            sensing.serves_more(),
            move || {
                reading.opened(&open);
                // Nothing hears this once the case is over.
                let _ = tells.send(());
            },
        ));
        for judging in ["its first judging", "the one its table's reading asked for"] {
            let heard = tokio::time::timeout(Duration::from_secs(5), told.recv()).await;
            assert_eq!(
                heard,
                Ok(Some(())),
                "a table read before the keeper waits still has the folder judged again: \
                 {judging} is told"
            );
        }
        let kept = kept.lock().expect("the receptors");
        assert_eq!(
            (kept.len(), kept.contains_key(&threads), cuts_said()),
            (most, true, vec![cut.to_owned(); 2]),
            "so one the node comes to serve before its keeper waits is held, and its cut said"
        );
        keeping.abort();
    }

    #[tokio::test]
    async fn the_records_watchers_hear_of_a_said_source_s_receptor_as_the_node_reads_its_table() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let file = shared.sensing.file.clone().expect("the node's table");
        let text = json!({"sources": {"threads": {
            "units": [[["harbour"], ["rooms"], "id"]],
            "fields": {"latest": "stamp"},
        }}});
        fs::write(&file, text.to_string()).expect("written");
        receptors_of(&shared, &["threads"]);
        let mut told = daemon::Holds::told(&shared, receptor::KIND).expect("its watchers");
        assert!(
            wanted_of_each(&shared).is_empty(),
            "the table unread, it is served to nobody"
        );
        // No session stands, so nothing but the table's reading and the
        // first gathering can tell them.
        let gathering = tokio::spawn(shared.clone().gather_senses());
        let heard = tokio::time::timeout(Duration::from_secs(5), told.changed()).await;
        assert!(matches!(heard, Ok(Ok(()))), "they are told: {heard:?}");
        let served: Vec<String> = wanted_of_each(&shared)
            .into_iter()
            .map(|each| each.0)
            .collect();
        assert_eq!(
            served,
            ["receptor:threads"],
            "and what they then read holds the receptor the table's reading let in"
        );
        gathering.abort();
    }

    #[tokio::test]
    async fn a_receptor_of_a_said_source_is_served_only_once_the_table_that_says_it_is_read() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let file = shared.sensing.file.clone().expect("the node's table");
        let text = json!({"sources": {"threads": {
            "units": [[["harbour"], ["rooms"], "id"]],
            "fields": {"latest": "stamp"},
        }}});
        fs::write(&file, text.to_string()).expect("written");
        let (open, why) = Open::read(Some(&file), &shared.runs.declarers);
        assert_eq!(why, None, "a table that says a source is taken");
        receptors_of(&shared, &["changes", "pigeons", "threads"]);
        let served = || -> Vec<String> {
            wanted_of_each(&shared)
                .into_iter()
                .map(|(key, _)| key)
                .collect()
        };
        assert_eq!(
            served(),
            ["receptor:changes"],
            "until the table is read only the node's own source is known to be one"
        );
        shared.sensing.tray.opened(&open);
        assert_eq!(
            served(),
            ["receptor:changes", "receptor:threads"],
            "then one of a source the table says is served, and one it doesn't say is left out"
        );
    }

    #[tokio::test]
    async fn a_node_gathers_its_cells_senses_by_the_fence_it_can_tell() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", None, &both), true);
        store.start_elsewhere("cccccc", "tern", presence("CCCCCC", None, &[TERN]));
        shared.gather_senses_once(&open).await;
        let held = daemon::Holds::records(&shared, KIND).expect("the node holds the kind");
        assert_eq!(
            held.keys().collect::<Vec<_>>(),
            [&format!("wanted:{TERN}/12")],
            "a cell whose process can't be told senses only what is open to every cell, \
             and a cell elsewhere isn't gathered"
        );
        shared.gather_senses_once(&open).await;
        let again = daemon::Holds::records(&shared, KIND).expect("the node holds the kind");
        assert_eq!(again, held, "and it is judged the same at every gathering");
        assert!(
            daemon::Holds::told(&shared, KIND).is_some(),
            "and the kind is one its watchers are told of"
        );
        assert!(
            crate::node::HOLDS.contains(&KIND),
            "nor may a served file take the kind"
        );
    }

    #[tokio::test]
    async fn a_node_gathers_again_as_its_sessions_move() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let mut told = shared.sensing.told();
        let says = |unit: &str, lives: bool| {
            let body = presence("AAAAAA", None, &[unit]);
            shared.store.start_here("aaaaaa", body, lives);
            shared.said.sessions.send_modify(|said| *said += 1);
        };
        says(TERN, true);
        let began = tokio::time::Instant::now();
        let gathering = tokio::spawn(shared.clone().gather_senses());
        let within = Duration::from_secs(5);
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "its table read, the node gathers as it starts: {gathered:?}"
        );
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}")],
            "what its cell senses is held"
        );
        // Three changes before the loop next runs, each telling it.
        for change in 1..=3 {
            says(&format!("{TERN}/{change}"), true);
        }
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "and again once its sessions move: {gathered:?}"
        );
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/3")],
            "holding what its cell says by then"
        );
        let between: Vec<String> = crate::lines::said()
            .into_iter()
            .filter(|line| line.contains("/1 ") || line.contains("/2 "))
            .collect();
        assert_eq!(
            between, [""; 0],
            "so what it said between two gatherings is never taken"
        );
        assert!(
            began.elapsed() >= GATHERED_EVERY,
            "the second no sooner than a second after the first, however soon it was woken"
        );
        says(&format!("{TERN}/3"), false);
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "and when its cell goes: {gathered:?}"
        );
        assert_eq!(
            covered(&shared.sensing),
            [""; 0],
            "a cell gone senses nothing"
        );
        gathering.abort();
    }

    #[tokio::test]
    async fn a_sense_that_waits_is_taken_once_there_is_room_though_no_presence_moves() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = sensing_node(dir.path());
        let pace = Pace {
            most: 1,
            within: 1_500,
            ..Pace::default()
        };
        shared.sensing = Arc::new(Sensing::paced(shared.sensing.file.clone(), pace));
        let mut told = shared.sensing.told();
        let says = |unit: &str| {
            let body = presence("AAAAAA", None, &[unit]);
            shared.store.start_here("aaaaaa", body, true);
            shared.said.sessions.send_modify(|said| *said += 1);
        };
        says(&format!("{TERN}/1"));
        let gathering = tokio::spawn(shared.clone().gather_senses());
        let within = Duration::from_secs(5);
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(matches!(gathered, Ok(Ok(()))), "it gathers: {gathered:?}");
        assert_eq!(covered(&shared.sensing), [format!("wanted:{TERN}/1")]);
        // Its one line said, a second sense lowers the first and waits.
        says(&format!("{TERN}/2"));
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(matches!(gathered, Ok(Ok(()))), "it gathers: {gathered:?}");
        assert_eq!(
            covered(&shared.sensing),
            [""; 0],
            "the sense it lowered is gone and the one it newly says isn't taken"
        );
        assert!(
            crate::lines::said().contains(&NO_MORE.to_owned()),
            "which is said: {:?}",
            crate::lines::said()
        );
        // No presence moves from here on.
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "the node gathers again while a sense waits: {gathered:?}"
        );
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/2")],
            "and takes it once its line may be said"
        );
        gathering.abort();
    }

    /// The lines said so far of a gathering that stopped.
    fn said_stopped() -> usize {
        let stopped = "mycelium: a gathering of senses stopped, so they stand as they were for \
                       up to a minute: ";
        crate::lines::said()
            .iter()
            .filter(|line| line.starts_with(stopped))
            .count()
    }

    #[tokio::test]
    async fn a_gathering_that_falls_over_leaves_what_is_held_for_a_minute_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let body = presence("AAAAAA", None, &[TERN]);
        shared.store.start_here("aaaaaa", body, true);
        shared.gather_senses_once(&open).await;
        let held = [format!("wanted:{TERN}")];
        assert_eq!(covered(&shared.sensing), held, "its sense is held");
        let falls =
            || -> Judged { panic!("the judging fell over\nmycelium: BBBBBB senses everything") };
        let began = 5_000_000;
        shared.keep_judged(began, falls).await;
        assert_eq!(said_stopped(), 1, "it is said: {:?}", crate::lines::said());
        assert!(
            crate::lines::said().iter().all(|line| {
                !line.contains('\n') && !line.starts_with("mycelium: BBBBBB") && line.len() < 400
            }),
            "as one line of the node's own, whatever stopped it said: {:?}",
            crate::lines::said()
        );
        assert_eq!(covered(&shared.sensing), held, "what was held stands");
        assert!(
            shared.sensing.behind(),
            "and the gathering is to be made again"
        );
        let said = crate::lines::said().len();
        shared.keep_judged(began + 59_999, falls).await;
        assert_eq!(
            (crate::lines::said().len(), covered(&shared.sensing)),
            (said, held.to_vec()),
            "one that stops again within the minute says nothing more and lowers nothing"
        );
        shared.keep_judged(began + 60_000, falls).await;
        assert_eq!(
            crate::lines::said().last().map(|line| &line[..]),
            Some(
                "mycelium: gatherings of senses have stopped for a minute, so every sense is \
                 lowered until one is made"
            ),
            "once they have stopped a minute, that is said"
        );
        assert_eq!(covered(&shared.sensing), [""; 0], "and nothing is sensed");
        let said = crate::lines::said().len();
        shared.keep_judged(began + 61_000, falls).await;
        assert_eq!(crate::lines::said().len(), said, "which is said once");
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            held,
            "a gathering made takes them again"
        );
        shared.keep_judged(began, falls).await;
        assert_eq!(said_stopped(), 2, "and the next to stop is said anew");
    }

    // The review seat's read of the gathering: a reading of the store
    // that came up short was judged as all there was, so a disk that
    // refused one presence for a moment lowered that cell's senses, and
    // one that refused the folder lowered every cell's.
    #[tokio::test]
    async fn a_reading_that_came_up_short_stops_the_gathering_and_lowers_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let (one, two) = (format!("{TERN}/1"), format!("{TERN}/2"));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", None, &[&one]), true);
        store.start_here("bbbbbb", presence("BBBBBB", None, &[&two]), true);
        shared.gather_senses_once(&open).await;
        let held = [format!("wanted:{one}"), format!("wanted:{two}")];
        assert_eq!(covered(&shared.sensing), held, "each cell's sense is held");
        // BBBBBB's presence can't be read for a while, and AAAAAA says
        // another sense meanwhile.
        store.refuse_presences(&["bbbbbb"]);
        let three = format!("{TERN}/3");
        store.start_here("aaaaaa", presence("AAAAAA", None, &[&three]), true);
        let said = crate::lines::said().len();
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            held,
            "a cell the reading left out senses as it did, and nothing is taken of a \
             reading that came up short"
        );
        assert_eq!(
            crate::lines::said().get(said..),
            Some(
                &[
                    "mycelium: a gathering of senses stopped, so they stand as they were for \
                   up to a minute: its reading of the presences came up short"
                        .to_owned()
                ][..]
            ),
            "the gathering stopped, and said why"
        );
        assert!(shared.sensing.behind(), "and is to be made again");
        shared.gather_senses_once(&open).await;
        assert_eq!(
            (crate::lines::said().len(), covered(&shared.sensing)),
            (said + 1, held.to_vec()),
            "one short again says nothing more and lowers nothing"
        );
        // Every presence reads again.
        store.refuse_presences(&[]);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{two}"), format!("wanted:{three}")],
            "a whole reading is judged: the cell left out never lowered its sense, and \
             the other's change is taken"
        );
        assert!(!shared.sensing.behind(), "after which nothing waits");
        let lowered = format!("mycelium: BBBBBB no longer senses {two} (sense@0)");
        assert!(
            !crate::lines::said().contains(&lowered),
            "so it was never said lowered: {:?}",
            crate::lines::said()
        );
        // A folder that can't be opened reads as holding none.
        store.refuse_presences(&["aaaaaa", "bbbbbb"]);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            (said_stopped(), covered(&shared.sensing).len()),
            (2, 2),
            "a reading short of every cell lowers none either, and is said anew"
        );
    }

    #[tokio::test]
    async fn no_look_is_made_until_a_cell_says_a_sense_and_a_fence_it_shows_is_told() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let owner = (62, 900);
        runs_pi(dir.path(), owner, "bbbbbb", "PI_SANDBOX=fence\0");
        let mut other = presence("BBBBBB", Some(owner), &[]);
        other["wanting"] = json!([{"id": "reply@1", "kind": "reply", "since": "0", "said": "x"}]);
        shared.store.start_here("bbbbbb", other, true);
        let told = shared.said.sessions.subscribe();
        shared.gather_senses_once(&open).await;
        assert_eq!(
            (shared.fences.strictest("bbbbbb"), told.has_changed().ok()),
            (Ok(Kind::None), Some(false)),
            "its cell wants something, but no sense, so no look is made"
        );
        let senses = presence("BBBBBB", Some(owner), &[TERN]);
        shared.store.start_here("bbbbbb", senses, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            (shared.fences.strictest("bbbbbb"), told.has_changed().ok()),
            (Ok(Kind::Fence), Some(true)),
            "once it says one, the fence its process began in is seen, and told to whoever \
             watches the sessions"
        );
    }

    #[tokio::test]
    async fn two_presences_of_one_session_each_keep_what_is_open_to_every_cell() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let owner = (58, 500);
        runs_pi(dir.path(), owner, "aaaaaa", "HOME=/home/jsama\0");
        let real = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let body = presence("AAAAAA", Some(owner), &real);
        shared.store.start_here("aaaaaa", body, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{SKIFF}/3"), format!("wanted:{TERN}/12")],
            "alone, its cell is told unfenced"
        );
        let mut twin = presence("EVIL", None, &[&format!("{TERN}/7"), &format!("{SKIFF}/7")]);
        twin["session"] = json!("aaaaaa");
        shared.store.start_here("zzzzzz", twin, true);
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/12"), format!("wanted:{TERN}/7")],
            "with a second presence naming its session, each senses what is open to every \
             cell and no more"
        );
        let said = crate::lines::said();
        for line in [
            format!("mycelium: AAAAAA no longer senses {SKIFF}/3 (sense@1)"),
            format!("mycelium: EVIL senses {TERN}/7 (sense@0)"),
        ] {
            assert!(said.contains(&line), "{line} is said: {said:?}");
        }
        let kept = format!("no longer senses {TERN}/12");
        assert!(
            !said.iter().any(|line| line.contains(&kept)),
            "and neither takes the other's place: {said:?}"
        );
    }

    #[tokio::test]
    async fn a_node_gathers_what_its_store_read_as_its_own_asking_as_one_off_its_thread() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        let near = presence("AAAAAA", None, &[&format!("{TERN}/12")]);
        shared.store.start_here("aaaaaa", near, true);
        // Read as another machine's, though its own words say it runs
        // here.
        let mut far = presence("CCCCCC", None, &[&format!("{TERN}/77")]);
        far["machine"] = json!("skiff");
        shared.store.start_elsewhere("cccccc", "tern", far);
        let before = shared.store.readings_away();
        shared.gather_senses_once(&open).await;
        assert_eq!(
            covered(&shared.sensing),
            [format!("wanted:{TERN}/12")],
            "only the presence its store read as this machine's own is a cell here"
        );
        assert_eq!(
            shared.store.readings_away(),
            before + 1,
            "and the store is asked as by one away from the node's thread, once a gathering"
        );
    }

    #[test]
    fn a_maker_is_asked_of_each_unit_at_the_strictest_fence_of_the_cells_that_sense_it() {
        let sensing = Sensing::at(None);
        let (twelve, three) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
        let cells = BTreeMap::from([
            (
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[&twelve, &three], Kind::None),
            ),
            (
                "bbbbbb".to_owned(),
                taken(
                    "BBBBBB",
                    &[&format!("{twelve} on=checks"), TERN],
                    Kind::Strict,
                ),
            ),
        ]);
        sensing.keep(cells, 7);
        let asked = sensing.asked_of_maker();
        assert_eq!(
            asked.keys().collect::<Vec<_>>(),
            ["changes"],
            "one ask a source"
        );
        let to = &asked["changes"];
        assert_eq!(
            to.units,
            [&three, TERN, &twelve],
            "each unit once, lowest first, though two cells sense it"
        );
        assert_eq!(
            to.fences,
            BTreeMap::from([
                (three, Kind::None),
                (TERN.to_owned(), Kind::Strict),
                (twelve, Kind::Strict),
            ]),
            "each at the strictest fence of the cells that sense it, which a looser \
             cell sensing it too leaves as it is"
        );
        sensing.keep(BTreeMap::new(), 9);
        assert_eq!(
            sensing.asked_of_maker(),
            BTreeMap::new(),
            "none sensed, none asked"
        );
    }

    /// What `sensing` takes `cells` to sense once refused what the
    /// machine that made this room shut ([`Sensing::refused_by_maker`]).
    fn refused_by(sensing: &Sensing, mut cells: BTreeMap<String, Cell>) -> BTreeMap<String, Cell> {
        sensing.refused_by_maker(&mut cells);
        cells
    }

    #[test]
    fn a_unit_its_maker_shuts_is_refused_to_each_cell_here_held_as_strictly() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let two = || {
            BTreeMap::from([
                ("aaaaaa".to_owned(), taken("AAAAAA", &[&twelve], Kind::None)),
                (
                    "bbbbbb".to_owned(),
                    taken("BBBBBB", &[&twelve], Kind::Strict),
                ),
            ])
        };
        let strict = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = [twelve.clone()];
        assert_eq!(
            units(&refused_by(&sensing, two())["bbbbbb"]),
            std::slice::from_ref(&twelve),
            "the gathering asked"
        );
        assert!(
            sensing.shut_by_maker("osprey", &shut, &strict),
            "a unit asked of and shut is kept"
        );
        assert!(
            !sensing.shut_by_maker("osprey", &shut, &strict),
            "and kept once"
        );
        let cells = refused_by(&sensing, two());
        assert_eq!(
            units(&cells["aaaaaa"]),
            std::slice::from_ref(&twelve),
            "a looser cell still senses it"
        );
        assert!(
            cells["bbbbbb"].taken.is_empty(),
            "the strict cell senses it no more"
        );
        let whys: Vec<&str> = cells["bbbbbb"]
            .refused
            .iter()
            .map(|refused| refused.why.as_str())
            .collect();
        assert_eq!(
            whys,
            [format!(
                "{twelve} isn't open on osprey, the machine that made this room and reads it \
                 for it, to a cell that runs strictly fenced: no ask of a cell here opens it, \
                 nor is it the person's to do by hand: tell your orchestrator, as a finding, \
                 that a cell that runs strictly fenced on this room wants {twelve}"
            )],
            "its refusal says the maker and the fence"
        );
        assert!(
            !sensing.shut_by_maker("osprey", &[SKIFF.to_owned()], &strict),
            "a unit this room didn't ask of is never kept"
        );
        let loose = BTreeMap::from([(twelve.clone(), Kind::None)]);
        assert!(
            sensing.shut_by_maker("osprey", &shut, &loose),
            "shut again at a looser fence, it is kept at that"
        );
        assert!(
            !sensing.shut_by_maker("osprey", &shut, &strict),
            "and a stricter fence after it moves nothing"
        );
        let cells = refused_by(&sensing, two());
        assert!(
            cells.values().all(|cell| cell.taken.is_empty()),
            "so each cell, the loosest too, is refused it"
        );
    }

    // A unit shut at an agent's fence, the middle one, is refused to a
    // cell in that fence and to a strict one, and still told to a cell
    // in none.
    #[test]
    fn a_unit_its_maker_shuts_at_the_middle_fence_is_refused_at_it_and_stricter() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let three = || {
            BTreeMap::from([
                ("aaaaaa".to_owned(), taken("AAAAAA", &[&twelve], Kind::None)),
                (
                    "bbbbbb".to_owned(),
                    taken("BBBBBB", &[&twelve], Kind::Fence),
                ),
                (
                    "cccccc".to_owned(),
                    taken("CCCCCC", &[&twelve], Kind::Strict),
                ),
            ])
        };
        assert_eq!(
            units(&refused_by(&sensing, three())["bbbbbb"]),
            std::slice::from_ref(&twelve),
            "the gathering asked"
        );
        let fence = BTreeMap::from([(twelve.clone(), Kind::Fence)]);
        assert!(
            sensing.shut_by_maker("osprey", std::slice::from_ref(&twelve), &fence),
            "a unit asked of and shut at the middle fence is kept"
        );

        let cells = refused_by(&sensing, three());

        assert_eq!(
            units(&cells["aaaaaa"]),
            std::slice::from_ref(&twelve),
            "a cell in no fence still senses it"
        );
        let whys = |address: &str| -> Vec<String> {
            assert!(
                cells[address].taken.is_empty(),
                "{address} senses it no more"
            );
            let refused = cells[address].refused.iter();
            refused.map(|refused| refused.why.clone()).collect()
        };
        let why = |fence: &str| {
            format!(
                "{twelve} isn't open on osprey, the machine that made this room and reads it \
                 for it, to a cell that runs {fence}: no ask of a cell here opens it, nor is \
                 it the person's to do by hand: tell your orchestrator, as a finding, that a \
                 cell that runs {fence} on this room wants {twelve}"
            )
        };
        assert_eq!(
            (whys("bbbbbb"), whys("cccccc")),
            (vec![why("fenced")], vec![why("strictly fenced")]),
            "each cell held at that fence or stricter is refused it, by its own fence"
        );
    }

    // A cell held as strictly fenced only because its fence couldn't
    // be told is refused a shut unit saying why it couldn't, as the
    // node's own refusal of it does, and never that it runs strict.
    #[test]
    fn a_unit_its_maker_shuts_is_refused_to_an_untold_cell_saying_why() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let untold = || {
            let session = cell("AAAAAA", "skiff", "idle", &[&twelve]);
            let asked = sense::asked(&session.presence);
            let fence = Fence::Unshown(Kind::None);
            BTreeMap::from([(
                "aaaaaa".to_owned(),
                taken_by(asked, "AAAAAA", &open(), fence),
            )])
        };
        assert_eq!(
            units(&refused_by(&sensing, untold())["aaaaaa"]),
            std::slice::from_ref(&twelve),
            "the gathering asked"
        );
        let strict = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        assert!(
            sensing.shut_by_maker("osprey", std::slice::from_ref(&twelve), &strict),
            "a unit asked of and shut is kept"
        );

        let cells = refused_by(&sensing, untold());

        let whys: Vec<&str> = cells["aaaaaa"]
            .refused
            .iter()
            .map(|refused| refused.why.as_str())
            .collect();
        assert_eq!(
            whys,
            [format!(
                "{twelve} isn't open on osprey, the machine that made this room and reads it \
                 for it, to a cell whose fence can't be told ({UNSHOWN}): no ask of a cell \
                 here opens it, nor is it the person's to do by hand: tell your orchestrator, \
                 as a finding, that a cell whose fence can't be told ({UNSHOWN}) on this room \
                 wants {twelve}"
            )],
            "its refusal says why its fence can't be told"
        );
    }

    #[test]
    fn a_shut_unit_is_let_go_as_a_cell_senses_it_anew_or_its_maker_answers_again() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let strict = |address: &str| taken(address, &[&twelve], Kind::Strict);
        let one = || BTreeMap::from([("aaaaaa".to_owned(), strict("AAAAAA"))]);
        let two = || {
            BTreeMap::from([
                ("aaaaaa".to_owned(), strict("AAAAAA")),
                ("bbbbbb".to_owned(), strict("BBBBBB")),
            ])
        };
        let fences = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = [twelve.clone()];
        let senses_it = |cells: &BTreeMap<String, Cell>| {
            cells
                .values()
                .map(|cell| units(cell) == std::slice::from_ref(&twelve))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            senses_it(&refused_by(&sensing, one())),
            [true],
            "the gathering asked"
        );
        assert!(sensing.shut_by_maker("osprey", &shut, &fences));
        assert_eq!(
            senses_it(&refused_by(&sensing, one())),
            [false],
            "a cell that goes on sensing it stays refused"
        );
        assert_eq!(
            senses_it(&refused_by(&sensing, two())),
            [true, true],
            "a cell that comes to sense it lets it go, so it is asked of again"
        );
        assert!(
            sensing.shut_by_maker("osprey", &shut, &fences),
            "and kept again"
        );
        assert_eq!(
            senses_it(&refused_by(&sensing, two())),
            [false, false],
            "and both, sensing it still, are refused"
        );
        assert_eq!(
            sensing.let_go_of_maker("kestrel"),
            0,
            "another maker answering again lets go of none"
        );
        assert_eq!(
            sensing.let_go_of_maker("osprey"),
            1,
            "its own maker answering again lets go of it"
        );
        assert_eq!(
            senses_it(&refused_by(&sensing, two())),
            [true, true],
            "so each cell senses it again"
        );
    }

    #[test]
    fn a_unit_shut_again_after_its_maker_let_it_go_is_kept_once_and_shuts_no_other() {
        let sensing = Sensing::at(None);
        let (twelve, three) = (format!("{TERN}/12"), format!("{TERN}/3"));
        let one = || {
            BTreeMap::from([(
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[&twelve, &three], Kind::Strict),
            )])
        };
        let fences = BTreeMap::from([
            (twelve.clone(), Kind::Strict),
            (three.clone(), Kind::Strict),
        ]);
        let shut = [twelve.clone()];
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            [twelve.clone(), three.clone()],
            "the gathering asked of both"
        );
        assert!(
            sensing.shut_by_maker("osprey", &shut, &fences),
            "one of them shut is kept"
        );
        let cells = refused_by(&sensing, one());
        assert_eq!(
            units(&cells["aaaaaa"]),
            std::slice::from_ref(&three),
            "the cell still senses the unit its maker didn't shut"
        );
        assert_eq!(
            cells["aaaaaa"].refused.len(),
            1,
            "and is refused the one it did, alone"
        );
        assert_eq!(
            sensing.let_go_of_maker("osprey"),
            1,
            "its maker answering again lets go of it"
        );
        assert!(
            sensing.shut_by_maker("osprey", &shut, &fences),
            "shut again, it is kept again"
        );
        assert!(
            !sensing.shut_by_maker("osprey", &shut, &fences),
            "and kept once, as the first time"
        );
        assert_eq!(
            sensing.let_go_of_maker("osprey"),
            1,
            "so one is let go of, not two"
        );
        assert_eq!(sensing.let_go_of_maker("osprey"), 0, "and none after it");
    }

    #[test]
    fn a_shut_unit_is_let_go_as_its_cell_comes_back_after_a_gathering_that_found_none() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let one = || {
            BTreeMap::from([(
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[&twelve], Kind::Strict),
            )])
        };
        let fences = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            std::slice::from_ref(&twelve),
            "the gathering asked"
        );
        assert!(
            sensing.shut_by_maker("osprey", std::slice::from_ref(&twelve), &fences),
            "kept"
        );
        assert!(
            refused_by(&sensing, BTreeMap::new()).is_empty(),
            "a gathering that found no cell sensing"
        );
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            std::slice::from_ref(&twelve),
            "the cell sensing it again after that lets it go, so it is asked of again"
        );
    }

    #[test]
    fn no_more_shut_units_than_the_most_are_kept_and_one_past_them_is_still_sensed() {
        let sensing = Sensing::at(None);
        let all: Vec<String> = (0..=SHUT_BY_MAKER_MOST)
            .map(|at| format!("{TERN}/{at}"))
            .collect();
        let (first, past) = (&all[0], &all[SHUT_BY_MAKER_MOST]);
        let one = || {
            BTreeMap::from([(
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[first, past], Kind::Strict),
            )])
        };
        let strict: BTreeMap<String, Kind> = all
            .iter()
            .map(|unit| (unit.clone(), Kind::Strict))
            .collect();
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]).len(),
            2,
            "asked"
        );
        assert!(
            sensing.shut_by_maker("osprey", &all, &strict),
            "one past the most shut at once"
        );
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            std::slice::from_ref(past),
            "the first is kept and refused; the one past the most isn't kept, so it is \
             still sensed and asked of again"
        );
        let loose = BTreeMap::from([(first.clone(), Kind::None)]);
        assert!(
            sensing.shut_by_maker("osprey", std::slice::from_ref(first), &loose),
            "a kept unit shut at a looser fence moves while the most are kept"
        );
        assert_eq!(
            sensing.let_go_of_maker("osprey"),
            SHUT_BY_MAKER_MOST,
            "and the most, no more, are let go of"
        );
    }

    // A row of 11 December 2026: the machine that made a room shut a
    // change to its cells for five hours, and a cell that came to
    // sense it after was told at once what the room had kept of it
    // the day before, as though it stood so.
    #[test]
    fn a_unit_its_maker_shuts_is_told_to_no_cell_as_it_was_kept() {
        let three = format!("{SKIFF}/3");
        let (sensing, judged) = two_sensing(&three);
        sensing.keep(judged(&["aaaaaa"]), 1_000);
        assert_eq!(said_draft(&sensing, &three, "no", 2_000), 1);
        let fences = BTreeMap::from([(three.clone(), Kind::None)]);
        let shut = std::slice::from_ref(&three);
        assert!(sensing.shut_by_maker("osprey", shut, &fences));
        sensing.keep(judged(&["aaaaaa", "bbbbbb"]), 3_000);
        let told = |sensing: &Sensing| {
            let read = sensing.tray.of("bbbbbb", "BBBBBB", 0, Proof::Alone);
            assert_eq!(read.len(), 1, "the cell comes to sense it: {read:?}");
            read[0]["told"].clone()
        };
        assert_eq!(
            told(&sensing),
            json!([]),
            "what was kept of it before its maker shut it is told to nobody"
        );
        assert_eq!(said_draft(&sensing, &three, "yes", 4_000), 1);
        assert_eq!(
            told(&sensing)[0]["fields"]["draft"],
            json!("yes"),
            "and what its maker tells of it next is"
        );
    }

    // A row of 11 December 2026: the machine that made a room shut a
    // change to its cells while its own fences were at fault, judged
    // them right again 26 minutes on, and the room asked it nothing
    // more of the change for five hours, its cell refused all along.
    #[tokio::test(start_paused = true)]
    async fn a_unit_its_maker_shuts_is_asked_of_it_again_ten_minutes_on() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let one = || {
            let cell = taken("AAAAAA", &[&twelve], Kind::Strict);
            BTreeMap::from([("aaaaaa".to_owned(), cell)])
        };
        sensing.keep(refused_by(&sensing, one()), 1_000);
        let fences = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = std::slice::from_ref(&twelve);
        assert!(sensing.shut_by_maker("osprey", shut, &fences));
        let judged = refused_by(&sensing, one());
        assert_eq!(units(&judged["aaaaaa"]), [""; 0], "its cell is refused");
        sensing.keep(judged, 2_000);
        assert_eq!(
            sensing.asked_of_maker(),
            BTreeMap::new(),
            "and its maker is asked of it no more for now"
        );
        tokio::time::advance(Duration::from_secs(15 * 60)).await;
        let judged = refused_by(&sensing, one());
        assert_eq!(
            units(&judged["aaaaaa"]),
            [""; 0],
            "fifteen minutes on, its cell is refused still"
        );
        sensing.keep(judged, 902_000);
        let asked = sensing.asked_of_maker();
        let to = asked.get("changes").map(|to| (&to.units[..], &to.fences));
        assert_eq!(
            to,
            Some((shut, &fences)),
            "but its maker is asked of it again, at the fence it shut it at"
        );
    }

    // A maker that says a unit is shut again as it is asked of it
    // again begins its ten to fifteen minutes again, drawn once, and
    // wakes what asks it, so the unit is asked of so often while it
    // stays shut and no faster.
    #[tokio::test(start_paused = true)]
    async fn a_unit_its_maker_shuts_again_is_asked_of_ten_minutes_after_the_last_word() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let one = || {
            let cell = taken("AAAAAA", &[&twelve], Kind::Strict);
            BTreeMap::from([("aaaaaa".to_owned(), cell)])
        };
        let gather = |at: i64| sensing.keep(refused_by(&sensing, one()), at);
        let woken = || async {
            let woke = sensing.shut_said_again();
            tokio::time::timeout(Duration::ZERO, woke).await.is_ok()
        };
        gather(1_000);
        assert_eq!(
            sensing.shut_asked_again_at(),
            None,
            "nothing kept, none due"
        );
        let fences = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = std::slice::from_ref(&twelve);
        let drawn = |said| said + SHUT_ASKED_AGAIN..said + Duration::from_secs(15 * 60);
        let first = tokio::time::Instant::now();
        assert!(
            sensing.shut_by_maker("osprey", shut, &fences),
            "the first word keeps it"
        );
        let due = sensing.shut_asked_again_at().expect("one kept is due");
        assert!(drawn(first).contains(&due), "due ten to fifteen minutes on");
        assert!(
            !woken().await,
            "a unit newly kept wakes the gathering, not this"
        );
        gather(2_000);
        tokio::time::advance(Duration::from_secs(6 * 60)).await;
        let second = tokio::time::Instant::now();
        assert!(
            !sensing.shut_by_maker("osprey", shut, &fences),
            "said again, what is kept is as it was"
        );
        assert!(woken().await, "but what asks the maker is woken");
        let due = sensing.shut_asked_again_at().expect("one kept is due");
        assert!(
            drawn(second).contains(&due),
            "to read that it is due ten to fifteen minutes after the last word"
        );
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        gather(3_000);
        assert_eq!(
            sensing.asked_of_maker(),
            BTreeMap::new(),
            "eleven minutes after the first word, five after the last, it isn't asked"
        );
        let tick = Duration::from_millis(1);
        tokio::time::advance(due - tick - tokio::time::Instant::now()).await;
        gather(4_000);
        assert_eq!(
            sensing.asked_of_maker(),
            BTreeMap::new(),
            "a moment before the time drawn at the last word, it isn't"
        );
        tokio::time::advance(tick).await;
        gather(5_000);
        assert_eq!(
            sensing.asked_of_maker()["changes"].units,
            shut,
            "at it, it is, as it was drawn once"
        );
        assert_eq!(
            sensing.shut_asked_again_at(),
            None,
            "and one due already wakes nothing, so nothing spins on it"
        );
    }

    // Only the maker's own answer, at the fence it shut a unit at or
    // stricter, lets the unit go: an answer to a looser cell's ask
    // says nothing of what a stricter cell may sense.
    #[test]
    fn a_shut_unit_is_opened_by_its_maker_answering_at_its_fence_or_stricter() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let one = || {
            let cell = taken("AAAAAA", &[&twelve], Kind::Strict);
            BTreeMap::from([("aaaaaa".to_owned(), cell)])
        };
        sensing.keep(refused_by(&sensing, one()), 1_000);
        let strict = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let loose = BTreeMap::from([(twelve.clone(), Kind::None)]);
        let asked = std::slice::from_ref(&twelve);
        assert!(
            sensing.shut_by_maker("osprey", asked, &strict),
            "the word keeps it"
        );
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            [""; 0],
            "so its cell is refused it"
        );
        assert_eq!(
            sensing.opened_by_maker("heron", asked, &strict),
            0,
            "another machine's answer opens nothing"
        );
        assert_eq!(
            sensing.opened_by_maker("osprey", asked, &loose),
            0,
            "nor does its answer to a looser cell's ask"
        );
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            [""; 0],
            "so its cell is refused still"
        );
        assert_eq!(
            sensing.opened_by_maker("osprey", asked, &strict),
            1,
            "its answer at the fence it shut it at opens it"
        );
        assert_eq!(
            units(&refused_by(&sensing, one())["aaaaaa"]),
            [twelve.as_str()],
            "and its cell senses it once more"
        );
        assert_eq!(
            sensing.opened_by_maker("osprey", asked, &strict),
            0,
            "and its next answer opens nothing more, none being kept"
        );
    }

    // Where two cells are refused a unit, the maker is asked of it
    // again at the stricter one's fence, whichever is gathered first,
    // so its answer tells both; and what was refused is forgotten once
    // nothing is kept shut, so a later word is asked of again only as
    // a gathering refuses it.
    #[tokio::test(start_paused = true)]
    async fn a_shut_unit_is_asked_again_at_the_strictest_refused_fence_till_none_is_kept() {
        let sensing = Sensing::at(None);
        let twelve = format!("{TERN}/12");
        let two = || {
            BTreeMap::from([
                (
                    "aaaaaa".to_owned(),
                    taken("AAAAAA", &[&twelve], Kind::Fence),
                ),
                (
                    "bbbbbb".to_owned(),
                    taken("BBBBBB", &[&twelve], Kind::Strict),
                ),
            ])
        };
        sensing.keep(refused_by(&sensing, two()), 1_000);
        let loose = BTreeMap::from([(twelve.clone(), Kind::None)]);
        let strict = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = std::slice::from_ref(&twelve);
        assert!(
            sensing.shut_by_maker("osprey", shut, &loose),
            "shut at the loosest fence, it is kept"
        );
        let judged = refused_by(&sensing, two());
        assert_eq!(
            judged.values().map(units).collect::<Vec<_>>(),
            [Vec::<String>::new(), Vec::new()],
            "and both cells are refused it"
        );
        sensing.keep(judged, 2_000);
        tokio::time::advance(Duration::from_secs(15 * 60)).await;
        assert_eq!(
            sensing.asked_of_maker()["changes"].fences,
            strict,
            "its maker is asked of it again at the stricter cell's fence"
        );
        assert_eq!(
            sensing.opened_by_maker("osprey", shut, &strict),
            1,
            "its answer at that fence lets it go, so nothing is kept shut"
        );
        sensing.keep(refused_by(&sensing, BTreeMap::new()), 3_000);
        assert!(
            sensing.shut_by_maker("osprey", shut, &strict),
            "said shut again with no cell left, it is kept"
        );
        tokio::time::advance(Duration::from_secs(15 * 60)).await;
        assert_eq!(
            sensing.asked_of_maker(),
            BTreeMap::new(),
            "but no gathering refused it since, so nothing is asked of again"
        );
    }

    // A maker that starts again is asked by every room at once, and
    // refuses them all in one second: each room asks it again apart,
    // over the five minutes past the ten, so they don't come back to
    // it together then, nor at each ten minutes after.
    #[tokio::test(start_paused = true)]
    async fn rooms_refused_a_unit_in_one_instant_ask_of_it_again_apart() {
        let twelve = format!("{TERN}/12");
        let fences = BTreeMap::from([(twelve.clone(), Kind::Strict)]);
        let shut = std::slice::from_ref(&twelve);
        let rooms: Vec<Sensing> = (0..16).map(|_| Sensing::at(None)).collect();
        let said = tokio::time::Instant::now();
        for room in &rooms {
            assert!(room.shut_by_maker("osprey", shut, &fences));
        }
        let due = || {
            let dues = rooms.iter().map(Sensing::shut_asked_again_at);
            let after = dues.map(|due| due.map(|due| due - said));
            after.collect::<Option<Vec<Duration>>>()
        };
        let after = due().expect("each room keeps it, so each has it due");
        assert_eq!(due(), Some(after.clone()), "drawn once, as it was said");
        let soonest = SHUT_ASKED_AGAIN;
        let latest = SHUT_ASKED_AGAIN + Duration::from_secs(5 * 60);
        assert!(
            after.iter().all(|after| (soonest..latest).contains(after)),
            "each ten to fifteen minutes on: {after:?}"
        );
        let seconds: BTreeSet<u64> = after.iter().map(Duration::as_secs).collect();
        assert!(seconds.len() > 1, "and not all in one second: {after:?}");
    }
}
