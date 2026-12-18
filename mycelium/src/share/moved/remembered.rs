//! What a state's marks said as a look last asked the disk of them,
//! remembered with the table that hears them move, so a look that
//! asks again is answered from memory.
//!
//! A link's whole look asks who was given what a hypha at a time,
//! and each ask went to the disk though the table had heard no mark
//! move: of a node with 37 links, half of what its whole looks cost.
//! So what an ask found is kept here, one keeping a table and so
//! one for every link of a state, and an ask is answered from it
//! while the table can say what moved since it was kept: a gift
//! moved forgets that machine's gifts, a ledger moved what is kept
//! of that hypha's, and anything else all of it. Where the table
//! can't say, as its watch doesn't hear every folder, more moved
//! than it keeps or a folder was made and the watch is not asked
//! for it yet, nothing is remembered and the disk answers, as it
//! always did.
//!
//! Only a look is answered so ([`Looking`]): whatever else asks of
//! a mark, as a person's command or a word heard, asks the disk. A
//! look that hears of a change a moment late says it a look later,
//! as one that began a moment sooner would. And what this process
//! itself writes holding the gifts is heard by no wait: while one
//! holds them nothing is remembered, and what was is forgotten as
//! it lets them go ([`writing`]), or as a look that writes marks
//! holding nothing says it did ([`wrote`]).
//!
//! A look asks for each hypha's ledger too, and each ask went to
//! the disk for the stamps of its whole, of its lines and of the
//! node's journal, to find that the copy this process keeps as
//! read still stood: a third of what a whole look asked of the disk
//! once the marks were remembered. So which hyphae's ledgers the
//! disk was found to hold as this process keeps them is remembered
//! here, and forgotten by hypha as the table hears a ledger's file
//! or a line of the journal move. No ledger is kept here: what this
//! process keeps as read answers, which each keep of its own writes
//! at once. The disk is asked of a ledger holding no memory
//! ([`recalled_apart`]), since a whole may take long to read and
//! links that ask beside don't wait for it.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use super::{Moved, What, Whole};
use crate::store::folders::plain::Named;

/// What this process writes of one state's gifts, counted.
#[derive(Default)]
pub(super) struct Writes {
    /// How many hold the gifts now ([`writing`]).
    writing: AtomicUsize,
    /// How many have let them go, or wrote holding nothing, in all.
    written: AtomicU64,
}

/// What is counted so of each state, by its folder: one, for a node.
static WRITES: LazyLock<Mutex<HashMap<PathBuf, Arc<Writes>>>> = LazyLock::new(Mutex::default);

/// What this process writes of the gifts of the state `state`,
/// counted: the one count for its tables and for all that write.
pub(super) fn writes_of(state: &Path) -> Arc<Writes> {
    let mut writes = WRITES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(of) = writes.get(state) {
        return Arc::clone(of);
    }
    // The counts of states nothing holds any longer go as one is added.
    writes.retain(|_, of| Arc::strong_count(of) > 1);
    Arc::clone(writes.entry(state.to_owned()).or_default())
}

thread_local! {
    /// The table of the look this thread makes now ([`Looking`]).
    static TABLE: RefCell<Option<Arc<Moved>>> = const { RefCell::new(None) };
}

/// A look made on this thread, until this drops: what it asks of
/// the marks may be answered from what its table remembers.
pub(in crate::share) struct Looking(Option<Arc<Moved>>);

impl Moved {
    /// Has the thread that calls it look by this table until what
    /// is answered drops.
    #[must_use]
    pub(in crate::share) fn looking(self: &Arc<Self>) -> Looking {
        Looking(TABLE.replace(Some(Arc::clone(self))))
    }
}

impl Drop for Looking {
    fn drop(&mut self) {
        TABLE.set(self.0.take());
    }
}

/// One in this process that holds a state's gifts ([`writing`]).
pub(in crate::share) struct Writing(Arc<Writes>);

/// Counts one more in this process as holding the gifts of the
/// state `state`, until what is answered says it
/// [`Writing::written`]: every look of that state asks the disk of
/// each mark meanwhile.
pub(in crate::share) fn writing(state: &Path) -> Writing {
    let writes = writes_of(state);
    writes.writing.fetch_add(1, Ordering::SeqCst);
    Writing(writes)
}

