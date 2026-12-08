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
//! presents in its hold. And of one hold no more than one finding is
//! told in [`UNSAID_AFTER`] ([`Paces`]): a program below a hold
//! chooses which sessions it presents there and whom each names, so
//! without a pace it had the node speak to any cell at each turn.
//! What a pace holds back is said in the log alone.
//!
//! It is told to the orchestrator its last presence names, where that
//! reads as an address other than its own; else to the cells the book
//! of starts names as its hold's starter and owner; else to nobody,
//! and the log says so. The notice is a finding, never an order, and
//! grants nothing: the orchestrator is the session's own word, as its
//! title is, and the notice says so, with no more than
//! [`TITLE_MOST`] characters of the title, in quotes. The node wakes
//! no program, starts none and ends none by it, and no timer of its
//! own looks for one.
//!
//! A reading of the presences that came up short says nothing of
//! whom a seat last named, so the five-minute telling waits for a
//! look that reads it. And one no cell could be told, the store
//! refusing each finding, is told at the next look.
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
//! told all the same, and the book's cells are not. A seat that turns
//! to another session of its own accord is told as one whose start
//! came up as another. And a machine whose sessions run as its node's
//! own account has no connection to stand, so nothing here reads it.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;

use super::Present;
use super::stands::{read_all, says_parked};
use crate::forage;
use crate::node::ended::lost::plain_id;
use crate::node::stood;
use crate::record::{Intent, Session};
use crate::store::{Reading, Store};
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
    /// hold starts no program, and one woken later is waited on anew.
    fn rests(&mut self) {
        self.since = None;
        self.told = false;
    }

    /// How many whole minutes its hold has lived with nothing
    /// presenting in it.
    fn minutes(&self) -> u64 {
        self.since.map_or(0, |since| since.elapsed().as_secs() / 60)
    }
}

/// When a finding was last told of each hold, by its wake, so of one
/// hold no more than one is told in [`UNSAID_AFTER`].
#[derive(Default)]
pub(super) struct Paces(HashMap<String, Instant>);

impl Paces {
    /// Whether a finding may be told of the hold `wake` names now.
    fn free(&self, wake: &str) -> bool {
        (self.0.get(wake)).is_none_or(|told| told.elapsed() >= UNSAID_AFTER)
    }

    /// Counts one told of the hold `wake` names now, and forgets each
    /// hold whose pace is over.
    fn told(&mut self, wake: &str) {
        self.0.retain(|_, told| told.elapsed() < UNSAID_AFTER);
        self.0.insert(wake.to_owned(), Instant::now());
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

/// A seat that stood, as a notice says it.
struct Seat<'a> {
    session: &'a str,
    machine: &'a str,
    held: &'a str,
    /// What its presence last said, where the store still reads one.
    last: Option<&'a Session>,
    /// Whether the cell told is the orchestrator that presence named,
    /// not one the book of starts names.
    lead_named: bool,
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
        text.push_str(match (self.last.is_some(), self.lead_named) {
            (true, true) => {
                " The title is the session's own word, and so is the orchestrator it named, \
                 whom this is told."
            }
            (true, false) => {
                " The title is the session's own word; this is told to the starter and owner \
                 the book of starts names for its hold."
            }
            (false, _) => {
                " This is told to the starter and owner the book of starts names for its hold."
            }
        });
        if let Some(held) = held {
            // Writing to a string can't fail.
            let _ = write!(
                text,
                " `mycelium attach {held}` on {machine} shows what its hold holds."
            );
        }
        text
    }

