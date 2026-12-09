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
//! Where the reading came up short of some presence, who answers to
//! a name is not known, and the orchestrator named is told
//! unchecked, which the log says. The notice is a finding, never an
//! order, and grants nothing: the orchestrator is the session's own
//! word, as its title is, and the notice says so, with no more than
//! [`TITLE_MOST`] characters of the title, in quotes. The node wakes
//! no program, starts none and ends none by it, and no timer of its
//! own looks for one.
//!
//! A reading of the presences that came up short says nothing of
//! whom a seat last named, so the five-minute telling waits for a
//! look that reads it, for five minutes more and no longer: one
//! still unread then is told by the book. And a five-minute telling
//! no cell could be told, the store refusing each finding, is tried
//! again once its hold's pace is over; any other the store refused
//! to every cell is in the log alone.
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
//! told all the same while the store reads a presence of it, and the
//! book's cells are not. A cell the book names that the seat itself
//! answered to is told as any other, where its session alone may
//! read it, and the log and the notice say which, as the finding is
//! written, by the presence its connection said last and the first
//! address it took: an address it answered to between is not named.
//! A telling the store took for one cell is spent, though that cell
//! be one the seat itself answered to. A seat that turns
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
use crate::node::ended::lost::plain_id;
use crate::node::stood;
use crate::record::{Intent, Session};
use crate::store::{Presence, Reading, Store};
use crate::wire::Draft;

/// How long a presence stands, its hold living and nothing presenting
/// in it, before whoever leads its session is told: five minutes,
/// past any start a holder makes again, which says itself in moments.
/// And how long after a finding told of a hold none more is.
pub(super) const UNSAID_AFTER: Duration = Duration::from_secs(5 * 60);

/// The most characters of a session's title a notice repeats.
const TITLE_MOST: usize = 80;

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
/// finding of each that this held back, told as its pace ends.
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
}

