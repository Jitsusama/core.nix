//! The record a holder keeps beside its socket: what it holds, the
//! terminals joined to it, what their viewers draw and the windows
//! they said they are, written whole again at each change and taken
//! away as the holder ends; with it goes the mark of a claim on the
//! hold ([`super::claimed`]), which says nothing of a hold that is
//! over, and one left from before the record's first writing.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::super::Held;
use super::super::outcome::Counted;
use super::claimed::CLAIMED;
use super::frozen::Freezing;
use crate::record::Window;

/// The record beside a holder's socket, written again as windows join and
/// leave, and taken away once the holder ends or is dropped.
pub(super) struct Record {
    pub(super) path: PathBuf,
    pub(super) staged: PathBuf,
    /// The holder's freezing of its program, kept with the record
    /// that names what is frozen and answers a claim, so a frozen
    /// program is ended before either says it is not.
    pub(super) freezing: Freezing,
    kept: Mutex<Kept>,
}

/// What the record says, and each joined window by its terminal's key.
pub(super) struct Kept {
    pub(super) held: Held,
    windows: Vec<(u64, Window)>,
    /// Each terminal joined now by its key, the one joined longest
    /// first, with the names it said its viewer draws. The record's
    /// count is how many these are, so the two can't come apart.
    sat: Vec<(u64, Vec<String>)>,
    next: u64,
    ended: bool,
    /// Whether a change couldn't be written and none has been written
    /// whole since, so the file says what an earlier one did.
    stale: bool,
    /// The journal's line of the start that last failed, where no
    /// start has succeeded since: never written, kept so that line
    /// is said once and not at every wake that fails the same way.
    unstarted: Option<String>,
    /// The run whose claim the holder answers, while its program is
    /// parked under that run's mark ([`super::claimed`]).
    claimed: Option<String>,
}

impl Kept {
    /// How many terminals are joined now.
    fn joined(&self) -> u32 {
        u32::try_from(self.sat.len()).unwrap_or(u32::MAX)
    }
}

/// What the log says as a record is first left unwritten. `id` is
/// escaped, as `holder --id` takes any words.
fn unwritten_line(id: &str, error: &io::Error) -> String {
    let id = id.as_bytes().escape_ascii();
    format!(
        "mycelium: {id}'s record couldn't be written, so it may say what it last \
         did until a change is written: {error}"
    )
}

/// What the log says once a record left unwritten is written whole.
fn rewritten_line(id: &str) -> String {
    let id = id.as_bytes().escape_ascii();
    format!("mycelium: {id}'s record is written again, whole")
}

/// The names every terminal in `sat` said its viewer draws, in the
/// order the one joined longest said them: none where one of them
/// said none, or where none is joined. So whoever draws for a held
/// session leaves out only what every window on it draws itself.
fn said_by_all(sat: &[(u64, Vec<String>)]) -> Vec<String> {
    let Some(((_, longest), rest)) = sat.split_first() else {
        return Vec::new();
    };
    let by_all = |name: &&String| rest.iter().all(|(_, said)| said.contains(*name));
    longest.iter().filter(by_all).cloned().collect()
}

impl Record {
    pub(super) fn write(dir: &Path, held: &Held) -> io::Result<Self> {
        let path = dir.join(format!("{}.json", held.id));
        let record = Self {
            freezing: Freezing::beside(&path, &held.id),
            path,
            staged: dir.join(format!(".{}.json.tmp", held.id)),
            kept: Mutex::new(Kept {
                held: held.clone(),
                windows: Vec::new(),
                sat: Vec::new(),
                next: 0,
                ended: false,
                stale: false,
                unstarted: None,
                claimed: None,
            }),
        };
        // A mark laid before this record was written claims an
        // earlier hold as this id, never this one: a node claims only
        // a hold whose record it has read.
        let _ = fs::remove_file(record.path.with_extension(CLAIMED));
        record.save(&record.kept())?;
        Ok(record)
    }

