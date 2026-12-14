//! A seat whose program hung up and that nothing in its hold said
//! again, told once to whoever leads it.
//!
//! On 8 December 2026 a room's harness quit a hub for a newly laid
//! harness, and the start its holder made again found no record of the
//! session and sat at a prompt. The node kept the hub's presence
//! standing, as it does through any start-again ([`super::stands`]),
//! with no timer to let it go, and told no one: for seventeen minutes
//! no cell knew, until a hand found it.
//!
//! The node starts no program again; a hold's holder does. What the
//! node sees is a seat's connection close while its hold lives, and
//! then what presents in that hold. So it keeps when each presence
//! came to stand so ([`Closed`]), and tells, once a close:
//!
//! - one that has stood [`UNSAID_AFTER`] with its hold living and
//!   nothing presenting in it, at the look the node already makes as
//!   what is held changes and each minute after;
//! - one let go as another session presents in its hold, at once;
//! - one let go as its hold parks though its last word was not that
//!   it parked, at once, as a holder parks a program that quit
//!   unasked too often, among the parks the node can't tell apart.
//!
//! One told at five minutes is told of no more, whatever then
//! presents in its hold or becomes of it. And of one hold no more
//! than one finding is told in [`UNSAID_AFTER`] ([`Paces`]): a
//! program below a hold chooses which sessions it presents there and
//! whom each names, so without a pace it had the node speak to any
//! cell at each turn. What a pace holds back is not lost, since the
//! one held back may be the last word on its hold, its park: the
//! last finding held back of a hold is told as that hold's pace
//! ends, at the look the node already makes or as the next finding
//! of it comes, saying from when it was held back and how many
//! before it were told to nobody, which the log counts: it names the
//! first held back of a minute alone. It is told so whether its hold
//! then lives or not.
//!
//! It is told to the cells the book of starts names as its hold's
//! starter and owner, always, and beside them to the orchestrator
//! its last presence names, where that reads as an address other
//! than its own that another session answers to: the book is the
//! node's own record and the orchestrator is the session's word, so
//! no orchestrator a seat names keeps the book's cells untold.
//! Where there is neither, nobody is told, and the log says so.
//! Where the reading came up short of some presence and no session
//! it did read answers to the orchestrator named, that one is told
//! unchecked, which the log and the notice say. The notice is a
//! finding, never an
//! order, and grants nothing: the orchestrator is the session's own
//! word, as its title is, and the notice says so, with no more than
//! [`notice::TITLE_MOST`] characters of the title, in quotes. The node wakes
//! no program, starts none and ends none by it, and no timer of its
//! own looks for one.
//!
//! A reading of the presences that came up short says nothing of
//! whom a seat last named, so the five-minute telling waits for a
//! look that reads it, for five minutes more and no longer: one
//! still unread then is told by the book. And a five-minute telling
//! no cell could be told, the store refusing each finding, is tried
//! again whole once its hold's pace is over. What the store refused
//! of any other telling, for one cell or for each, is owed to the
//! cells it refused and told them once that pace is over, at the
//! node's look or as the next finding of that hold comes, whichever
//! is first, as written and saying it is told again and when it was
//! written ([`Paces::owe`]), whatever that pace held back since,
//! which is told beside it: so a starter or owner
//! the store refused is not left out because the orchestrator a
//! seat named was told.
//!
//! Once and the pace are read before the store is and written after
//! the finding is said, with no lock held between. That is sound
//! while the node runs on one thread and a telling awaits nothing,
//! as now.
//!
//! One kept for a parked hold waits on nothing while that hold is
//! parked, and the five minutes are counted anew from the look that
//! first finds the hold woken, so a seat woken hours on is given the
//! same wait, and one whose waking never says it is told too.
//!
//! Once is kept with the standing connection. Nothing of one outlives
//! the node but a presence kept for a parked hold, whose close is not
//! kept with it, so a node started again tells of no close it never
//! saw, and of none twice.
//!
//! Known. A hold parked for quitting too often reads here as any
//! park: its holder keeps why in the journal alone, so a seat whose
//! last word was that it parked is kept parked and nothing is told.
//! A session carried here names no orchestrator until its harness
//! says one, and its arrival is booked on the machine it left, so it
//! is said in the log alone. An orchestrator that has itself ended is
//! told all the same while the store reads a presence of it, beside
//! the book's cells. A cell the book names that the seat itself
//! answered to is told as any other, and the log and the notice say
//! which, on the session's word and as the finding is written, by
//! the presence its connection said last and the first address it
//! took: an address it answered to between is not named. What the
//! store refused is told again once: refused then too, it is in the
//! log alone, which says it is tried no more. One told again takes
//! none of its hold's pace, so a cell the store refused may read two
//! findings of one hold together. What is owed is kept in the
//! node's memory alone, as a finding held back is, so a node that
//! stops before it is told again tells it to nobody, which is why
//! the log says it is told again if the node runs till then. A
//! hold's starter
//! and owner are told of each seat of it that is told, the at-once
//! tellings among them, so one finding a hold in five minutes
//! reaches them where its seats name an orchestrator too. A seat
//! that turns
//! to another session of its own accord is told as one whose start
//! came up as another. A finding still held back as the node stops
//! is told to nobody, and one held back is told to the cells chosen
//! as it was written. And a machine whose sessions run as its node's
//! own account has no connection to stand, so nothing here reads it.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;

