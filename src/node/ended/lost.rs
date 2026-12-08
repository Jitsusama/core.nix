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
//! on, and is judged there alone. Later is read from the two
//! machines' own times, except where this node knew the other going
//! at an earlier look than this one ([`Goings`]): that word is from
//! before, whatever a clock that runs ahead says. One this node saw
//! standing on another machine after it went, by no such word from
//! before, its own machine among them, moved on: that
//! is kept in the same file, so its end where it went, which no store
//! says of this node's own machine, is no loss where it left. One
//! given up after its link dropped is not told: nothing said it
//! ended. Nor is one parked, which its presence's own word says.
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
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use crate::forage;
use crate::hold::outcome::Outcome;
use crate::link::stubs::RELAYED_FROM;
pub use crate::node::ended::relayed::{Relayed, relayed_in};
use crate::node::idle::{self, Notice, Stretch, Told};
use crate::record::{Session, State};

/// How long after it ended a lane is still told as lost: a day, as
/// long as what was told is kept, so none is told twice.
pub const LOST_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// How old the last presence of a lane elsewhere is before it is told
/// as ended: ten minutes, as `ended` settles a session's end here,
/// past a holder starting its program again and a carry landing.
pub const SETTLED_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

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
    /// The goings elsewhere it knows, in the order it knew them.
    goings: Mutex<Goings>,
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
            goings: Mutex::default(),
            relayed,
        }
    }

    /// Notes that this node relayed an end of the hold `held` on
    /// `machine`, which that machine took or which went to the link to
    /// it unanswered. One that can't be kept is said, and held for
    /// this node's life.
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

    /// Notes the end this node asked of the hold `held` on `machine`
    /// as relayed ([`Self::relayed_end`]), where its machine answered
    /// it as an end of that hold, by whatever name it gave itself.
    /// An answer naming another hold is the one sign the hold asked
    /// may not have ended: until 8 December 2026 the hold asked was
    /// noted all the same, so one that ran on and was lost within
    /// two days was told to nobody. Neither hold is noted then, which
    /// the log says, so each is told as any lane is if it ends with
    /// no end asked. The log says too where the machine answered of
    /// the hold asked by another name than the one it was asked as.
    /// It answers whether the end was of the hold asked, so each door
    /// that relays an end judges that here and nowhere else.
    pub fn end_answered(&self, (machine, held): (&str, &str), answered: (&str, &str)) -> bool {
        if answered.1 == held {
            if !answered.0.eq_ignore_ascii_case(machine) {
                said!(
                    "{} answered the end of {} this node asked of it by the name {}: it is \
                     kept as ended on {}",
                    machine.escape_debug(),
                    held.escape_debug(),
                    answered.0.escape_debug(),
                    machine.escape_debug()
                );
            }
            self.relayed_end(machine, held);
            return true;
        }
        said!(
            "{} answered the end of {} this node asked of it as an end of {} on {}, another \
             hold, so neither is kept as ended on purpose, and this node may tell of \
             either as ended with no end asked",
            machine.escape_debug(),
            held.escape_debug(),
            answered.1.escape_debug(),
            answered.0.escape_debug()
        );
        false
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
    /// this node first knew it gone ([`Noticed::since`]). One whose
    /// session stands on another machine than it went from, by a
    /// word written after it went ([`went_on_to`]), went on from
    /// there, which is kept ([`Relayed::went_on`]) and leaves it
    /// out from then on, though that session ends where it went: on
    /// `here`, this node's own machine, no store says it went, and
    /// until 8 December 2026 its starter was told it was lost on the
    /// machine it had left. A word this node knows is from before
    /// the going ([`Self::before`]) shows no such thing, whatever
    /// time it says.
    pub fn gone_since(
        &self,
        gone: Vec<Session>,
        sessions: &[Session],
        here: &str,
        now: jiff::Timestamp,
    ) -> Vec<(Session, jiff::Timestamp)> {
        let goings = self.goings_at(&gone, now);
        for one in &gone {
            let went_on =
                |other: &Session| went_on_to(one, other, here) && !goings.before(one, other);
            if !sessions.iter().any(went_on) {
                continue;
            }
            if let Err(error) = self.relayed.went_on((&one.machine, &one.id), &one.at, now) {
                said!(
                    "that {} went on from {} can't be kept, so this node started again may \
                     tell of it as ended there with no end asked: {error}",
                    one.id.escape_debug(),
                    one.machine.escape_debug()
                );
            }
        }
        drop(goings);
        let gone: Vec<Session> = gone
            .into_iter()
            .filter(|one| !self.relayed.moved_on(&one.machine, &one.id, &one.at))
            .collect();
        let stands = |id: &str| sessions.iter().any(|one| one.id == id);
        self.noticed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .since(gone, &stands, now)
    }

    /// The goings it knows, `gone` taken in as one more look
    /// ([`Goings::take`]).
    fn goings_at(&self, gone: &[Session], now: jiff::Timestamp) -> MutexGuard<'_, Goings> {
        let mut goings = self.goings.lock().unwrap_or_else(PoisonError::into_inner);
        goings.take(gone, now);
        goings
    }

    /// Takes `gone` in at a look that tells nothing, so the order
    /// the goings are known in is kept through it.
    pub fn known_gone(&self, gone: &[Session], now: jiff::Timestamp) {
        drop(self.goings_at(gone, now));
    }

    /// Whether `other`, a word of the session `gone` under another
    /// machine, is from before `gone` went, as this node knows by
    /// the order it knew the goings in ([`Goings::before`]).
    pub fn before(&self, gone: &Session, other: &Session) -> bool {
        self.goings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .before(gone, other)
    }
}