    pub(super) fn kept(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the record whole, through a staged file renamed into place,
    /// unless the holder has ended.
    fn save(&self, kept: &Kept) -> io::Result<()> {
        if kept.ended {
            return Ok(());
        }
        let held = Held {
            windows: kept
                .windows
                .iter()
                .map(|(_, window)| window.clone())
                .collect(),
            ..kept.held.clone()
        };
        let claimed = kept.claimed.as_deref();
        let freezing = (self.freezing.can(), self.freezing.pid());
        let viewers = said_by_all(&kept.sat);
        let written = super::super::passed::record(&held, &viewers, claimed, freezing);
        fs::write(&self.staged, written.map_err(io::Error::other)?)?;
        fs::rename(&self.staged, &self.path)
    }

    /// Makes `change` to what the record says and writes it whole
    /// ([`Self::writes`]), saying on the log what that has to say only
    /// once the record is let go, so the record isn't held while the
    /// log is written. The lines keep the order of the changes, as a
    /// holder's tasks share one thread and nothing here waits between
    /// letting go and saying.
    pub(super) fn changes(&self, change: impl FnOnce(&mut Kept)) {
        let line = {
            let mut kept = self.kept();
            change(&mut kept);
            self.writes(&mut kept)
        };
        if let Some(line) = line {
            crate::lines::say(&line);
        }
    }

    /// Writes the record whole after a change, answering the line the
    /// log is owed. One that can't be written keeps what it said
    /// before, and the next change writes it whole again: the log says
    /// when the file is first left behind, as what it says may then be
    /// wrong, and when a change is written again. A hold that has
    /// ended writes its record no more, so nothing is written or said
    /// of it. Only a holder with a log says either
    /// line: one a node started, or one in the scope kept apart for a
    /// node's holds. A person's own `mycelium hold` has none.
    fn writes(&self, kept: &mut Kept) -> Option<String> {
        if kept.ended {
            return None;
        }
        match (self.save(kept), kept.stale) {
            (Err(error), false) => {
                kept.stale = true;
                Some(unwritten_line(&kept.held.id, &error))
            }
            (Ok(()), true) => {
                kept.stale = false;
                Some(rewritten_line(&kept.held.id))
            }
            (Err(_), true) | (Ok(()), false) => None,
        }
    }

    /// Adds a joined terminal's window, the latest, answering its key.
    pub(super) fn joined(&self, mut window: Window) -> u64 {
        let mut key = 0;
        window.joined_at = Some(jiff::Timestamp::now());
        self.changes(|kept| {
            key = kept.next;
            kept.next += 1;
            kept.windows.push((key, window));
        });
        key
    }

    /// Takes away the window of the terminal keyed `key`, which has left.
    pub(super) fn left(&self, key: u64) {
        self.changes(|kept| kept.windows.retain(|(each, _)| *each != key));
    }

    /// Counts a terminal that joined, said which window it is or not,
    /// with the `names` it said its viewer draws, answering its key.
    /// Both go in the one writing, so the record never says a terminal
    /// joined whose names it has yet to say.
    pub(super) fn sits(&self, names: Vec<String>) -> u64 {
        let mut key = 0;
        self.changes(|kept| {
            key = kept.next;
            kept.next += 1;
            kept.sat.push((key, names));
            kept.held.joined = Some(kept.joined());
            kept.held.unjoined_since = None;
        });
        key
    }

    /// Counts the terminal keyed `key` as gone, its names with it, and
    /// says since when none is joined where it was the last.
    pub(super) fn rises(&self, key: u64) {
        self.changes(|kept| {
            kept.sat.retain(|(each, _)| *each != key);
            kept.held.joined = Some(kept.joined());
            if kept.sat.is_empty() {
                kept.held.unjoined_since = Some(jiff::Timestamp::now().to_string());
            }
        });
    }

    /// Says none is joined since now, where none is: its command
    /// comes to name another session than the one it ran, so what it
    /// said of none joined, ever or since it began, it said of that
    /// one, and the session it runs next may have had a terminal
    /// where it ran before. The time is later than the hold's own
    /// start, so it reads as a terminal lost rather than as none
    /// ever joined: listed, never hidden.
    pub(super) fn names_another(&self) {
        self.changes(|kept| {
            if kept.held.joined == Some(0) {
                kept.held.unjoined_since = Some(jiff::Timestamp::now().to_string());
            }
        });
    }

    /// Answers the claim of `run` on the hold, or none where `run` is
    /// none, writing the record only where that changes what it says.
    /// A program frozen where it stands is ended before a claim is
    /// answered: its node packs the session once it reads the answer.
    pub(super) fn answers(&self, run: Option<&str>) {
        if self.kept().claimed.as_deref() != run {
            if run.is_some() {
                let id = self.kept().held.id.clone();
                self.freezing.ends(&id, "its hold being claimed for a move");
            }
            self.changes(|kept| kept.claimed = run.map(str::to_owned));
        }
    }

    /// Says the program is parked, with no process of its own.
    pub(super) fn parks(&self) {
        self.changes(|kept| {
            kept.held.pid = 0;
            kept.held.parked = true;
        });
    }

    /// Says the program runs again, as `pid`, started with `command`.
    /// A start that fails after it is a failure of its own, so what
    /// was said of one before it is forgotten.
    pub(super) fn runs(&self, pid: u32, command: &[String]) {
        self.changes(|kept| {
            kept.held.pid = pid;
            command.clone_into(&mut kept.held.command);
            kept.held.parked = false;
            kept.unstarted = None;
            // Only a parked program's holder answers a claim.
            kept.claimed = None;
        });
    }

    /// Whether `line`, the journal's of a start that failed, is news:
    /// not the line said of the start that last failed, no start
    /// having succeeded since. It is remembered as said.
    pub(super) fn fails_anew(&self, line: &str) -> bool {
        let mut kept = self.kept();
        let anew = kept.unstarted.as_deref() != Some(line);
        if anew {
            kept.unstarted = Some(line.to_owned());
        }
        anew
    }

    /// What it says now of the terminals joined, kept with how the
    /// hold ended.
    pub(super) fn counted(&self) -> Option<Counted> {
        let kept = self.kept();
        Some(Counted {
            joined: kept.held.joined?,
            unjoined_since: kept.held.unjoined_since.clone(),
        })
    }

    /// Takes the record away for good, so no terminal leaving after can
    /// write it back.
    pub(super) fn end(&self) {
        // No program outlives its hold frozen.
        let id = self.kept().held.id.clone();
        self.freezing.ends(&id, "its hold ending");
        self.kept().ended = true;
        // The record is this holder's alone; if it's already gone there is
        // nothing to take away.
        let _ = fs::remove_file(&self.path);
        // A claim is on a hold that stands, so its mark goes with it.
        let _ = fs::remove_file(self.path.with_extension(CLAIMED));
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        self.end();
    }
}

/// A joined terminal in the record's count, taken out of it when
/// dropped: counted once it says its size, the first thing a terminal
/// joining says but for what its viewer draws, so what only asks
/// whether the holder answers, as an end's look and the node's do, is
/// never counted as somebody there.
pub(super) struct Sat<'a> {
    record: &'a Record,
    key: u64,
}

impl<'a> Sat<'a> {
    /// Counts a terminal that said its viewer draws `names`.
    pub(super) fn at(record: &'a Record, names: Vec<String>) -> Self {
        let key = record.sits(names);
        Self { record, key }
    }
}

impl Drop for Sat<'_> {
    fn drop(&mut self) {
        self.record.rises(self.key);
    }
}

/// A joined terminal's window in the record, taken away when dropped.
pub(super) struct Joined<'a> {
    pub(super) record: &'a Record,
    pub(super) key: Option<u64>,
}

impl Joined<'_> {
    /// The terminal says it is `window`, in place of any it said before.
    pub(super) fn is(&mut self, window: Window) {
        if let Some(key) = self.key.take() {
            self.record.left(key);
        }
        self.key = Some(self.record.joined(window));
    }
}

impl Drop for Joined<'_> {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            self.record.left(key);
        }
    }
}