use super::Present;
use super::holding::Holding;
use super::stands::{Paced, read_all, says_parked};
use crate::forage;
use crate::node::Shared;
use crate::record::{Intent, Session};
use crate::store::{Presence, Reading, Store};
use crate::wire::Draft;

mod notice;

use notice::{By, Names, SessionStood};

/// How long a presence stands, its hold living and nothing presenting
/// in it, before whoever leads its session is told: five minutes,
/// past any start a holder makes again, which says itself in moments.
/// And how long after a finding told of a hold none more is.
pub(super) const UNSAID_AFTER: Duration = Duration::from_secs(5 * 60);

/// When a connection closed whose presence came to stand, and whether
/// what became of it was told since.
#[derive(Clone, Copy)]
pub(super) struct Closed {
    /// By the clock, for whoever is told.
    at: jiff::Timestamp,
    /// Since when its hold has lived with nothing presenting in it,
    /// by the node's own count of time, which no clock set anew
    /// moves: from the close, or from the look that first saw the
    /// hold woken after a park; none while the hold is parked.
    since: Option<Instant>,
    told: bool,
}

impl Closed {
    /// A close seen now.
    pub(super) fn now() -> Self {
        Self {
            at: jiff::Timestamp::now(),
            since: Some(Instant::now()),
            told: false,
        }
    }

    /// Whether it is to be told now that nothing said it again, as a
    /// look finds its hold living: the hold has lived so for
    /// [`UNSAID_AFTER`] and nothing was told of it since.
    fn due(&mut self) -> bool {
        let since = *self.since.get_or_insert_with(Instant::now);
        !self.told && since.elapsed() >= UNSAID_AFTER
    }

    /// Has it wait on nothing, as its hold is found parked: a parked
    /// hold starts no program, and one woken later is waited on anew,
    /// where nothing was told of it yet.
    fn rests(&mut self) {
        self.since = None;
    }

    /// Whether its hold has lived so for twice [`UNSAID_AFTER`], past
    /// which a reading that came up short is waited on no more.
    fn long(&self) -> bool {
        (self.since).is_some_and(|since| since.elapsed() >= 2 * UNSAID_AFTER)
    }

    /// How many whole minutes its hold has lived with nothing
    /// presenting in it.
    fn minutes(&self) -> u64 {
        self.since.map_or(0, |since| since.elapsed().as_secs() / 60)
    }
}

/// When a finding was last told of each hold, by its wake, so of one
/// hold no more than one is told in [`UNSAID_AFTER`], and the last
/// finding of each that this held back, told as its pace ends, as is
/// what the store refused of each told since.
#[derive(Default)]
pub(super) struct Paces {
    holds: HashMap<String, Pace>,
    /// When the log last said that one was held back, said at a pace
    /// as the lines of a close are ([`Paced::HeldBack`]).
    pub(super) said: super::watch::Left,
}

