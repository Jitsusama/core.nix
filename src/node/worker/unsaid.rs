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
//! came to stand so ([`Closed`]), and tells, once:
//!
//! - one that has stood [`UNSAID_AFTER`] with its hold living and
//!   nothing presenting in it, at the look the node already makes as
//!   what is held changes and each minute after;
//! - one let go as another session presents in its hold, at once;
//! - one let go as its hold parks though its last word was not that
//!   it parked, at once, as a holder parks a program that quit
//!   unasked too often.
//!
//! It is told to the orchestrator its last presence names, where that
//! reads as an address; else to the cells the book of starts names as
//! its hold's starter and owner; else to nobody, and the log says so.
//! The notice is a finding, never an order, and grants nothing: the
//! orchestrator is the session's own word, as its title is, which is
//! said in quotes. The node wakes no program, starts none and ends
//! none by it, and no timer of its own looks for one.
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
//! is said in the log alone. A seat that turns to another session of
//! its own accord is told as one whose start came up as another. And
//! a machine whose sessions run as its node's own account has no
//! connection to stand, so nothing here reads it.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::Present;
use crate::forage;
use crate::node::ended::lost::plain_id;
use crate::node::stood;
use crate::record::{Intent, Session};
use crate::store::{Reading, Store};
use crate::wire::Draft;

/// How long a presence stands, its hold living and nothing presenting
/// in it, before whoever leads its session is told: five minutes,
/// past any start a holder makes again, which says itself in moments.
pub(super) const UNSAID_AFTER: Duration = Duration::from_secs(5 * 60);

/// When a connection closed whose presence came to stand for a hold
/// that lived, and whether it was told since that nothing said it
/// again.
#[derive(Clone, Copy)]
pub(super) struct Closed {
    /// By the clock, for whoever is told.
    at: jiff::Timestamp,
    /// Since when its hold has lived with nothing presenting in it,
    /// by the node's own count of time, which no clock set anew
    /// moves: from the close, or from the look that first saw the
    /// hold woken after a park; none while the hold is parked.
    since: Option<tokio::time::Instant>,
    told: bool,
}

impl Closed {
    /// A close seen now.
    pub(super) fn now() -> Self {
        Self {
            at: jiff::Timestamp::now(),
            since: Some(tokio::time::Instant::now()),
            told: false,
        }
    }

    /// Whether it is to be told now that nothing said it again, as a
    /// look finds its hold living: the hold has lived so for
    /// [`UNSAID_AFTER`] and it was not told of since. It then counts as
    /// told.
    fn due(&mut self) -> bool {
        let since = *self.since.get_or_insert_with(tokio::time::Instant::now);
        let due = !self.told && since.elapsed() >= UNSAID_AFTER;
        self.told |= due;
        due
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
    closed: Closed,
}

impl Seat<'_> {
    /// What a cell is told became of it.
    fn told(&self, became: &Became) -> String {
        let address = self.last.map(|last| last.address.as_str());
        let named = address.filter(|address| forage::is_address(address));
        let title = self.last.and_then(|last| last.title.as_deref());
        let machine = forage::one_line(self.machine);
        let held = stood::repeated(self.held);
        let what = match became {
            Became::Unsaid => format!(
                "nothing in its hold has said itself as it since, though the hold has run a \
                 program for the last {} min, which may sit at a prompt nobody answers",
                self.closed.minutes()
            ),
            Became::Another(other) => format!(
                "its hold now runs another session, {}, so this node holds it as ended",
                Some(*other)
                    .filter(|other| plain_id(other))
                    .unwrap_or("whose id is no plain word")
            ),
            Became::Parked => "its hold has parked though its last word was not that it \
                               parked, as a holder parks a program that quits unasked too \
                               often, so this node holds it as ended; a key in its window \
                               starts it again"
                .to_owned(),
        };
        let mut text = format!(
            "{} on {machine}, held {}, titled \"{}\": the program that said it hung up at {}, \
             and {what}",
            named.unwrap_or("A session"),
            held.unwrap_or(stood::NO_ID),
            forage::one_line(title.unwrap_or("untitled")).replace('"', "'"),
            self.closed.at.strftime("%Y-%m-%dT%H:%M:%SZ"),
        );
        if plain_id(self.session) {
            text.push_str("; its session is ");
            text.push_str(self.session);
        } else {
            text.push_str("; its session's id is no plain word, so it isn't repeated");
        }
        text.push_str(
            ".\nThis node woke no program, started none and ended none by it, and tells of it \
             once.",
        );
        if let Some(held) = held {
            // Writing to a string can't fail.
            let _ = write!(
                text,
                " `mycelium attach {held}` on {machine} shows what its hold holds."
            );
        }
        text
    }
}

