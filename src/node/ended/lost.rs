//! Lanes lost, told to the cells that started and own them.
//!
//! On 7 December 2026 a lane's pi on a room was killed as the room ran
//! short of memory, with no end asked by its starter, its owner or
//! itself, and no cell heard of it until a question put to it was
//! refused half an hour on. A hub starts lanes and moves on, so only
//! the node that relayed a lane's start knows whose it was (`idle`
//! says the same of a lane left idle), and that node says so here.
//!
//! Each minute, beside its look at idle lanes, the node looks at the
//! holds its book names a starter or an owner for that ended with no
//! end asked. Each is told once to each of those cells running on this
//! machine: one finding a cell, listing each such lane, when it ended,
//! how where this node knows, and the words that bring its session
//! back on its own conversation. What was told is kept in a file of
//! its realm's own beside the book of starts, as what was told of idle
//! lanes is, so a node started again tells nothing twice.
//!
//! A lane held here is judged by what its holder kept as it let its
//! program go ([`crate::hold::outcome`]): one ended as asked, by
//! whoever asked, is not lost, nor one whose program exited 0, as a pi
//! that quits of its own accord does, nor one that never started,
//! which its starter is told as its start answers. Any other is lost:
//! killed by a signal, or exited with another code. It is told at the
//! next look, since the outcome is written only once the hold is over.
//!
//! A lane held elsewhere is judged by less. A link takes a session's
//! presence away as its machine says it ended and keeps what it last
//! said for a week ([`crate::store::Store::gone`]); how it ended stays
//! on its machine, which says none of it over a link. So such a lane
//! is told as ended, how not known here, once this node has known it
//! gone for [`SETTLED_AFTER`] and it has come back nowhere: a holder
//! that starts its program again, or a carry that lands it on another
//! machine, is no loss. That tells a lane that quit of its own accord
//! too, and one ended by an ask this node did not relay; the notice
//! says how isn't known rather than that it was lost. The ends it
//! relayed are kept in a file beside what it told ([`Relayed`]), so a
//! node started again tells of none of them. One whose session stands
//! again is forgotten, and judged afresh should it go again; one
//! whose session went again later from another machine was carried
//! on, and is judged there alone. One given up after its link dropped
//! is not told: nothing said it ended. Nor is one parked, which its
//! presence's own word says.
//!
//! Nothing older than [`LOST_WITHIN`] is told: a lane here by when
//! its holder let it go, one elsewhere by when this node first knew
//! it gone, or, of one gone before this node started, by when its
//! presence was last written. Nor is anything from before a node on
//! this machine first kept that file, by the same count: a node that
//! first runs this tells of no lane already ended, whose ends it
//! relayed it never kept. A lane is listed by its held id and its
//! title where its session can't be found.
//!
//! A notice lists [`LISTED_MOST`] lanes at most and marks only those
//! told, so the rest are told at the next look: a lane lost is no
//! session, and its notice is the one place its ids are said.
//!
//! The notice is a finding, never an order, and grants nothing: who
//! may bring a session back is judged as any start of it is. A lane's
//! machine, held id and title are this node's own book's; its address
//! and its session's id are its presence's word, another machine's
//! for a lane elsewhere, so an address that isn't one is left out and
//! an id that isn't a plain word is not repeated, since the cell told
//! is shown that id beside words to run. A title is its starter's
//! word and is said in quotes, so a quote in it is said as `'`: it
//! closes no quote and forges nothing of the line after it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{fs, io};

use serde_json::Value;

use crate::forage;
use crate::hold::outcome::Outcome;
use crate::node::idle::{self, Notice, Stretch, Told};
use crate::record::{Session, State};

/// How long after it ended a lane is still told as lost: a day, as
/// long as what was told is kept, so none is told twice.
pub const LOST_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// How old the last presence of a lane elsewhere is before it is told
/// as ended: ten minutes, as `ended` settles a session's end here,
/// past a holder starting its program again and a carry landing.
pub const SETTLED_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// How long an end this node relayed is kept: two days, twice as long
/// as an end may still be told, so none it relayed is told by a node
/// started since.
pub const RELAYED_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(48);

/// The most the file of relayed ends is read to, in bytes.
const RELAYED_MOST: u64 = 8 << 20;

