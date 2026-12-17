//! What a making of stubs keeps of the one before it, so that it
//! works out again only what moved.
//!
//! A stub comes of what its session said, the machine it lives on,
//! which of its names it alone goes by and whether its quest is kept
//! home, so while each of those stands the stub does. A node holding
//! thousands of sessions hears one of them say its presence again
//! many times a second, each a reading of its own, and a making that
//! asked of every presence what its stub was made of hashed and
//! compared as much for the thousands that stood as for the one that
//! moved. So what was made of each presence is kept in the reading's
//! own order ([`Row`]), and a making walks the reading beside it
//! ([`Walk`]): a presence whose very body stands where it stood is
//! given the stub made of it, and only one that moved, came or went
//! is asked after by its session ([`Was`]).
//!
//! A body is held weakly throughout: its place is what is matched, a
//! place held is never lived in by another body, and one the store
//! let go of is kept alive by nothing here.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use serde_json::Value;
use tokio::time::Instant;

use super::{MADE_STANDS, Stub, addresses};
use crate::store::Presence;

/// What a session's stub was last made of, and the stub: all that a
/// stub says or leaves out comes of these, so while each stands the
/// stub does, and nothing of it is worked out again. Made once a
/// reading of presence, a node that read presence anew some ten times
/// a second spent a fifth of a core on 7 December making the stubs of
/// 475 sessions of which one had moved.
pub(super) struct Was {
    /// Where what the session said lives, the very body: one that
    /// says anything else is another, since a store shares a body
    /// with every reading of it until its file changes. Its place is
    /// kept and not the body, so one let go of costs nothing here and
    /// nothing else comes to live where it did.
    pub(super) body: Weak<Value>,
    /// The machine the session lives on.
    pub(super) machine: String,
    /// The addresses it was told by: those it names that no other
    /// session standing went by.
    pub(super) own: Vec<String>,
    /// Whether its session's quest was kept home.
    pub(super) untitled: bool,
    /// When that was last asked ([`MADE_STANDS`]).
    pub(super) asked: Instant,
    /// The stub made of them.
    pub(super) stub: Stub,
}

/// The addresses a body names ([`addresses`]), read once a body.
struct Named {
    /// Where the body lives, held so that nothing else comes to live
    /// there while its names are kept.
    body: Weak<Value>,
    /// The addresses it names.
    names: Arc<[String]>,
}

/// What a making made of one presence, kept in the presence's place
/// in its reading.
#[derive(Default)]
pub(super) struct Row {
    /// Where the body the presence said lives.
    body: Weak<Value>,
    /// The machine it lived on, the stub made of it and when its
    /// quest's mark was last asked; none where no stub was told of it.
    made: Option<(String, Stub, Instant)>,
}

impl Row {
    /// What was made of `presence`: for one told, the machine it
    /// lives on, its stub and when its quest's mark was asked.
    pub(super) fn of(presence: &Presence, made: Option<(&str, &Stub, Instant)>) -> Self {
        Self {
            body: Arc::downgrade(&presence.body),
            made: made.map(|(machine, stub, asked)| (machine.to_owned(), stub.clone(), asked)),
        }
    }

    /// This row, of a presence no stub is told of now.
    pub(super) fn untold(self) -> Self {
        Self { made: None, ..self }
    }

    /// The stub made of this row's presence, where one living on
    /// `machine` that says the same body is still told by it at `at`:
    /// it lived there as the stub was made, and its quest's mark was
    /// asked within [`MADE_STANDS`].
    pub(super) fn stands(&self, machine: &str, at: Instant) -> Option<&Stub> {
        let (lived, stub, asked) = self.made.as_ref()?;
        (lived == machine && at.duration_since(*asked) < MADE_STANDS).then_some(stub)
    }
}

/// What stubs were made of before, so a making works out again only
/// what moved.
#[derive(Default)]
pub(super) struct Before {
    /// Each stub last made, by its session's id, with what it was
    /// made of.
    pub(super) stubs: HashMap<String, Was>,
    /// The addresses each body still held somewhere names, by where
    /// the body lives.
    names: HashMap<usize, Named>,
    /// What the last making made of each presence, in their order:
    /// as many as that reading held.
    rows: Vec<Row>,
    /// Which count of who goes by what the last making read
    /// ([`crate::link::usable::Known::named`]), none before any.
    count: Option<u64>,
}

impl Before {
    /// The addresses `body`, a presence of `session`, names, read
    /// from it only where no making held that very body before.
    pub(super) fn named(&mut self, session: &str, body: &Arc<Value>) -> Arc<[String]> {
        let place = Arc::as_ptr(body).addr();
        let named = self.names.entry(place).or_insert_with(|| Named {
            body: Arc::downgrade(body),
            names: addresses(session, body).into(),
        });
        Arc::clone(&named.names)
    }

    /// Begins a making of a reading of `most` presences, whose count
    /// of who goes by what is `named`: the rows the last making kept,
    /// to be walked beside it. None of them stands where that count
    /// has moved since, as a name another session came to go by is
    /// left off a stub whose own session said nothing new.
    pub(super) fn walk(&mut self, most: usize, named: u64) -> Walk {
        let counted = self.count.replace(named) == Some(named);
        Walk {
            was: std::mem::take(&mut self.rows),
            next: 0,
            rows: Vec::with_capacity(most),
            counted,
        }
    }

    /// Ends a making: keeps the rows `walk` made, and lets go of the
    /// names of each body nothing holds any more.
    pub(super) fn keep(&mut self, walk: Walk) {
        self.rows = walk.rows;
        (self.names).retain(|_, named| named.body.strong_count() > 0);
    }
}

/// One reading walked beside the rows kept of the one before it.
pub(super) struct Walk {
    /// The rows the making before kept, in its reading's order.
    was: Vec<Row>,
    /// The first of them no presence of this reading has met.
    next: usize,
    /// The rows of this making, one a presence met.
    rows: Vec<Row>,
    /// Whether who goes by what is counted as it was at that making.
    counted: bool,
}

impl Walk {
    /// Whether the row kept at `nth` is of the body `presence` says.
    fn holds(&self, nth: usize, presence: &Presence) -> bool {
        let row = self.was.get(nth);
        row.is_some_and(|row| std::ptr::eq(row.body.as_ptr(), Arc::as_ptr(&presence.body)))
    }

    /// The row kept of the very body `presence` says, the reading's
    /// next, with `after` the one that follows it; none where it said
    /// something new, came since, or who goes by what has moved. A
    /// store reads its presences in one order, so a session gone is
    /// stepped past where the row after it is this presence's, and one
    /// come takes no row where the next presence's is still to meet.
    pub(super) fn meets(&mut self, presence: &Presence, after: Option<&Presence>) -> Option<Row> {
        if !self.holds(self.next, presence) {
            if self.holds(self.next + 1, presence) {
                self.next += 1;
            } else {
                let came = after.is_some_and(|after| self.holds(self.next, after));
                self.next += usize::from(!came);
                return None;
            }
        }
        let row = self.was.get_mut(self.next).map(std::mem::take);
        self.next += 1;
        row.filter(|_| self.counted)
    }

    /// Keeps `row` as what this making made of the presence last met.
    pub(super) fn keeps(&mut self, row: Row) {
        self.rows.push(row);
    }
}
