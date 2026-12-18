//! Who started each hold the book's lines landed as, and what the
//! newest start of each named of it, read from the lines once and
//! kept until a line may have changed.
//!
//! A node asks both of its book at every judgement of its sessions
//! and each time it makes its cells for their forages, several times
//! a second at rest, and each asking read every line the book holds,
//! thousands of them, into a map of its own: on a laptop at rest the
//! two readings stood in 169 of the 5,843 samples a minute's profile
//! took of its node, while its book stood unchanged for minutes.
//!
//! What stands or falls with a line is told by construction, not by
//! a list of the places that change one. The book holds its lines,
//! within its bound and past it, each in a [`Stamped`], which takes
//! a stamp no other is given every time it is borrowed to be
//! changed; a map read at one pair of stamps is handed out again
//! while both stand. So a place that comes to change a line drops
//! what was read without knowing of it. A borrow to change that
//! changes nothing drops it too, so the places a judgement tells
//! the book what it found borrow a line to change only where one
//! changes.

use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::{Book, Named, Naming, Said, Starters, Starts};
use crate::wire::By;

/// The stamp the next borrow to change takes. One counter for every
/// [`Stamped`] this process holds, so two that bear one stamp hold
/// the same lines whichever book they are of: lines made empty bear
/// none, a copy bears its original's with its lines, and nothing
/// else changes lines but a borrow, which takes a stamp of its own.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// The book's lines, with the stamp of the last borrow that could
/// change them.
#[derive(Debug, Clone, Default)]
pub(super) struct Stamped<T> {
    lines: T,
    stamp: u64,
}

impl<T> Deref for Stamped<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.lines
    }
}

impl<T> DerefMut for Stamped<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.stamp = NEXT.fetch_add(1, Ordering::Relaxed);
        &mut self.lines
    }
}

/// The stamps of the book's lines within its bound and of those past
/// it.
type Stamps = (u64, u64);

/// What was last read of the book's lines, each with the stamps the
/// lines bore as it was read.
#[derive(Debug, Default)]
pub(super) struct Read {
    starters: Mutex<Option<(Stamps, Starters)>>,
    said: Mutex<Option<(Stamps, Said)>>,
    named: Mutex<Option<(Stamps, Named)>>,
    began: Mutex<Option<(Stamps, Begun)>>,
}

/// Each hold the book's newest lines name a cell as beginning, the
/// cell first, then the hold's machine and its id, newest first
/// ([`Starts::begun`]).
type Begun = Arc<[(String, String, String)]>;

/// What `kept` holds where it was read of lines that bore `stamps`,
/// else what `read` reads now, kept in its place.
fn kept_or<T: Clone>(
    kept: &Mutex<Option<(Stamps, T)>>,
    stamps: Stamps,
    read: impl FnOnce() -> T,
) -> T {
    let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
    match &*kept {
        Some((at, read)) if *at == stamps => read.clone(),
        _ => {
            let read = read();
            *kept = Some((stamps, read.clone()));
            read
        }
    }
}

impl Book {
    /// The stamps its lines bear now.
    fn stamps(&self) -> Stamps {
        (self.kept.stamp, self.past.kept.stamp)
    }
}

impl Starts {
    /// The cell that started each session this node started for one, as
    /// its book says, by the machine and held id it landed as: the newest
    /// line for each, read under one hold of the book, so a node judging
    /// every session holds back no start while it does; and read once
    /// for as long as no line may have changed.
    #[must_use]
    pub fn starters(&self) -> Starters {
        self.starters_held(&self.lock())
    }

    /// [`Self::starters`] of this book where `book` is the hold of it
    /// the asker has already, which reads more of it under that one
    /// hold.
    pub(super) fn starters_held(&self, book: &Book) -> Starters {
        kept_or(&self.read.starters, book.stamps(), || {
            starters_read(book, false)
        })
    }

    /// Who this node says started each hold its book keeps: the
    /// starter [`Self::starters`] names, and of a hold they name
    /// none of, the cell its newest line keeps as asking a start
    /// relayed here ([`super::Kept::relayed_for`]). A start relayed
    /// is counted toward its starter only where it was asked, so
    /// the machine it landed on named none, and each machine but
    /// the asker's read a lane a cell started as nobody's. Read as
    /// [`Self::starters`] are, once for as long as no line may have
    /// changed, for the listing, a link's end and the line of a
    /// carry, which keeps that cell as the starter its session
    /// leaves with, so the start that lands the session, there or
    /// back here, names the cell in the book it lands in. No hold
    /// is ended, brought back, counted or told of by this reading
    /// itself.
    #[must_use]
    pub fn said(&self) -> Said {
        let book = self.lock();
        kept_or(&self.read.said, book.stamps(), || {
            Said(starters_read(&book, true))
        })
    }