/// The most lanes one notice lists.
const LISTED_MOST: usize = 20;

/// The most bytes of a session's id a notice repeats.
const ID_MOST: usize = 128;

/// Whether `id` is a session's id a notice may repeat beside words to
/// run: letters, digits, `-`, `_` and `.` alone, opening with a letter
/// or a digit, at most [`ID_MOST`] of them.
fn plain_id(id: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.');
    (1..=ID_MOST).contains(&id.len())
        && id.bytes().all(plain)
        && id.as_bytes()[0].is_ascii_alphanumeric()
}

/// When a node on this machine first kept word of lost lanes, and the
/// ends of holds elsewhere this node and those before it relayed
/// since, by machine and held id with when. Where it names a file
/// they are kept there past the node's life, a line each after the
/// line that says `first`: until 7 December 2026 the ends relayed were
/// kept for a node's life alone, so a node started again told each
/// starter of every lane it had ended on purpose in the last day, as
/// ended with no end asked.
#[derive(Debug)]
pub struct Relayed {
    first: jiff::Timestamp,
    ends: Mutex<HashMap<(String, String), jiff::Timestamp>>,
    /// Where they are kept.
    kept: Option<PathBuf>,
}

/// A line of the file of relayed ends.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum Line {
    /// When the file was first kept.
    First { first: jiff::Timestamp },
    /// An end relayed: the hold, its machine and when.
    End {
        machine: String,
        held: String,
        at: jiff::Timestamp,
    },
}

impl Relayed {
    /// None relayed, first kept at `now`, and kept in `file` from
    /// here on where one is named.
    #[must_use]
    pub fn since(now: jiff::Timestamp, file: Option<PathBuf>) -> Self {
        Self {
            first: now,
            ends: Mutex::default(),
            kept: file,
        }
    }

    /// What `file` keeps, and kept there from here on. Where nothing
    /// stands at `file` it is first kept at `now`, and written at
    /// once, so the node started next reads the same; where the
    /// folder it would stand in isn't there either it is written
    /// with the first end noted, and no error. A line that doesn't
    /// read as one is passed over. It is read where it is a
    /// plain file of [`RELAYED_MOST`] bytes at most, never through a
    /// link.
    ///
    /// # Errors
    ///
    /// Where the file is there and can't be read so or says no
    /// `first`, or isn't there and can't be written, naming it: its
    /// caller keeps it as first kept at `now`, which tells of less.
    pub fn kept_in(file: PathBuf, now: jiff::Timestamp) -> io::Result<Self> {
        let unread =
            |file: &Path, why: &str| io::Error::other(format!("{:?} {why}", file.display()));
        let Some(bytes) = forage::read_at_most(&file, RELAYED_MOST) else {
            return match fs::symlink_metadata(&file) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    // Where its folder isn't there, neither is the book
                    // of starts kept in it, so this node knows no cell
                    // to tell of anything: it is written with the
                    // first end noted, once the folder is made.
                    let unmade = file.parent().is_some_and(|folder| {
                        fs::symlink_metadata(folder)
                            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
                    });
                    let kept = Self::since(now, Some(file));
                    if unmade {
                        return Ok(kept);
                    }
                    kept.write().map(|()| kept)
                }
                _ => Err(unread(&file, "is no plain file of eight mebibytes at most")),
            };
        };
        let (mut first, mut ends) = (None, HashMap::new());
        let lines = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.trim_ascii().is_empty());
        for line in lines {
            match serde_json::from_slice::<Line>(line) {
                Ok(Line::First { first: said }) => first = first.or(Some(said)),
                Ok(Line::End { machine, held, at }) => {
                    ends.insert((machine, held), at);
                }
                Err(_) => {}
            }
        }
        let first = first.ok_or_else(|| unread(&file, "says no first"))?;
        Ok(Self {
            first,
            ends: Mutex::new(ends),
            kept: Some(file),
        })
    }

    /// When a node on this machine first kept this.
    #[must_use]
    pub fn first(&self) -> jiff::Timestamp {
        self.first
    }

    /// Notes at `now` an end of the hold `held` on `machine` that
    /// this node relayed and that machine took, lets go those older
    /// than [`RELAYED_FOR`], and writes the rest to its file.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: the end is kept
    /// for this node's life all the same.
    pub fn noted(&self, machine: &str, held: &str, now: jiff::Timestamp) -> io::Result<()> {
        {
            let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
            ends.retain(|_, at| now.duration_since(*at).abs() <= RELAYED_FOR);
            ends.insert((machine.to_owned(), held.to_owned()), now);
        }
        self.write()
    }

    /// Whether an end of the hold `held` on `machine` is kept as
    /// relayed.
    #[must_use]
    pub fn relayed(&self, machine: &str, held: &str) -> bool {
        self.ends
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(&(machine.to_owned(), held.to_owned()))
    }

    /// Writes all it keeps to its file, where it names one, whole and
    /// then in its place ([`crate::carry::settle::put_whole`]).
    fn write(&self) -> io::Result<()> {
        let Some(file) = &self.kept else {
            return Ok(());
        };
        let ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        let first = Line::First { first: self.first };
        let ends = ends.iter().map(|((machine, held), at)| Line::End {
            machine: machine.clone(),
            held: held.clone(),
            at: *at,
        });
        let mut lines = String::new();
        for line in std::iter::once(first).chain(ends) {
            lines.push_str(&serde_json::to_string(&line).map_err(io::Error::other)?);
            lines.push('\n');
        }
        crate::carry::settle::put_whole(file, lines.as_bytes())
            .map_err(|error| io::Error::other(format!("{:?}: {error}", file.display())))
    }
}