/// The pace of one hold.
struct Pace {
    told: Instant,
    /// The last finding held back since, and how many before it were.
    owed: Option<(Finding, u32)>,
    /// What the store refused of the finding told since, kept for
    /// the cells it refused ([`Paces::owe`]): no finding held back
    /// takes its place. One at most where no two tellings of the
    /// hold cross, since each telling that takes the pace tells what
    /// is kept here first.
    again: Vec<Finding>,
}

impl Pace {
    /// One that starts now, owed nothing.
    fn now() -> Self {
        Self {
            told: Instant::now(),
            owed: None,
            again: Vec::new(),
        }
    }

    /// Whether it is over and owed nothing, so nothing is kept of it.
    fn spent(&self) -> bool {
        self.owed.is_none() && self.again.is_empty() && self.told.elapsed() >= UNSAID_AFTER
    }
}

/// A finding of a seat: the cells it is told, its words, the seat as
/// the log says it, and when it was written, by the clock as it
/// stood then: the node's own count of time stands still while a
/// machine sleeps, so an age by it would say a later time.
struct Finding {
    cells: BTreeSet<String>,
    text: String,
    of: String,
    at: jiff::Timestamp,
    /// Whether it is what the store refused of a finding, kept for
    /// the cells it refused ([`Self::say`]).
    again: bool,
}

/// What remains of a finding once it is said ([`Finding::say`]).
enum Remains {
    /// Nothing: each cell was told, or it was told twice.
    Nothing,
    /// Itself for the cells the store refused, to be told them again
    /// ([`Paces::owe`]).
    Owed(Finding),
    /// All of it, the store having refused every cell of one that
    /// stands on then: it is owed to no cell, and tried whole where
    /// its seat stands unsaid still.
    Whole,
}

impl Finding {
    /// Says it to each of its cells as the node of `shared`, and
    /// what is left of it: itself for the cells the store refused,
    /// where it refused any, to be told them again; all of it where
    /// it refused each and the finding `stands` on then; and nothing
    /// of one told again already, which is told twice and no more.
    /// One a pace held back says so and from when, since it is told
    /// as it was written then, and how many of its hold `held_back`
    /// before it, told to nobody; one told again says that, and when
    /// it was written. The log says of each cell, in their order,
    /// that it is told or, of one the store refused, what comes of
    /// it, by which of the three remains.
    fn say<S: Store>(
        mut self,
        shared: &Shared<S>,
        held_back: Option<u32>,
        stands: bool,
    ) -> Remains {
        let twice = self.again;
        if twice {
            self.told_again();
        } else if let Some(more) = held_back {
            self.held_back(more);
        }
        let tried: Vec<(String, Result<(), String>)> = (self.cells.iter())
            .map(|cell| (cell.clone(), says(shared, cell, &self.text)))
            .collect();
        let refused = tried.iter().filter(|(_, took)| took.is_err()).count();
        let whole = stands && refused == tried.len();
        let next = if twice {
            "This node tried it twice and tries it no more."
        } else if whole {
            "This node tries each cell again in 5 min if the seat stands unsaid still."
        } else {
            "This node tells it again in 5 min if this node runs till then."
        };
        // What comes of a refusal is known once each cell was tried,
        // so the lines are said after, cell by cell.
        for (cell, took) in tried {
            match took {
                Ok(()) => {
                    said!("told {cell} that {}", self.of);
                    self.cells.remove(&cell);
                }
                Err(error) => said!("{cell} can't be told that {}: {error}. {next}", self.of),
            }
        }
        self.again = true;
        if twice || refused == 0 {
            Remains::Nothing
        } else if whole {
            Remains::Whole
        } else {
            Remains::Owed(self)
        }
    }

    /// Adds to its words that it is told again, the store not having
    /// taken it the first time, and when it was written.
    fn told_again(&mut self) {
        // Writing to a string can't fail.
        let _ = write!(
            self.text,
            "\nThis node tells this again: its store did not take it for this cell the \
             first time. It wrote it at {}.",
            self.at.strftime("%Y-%m-%dT%H:%M:%SZ")
        );
    }