/// The goings elsewhere this node knows, for its own life: of each
/// machine's latest going of a session, the time its last word said
/// and the look at which this node first knew it gone.
///
/// It is what tells a word from before a going from one after it
/// where two machines' clocks differ. A store keeps one word of a
/// session, so a lane's word on the machine it was carried to stands
/// here only once the word of the machine it left was let go, and
/// this node knows that earlier going at an earlier look. Until 8
/// December 2026 the two words' own times were all that was read, so
/// a lane carried from a machine whose clock ran ahead and lost
/// where it landed read as carried on from there, or as moved on
/// where the older word stood again, and its starter was never told.
/// A node that first knows both goings at one look, as one just
/// started does, still has the two times alone.
///
/// The looks are counted, never timed, and a going is kept though a
/// look's list lacks it: as it landed on 8 December the order was
/// this machine's clock at each look and a going missing from one
/// look was known anew at the next, so a clock set back here, or one
/// machine's goings unread for a look, read a true carry on as from
/// before, and its starter was told of a loss where it left.
#[derive(Debug, Default)]
struct Goings {
    /// How many looks have taken goings in.
    looks: u64,
    /// By the going's machine and session: what its last word said
    /// of when, the look this node first knew it at, and when that
    /// was, by which it is forgotten.
    known: HashMap<(String, String), (jiff::Timestamp, u64, jiff::Timestamp)>,
}

/// How long a going is kept known: eight days, past the week a
/// store keeps what a session last said as it went.
const GOING_KNOWN_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(192);

impl Goings {
    /// Takes in `gone` as one more look: a going new to this node,
    /// or one whose machine now says another time than it did, is
    /// known from this look. One the list lacks is kept, since a
    /// list that read short lacks what still went, until it is
    /// [`GOING_KNOWN_FOR`] old by `now`; one whose time reads as none
    /// is forgotten. A stub that went says nothing of where its
    /// session did.
    fn take(&mut self, gone: &[Session], now: jiff::Timestamp) {
        self.looks += 1;
        for one in gone.iter().filter(|one| !stub(one)) {
            let key = (one.machine.clone(), one.id.clone());
            let Ok(said) = one.at.parse::<jiff::Timestamp>() else {
                self.known.remove(&key);
                continue;
            };
            if self.known.get(&key).is_none_or(|(was, ..)| *was != said) {
                self.known.insert(key, (said, self.looks, now));
            }
        }
        self.known
            .retain(|_, (_, _, first)| now.duration_since(*first) <= GOING_KNOWN_FOR);
    }