/// What `file` keeps of the ends relayed ([`Relayed::kept_in`]), or,
/// where it can't be read, none, first kept at `now`, which the log
/// says.
#[must_use]
pub fn relayed_in(file: &Path, now: jiff::Timestamp) -> Relayed {
    Relayed::kept_in(file.to_path_buf(), now).unwrap_or_else(|error| {
        said!(
            "the ends of lanes elsewhere this node relayed can't be kept, so it tells of no \
             lane that ended before now, and one started again may tell of an end asked \
             through this one: {error}"
        );
        Relayed::since(now, Some(file.to_path_buf()))
    })
}

/// What a node keeps for telling of lost lanes.
pub struct Telling {
    /// The ends it told, to which cells, kept past its own life.
    pub told: Told,
    /// When it began.
    began: jiff::Timestamp,
    /// The session it last saw running in each hold here, by the
    /// hold's id: its id and address.
    seen: Mutex<HashMap<String, (String, String)>>,
    /// When it first knew each session elsewhere gone.
    noticed: Mutex<Noticed>,
    /// The holds elsewhere whose end it relayed, and when it first
    /// kept them.
    relayed: Relayed,
}

impl Telling {
    /// A telling that keeps what it told in `told` and the ends it
    /// relayed in `relayed`.
    pub fn keeping(told: Told, relayed: Relayed) -> Self {
        Self {
            told,
            began: jiff::Timestamp::now(),
            seen: Mutex::default(),
            noticed: Mutex::default(),
            relayed,
        }
    }

    /// Notes that this node relayed an end of the hold `held` on
    /// `machine`, which that machine took. One that can't be kept is
    /// said, and held for this node's life.
    pub fn relayed_end(&self, machine: &str, held: &str) {
        let noted = self.relayed.noted(machine, held, jiff::Timestamp::now());
        if let Err(error) = noted {
            said!(
                "the end of {} on {} this node relayed can't be kept, so this node started \
                 again may tell of it as ended with no end asked: {error}",
                held.escape_debug(),
                machine.escape_debug()
            );
        }
    }

    /// Whether this node, or one before it on this machine, relayed
    /// an end of the hold `held` on `machine`.
    pub fn end_relayed(&self, machine: &str, held: &str) -> bool {
        self.relayed.relayed(machine, held)
    }

    /// When a node on this machine first kept word of lost lanes:
    /// nothing that ended before is told.
    pub fn kept_since(&self) -> jiff::Timestamp {
        self.relayed.first()
    }