    /// Adds to its words that a pace held it back, from when it was
    /// written, and how many `more` of its hold were held back before
    /// it and told to nobody.
    fn held_back(&mut self, more: u32) {
        // Writing to a string can't fail.
        let _ = write!(
            self.text,
            "\nThis node held this back from {}: of one hold it tells one finding in 5 min.",
            self.at.strftime("%Y-%m-%dT%H:%M:%SZ")
        );
        if more > 0 {
            let _ = write!(
                self.text,
                " Held back before it and told to nobody: {more} more of that hold, \
                 which this node counts in its log."
            );
        }
    }
}

impl Paces {
    /// Whether a finding may be told of the hold `wake` names now.
    fn free(&self, wake: &str) -> bool {
        (self.holds.get(wake)).is_none_or(|pace| pace.told.elapsed() >= UNSAID_AFTER)
    }

    /// Takes the turn of `new`, a finding of the hold `wake` names:
    /// the findings to tell now, in their order, each held back with
    /// how many were held back before it, and whether `new` is held
    /// back. Inside the hold's pace `new` is held back in place of
    /// any held back before it, and none is told. Past it what the
    /// store refused of the one told before is told first, again
    /// ([`Self::owe`]), so that no finding that comes before the
    /// node looks leaves it waiting a pace more; then the one held
    /// back, being the older, and `new` held back in its place; else
    /// `new`. What is told counts toward the pace from now, and
    /// each hold whose pace is over and that is owed nothing is
    /// forgotten.
    fn turn(&mut self, wake: &str, new: Finding) -> (Vec<(Finding, Option<u32>)>, bool) {
        self.holds.retain(|_, pace| !pace.spent());
        let free = self.free(wake);
        let pace = self.holds.entry(wake.to_owned()).or_insert_with(Pace::now);
        if !free {
            let before = (pace.owed.take()).map_or(0, |(_, before)| before + 1);
            pace.owed = Some((new, before));
            return (Vec::new(), true);
        }
        pace.told = Instant::now();
        let mut now: Vec<_> = (pace.again.drain(..)).map(|again| (again, None)).collect();
        let Some((older, before)) = pace.owed.take() else {
            now.push((new, None));
            return (now, false);
        };
        pace.owed = Some((new, 0));
        now.push((older, Some(before)));
        (now, true)
    }

    /// Keeps `left`, what the store refused of a finding just told
    /// of the hold `wake` names, to be told the cells it refused once
    /// that hold's pace is over ([`Self::due`], [`Self::turn`]),
    /// once, whatever finding of that hold is held back by then. A
    /// hold that keeps no pace is owed nothing: one made for it here
    /// would hold its next finding back, and a finding is told
    /// inside a pace, so none is without; the log says it is dropped,
    /// having said it is told again.
    fn owe(&mut self, wake: &str, left: Finding) {
        let Some(pace) = self.holds.get_mut(wake) else {
            said!(
                "nobody is told again that {}: its hold keeps no pace, so what the store \
                 refused is tried no more",
                left.of
            );
            return;
        };
        pace.again.push(left);
    }

    /// Takes what each hold whose pace is over is owed, by its wake:
    /// what the store refused of a finding told, to be told again,
    /// and then the finding held back, with how many were held back
    /// before it. The one held back counts as told now; one told
    /// again takes none of the pace, having had its turn. Each hold
    /// whose pace is over and that is owed nothing is forgotten
    /// first, so one of which no finding comes again is not kept.
    fn due(&mut self) -> Vec<(String, Finding, Option<u32>)> {
        self.holds.retain(|_, pace| !pace.spent());
        let mut due = Vec::new();
        for (wake, pace) in &mut self.holds {
            if pace.told.elapsed() < UNSAID_AFTER {
                continue;
            }
            due.extend((pace.again.drain(..)).map(|again| (wake.clone(), again, None)));
            if let Some((owed, before)) = pace.owed.take() {
                pace.told = Instant::now();
                due.push((wake.clone(), owed, Some(before)));
            }
        }
        due
    }
}

impl super::Holdings {
    /// Tells what each hold whose pace is over is owed, at the look
    /// the node already makes ([`Self::let_go_ended`]): each finding
    /// the store refused, again, and the one its pace held back.
    /// What the store refuses of one held back is owed in its turn;
    /// what it refuses of one told again is in the log alone.
    pub(super) fn tell_held_back<S: Store>(&self, shared: &Shared<S>) {
        let due = self.lock().told.due();
        for (wake, finding, before) in due {
            if let Remains::Owed(left) = finding.say(shared, before, false) {
                self.lock().told.owe(&wake, left);
            }
        }
    }
}

