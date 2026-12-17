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

use super::{Book, Named, Naming, Starters, Starts};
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
    named: Mutex<Option<(Stamps, Named)>>,
}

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
        kept_or(&self.read.starters, book.stamps(), || starters_read(book))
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
}

/// Who started each hold, as the lines of `book` say now.
fn starters_read(book: &Book) -> Starters {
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
        };
        named.insert((machine.clone(), held.clone()), naming);
    }
    Named(Arc::new(named))
}