    /// Takes in which of `sessions` runs in which hold on `machine`,
    /// this node's own, and answers the session it last saw running
    /// in each hold there: what a holder kept of an end names its
    /// hold alone, and a session ended is in no hold. One is kept
    /// while its session runs or `ended`, the holds whose end is kept,
    /// names its hold.
    pub fn seen_in(
        &self,
        sessions: &[Session],
        machine: &str,
        ended: &[Outcome],
    ) -> HashMap<String, (String, String)> {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let running: Vec<(&str, &Session)> = sessions
            .iter()
            .filter(|one| one.machine == machine)
            .filter(|one| matches!(one.state, State::Busy | State::Idle))
            .filter_map(|one| Some((one.held.as_deref()?, one)))
            .collect();
        seen.retain(|held, _| {
            running.iter().any(|(runs_in, _)| runs_in == held)
                || ended.iter().any(|outcome| outcome.id == *held)
        });
        for (held, one) in running {
            seen.insert(held.to_owned(), (one.id.clone(), one.address.clone()));
        }
        seen.clone()
    }

    /// When this node began.
    pub fn began(&self) -> jiff::Timestamp {
        self.began
    }

    /// Each of `gone` that stands nowhere among `sessions`, with when
    /// this node first knew it gone ([`Noticed::since`]).
    pub fn gone_since(
        &self,
        gone: Vec<Session>,
        sessions: &[Session],
        now: jiff::Timestamp,
    ) -> Vec<(Session, jiff::Timestamp)> {
        let stands = |id: &str| sessions.iter().any(|one| one.id == id);
        self.noticed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .since(gone, &stands, now)
    }
}

/// What this node's book says of a hold: the cells to tell of it, its
/// starter and the owner its start named, and the title its start
/// gave it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Booked {
    /// The cells told, by address.
    pub cells: Vec<String>,
    /// The title its start gave it.
    pub title: Option<String>,
}

/// A lane that ended with no end asked, as its notice lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    /// Its session's id and address, where the node can tell them.
    pub session: Option<(String, String)>,
    /// The machine it was held on.
    pub machine: String,
    /// Its held id there.
    pub held: String,
    /// The cells told and its title, by the book.
    pub booked: Booked,
    /// When it ended, as its holder kept it, or for a lane elsewhere
    /// when its presence was last written, before it ended.
    pub at: jiff::Timestamp,
    /// How it ended, in words that follow "it"; none for a lane
    /// elsewhere, whose machine keeps that.
    pub how: Option<String>,
}

impl Lost {
    /// What marks this end as told: the hold on its machine, and when
    /// it ended.
    fn stretch(&self) -> Stretch {
        (format!("{}/{}", self.machine, self.held), self.at)
    }
}

/// What the node knows beside the sessions it sees: its book, and
/// which sessions are away for a reason of their own.
pub struct Known<'a> {
    /// The machine the node runs on.
    pub machine: &'a str,
    /// What the book says of the hold `held` on `machine`.
    pub booked: &'a dyn Fn(&str, &str) -> Booked,
    /// The session this node last saw running in each hold here, and
    /// when the node began.
    pub seen: (&'a HashMap<String, (String, String)>, jiff::Timestamp),
    /// When a node on this machine first kept word of lost lanes:
    /// nothing that ended before is told.
    pub kept_since: jiff::Timestamp,
    /// Whether a session, by its id, is away to come back: carried
    /// from here, or waiting its turn.
    pub coming_back: &'a dyn Fn(&str) -> bool,
    /// Whether this node relayed an end of the hold `held` on
    /// `machine`.
    pub end_relayed: &'a dyn Fn(&str, &str) -> bool,
}

/// Whether `session` runs, anywhere.
fn runs(sessions: &[Session], session: &str) -> bool {
    sessions
        .iter()
        .any(|one| one.id == session && matches!(one.state, State::Busy | State::Idle))
}

/// The process a presence says wrote it.
fn writer(session: &Session) -> Option<u64> {
    session.presence.get("owner")?.get("pid")?.as_u64()
}

/// Whether `at` is within [`LOST_WITHIN`] of `now`, either side: an
/// end written ahead of the clock is as untold as an old one.
fn lately(at: jiff::Timestamp, now: jiff::Timestamp) -> bool {
    now.duration_since(at).abs() <= LOST_WITHIN
}