    /// Its title as its presence last said it: no more than
    /// [`TITLE_MOST`] characters of it, on one line, its quotes and
    /// backticks turned so it closes no quote and opens no code.
    fn titled(&self) -> String {
        let Some(last) = self.last else {
            return "whose presence this node no longer reads".to_owned();
        };
        let title = forage::one_line(last.title.as_deref().unwrap_or("untitled"));
        let mut bounded: String = title.chars().take(TITLE_MOST).collect();
        if bounded.len() < title.len() {
            bounded.push_str("...");
        }
        format!("titled \"{}\"", bounded.replace(['"', '`'], "'"))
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

    /// The session this connection stands for, its hold's wake and
    /// its close, where `became` of it is to be told now: it closed
    /// under a hold the node kept, nothing was told of that close yet,
    /// and for [`Became::Unsaid`] its wait is over ([`Closed::due`]).
    fn owed(&self, became: &Became) -> Option<(String, String, Closed)> {
        let mut held = self.holdings.lock();
        let connection = held.connections.get_mut(&self.id)?;
        let session = connection.holding.as_ref()?.session.clone();
        let wake = connection.wake.clone()?;
        let closed = connection.closed.as_mut()?;
        let owed = match became {
            Became::Unsaid => closed.due(),
            Became::Another(_) | Became::Parked => !closed.told,
        };
        owed.then_some((session, wake, *closed))
    }

    /// Tells whoever leads the session this connection stands for
    /// what `became` of it, once a close ([`Self::owed`]) and of its
    /// hold once in [`UNSAID_AFTER`] ([`Paces`]). Nothing of one
    /// taken up for a hold already parked as the node started, whose
    /// close it never saw. `read` is the presences the store holds,
    /// read once a look and only here.
    pub(super) fn tell(&self, became: &Became, read: &mut Option<Arc<Reading>>) {
        let Some((session, wake, closed)) = self.owed(became) else {
            return;
        };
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
        // A reading that came up short says nothing of whom it last
        // named: one that stands on waits for a look that reads it.
        if own.is_none() && !read_all(reading) && matches!(became, Became::Unsaid) {
            return;
        }
        // One that said its own park is let go for another cause, as
        // where its mark can't be made: the log says that one.
        if own.is_some_and(|own| says_parked(&own.body, &wake)) && matches!(became, Became::Parked)
        {
            return;
        }
        let last = own.and_then(|one| crate::mesh::session(one, &shared.machine));
        let (cells, lead_named) = self.led_by(last.as_ref(), held);
        let seat = Seat {
            session: &session,
            machine: &shared.machine,
            held,
            last: last.as_ref(),
            lead_named,
            closed,
        };
        let of = format!("{session}, which hung up in the hold {held}, was not said again there");
        let told = if cells.is_empty() {
            said!(
                "nobody is told that {of}: its last presence names no orchestrator but \
                 itself and the book no starter or owner of its hold"
            );
            None
        } else if !self.holdings.lock().told.free(&wake) {
            said!("nobody is told so soon that {of}: of one hold one finding is told in 5 min");
            None
        } else {
            let text = seat.told(became);
            Some(
                cells
                    .iter()
                    .filter(|cell| self.says(cell, &text, &of))
                    .count(),
            )
        };
        // One the store refused to every cell is told at the next look.
        if told == Some(0) {
            return;
        }
        let mut held = self.holdings.lock();
        if told.is_some() {
            held.told.told(&wake);
        }
        if let Some(closed) =
            (held.connections.get_mut(&self.id)).and_then(|connection| connection.closed.as_mut())
        {
            closed.told = true;
        }
    }

    /// Says `text` to `cell` as this node, a finding, and whether the
    /// store took it; the log says which, `of` being the seat.
    fn says(&self, cell: &str, text: &str, of: &str) -> bool {
        let shared = self.shared;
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

    /// The cells told of a seat whose presence last said `last`, held
    /// here as `held`, and whether that is the orchestrator it named:
    /// that one, where it reads as an address other than the seat's
    /// own, else its hold's starter and owner by the book of starts,
    /// and never the seat itself.
    fn led_by(&self, last: Option<&Session>, held: &str) -> (BTreeSet<String>, bool) {
        let shared = self.shared;
        let address = |said: &str| forage::is_address(said).then(|| said.to_ascii_uppercase());
        let own = last.and_then(|last| address(&last.address));
        let lead = last
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address)
            .filter(|lead| Some(lead) != own.as_ref());
        if let Some(lead) = lead {
            return (BTreeSet::from([lead]), true);
        }
        let starter = shared.starts.starters();
        let named = shared.starts.named();
        let owner = (named.of(&shared.machine, held)).and_then(|naming| naming.owner.as_deref());
        let cells = (starter.of(&shared.machine, held).into_iter())
            .chain(owner)
            .filter_map(address)
            .filter(|cell| Some(cell) != own.as_ref())
            .collect();
        (cells, false)
    }
}