/// What became of a seat that stood past its connection's close.
pub(super) enum Became<'a> {
    /// Nothing presented in its hold, which lives, for
    /// [`UNSAID_AFTER`].
    Unsaid,
    /// This other session presented in its hold.
    Another(&'a str),
    /// Its hold parked, its last word not that it parked.
    Parked,
}

impl<S: Store> Present<'_, S> {
    /// Has what this connection stands for wait on no start, as it is
    /// kept for a hold that is parked ([`Closed::rests`]).
    pub(super) fn rests(&self) {
        let mut held = self.holdings.lock();
        if let Some(connection) = held.connections.get_mut(&self.id)
            && let Some(closed) = connection.closed.as_mut()
        {
            closed.rests();
        }
    }

    /// Keeps that this connection closes now, its hold found parked
    /// already, as [`super::stands`] keeps one that closes under a
    /// hold that lives.
    pub(super) fn closes(&self) {
        if let Some(connection) = self.holdings.lock().connections.get_mut(&self.id) {
            connection.closed = Some(Closed::now());
        }
    }

    /// The session this connection stands for and the names it
    /// answered to, its hold's wake and its close, where `became` of
    /// it is to be told now: it closed
    /// under a hold the node kept, nothing was told of that close yet,
    /// and for [`Became::Unsaid`] its wait is over ([`Closed::due`])
    /// and so is its hold's pace, which it waits out as it stands.
    fn owed(&self, became: &Became) -> Option<(Holding, String, Closed)> {
        let mut held = self.holdings.lock();
        let held = &mut *held;
        let connection = held.connections.get_mut(&self.id)?;
        let session = connection.holding.clone()?;
        let wake = connection.wake.clone()?;
        let closed = connection.closed.as_mut()?;
        let owed = match became {
            Became::Unsaid => closed.due() && held.told.free(&wake),
            Became::Another(_) | Became::Parked => !closed.told,
        };
        owed.then_some((session, wake, *closed))
    }

    /// Tells whoever leads the session this connection stands for
    /// what `became` of it, once a close ([`Self::owed`]) and of its
    /// hold once in [`UNSAID_AFTER`], what that holds back being told
    /// as the pace ends ([`Paces::turn`]). Nothing of one taken up
    /// for a hold already parked as the node started, whose close it
    /// never saw. `read` is the presences the store holds, read once
    /// a look and only here.
    pub(super) fn tell(&self, became: &Became, read: &mut Option<Arc<Reading>>) {
        let Some((answered, wake, closed)) = self.owed(became) else {
            return;
        };
        let session = answered.session.clone();
        let Some(held) = Path::new(&wake)
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
        else {
            return;
        };
        let shared = self.shared;
        let reading = read.get_or_insert_with(|| shared.store.reading());
        let own = (reading.presences.iter())
            .find(|one| one.elsewhere.is_none() && one.session == session);
        let unsaid = matches!(became, Became::Unsaid);
        // A reading that came up short says nothing of whom it last
        // named: one that stands on waits for a look that reads it,
        // though not for good.
        if own.is_none() && !read_all(reading) && unsaid && !closed.long() {
            return;
        }
        // One that said its own park is let go for another cause, as
        // where its mark can't be made: the log says that one.
        if own.is_some_and(|own| says_parked(&own.body, &wake)) && matches!(became, Became::Parked)
        {
            return;
        }
        let last = own.and_then(|one| crate::mesh::session(one, &shared.machine));
        let (cells, by) = self.led_by(reading, &answered, last.as_ref(), held);
        let stood = SessionStood {
            session: &session,
            machine: &shared.machine,
            held,
            last: last.as_ref(),
            by: &by,
            closed,
        };
        let of = format!("{session}, which hung up in the hold {held}, was not said again there");
        if let By::Both { book } = by {
            let whom = if book == Names::Others {
                "the orchestrator named is unchecked and, beside the book's cells, is"
            } else {
                "the orchestrator named is unchecked and, the book naming no other cell to \
                 tell, is alone"
            };
            said!("this node could not read every presence, so {whom} to be told that {of}");
        }
        let spent = if cells.is_empty() {
            said!("nobody is told that {of}: {}", by.nobody(last.as_ref()));
            true
        } else {
            let text = stood.told(became) + &stood.itself(&answered, &cells, &of);
            let new = Finding {
                cells,
                text,
                of: of.clone(),
                at: jiff::Timestamp::now(),
                again: false,
            };
            let (now, held_back) = self.holdings.lock().told.turn(&wake, new);
            if held_back {
                let line = format!(
                    "nobody is told so soon that {of}: of one hold one finding is told in 5 min"
                );
                self.holdings.say_paced(Paced::HeldBack, &session, &line);
            }
            // A five-minute telling the store refused to every cell
            // stands on, and is tried again whole once the pace is
            // over. What it refused of any other is owed to the
            // cells it refused.
            let mut stands = false;
            for (finding, late) in now {
                match finding.say(shared, late, unsaid && !held_back) {
                    Remains::Owed(left) => self.holdings.lock().told.owe(&wake, left),
                    Remains::Whole => stands = true,
                    Remains::Nothing => {}
                }
            }
            !stands
        };
        if spent
            && let Some(connection) = self.holdings.lock().connections.get_mut(&self.id)
            && let Some(closed) = connection.closed.as_mut()
        {
            closed.told = true;
        }
    }

    /// The cells told of a seat whose presence last said `last`, held
    /// here as `held`, and who they are ([`By`]): its hold's starter
    /// and owner by the book of starts, always, and beside them the
    /// orchestrator it named, where that reads as an address another
    /// session answers to ([`Self::others`]) by a connection or by a
    /// presence that reads as a session's, and is none of the seat's
    /// own. The orchestrator is the session's word and the book is
    /// this node's own record, so none it names keeps the book's
    /// cells untold. Its own, by which no orchestrator is its own
    /// self, are its session's id and the first address its
    /// connection `answered` took, whatever presence it said there
    /// after ([`Holding::after`]). Those the
    /// book names are told whatever the seat calls itself: the book
    /// is this node's own record and each name of a seat is the
    /// session's word, so no name it takes keeps its hold's starter
    /// or owner from being told, at worst the seat of itself, which
    /// the log and the notice then say ([`SessionStood::itself`]). A reading
    /// that came up short says who answers to a name only of the
    /// sessions it read: an orchestrator none of those answers to
    /// is told beside the book's all the same, unchecked.
    fn led_by(
        &self,
        reading: &Reading,
        answered: &Holding,
        last: Option<&Session>,
        held: &str,
    ) -> (BTreeSet<String>, By) {
        let shared = self.shared;
        let own: BTreeSet<String> = (answered.first.iter())
            .chain([&answered.session])
            .filter_map(|name| address(name))
            .collect();
        let others = self.others(reading, &answered.session);
        let whole = read_all(reading);
        let said = last
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address);
        // A further name of the seat's that it names as its lead is
        // passed over where the reading is whole and no other
        // session answers to it.
        let lead = (said.as_ref())
            .filter(|lead| !own.contains(*lead) && (!whole || others.contains(*lead)));
        let unanswered = lead.is_none() && (said.as_ref()).is_some_and(|lead| !own.contains(lead));
        let starter = shared.starts.starters();
        let named = shared.starts.named();
        let owner = (named.of(&shared.machine, held)).and_then(|naming| naming.owner.as_deref());
        let mut cells: BTreeSet<String> = (starter.of(&shared.machine, held).into_iter())
            .chain(owner)
            .filter_map(address)
            .collect();
        let by = if let Some(lead) = lead {
            let book = Names::beside(&cells, lead);
            cells.insert(lead.clone());
            if others.contains(lead) {
                By::Lead { book }
            } else {
                By::Both { book }
            }
        } else {
            By::Book { unanswered }
        };
        (cells, by)
    }

    /// The names a session other than `session` answers to here, by
    /// which alone an orchestrator a seat names is answered: what
    /// each other connection to this node answers to, and the id of
    /// each other the store read a presence of that reads as a
    /// session's and each address that presence lists, on any
    /// machine and living or not. A presence that names this machine
    /// itself as where its session runs is passed over: it is no
    /// machine's word, whoever wrote it ([`crate::mesh::session`]),
    /// so no name it lists, nor its id, is one a session answers to.
    fn others(&self, reading: &Reading, session: &str) -> BTreeSet<String> {
        let held = self.holdings.lock();
        let mut sessions: BTreeSet<String> = (held.connections.values())
            .filter_map(|connection| connection.holding.as_ref())
            .filter(|other| other.session != session)
            .flat_map(|other| other.names.iter())
            .filter_map(|name| address(name))
            .collect();
        let machine = &self.shared.machine;
        let its_machines = |other: &&Presence| other.elsewhere.as_ref() != Some(machine);
        let read = (reading.presences.iter()).filter(|other| other.session != session);
        for other in read.filter(its_machines) {
            if crate::mesh::session(other, machine).is_some() {
                sessions.extend(listed(other).chain(address(&other.session)));
            }
        }
        sessions
    }
}