/// The lanes held here that `outcomes`, what the holders here kept,
/// say ended with no end asked, at `now`.
pub fn here(
    outcomes: &[Outcome],
    sessions: &[Session],
    known: &Known,
    now: jiff::Timestamp,
) -> Vec<Lost> {
    outcomes
        .iter()
        .filter(|outcome| !outcome.asked && outcome.code != Some(0))
        .filter(|outcome| outcome.code.is_some() || outcome.signal.is_some())
        .filter_map(|outcome| {
            let at = outcome.at.parse::<jiff::Timestamp>().ok()?;
            let booked = (known.booked)(known.machine, &outcome.id);
            if !lately(at, now) || at < known.kept_since || booked.cells.is_empty() {
                return None;
            }
            // The session this node saw run in the hold, else the one
            // here whose presence the program's process wrote, as a
            // session held is known while it runs.
            let (seen, began) = known.seen;
            let session = seen.get(&outcome.id).cloned().or_else(|| {
                let pid = u64::from(outcome.pid?);
                sessions
                    .iter()
                    .find(|one| one.machine == known.machine && writer(one) == Some(pid))
                    .map(|one| (one.id.clone(), one.address.clone()))
            });
            // An end from before this node began whose session it
            // can't name may be of one long since back under another
            // hold, as each is after its machine starts again.
            if session.is_none() && at < began {
                return None;
            }
            if let Some((id, _)) = &session
                && (runs(sessions, id) || (known.coming_back)(id))
            {
                return None;
            }
            Some(Lost {
                session,
                machine: known.machine.to_owned(),
                held: outcome.id.clone(),
                booked,
                at,
                how: Some(outcome.how()),
            })
        })
        .collect()
}

/// When this node first knew each session elsewhere gone, kept for its
/// own life: a link says a session ended and keeps what it last said,
/// never when it took it away.
#[derive(Debug, Default)]
pub struct Noticed {
    /// By the session's machine and id; none until the first look.
    since: Option<HashMap<(String, String), jiff::Timestamp>>,
}

impl Noticed {
    /// Each of `gone` with when this node first knew it gone: `now`
    /// for one new since its last look, and for one gone before its
    /// first, when its presence was last written, else `now`. One gone
    /// no more is forgotten, and so is one whose session `stands`
    /// again, by its id, which is left out: a store keeps what a
    /// session last said as it went for a week, though it came back,
    /// so one that came back and went again would else be judged by
    /// when it first went.
    fn since(
        &mut self,
        gone: Vec<Session>,
        stands: &dyn Fn(&str) -> bool,
        now: jiff::Timestamp,
    ) -> Vec<(Session, jiff::Timestamp)> {
        let first = self.since.is_none();
        let mut was = self.since.take().unwrap_or_default();
        let mut is = HashMap::new();
        let mut known = Vec::new();
        for one in gone {
            if stands(&one.id) {
                continue;
            }
            let key = (one.machine.clone(), one.id.clone());
            let since = was.remove(&key).unwrap_or_else(|| {
                let written = one.at.parse::<jiff::Timestamp>().ok();
                written.filter(|_| first).unwrap_or(now)
            });
            is.insert(key, since);
            known.push((one, since));
        }
        self.since = Some(is);
        known
    }
}

/// The lanes held elsewhere that `gone`, the sessions other machines
/// said ended with when this node first knew each gone, names at
/// `now`: each settled, back nowhere among `sessions`, gone from no
/// other machine later, and ended by no ask this node relayed.
pub fn elsewhere(
    gone: &[(Session, jiff::Timestamp)],
    sessions: &[Session],
    known: &Known,
    now: jiff::Timestamp,
) -> Vec<Lost> {
    // When each session last went, from whichever machine: one that
    // went again later from another was carried on from this one.
    let mut last: HashMap<&str, jiff::Timestamp> = HashMap::new();
    for (one, _) in gone {
        if let Ok(at) = one.at.parse::<jiff::Timestamp>() {
            let latest = last.entry(one.id.as_str()).or_insert(at);
            *latest = (*latest).max(at);
        }
    }
    gone.iter()
        .filter(|(one, _)| one.machine != known.machine)
        .filter(|(one, _)| one.presence.get("state").and_then(Value::as_str) != Some("parked"))
        // Given up after its link dropped, so nothing said it ended.
        .filter(|(one, _)| one.presence.get("unreachableSince").is_none())
        .filter_map(|(one, since)| {
            let held = one.held.as_deref()?;
            // What marks it as told outlives this node, so it is when
            // its presence was last written, not when the node looked.
            let at = one.at.parse::<jiff::Timestamp>().ok()?;
            let settled = now.duration_since(*since) >= SETTLED_AFTER;
            let back = sessions.iter().any(|other| other.id == one.id);
            if !settled || !lately(*since, now) || back || (known.coming_back)(&one.id) {
                return None;
            }
            let carried_on = last.get(one.id.as_str()).is_some_and(|last| *last > at);
            if *since < known.kept_since || carried_on {
                return None;
            }
            if (known.end_relayed)(&one.machine, held) {
                return None;
            }
            let booked = (known.booked)(&one.machine, held);
            if booked.cells.is_empty() {
                return None;
            }
            Some(Lost {
                session: Some((one.id.clone(), one.address.clone())),
                machine: one.machine.clone(),
                held: held.to_owned(),
                booked,
                at,
                how: None,
            })
        })
        .collect()
}

