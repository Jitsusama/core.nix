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
//! how where this node knows, and what to read before anything
//! brings its session back. What was told is kept in a file of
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
//! Two things a node reads of a session that writes no presence
//! hold a finding back while they stand, and no longer. A living
//! hold on this machine that names it, by its arrival or by pi's
//! resume of it, runs it or is about to. And a carry of it that its
//! own machine's node told this one of, ordered within the hour a
//! carry is taken as on its way, is that node's to end: it lands
//! the session, or brings it back. On 10 December 2026 a room's
//! node carried a session itself, the carry failed and that node
//! brought the session back to a prompt that wrote no presence;
//! this node told it as ended six minutes on, with words to start
//! it, and a second of it was started beside the first. A room
//! tells the machine that made it of no carry, so this node read
//! nothing of that one, and what it can't read it no longer talks
//! past: the notice ends with what to read, on the machine a lane
//! was held on and any it was carried to, before anything is
//! started, and says no words that start a session.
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
use crate::node::ended::CARRIED_WITHIN;
use crate::node::ended::goings::{Goings, Noticed};
pub use crate::node::ended::relayed::{Relayed, relayed_in};
use crate::node::idle::{self, Notice, Stretch, Told};
use crate::node::own_hold;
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
pub(in crate::node) fn plain_id(id: &str) -> bool {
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
    /// hold's id.
    seen: Mutex<HashMap<String, Seen>>,
    /// When it first knew each session elsewhere gone.
    noticed: Mutex<Noticed>,
    /// The goings elsewhere it knows, in the order it knew them.
    goings: Mutex<Goings>,
    /// The holds elsewhere whose end it relayed, and when it first
    /// kept them.
    relayed: Relayed,
}

/// A session last seen running in a hold here.
struct Seen {
    id: String,
    address: String,
    /// Whether the hold is its own ([`own_hold`]), not one it only
    /// says it is joined in.
    own: bool,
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
    /// an end of the hold `held` on `machine` in the last two days,
    /// by this machine's clock ([`Relayed::relayed`]).
    pub fn end_relayed(&self, machine: &str, held: &str) -> bool {
        (self.relayed).relayed(machine, held, jiff::Timestamp::now())
    }

    /// Takes one look at the holds elsewhere a session of `sessions`
    /// runs in at `now`, and lets go the end relayed of each seen so
    /// at ten looks running, ten minutes or more after it was noted
    /// ([`Relayed::stood`]), which the log says. Until 8
    /// December 2026 nothing let one go: an end that took nothing
    /// hushed the loss of its hold for as long as the note was kept.
    pub fn stood_on(&self, sessions: &[Session], machine: &str, now: jiff::Timestamp) {
        let standing = (sessions.iter())
            .filter(|one| one.machine != machine)
            .filter(|one| matches!(one.state, State::Busy | State::Idle))
            .filter_map(|one| Some((one.machine.as_str(), one.held.as_deref()?)));
        let (stood, written) = self.relayed.stood(standing, now);
        for (machine, held) in &stood {
            said!(
                "{} on {} runs ten minutes after this node relayed an end of it, so it is \
                 kept as ended on purpose no longer",
                held.escape_debug(),
                machine.escape_debug()
            );
        }
        if let Err(error) = written {
            said!(
                "the ends this node relayed can't be kept, so this node started again may \
                 keep as ended on purpose a hold that ran on: {error}"
            );
        }
    }

    /// When a node on this machine first kept word of lost lanes:
    /// nothing that ended before is told.
    pub fn kept_since(&self) -> jiff::Timestamp {
        self.relayed.first()
    }

