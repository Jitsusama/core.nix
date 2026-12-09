//! Whether a Btrfs disk is being moved: a balance, or a device added,
//! removed, replaced or resized, takes the disk's runs from where they
//! lie and writes them elsewhere. A count beside one reads a run where
//! it was and again where it went, so it counts it twice. The kernel
//! names the operation under way in the disk's `exclusive_operation`,
//! and a count asks it before it begins, as it goes and as it ends.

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

/// What the kernel's `line` says is moving its disk. A line that isn't
/// there names nothing, since a kernel before 5.10 has none and neither
/// has a disk taken away. One that won't read is taken as an operation:
/// a count that can't tell waits.
fn said(line: &Path) -> Option<String> {
    match fs::read_to_string(line) {
        Ok(said) => operation(&said).map(str::to_owned),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => Some(format!("operation, which wouldn't read: {error}")),
    }
}

/// The kernel's line for the Btrfs disk `path` is on: none for another
/// kind of disk, or a path that isn't there, which a count refuses for
/// itself.
fn line(path: &Path) -> Option<PathBuf> {
    let pool = crate::pool::btrfs_sysfs(path).ok()??;
    Some(pool.join("exclusive_operation"))
}

/// The operation moving the Btrfs disk `path` is on now, where one is.
#[must_use]
pub fn moving(path: &Path) -> Option<String> {
    said(&line(path)?)
}

/// How often a count looks at its disk's line as it goes.
const LOOKED_EVERY: Duration = Duration::from_millis(200);

/// A count's watch for an operation moving the disk it reads. Asked as
/// often as a count asks whether to stop, it looks at the kernel's line
/// no more than once in a while, and once it has seen an operation it
/// goes on saying so, since what was read beside one stays doubtful
/// after it ends.
pub struct Watch {
    line: Option<PathBuf>,
    every: Duration,
    looked: Cell<Instant>,
    seen: RefCell<Option<String>>,
}

impl Watch {
    /// Over the disk `path` is on, looked at now.
    #[must_use]
    pub fn on(path: &Path) -> Watch {
        Watch::over(line(path), LOOKED_EVERY)
    }

    /// Over the file `line`, looked at now and then no more than once
    /// in `every`.
    #[must_use]
    pub fn over(line: Option<PathBuf>, every: Duration) -> Watch {
        let watch = Watch {
            line,
            every,
            looked: Cell::new(Instant::now()),
            seen: RefCell::new(None),
        };
        watch.look();
        watch
    }

    fn look(&self) {
        self.looked.set(Instant::now());
        let mut seen = self.seen.borrow_mut();
        if seen.is_none() {
            *seen = self.line.as_deref().and_then(said);
        }
    }

    /// Whether an operation has been seen moving the disk, looking again
    /// where the last look is old enough.
    pub fn seen(&self) -> bool {
        if self.looked.get().elapsed() >= self.every {
            self.look();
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

/// The failure a count ends with for `operation` moving its disk.
#[must_use]
pub fn moved(operation: &str) -> io::Error {
    let said = format!("the disk's {operation} moves what a count reads");
    io::Error::new(io::ErrorKind::ResourceBusy, said)
}