/// The notices due for `lost`, as the node on `machine` sees
/// `sessions` at `now`: one a cell that runs here, leaving out each
/// end `told` has told it.
pub fn notices(
    lost: &[Lost],
    sessions: &[Session],
    machine: &str,
    (told, now): (&Told, jiff::Timestamp),
) -> Vec<Notice> {
    told.trim(now);
    let mut due: BTreeMap<String, Vec<&Lost>> = BTreeMap::new();
    for lane in lost {
        let cells: BTreeSet<String> = lane
            .booked
            .cells
            .iter()
            .filter(|cell| forage::is_address(cell))
            .filter(|cell| idle::runs_here(sessions, cell, machine))
            .map(|cell| cell.to_ascii_uppercase())
            .collect();
        for cell in cells {
            if !told.told(&cell, &lane.stretch()) {
                due.entry(cell).or_default().push(lane);
            }
        }
    }
    due.into_iter()
        .map(|(cell, lanes)| Notice {
            text: told_of(&lanes),
            // Only those the notice lists: the rest are told next.
            stretches: lanes
                .iter()
                .take(LISTED_MOST)
                .map(|lane| lane.stretch())
                .collect(),
            cell,
        })
        .collect()
}

/// What a cell is told of `lanes`.
fn told_of(lanes: &[&Lost]) -> String {
    let count = lanes.len();
    let mut text = if count == 1 {
        "A lane you started or own ended with no end asked through this node:".to_owned()
    } else {
        format!("{count} lanes you started or own ended with no end asked through this node:")
    };
    for lane in lanes.iter().take(LISTED_MOST) {
        let named = lane
            .session
            .as_ref()
            .map(|(_, address)| address.as_str())
            .filter(|address| forage::is_address(address))
            .unwrap_or("a lane");
        let title = lane.booked.title.as_deref().unwrap_or("untitled");
        let at = lane.at.strftime("%Y-%m-%dT%H:%M:%SZ");
        let how = lane.how.as_ref().map_or_else(
            || {
                format!(
                    "ended, and how is kept on {}, not said to this node; its presence was \
                     last written at {at}",
                    forage::one_line(&lane.machine)
                )
            },
            |how| format!("{how}, at {at}"),
        );
        let _ = write!(
            text,
            "\n- {named} on {}, held {}, titled \"{}\": it {how}",
            forage::one_line(&lane.machine),
            forage::one_line(&lane.held),
            forage::one_line(title).replace('"', "'"),
        );
        match &lane.session {
            Some((id, _)) if plain_id(id) => {
                let _ = write!(text, "; its session is {id}");
            }
            Some(_) => text.push_str("; its session's id is no plain word, so it isn't repeated"),
            None => text.push_str("; its session isn't known here"),
        }
    }
    if count > LISTED_MOST {
        let more = count - LISTED_MOST;
        let _ = write!(text, "\n- and {more} more, told at this node's next look");
    }
    text.push_str(
        "\nNothing wakes one. Where its work isn't done, bring its session back on its own \
         conversation with `mycelium start --need machine=MACHINE -- pi --session SESSION`. \
         Each is told once.",
    );
    text
}