impl<S: Store> Present<'_, S> {
    /// Whether what this connection stands for is to be told now as
    /// one nothing said again ([`Closed::due`]).
    pub(super) fn unsaid_due(&self) -> bool {
        let mut held = self.holdings.lock();
        let closed =
            (held.connections.get_mut(&self.id)).and_then(|connection| connection.closed.as_mut());
        closed.is_some_and(Closed::due)
    }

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

    /// Tells whoever leads the session this connection stands for
    /// what `became` of it, where it came to stand as its connection
    /// closed under a hold that lived: nothing of one kept for a hold
    /// already parked, whose session said its own park. `read` is the
    /// presences the store holds, read once a look and only here.
    pub(super) fn tell(&self, became: &Became, read: &mut Option<Arc<Reading>>) {
        let stood = (self.holdings.lock().connections.get(&self.id)).and_then(|connection| {
            let session = connection.holding.as_ref()?.session.clone();
            Some((session, connection.wake.clone()?, connection.closed?))
        });
        let Some((session, wake, closed)) = stood else {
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
        // One that said its own park is let go for another cause, as
        // where its mark can't be made: the log says that one.
        let parked = own.is_some_and(|own| super::stands::says_parked(&own.body, &wake));
        if parked && matches!(became, Became::Parked) {
            return;
        }
        let last = own.and_then(|one| crate::mesh::session(one, &shared.machine));
        let seat = Seat {
            session: &session,
            machine: &shared.machine,
            held,
            last: last.as_ref(),
            closed,
        };
        let text = seat.told(became);
        let cells = self.led_by(last.as_ref(), held);
        if cells.is_empty() {
            said!(
                "nobody is told that {session}, which hung up in the hold {held}, was not \
                 said again there: its last presence names no orchestrator and the book no \
                 starter or owner of its hold"
            );
        }
        for cell in cells {
            let draft = super::super::peer(&cell).map(|group| Draft {
                from: shared.speaker(),
                groups: vec![group],
                intent: Some(Intent::Finding),
                text: text.clone(),
                re: None,
                realm: None,
                proposes: false,
            });
            match draft.and_then(|draft| shared.say(&draft)) {
                Ok(_) => said!(
                    "told {cell} that {session}, which hung up in the hold {held}, was not \
                     said again there"
                ),
                Err(error) => said!(
                    "{cell} can't be told that {session}, which hung up in the hold {held}, \
                     was not said again there: {error}"
                ),
            }
        }
    }

    /// The cells told of a seat whose presence last said `last`, held
    /// here as `held`: the orchestrator it names, where that reads as
    /// an address, else its hold's starter and owner by the book of
    /// starts, and never the seat itself.
    fn led_by(&self, last: Option<&Session>, held: &str) -> BTreeSet<String> {
        let shared = self.shared;
        let address = |said: &str| forage::is_address(said).then(|| said.to_ascii_uppercase());
        let lead = last
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address);
        let mut cells: BTreeSet<String> = if let Some(lead) = lead {
            BTreeSet::from([lead])
        } else {
            let starter = shared.starts.starters();
            let named = shared.starts.named();
            let owner =
                (named.of(&shared.machine, held)).and_then(|naming| naming.owner.as_deref());
            (starter.of(&shared.machine, held).into_iter())
                .chain(owner)
                .filter_map(address)
                .collect()
        };
        if let Some(own) = last.and_then(|last| address(&last.address)) {
            cells.remove(&own);
        }
        cells
    }
}
