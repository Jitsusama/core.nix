//! Whether a Btrfs disk is being moved: a balance, or a device added,
//! removed, replaced or resized, takes the disk's runs from where they
//! lie and writes them elsewhere. A count beside one reads a run where
//! it was and again where it went, so it counts it twice. The kernel
//! names the operation under way in the disk's `exclusive_operation`,
//! which a count looks at before it begins, as it goes and as it ends.
//! Its looks as it goes are only as frequent as its asks whether to
//! stop, so a move too brief for any of them is found by what it
//! leaves: every move goes through one tree of the disk, whose stamp a
//! count takes first, once the disk has committed what an earlier move
//! left pending, and compares at each look after and last.

use crate::counting::{Asked, Count};
use crate::places::Trees;
use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The operation a Btrfs disk's own line names, where one is under way.
/// None where the line says so or a balance is paused, which moves
/// nothing until it is taken up again.
#[must_use]
pub fn operation(said: &str) -> Option<&str> {
    match said.trim() {
        "none" | "balance paused" => None,
        // The kernel leaves none unnamed, so a count that can't tell waits.
        "" => Some("unnamed operation"),
        operation => Some(operation),
    }
}

/// The kernel's line in a Btrfs disk's sysfs folder.
const LINE: &str = "exclusive_operation";

/// What the kernel's `line` says is moving its disk, and `absent` where
/// the line isn't there. One that won't read is taken as an operation:
/// a count that can't tell waits.
fn said(line: &Path, absent: Option<&str>) -> Option<String> {
    match fs::read_to_string(line) {
        Ok(said) => operation(&said).map(str::to_owned),
        Err(error) if error.kind() == io::ErrorKind::NotFound => absent.map(str::to_owned),
        Err(error) => Some(format!("operation, which wouldn't read: {error}")),
    }
}

/// The operation moving the Btrfs disk `path` is on now, where one is:
/// what the guard asks before it begins a count. None for another kind
/// of disk, a path that isn't there, a disk that couldn't be asked or a
/// kernel before 5.10, which has no line: a count begun on any of those
/// refuses it for itself and says why.
#[must_use]
pub fn moving(path: &Path) -> Option<String> {
    let pool = crate::pool::btrfs_sysfs(path).ok()??;
    said(&pool.join(LINE), None)
}

/// How long a count leaves between two looks at its disk's line as it
/// goes, at the least.
const LOOKED_EVERY: Duration = Duration::from_millis(200);

/// A count's watch for an operation moving the disk it reads. Asked as
/// often as a count asks whether to stop, it looks at the kernel's line
/// no more than once in a while, and once it has seen an operation it
/// goes on saying so, since what was read beside one stays doubtful
/// after it ends.
pub struct Watch {
    line: PathBuf,
    every: Duration,
    clock: Box<dyn Fn() -> Instant>,
    looked: Cell<Instant>,
    seen: RefCell<Option<String>>,
}

impl Watch {
    /// Over the Btrfs disk whose sysfs folder is `pool`, looked at now.
    /// Fails where the kernel keeps no line there, as before Linux
    /// 5.10: a count on it couldn't tell.
    pub fn on(pool: &Path) -> io::Result<Watch> {
        let line = pool.join(LINE);
        if !line.try_exists()? {
            return Err(io::Error::other(
                "this kernel doesn't say what moves its disks, which Linux does from \
                 5.10, so a count couldn't tell whether its disk was moved",
            ));
        }
        Ok(Watch::over(line, LOOKED_EVERY))
    }

    /// Over the file `line`, looked at now and then no more than once
    /// in `every`.
    #[must_use]
    pub fn over(line: PathBuf, every: Duration) -> Watch {
        Watch::timed(line, every, Box::new(Instant::now))
    }

    /// As `over`, with the time read from `clock`: what a case hands a
    /// watch to prove how often it looks.
    #[must_use]
    pub fn timed(line: PathBuf, every: Duration, clock: Box<dyn Fn() -> Instant>) -> Watch {
        let watch = Watch {
            line,
            every,
            looked: Cell::new(clock()),
            clock,
            seen: RefCell::new(None),
        };
        watch.look();
        watch
    }