    /// Takes in which of `sessions` runs in which hold on `machine`,
    /// this node's own, and answers the session it last saw running
    /// in each hold there: what a holder kept of an end names its
    /// hold alone, and a session ended is in no hold. A hold's is
    /// kept while a session runs in it or `ended`, the holds whose
    /// end is kept, names it. A hold's own session ([`own_hold`]) is
    /// kept over one that only says it is joined there, which stands
    /// for a hold no session of its own was seen in, as a window's
    /// join of a hosted session is. Until 8 December 2026 the last
    /// listed of those running was kept whichever it was: one joined
    /// runs on in its host as the hold's program dies, so a lane
    /// lost beside one read as running, and was told to nobody. Two
    /// things stand. Of two sessions found as a hold's own the last
    /// listed is kept, so one that names a lane's wake file hushes
    /// its loss still. And an own session is kept after it ended
    /// while one of another id runs joined in its hold, so that
    /// hold's end is then told as the loss of the one that ended.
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
            let own = own_hold(one).is_some();
            if own || !seen.get(held).is_some_and(|kept| kept.own) {
                let (id, address) = (one.id.clone(), one.address.clone());
                seen.insert(held.to_owned(), Seen { id, address, own });
            }
        }
        seen.iter()
            .map(|(held, one)| (held.clone(), (one.id.clone(), one.address.clone())))
            .collect()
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
        let goings = self.goings_at(&gone);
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
    fn goings_at(&self, gone: &[Session]) -> MutexGuard<'_, Goings> {
        let mut goings = self.goings.lock().unwrap_or_else(PoisonError::into_inner);
        goings.take(gone);
        goings
    }

    /// Takes `gone` in at a look that tells nothing, so the order
    /// the goings are known in is kept through it.
    pub fn known_gone(&self, gone: &[Session]) {
        drop(self.goings_at(gone));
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

/// Whether `session` says a home node relayed it: a stub of a
/// session that lives on another machine, where it isn't under this
/// node's own ([`own_word`]).
pub(super) fn stub(session: &Session) -> bool {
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
    /// Whether a living hold on this machine names a session, by
    /// its id ([`named_by`]): it may run with no presence written
    /// yet.
    pub held_here: &'a dyn Fn(&str) -> bool,
    /// Whether the node of a machine told this one of a carry of a
    /// session from it that may be on its way yet
    /// ([`carried_by`]): the machine first, then the session's id.
    pub carries: &'a dyn Fn(&str, &str) -> bool,
    /// Whether this node relayed an end of the hold `held` on
    /// `machine`.
    pub end_relayed: &'a dyn Fn(&str, &str) -> bool,
    /// Whether the second, a word of the first's session under
    /// another machine, is from before the first went
    /// ([`Telling::before`]).
    pub before: &'a dyn Fn(&Session, &Session) -> bool,
}

/// Whether `command`, what a hold runs, names `session`: as the
/// arrival of its carry, or as pi's resume of it, which errs toward
/// a match ([`crate::hold::turn::resumes`]). A match only holds a
/// finding back while the hold lives.
pub fn named_by(command: &[String], session: &str) -> bool {
    crate::carry::arrives(command).is_some_and(|arrives| arrives.session == session)
        || crate::hold::turn::resumes(command, session)
}

/// Whether `told`, the carries the node of `machine` last told this
/// one of, holds one of `session` from that machine that may be on
/// its way at `now`: ordered within [`CARRIED_WITHIN`], the hour
/// this node takes a carry of its own as on its way, and not one
/// its session refused. What is told says no more of how a carry
/// stands, so one that failed or came back within the hour reads
/// the same, and its machine's node is the one that brings its
/// session back. Past the hour it holds nothing back: a lane
/// carried and lost is told late, never left untold.
pub fn carried_by(told: &[Value], machine: &str, session: &str, now: jiff::Timestamp) -> bool {
    told.iter().any(|carry| {
        let word = |field: &str| carry.get(field).and_then(Value::as_str);
        let ordered = word("at").and_then(|at| at.parse::<jiff::Timestamp>().ok());
        word("session") == Some(session)
            && word("from") == Some(machine)
            && carry.get("refused").is_none()
            && ordered.is_some_and(|at| {
                (0..=CARRIED_WITHIN).contains(&(now.as_millisecond() - at.as_millisecond()))
            })
    })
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
                && (runs(sessions, id) || (known.coming_back)(id) || (known.held_here)(id))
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
            if (known.held_here)(&one.id) || (known.carries)(&one.machine, &one.id) {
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
            crate::node::stood::repeated(&lane.held).unwrap_or(crate::node::stood::NO_ID),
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
        "\nNothing wakes one, and this node can't read every hold: a session may run yet \
         with no presence written. Before anything brings one back, read how its session \
         stands on the machine it was held on and on any it was carried to, with \
         `mycelium stands SESSION` asked there. Only `ended` there is a loss; any other \
         word is a session that may run yet, and one started beside it runs twice. Each \
         is told once.",
    );
    text
}