    /// What each session this node started was named, as its book says,
    /// by the machine and held id it landed as: the newest line for
    /// each, as [`Self::starters`] reads them, so a start again under the
    /// same hold that names no title leaves it its window's name.
    #[must_use]
    pub fn named(&self) -> Named {
        let book = self.lock();
        kept_or(&self.read.named, book.stamps(), || named_read(&book))
    }

    /// Each hold the book names a cell as beginning, the cell first,
    /// then the hold's machine and its id, newest first by when the
    /// hold's newest line was kept: the cell the book names its
    /// starter ([`Self::starters`]), which is the cell this node
    /// counted the start toward at its own socket, or the cell the
    /// line of a carry kept as the starter its session left with,
    /// and never one a line only keeps as asking a start relayed
    /// here. Read once for as long as no line may have changed, as
    /// the starters are.
    ///
    /// What it gives: what a node says of the holds a cell of its
    /// machine began on other machines
    /// ([`crate::wire::Request::StartedOn`]) is its own book's word.
    /// Nothing is ended, reopened or counted by it.
    #[must_use]
    pub fn begun(&self) -> Begun {
        let book = self.lock();
        let starters = self.starters_held(&book);
        kept_or(&self.read.began, book.stamps(), || {
            begun_read(&book, &starters)
        })
    }
}

/// Which cell began each hold, as the lines of `book` and the
/// `starters` read of them say now, newest first.
fn begun_read(book: &Book, starters: &Starters) -> Begun {
    let mut newest = BTreeMap::new();
    for one in book.lines() {
        if let (Some(machine), Some(held)) = (&one.machine, &one.held) {
            newest.insert((machine, held), one.at);
        }
    }
    let mut begun: Vec<_> = (newest.into_iter())
        .filter_map(|((machine, held), at)| {
            let cell = starters.of(machine, held)?;
            Some((at, cell.to_owned(), machine.clone(), held.clone()))
        })
        .collect();
    begun.sort_by_key(|one| std::cmp::Reverse(one.0));
    let holds = begun.into_iter();
    holds
        .map(|(_, cell, machine, held)| (cell, machine, held))
        .collect()
}

/// Who started each hold, as the lines of `book` say now; where
/// `relayed`, a line that names no starter names the cell it keeps
/// as asking a start relayed here ([`super::Kept::relayed_for`]).
fn starters_read(book: &Book, relayed: bool) -> Starters {
    let mut starters = BTreeMap::new();
    for one in book.lines() {
        let (Some(machine), Some(held)) = (&one.machine, &one.held) else {
            continue;
        };
        let landed = (machine.clone(), held.clone());
        // Only an agent's start names its starter, so no cell ends a
        // start booked as the person's, whatever its line says of
        // who asked. A carry's arrival names the cell its line keeps
        // as its session's starter where it left: alone where the
        // start is the person's, and before the cell that asked it
        // where an agent's, which gains no end by carrying. So
        // does the node's own resume of a session whose carry
        // failed, where that carry's line keeps one. Where the
        // carry's line keeps none, either start's line says so
        // and names nobody, whichever cell it counts toward,
        // and so takes away what an older line named for the
        // same machine and hold. So does the line of an agent's
        // start shaped as the arrival of a session this node
        // carried that matched no carry it kept.
        let left = one.left_started_by.as_ref();
        let starter = match one.by {
            By::Agent(_) => left.or(one.started_by.as_ref()),
            By::Person => left,
        };
        let starter = starter.filter(|_| !one.says_no_starter());
        let starter = starter.or_else(|| one.relayed_for().filter(|_| relayed));
        match starter {
            Some(by) => starters.insert(landed, by.clone()),
            None => starters.remove(&landed),
        };
    }
    Starters(Arc::new(starters))
}

/// What the newest start of each hold named of it, as the lines of
/// `book` say now.
fn named_read(book: &Book) -> Named {
    let mut named = BTreeMap::new();
    for one in book.lines() {
        let (Some(machine), Some(held)) = (&one.machine, &one.held) else {
            continue;
        };
        // The quest a line keeps is the asking cell's, which a
        // carry's arrival names the starter only where it is the
        // cell its session left with, and which a line that says
        // its session left with no starter, or that its arrival
        // matched no carry, names nobody's.
        let left = one.left_started_by.as_ref();
        let asked =
            left.is_none_or(|left| Some(left) == one.started_by.as_ref()) && !one.says_no_starter();
        let naming = Naming {
            title: one.title.clone(),
            owner: one.owner.clone(),
            quest: one.quest.clone().filter(|_| asked),
            made_by: one.made_by.clone(),
            asked_by: one.asked_by(),
            rehearsal: one.rehearsal.said(),
        };
        named.insert((machine.clone(), held.clone()), naming);
    }
    Named(Arc::new(named))
}