/// `said` as a cell's address, where it could be one.
fn address(said: &str) -> Option<String> {
    forage::is_address(said).then(|| said.to_ascii_uppercase())
}

/// Each address `presence` lists, however many: more than a
/// connection keeps of them.
fn listed(presence: &Presence) -> impl Iterator<Item = String> + '_ {
    (presence.body["addresses"].as_array().into_iter())
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter_map(address)
}

/// Says `text` to `cell` as the node of `shared`, a finding, and
/// why the store refused it where it did; the caller says in the
/// log what came of it.
fn says<S: Store>(shared: &Shared<S>, cell: &str, text: &str) -> Result<(), String> {
    let draft = super::super::peer(cell).map(|group| Draft {
        from: shared.speaker(),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: text.to_owned(),
        re: None,
        realm: None,
        proposes: false,
    });
    draft.and_then(|draft| shared.say(&draft)).map(|_| ())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Finding, Paces};

    /// A finding written at a set time, long before it is told.
    fn written() -> Finding {
        Finding {
            again: false,
            cells: BTreeSet::new(),
            text: "A notice.".to_owned(),
            of: "a seat was not said again".to_owned(),
            at: "2026-12-08T10:15:30Z".parse().expect("a time"),
        }
    }

    // What the store refused of a finding made a pace anew for a
    // hold that kept none, which would hold that hold's next finding
    // back as one told again never does (council 000067, F4). No
    // telling reaches that today: a finding is told inside a pace.
    // And it was dropped with no word, the log having just said it
    // is told again (council 000069, F3): the log says the drop.
    #[test]
    fn what_is_owed_of_a_hold_that_keeps_no_pace_starts_none() {
        let mut paces = Paces::default();

        paces.owe("5e551011.wake", written());

        assert!(
            paces.free("5e551011.wake") && paces.holds.is_empty(),
            "its next finding is told at once"
        );
        assert_eq!(
            crate::lines::said().last().map(String::as_str),
            Some(
                "nobody is told again that a seat was not said again: its hold keeps no \
                 pace, so what the store refused is tried no more"
            ),
            "and the log says what was owed is dropped"
        );
    }

    // A finding told again says when it was written, which the test
    // of it under a paused timer can't tell from the clock as it is
    // told (council 000067, F2): this one sets the stamp, as the one
    // below does of a finding held back.
    #[test]
    fn a_finding_told_again_says_the_time_it_was_written_with() {
        let mut finding = written();

        finding.told_again();

        assert_eq!(
            finding.text,
            "A notice.\nThis node tells this again: its store did not take it for this cell \
             the first time. It wrote it at 2026-12-08T10:15:30Z."
        );
    }

    // A finding a pace held back said from when by a sum on a timer
    // that stands still while a machine sleeps, and then by the clock
    // as it was told (councils 000053 and 000056). It says the clock
    // as it was written, which a test under a paused timer can't tell
    // from the clock as it is told: this one sets the stamp.
    #[test]
    fn a_finding_held_back_says_the_time_it_was_written_with() {
        let mut finding = written();

        finding.held_back(2);

        assert_eq!(
            finding.text,
            "A notice.\nThis node held this back from 2026-12-08T10:15:30Z: of one hold it \
             tells one finding in 5 min. Held back before it and told to nobody: 2 more of \
             that hold, which this node counts in its log."
        );
    }
}