impl Finding {
    /// Says it to each of its cells as the node of `shared`, and how
    /// many the store took it for. One a pace held back says so and
    /// from when, since it is told as it was written then, and how
    /// many of its hold `held_back` before it, told to nobody.
    fn say<S: Store>(mut self, shared: &Shared<S>, held_back: Option<u32>) -> usize {
        if let Some(more) = held_back {
            self.held_back(more);
        }
        (self.cells.iter())
            .filter(|cell| says(shared, cell, &self.text, &self.of))
            .count()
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
    /// the finding to tell now, with how many were held back before
    /// it where it was itself, and whether `new` is held back. Inside
    /// the hold's pace `new` is held back in place of any held back
    /// before it, and none is told. Past it the one held back is told
    /// first, being the older, and `new` held back in its place; else
    /// `new` is. What is told counts toward the pace from now, and
    /// each hold whose pace is over and that is owed nothing is
    /// forgotten.
    fn turn(&mut self, wake: &str, new: Finding) -> (Option<(Finding, Option<u32>)>, bool) {
        (self.holds).retain(|_, pace| pace.owed.is_some() || pace.told.elapsed() < UNSAID_AFTER);
        let free = self.free(wake);
        let pace = self.holds.entry(wake.to_owned()).or_insert_with(|| Pace {
            told: Instant::now(),
            owed: None,
        });
        if !free {
            let before = pace.owed.take().map_or(0, |(_, before)| before + 1);
            pace.owed = Some((new, before));
            return (None, true);
        }
        pace.told = Instant::now();
        match pace.owed.replace((new, 0)) {
            Some((older, before)) => (Some((older, Some(before))), true),
            None => (pace.owed.take().map(|(new, _)| (new, None)), false),
        }
    }

    /// Takes each finding held back whose hold's pace is over, with
    /// how many were held back before it, counting it told now. Each
    /// hold whose pace is over and that is owed nothing is forgotten
    /// first, so one of which no finding comes again is not kept.
    fn due(&mut self) -> Vec<(Finding, u32)> {
        (self.holds).retain(|_, pace| pace.owed.is_some() || pace.told.elapsed() < UNSAID_AFTER);
        let mut due = Vec::new();
        for pace in self.holds.values_mut() {
            if pace.told.elapsed() >= UNSAID_AFTER
                && let Some(owed) = pace.owed.take()
            {
                pace.told = Instant::now();
                due.push(owed);
            }
        }
        due
    }
}

impl super::Holdings {
    /// Tells each finding a pace held back whose hold's pace is over,
    /// at the look the node already makes ([`Self::let_go_ended`]).
    /// One the store takes for no cell is in the log alone.
    pub(super) fn tell_held_back<S: Store>(&self, shared: &Shared<S>) {
        let due = self.lock().told.due();
        for (finding, before) in due {
            finding.say(shared, Some(before));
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

/// Who the cells told of a seat are ([`Present::led_by`]).
enum By {
    /// The orchestrator its last presence named, which another
    /// session answers to, beside those the book of starts names
    /// for its hold, `book` where it names any.
    Lead { book: bool },
    /// That orchestrator and those the book of starts names for its
    /// hold, `book` where it names any: the reading came up short,
    /// so who answers to the first is not known.
    Both { book: bool },
    /// Those the book names, or nobody where it names none;
    /// `unanswered` where its presence named an orchestrator that no
    /// other session this node reads of answers to.
    Book { unanswered: bool },
}

impl By {
    /// Why nobody is told of a seat whose presence last read as
    /// `last`, as the log says it. What it named is known only of a
    /// presence that reads as a session's.
    fn nobody(&self, last: Option<&Session>) -> String {
        let lead = last.map(|last| last.orchestrated_by.as_deref());
        let unanswered = matches!(self, Self::Book { unanswered: true });
        let known = match lead {
            Some(Some(lead)) if !forage::is_address(lead) => {
                "its last presence names an orchestrator that reads as no address and the book"
            }
            Some(_) if unanswered => {
                "its last presence names an orchestrator no other session this node reads of \
                 answers to and the book"
            }
            Some(_) => "its last presence names no orchestrator but itself and the book",
            None => "this node can't read its last presence and the book names",
        };
        format!("{known} no starter or owner of its hold")
    }
}

/// A seat that stood, as a notice says it.
struct Seat<'a> {
    session: &'a str,
    machine: &'a str,
    held: &'a str,
    /// What its presence last said, where the store still reads one.
    last: Option<&'a Session>,
    /// Who the cells told are.
    by: &'a By,
    closed: Closed,
}

impl Seat<'_> {
    /// What a cell is told became of it.
    fn told(&self, became: &Became) -> String {
        let machine = forage::one_line(self.machine);
        let held = stood::repeated(self.held);
        let what = match became {
            Became::Unsaid => format!(
                "nothing in its hold has said itself as it since, though the hold has run a \
                 program for the last {} min, which may sit at a prompt nobody answers",
                self.closed.minutes()
            ),
            Became::Another(other) => format!(
                "another session, {}, has presented in its hold since, so this node holds it \
                 as ended",
                Some(*other)
                    .filter(|other| plain_id(other))
                    .unwrap_or("whose id is no plain word")
            ),
            Became::Parked => "its hold has parked with no word from it of a park, which a \
                               holder does to a program that quits unasked too often and \
                               this node can't tell from another park, so this node holds it \
                               as ended; a key in its window starts its hold's program again"
                .to_owned(),
        };
        let address = self.last.map(|last| last.address.as_str());
        let mut text = format!(
            "{} on {machine}, held {}, {}: the program that said it hung up at {}, and {what}",
            (address.filter(|address| forage::is_address(address))).unwrap_or("A session"),
            held.unwrap_or(stood::NO_ID),
            self.titled(),
            self.closed.at.strftime("%Y-%m-%dT%H:%M:%SZ"),
        );
        if plain_id(self.session) {
            text.push_str("; its session is ");
            text.push_str(self.session);
        } else {
            text.push_str("; its session's id is no plain word, so it isn't repeated");
        }
        text.push_str(
            ".\nThis node woke no program, started none and ended none by it, and says this \
             once.",
        );
        let lead = (self.last)
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(self::address)
            .unwrap_or_default();
        let book = "the starter and owner the book of starts names for its hold";
        // Writing to a string can't fail.
        let _ = match (self.last.is_some(), self.by) {
            (true, By::Lead { book: false }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, whom this is told."
            ),
            (true, By::Lead { book: true }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This is told to that orchestrator and, \
                 since the book of starts is this node's own record, to the starter and \
                 owner it names for its hold."
            ),
            (true, By::Both { book: true }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This node could not read every presence, so \
                 this is told to that orchestrator and to {book}."
            ),
            (true, By::Both { book: false }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This node could not read every presence, so \
                 it did not check that a session answers to that orchestrator, whom alone \
                 this is told: the book of starts names no other cell to tell for its hold."
            ),
            (true, By::Book { unanswered: true }) => write!(
                text,
                " The address and title are the session's own words. It named an \
                 orchestrator, {lead}, that no other session this node reads of answers \
                 to, so this is told to {book}."
            ),
            (true, _) => write!(
                text,
                " The address and title are the session's own words; this is told to {book}."
            ),
            (false, _) => write!(text, " This is told to {book}."),
        };
        if let Some(held) = held {
            let _ = write!(
                text,
                " `mycelium attach {held}` on {machine} shows what its hold holds."
            );
        }
        text
    }

    /// Its title as its presence last said it: no more than
    /// [`TITLE_MOST`] characters of it, on one line, its quotes and
    /// backticks turned so it closes no quote and opens no code, and
    /// that it is cut said outside its quotes, in the node's words.
    /// None where the store reads no presence of it, or one that
    /// reads as no session's.
    fn titled(&self) -> String {
        let Some(last) = self.last else {
            return "whose last presence this node can't read".to_owned();
        };
        let title = forage::one_line(last.title.as_deref().unwrap_or("untitled"));
        let bounded: String = title.chars().take(TITLE_MOST).collect();
        let cut = if bounded.len() < title.len() {
            format!(" (its first {TITLE_MOST} characters)")
        } else {
            String::new()
        };
        format!("titled \"{}\"{cut}", bounded.replace(['"', '`'], "'"))
    }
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
        let seat = connection.holding.clone()?;
        let wake = connection.wake.clone()?;
        let closed = connection.closed.as_mut()?;
        let owed = match became {
            Became::Unsaid => closed.due() && held.told.free(&wake),
            Became::Another(_) | Became::Parked => !closed.told,
        };
        owed.then_some((seat, wake, *closed))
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
        let seat = Seat {
            session: &session,
            machine: &shared.machine,
            held,
            last: last.as_ref(),
            by: &by,
            closed,
        };
        let of = format!("{session}, which hung up in the hold {held}, was not said again there");
        if let By::Both { book } = by {
            let whom = if book {
                "the orchestrator named and the book's cells are both"
            } else {
                "the orchestrator named, the book naming no other cell to tell, is alone"
            };
            said!("this node could not read every presence, so {whom} to be told that {of}");
        }
        let spent = if cells.is_empty() {
            said!("nobody is told that {of}: {}", by.nobody(last.as_ref()));
            true
        } else {
            let text = seat.told(became) + &itself(&answered, &cells, &of);
            let new = Finding {
                cells,
                text,
                of: of.clone(),
                at: jiff::Timestamp::now(),
            };
            let (now, held_back) = self.holdings.lock().told.turn(&wake, new);
            if held_back {
                let line = format!(
                    "nobody is told so soon that {of}: of one hold one finding is told in 5 min"
                );
                self.holdings.say_paced(Paced::HeldBack, &session, &line);
            }
            let reached = now.map(|(finding, late)| finding.say(shared, late));
            // A five-minute telling the store refused to every cell
            // stands on, and is tried again once the pace is over.
            held_back || !unsaid || reached.is_some_and(|reached| reached > 0)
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
    /// connection `seat` took, whatever presence it said there
    /// after ([`Holding::after`]). Those the
    /// book names are told whatever the seat calls itself: the book
    /// is this node's own record and each name of a seat is the
    /// session's word, so no name it takes keeps its hold's starter
    /// or owner from being told, at worst the seat of itself, which
    /// the log and the notice then say ([`itself`]). A reading that
    /// came up short says nothing of who answers to a name, and the
    /// orchestrator is told beside the book's all the same, the
    /// notice saying it is not checked.
    fn led_by(
        &self,
        reading: &Reading,
        seat: &Holding,
        last: Option<&Session>,
        held: &str,
    ) -> (BTreeSet<String>, By) {
        let shared = self.shared;
        let own: BTreeSet<String> = (seat.first.iter())
            .chain([&seat.session])
            .filter_map(|name| address(name))
            .collect();
        let others = self.others(reading, &seat.session);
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
            let book = !cells.is_empty();
            cells.insert(lead.clone());
            if whole {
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
    /// machine and living or not.
    fn others(&self, reading: &Reading, session: &str) -> BTreeSet<String> {
        let held = self.holdings.lock();
        let mut sessions: BTreeSet<String> = (held.connections.values())
            .filter_map(|connection| connection.holding.as_ref())
            .filter(|other| other.session != session)
            .flat_map(|other| other.names.iter())
            .filter_map(|name| address(name))
            .collect();
        let machine = &self.shared.machine;
        for other in (reading.presences.iter()).filter(|other| other.session != session) {
            if crate::mesh::session(other, machine).is_some() {
                sessions.extend(listed(other).chain(address(&other.session)));
            }
        }
        sessions
    }
}

/// What a notice told to `cells` says of each that `seat`'s own
/// connection answered to, by the presence it said last or by the
/// first address it took, which the log says too: such a cell may
/// be read by that session started again, which must not take the
/// notice for another cell's. That it answered there is the
/// session's word, so the notice says so and reads true for any
/// other reader too, who is not told it is about itself. Nothing
/// where there is none.
fn itself(seat: &Holding, cells: &BTreeSet<String>, of: &str) -> String {
    let names: BTreeSet<String> = (seat.names.iter())
        .chain(seat.first.iter())
        .filter_map(|name| address(name))
        .collect();
    let own: Vec<&str> = (cells.intersection(&names).map(String::as_str)).collect();
    if own.is_empty() {
        return String::new();
    }
    let own = own.join(", ");
    said!(
        "of the cells to be told that {of}, its own connection answered to {own}, by the \
         session's word"
    );
    format!(
        " By the session's own word its connection answered to {own}. A reader at such an \
         address that was that session, or is its cell started again, reads here of its \
         own earlier connection, not of another cell; any other reader there reads of a \
         session that answered to its address."
    )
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
/// whether the store took it; the log says which, `of` being the
/// seat.
fn says<S: Store>(shared: &Shared<S>, cell: &str, text: &str, of: &str) -> bool {
    let draft = super::super::peer(cell).map(|group| Draft {
        from: shared.speaker(),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: text.to_owned(),
        re: None,
        realm: None,
        proposes: false,
    });
    let said = draft.and_then(|draft| shared.say(&draft));
    match &said {
        Ok(_) => said!("told {cell} that {of}"),
        Err(error) => said!("{cell} can't be told that {of}: {error}"),
    }
    said.is_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::Finding;

    // A finding a pace held back said from when by a sum on a timer
    // that stands still while a machine sleeps, and then by the clock
    // as it was told (councils 000053 and 000056). It says the clock
    // as it was written, which a test under a paused timer can't tell
    // from the clock as it is told: this one sets the stamp.
    #[test]
    fn a_finding_held_back_says_the_time_it_was_written_with() {
        let mut finding = Finding {
            cells: BTreeSet::new(),
            text: "A notice.".to_owned(),
            of: String::new(),
            at: "2026-12-08T10:15:30Z".parse().expect("a time"),
        };

        finding.held_back(2);

        assert_eq!(
            finding.text,
            "A notice.\nThis node held this back from 2026-12-08T10:15:30Z: of one hold it \
             tells one finding in 5 min. Held back before it and told to nobody: 2 more of \
             that hold, which this node counts in its log."
        );
    }
}