    fn look(&self) {
        self.looked.set((self.clock)());
        let mut seen = self.seen.borrow_mut();
        if seen.is_none() {
            // A line gone from under a watch is a disk taken away, or
            // a folder worked out wrong: either way it can't tell.
            *seen = said(&self.line, Some("operation, whose line is gone,"));
        }
    }

    /// Whether an operation has been seen moving the disk, looking again
    /// where the last look is old enough.
    pub fn seen(&self) -> bool {
        self.seen_or(&|| false)
    }

    /// As `seen`, asking `unseen` at each look that finds the line
    /// still: whether the disk was moved in a way its line no longer
    /// shows, which is then seen as a relocation no look met.
    pub fn seen_or(&self, unseen: &dyn Fn() -> bool) -> bool {
        let since = (self.clock)().saturating_duration_since(self.looked.get());
        if since >= self.every {
            self.look();
            let mut seen = self.seen.borrow_mut();
            if seen.is_none() && unseen() {
                *seen = Some(UNSEEN.to_owned());
            }
        }
        self.seen.borrow().is_some()
    }

    /// The operation seen at any look, this last one among them: asked
    /// as a count ends, before anything of it is kept.
    pub fn ended(&self) -> Option<String> {
        self.look();
        self.seen.borrow().clone()
    }
}

/// What a watch names a move it found by the stamp alone.
const UNSEEN: &str = "relocation, which no look met,";

/// Counts the filesystem `trees` reads as `crate::counting::count`
/// does, with `watch` over its disk: busy where an operation was moving
/// the disk as the count began, went or ended, or where the disk was
/// moved beside it unseen, and nothing is then tallied. The subvolumes
/// read by then are kept, under the stamps they had as the count began,
/// so each is read again if what moved was its.
pub fn watched<T: Trees>(trees: &T, asked: &Asked, watch: &Watch) -> io::Result<Option<Count>> {
    // A disk under an operation is left as it is: a commit asked for
    // beside a balance would only wait on it.
    if let Some(operation) = watch.ended() {
        return Err(moved(&operation));
    }
    // Asked before the disk is made to write for a count that is to
    // read nothing.
    if (asked.stop)() {
        return Ok(None);
    }
    // Committed before the stamp is taken: a relocation over by now
    // left its last change to the tree of moves for the next commit,
    // and that commit landing beside this count would read as a move
    // under it.
    trees.settle()?;
    // Taken before the line is looked at: an operation under way at
    // the look is seen by it, and one that begins after it makes
    // another stamp before it moves a run.
    let before = trees.moves()?;
    if let Some(operation) = watch.ended() {
        return Err(moved(&operation));
    }
    // Compared at each look as it goes too, so a count moved under
    // unseen ends within a look of the stamp changing rather than
    // reading on to its end for nothing. A stamp that won't read is
    // left to the compare as the count ends, which fails saying why.
    let restamped = || trees.moves().is_ok_and(|stamp| stamp != before);
    let stopped = || (asked.stop)() || watch.seen_or(&restamped);
    let looking = Asked {
        classes: asked.classes,
        marks: asked.marks.clone(),
        declared: asked.declared,
        folder: asked.folder,
        stop: &stopped,
    };
    let counted = crate::counting::count(trees, &looking);
    // Asked before a failure is looked at: a count moved under may fail
    // of that alone.
    if let Some(operation) = watch.ended() {
        return Err(moved(&operation));
    }
    if trees.moves()? != before {
        return Err(moved(UNSEEN));
    }
    counted
}

/// The failure a count ends with for `operation` moving its disk.
#[must_use]
pub fn moved(operation: &str) -> io::Error {
    let said = format!("the disk's {operation} moves what a count reads");
    io::Error::new(io::ErrorKind::ResourceBusy, said)
}