    /// Whether `other`, a word of the session `gone` under another
    /// machine, is from before `gone` went: no later, by its own
    /// machine's clock, than a going from that machine this node
    /// knew at an earlier look than it knew `gone`. Such a word was
    /// written before the lane stood where it went from, so it shows
    /// where the lane was, never where it went.
    fn before(&self, gone: &Session, other: &Session) -> bool {
        let known = |one: &Session| {
            let key = (one.machine.clone(), one.id.clone());
            self.known.get(&key).map(|(said, look, _)| (*said, *look))
        };
        let (Some((_, since)), Some((last, earlier))) = (known(gone), known(other)) else {
            return false;
        };
        let written = other.at.parse::<jiff::Timestamp>();
        written.is_ok_and(|written| written <= last) && earlier < since
    }
}

/// Whether `session` says a home node relayed it: a stub of a
/// session that lives on another machine, where it isn't under this
/// node's own ([`own_word`]).
fn stub(session: &Session) -> bool {
    session.presence.get(RELAYED_FROM).is_some()
}

/// Whether `other` shows that `gone`, a session its machine said
/// went, went on to stand on another machine: that machine's own
/// word of the same session, written after the going. A word from
/// before it shows where the session was, not where it went, and a
/// home node's stub is no machine's own word, so neither counts:
/// until the mend of 8 December 2026 any presence of the id under
/// another machine's name did, one parked there long since or a
/// stub of the lane on the very machine it ended on, and one look
/// at it kept a real loss from its starter for eight days. A lane
/// seen elsewhere only by an older word is held back while that
/// stands there, and judged once it doesn't. A stub holds nothing
/// back: a link keeps one with no time, so it reads as no session
/// at all, and its lane is told as any that stands nowhere is; one
/// with a time is what a store from before links took it away may
/// still hold, and holds back as an older word does.
fn went_on_to(gone: &Session, other: &Session, here: &str) -> bool {
    let written_after = || {
        let went = gone.at.parse::<jiff::Timestamp>().ok()?;
        let written = other.at.parse::<jiff::Timestamp>().ok()?;
        Some(written > went)
    };
    other.id == gone.id
        && other.machine != gone.machine
        && own_word(other, here)
        && written_after() == Some(true)
}

/// Whether `session` is its machine's own word, not a home node's
/// stub of a session that lives on another. One under `here`, this
/// node's own machine, is that machine's own whatever it says
/// relayed it, as an ask of a secret reads one already: until 8
/// December 2026 a session that landed here and said
/// `relayedFrom`, as whatever writes its presence may have it say,
/// read as a stub, so its move on was never kept and its end here
/// was told as a loss on the machine it had left.
fn own_word(session: &Session, here: &str) -> bool {
    session.machine == here || !stub(session)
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
    /// Whether the second, a word of the first's session under
    /// another machine, is from before the first went
    /// ([`Telling::before`]).
    pub before: &'a dyn Fn(&Session, &Session) -> bool,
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
    // went again later from another was carried on from this one,
    // unless this node knew that other going first. A
    // stub that went says nothing of where its session did, whatever
    // time it says. The word alone is read, not whose machine it is
    // under ([`own_word`]): a link is never made with this machine
    // itself, so none it lets go is under this machine's name. A
    // store that holds one all the same, as a machine renamed may,
    // is trusted for nothing: its stub is read as any stub is, which
    // tells of a loss rather than keeps it, and it is left out
    // below.
    let mut last: HashMap<&str, jiff::Timestamp> = HashMap::new();
    for (one, _) in gone.iter().filter(|(one, _)| !stub(one)) {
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
            // A going this node knew before this one is no later one,
            // whatever time its machine's clock gave it. The map says
            // at once where no going of its id reads later, as of a
            // lane that went from one machine alone; only past it is
            // each going asked.
            let later = |other: &Session| {
                let last = || other.at.parse::<jiff::Timestamp>();
                other.id == one.id && !stub(other) && last().is_ok_and(|last| last > at)
            };
            let carried_on = last.get(one.id.as_str()).is_some_and(|last| *last > at)
                && gone
                    .iter()
                    .any(|(other, _)| later(other) && !(known.before)(one, other));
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