impl Writing {
    /// Counts this one as having let the gifts go, which it says
    /// once: each table of the state forgets what it remembers at
    /// the next ask.
    pub(in crate::share) fn written(&self) {
        // Counted as written before it is counted out, so a look
        // that finds nobody writing finds this one's writing told.
        self.0.written.fetch_add(1, Ordering::SeqCst);
        self.0.writing.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Says that this process wrote marks of the state `state` just
/// now holding nothing, as a look that takes an ended hypha back
/// from every machine does: each table of the state forgets what
/// it remembers at the next ask, where the watch would tell of it
/// a moment after.
pub(in crate::share) fn wrote(state: &Path) {
    writes_of(state).written.fetch_add(1, Ordering::SeqCst);
}

/// What a mark of a gift held: none where no mark was there.
#[derive(Clone)]
pub(in crate::share) struct Held(pub(in crate::share) Option<Vec<u8>>);

/// What one machine's marks of its gifts said.
#[derive(Default)]
struct Given {
    /// The names in its folder, where they were listed whole.
    named: Option<Arc<Named>>,
    /// Whether the mark of each hypha asked of stands.
    stands: HashMap<String, bool>,
    /// What the mark of each hypha asked of holds.
    holds: HashMap<String, Held>,
}

/// What a state's marks said as a look last asked the disk of them.
#[derive(Default)]
pub(in crate::share) struct Marks {
    /// Where the table stood as this was last held against it.
    at: u64,
    /// How many in this process had let the gifts go by then.
    written: u64,
    /// What each machine's gifts said, by its name.
    given: HashMap<String, Given>,
    /// The machines that have a folder of gifts.
    machines: Option<Arc<Named>>,
    /// Who was given what, every machine's marks in one table,
    /// where a look made it ([`Whole`]).
    whole: Option<Arc<Whole>>,
    /// How many gifts were told to have moved since all was last
    /// forgotten: what a table of them all is kept by
    /// ([`Asking::keep_gifts`]).
    gifts: u64,
    /// The marks of hyphae workers began that were found standing.
    begun: HashSet<PathBuf>,
    /// Whether a person's stop of each hypha asked of is marked.
    stopped: HashMap<String, bool>,
    /// The hyphae whose ledger the disk was found to hold as this
    /// process keeps it as read, one that isn't there among them.
    ledgers: HashSet<String>,
    /// How many times all that was remembered was forgotten.
    forgotten: u64,
}

impl Marks {
    /// Whether what is remembered may answer now, with all the
    /// table says moved since forgotten. Where the table can't say
    /// what moved, or one in this process holds the gifts, nothing
    /// may and nothing is remembered on.
    fn stands(&mut self, table: &Moved) -> bool {
        let writing = table.writes.writing.load(Ordering::SeqCst) != 0;
        let written = table.writes.written.load(Ordering::SeqCst);
        let heard = table.heard_since(self.at).filter(|_| !writing);
        let Some((moved, at)) = heard else {
            self.forget(table.count(), written);
            return false;
        };
        if written != self.written {
            self.forget(at, written);
        }
        for what in moved {
            match what {
                // Every name that reads as the one heard, since a
                // disk that folds letters keeps one folder for all.
                What::Gift(machine) => {
                    let heard = |name: &String| name.eq_ignore_ascii_case(&machine);
                    self.given.retain(|name, _| !heard(name));
                    self.machines = None;
                    self.whole = None;
                    self.gifts += 1;
                }
                What::Ledger(hypha) => {
                    self.stopped.remove(&hypha);
                    self.ledgers.remove(&hypha);
                }
                What::Anything => self.forget(at, written),
            }
        }
        self.at = at;
        true
    }

    /// Forgets all that is remembered, as of the table's count `at`
    /// and of `written` in this process having let the gifts go.
    fn forget(&mut self, at: u64, written: u64) {
        *self = Self {
            at,
            written,
            forgotten: self.forgotten + 1,
            ..Self::default()
        };
    }

    /// The names in `machine`'s folder of gifts, where remembered.
    pub(in crate::share) fn named(&self, machine: &str) -> Option<Arc<Named>> {
        self.given.get(machine)?.named.clone()
    }

    /// Remembers `named` as the names in `machine`'s folder of gifts.
    pub(in crate::share) fn keep_named(&mut self, machine: &str, named: Arc<Named>) {
        self.of(machine).named = Some(named);
    }

    /// Whether `machine`'s mark of `hypha` stands, where remembered:
    /// one its folder's names, listed whole, don't hold stands not.
    pub(in crate::share) fn gift_stands(&self, machine: &str, hypha: &str) -> Option<bool> {
        let given = self.given.get(machine)?;
        let unnamed = |named: &Arc<Named>| !named.names.contains(OsStr::new(hypha));
        if given.named.as_ref().is_some_and(unnamed) {
            return Some(false);
        }
        given.stands.get(hypha).copied()
    }

    /// Remembers whether `machine`'s mark of `hypha` `stands`.
    pub(in crate::share) fn keep_gift_stands(&mut self, machine: &str, hypha: &str, stands: bool) {
        self.of(machine).stands.insert(hypha.to_owned(), stands);
    }

    /// What `machine`'s mark of `hypha` holds, where remembered.
    pub(in crate::share) fn gift_holds(&self, machine: &str, hypha: &str) -> Option<Held> {
        self.given.get(machine)?.holds.get(hypha).cloned()
    }

    /// Remembers what `machine`'s mark of `hypha` `holds`.
    pub(in crate::share) fn keep_gift_holds(&mut self, machine: &str, hypha: &str, holds: Held) {
        self.of(machine).holds.insert(hypha.to_owned(), holds);
    }

    /// The machines that have a folder of gifts, where remembered.
    pub(in crate::share) fn machines(&self) -> Option<Arc<Named>> {
        self.machines.clone()
    }

    /// Remembers `named` as the machines with a folder of gifts.
    pub(in crate::share) fn keep_machines(&mut self, named: Arc<Named>) {
        self.machines = Some(named);
    }

    /// Who was given what, whole, where remembered: forgotten as
    /// any machine's gift is heard to move.
    pub(in crate::share) fn whole(&self) -> Option<Arc<Whole>> {
        self.whole.clone()
    }

    /// Remembers `whole` as who was given what.
    pub(in crate::share) fn keep_whole(&mut self, whole: Arc<Whole>) {
        self.whole = Some(whole);
    }

    /// Whether the mark at `mark`, of a hypha a worker began, is
    /// remembered standing: one found not there is never kept, so
    /// none is read as missing by this.
    pub(in crate::share) fn began(&self, mark: &Path) -> Option<()> {
        self.begun.contains(mark).then_some(())
    }

    /// Remembers that the mark at `mark` stands.
    pub(in crate::share) fn keep_began(&mut self, mark: &Path) {
        self.begun.insert(mark.to_owned());
    }

    /// Whether a person's stop of `hypha` is marked, where remembered.
    pub(in crate::share) fn stopped(&self, hypha: &str) -> Option<bool> {
        self.stopped.get(hypha).copied()
    }

    /// Remembers whether a person's stop of `hypha` is `marked`.
    pub(in crate::share) fn keep_stopped(&mut self, hypha: &str, marked: bool) {
        self.stopped.insert(hypha.to_owned(), marked);
    }

    /// Whether the disk was found to hold `hypha`'s ledger as this
    /// process keeps it as read, and nothing of it moved since.
    pub(in crate::share) fn ledger_stands(&self, hypha: &str) -> Option<()> {
        self.ledgers.contains(hypha).then_some(())
    }

    /// Remembers that the disk holds `hypha`'s ledger as this
    /// process keeps it as read.
    pub(in crate::share) fn keep_ledger(&mut self, hypha: &str) {
        self.ledgers.insert(hypha.to_owned());
    }

    /// What is remembered of `machine`'s gifts, to add to.
    fn of(&mut self, machine: &str) -> &mut Given {
        self.given.entry(machine.to_owned()).or_default()
    }
}

/// What a look on this thread is answered of a mark of the state
/// `state`: what `kept` finds remembered, and else what `read`
/// reads of the disk, which `keep` then remembers. None where
/// nothing may be answered from memory, as no look is made on this
/// thread, its table is another state's or can't say what moved,
/// or `read` found nothing to keep: its caller then asks the disk
/// as it always did. The memory is held while the disk is read, so
/// links that ask beside wait and take that reading.
pub(in crate::share) fn recalled<T: Clone>(
    state: &Path,
    kept: impl FnOnce(&Marks) -> Option<T>,
    read: impl FnOnce() -> Option<T>,
    keep: impl FnOnce(&mut Marks, T),
) -> Option<T> {
    let table = TABLE.with_borrow(Clone::clone)?;
    if table.told.state[0] != state {
        return None;
    }
    let mut marks = table.marks.lock().unwrap_or_else(PoisonError::into_inner);
    if !marks.stands(&table) {
        return None;
    }
    if let Some(found) = kept(&marks) {
        return Some(found);
    }
    let found = read()?;
    keep(&mut marks, found.clone());
    Some(found)
}

/// What a look on this thread is answered from memory of the state
/// `state`, or how it is to ask the disk.
pub(in crate::share) enum Recalled<T> {
    /// What was found remembered.
    Kept(T),
    /// Nothing was: the disk is asked, and what it answers may be
    /// remembered ([`Asking::keep`]).
    Asked(Asking),
    /// Nothing may be answered from memory nor remembered: the disk
    /// is asked as it always was.
    Disk,
}

/// An ask of the disk that a look makes holding no memory, for what
/// may take long to read: where its table's memory stood as the ask
/// began.
pub(in crate::share) struct Asking {
    /// The table of the look that asks.
    table: Arc<Moved>,
    /// Where the table stood as its memory was last held against it.
    at: u64,
    /// How many times all it remembered was forgotten by then.
    forgotten: u64,
    /// How many gifts it was told had moved by then, since that.
    gifts: u64,
}

/// What a look on this thread is answered of the state `state` as
/// [`recalled`] answers it, but with the disk asked by its caller
/// once the memory is let go: what `kept` finds remembered, else
/// the ask to keep the disk's answer by, and where nothing may be
/// answered from memory, that the disk is asked as it always was.
pub(in crate::share) fn recalled_apart<T>(
    state: &Path,
    kept: impl FnOnce(&Marks) -> Option<T>,
) -> Recalled<T> {
    let table = TABLE.with_borrow(Clone::clone);
    let Some(table) = table.filter(|table| table.told.state[0] == state) else {
        return Recalled::Disk;
    };
    let mut marks = table.marks.lock().unwrap_or_else(PoisonError::into_inner);
    if !marks.stands(&table) {
        return Recalled::Disk;
    }
    if let Some(found) = kept(&marks) {
        return Recalled::Kept(found);
    }
    let (at, forgotten, gifts) = (marks.at, marks.forgotten, marks.gifts);
    drop(marks);
    Recalled::Asked(Asking {
        table,
        at,
        forgotten,
        gifts,
    })
}

impl Asking {
    /// Has `keep` remember what the disk answered this ask, unless
    /// the memory was told of something that moved, or forgot all
    /// it held, since the ask began: what moved may be what was
    /// asked of, read before it moved. What the table hears from
    /// the ask's beginning on and has yet to tell the memory
    /// forgets it at the next ask.
    pub(in crate::share) fn keep(self, keep: impl FnOnce(&mut Marks)) {
        let marks = self.table.marks.lock();
        let mut marks = marks.unwrap_or_else(PoisonError::into_inner);
        if (marks.at, marks.forgotten) == (self.at, self.forgotten) {
            keep(&mut marks);
        }
    }

    /// Has `keep` remember what the disk answered this ask of
    /// who was given what, unless the memory was told of a gift
    /// that moved, or forgot all it held, since the ask began.
    /// Anything else that moved meanwhile, as a ledger does many
    /// times a second, is nothing such an ask read, and an ask of
    /// every mark is long enough to be told of one each time.
    pub(in crate::share) fn keep_gifts(self, keep: impl FnOnce(&mut Marks)) {
        let marks = self.table.marks.lock();
        let mut marks = marks.unwrap_or_else(PoisonError::into_inner);
        if (marks.gifts, marks.forgotten) == (self.gifts, self.forgotten) {
            keep(&mut marks);
        }
    }
}
