//! The writers' hold: the mark and the call that keep the guard's own
//! reading and writing off the disk while its owner is using it.

use super::Guard;
use crate::calls::{Call, Heard, LONGEST};
use crate::clock::{Awake, Tick};
use crate::giving_way::Way;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// What the guard has seen of each writers' mark that stands: a mark
/// another program leaves while it reads or writes the disk hard. One
/// holds for the longest a call holds for from its file's own time,
/// and past that holds nothing: a holder that died before it took its
/// mark down left it for good, the one hold with no end, and a
/// filling disk waited on it until nearly full. A holder at work for
/// longer touches its mark.
///
/// Its file's time is read once, as the mark is found or found
/// touched, and is as old as the machine has been awake since, by
/// the guard's record of when it was: a mark laid before a night
/// asleep and found after it, by this guard or one started since, is
/// no older for the night. From there its age runs on the guard's own
/// time, which no setting of the clock moves and the machine's sleep
/// adds nothing to, so a clock set back under one holds it no longer.
#[derive(Clone, Default)]
pub(super) struct WritersMarks {
    seen: BTreeMap<PathBuf, MarkSeen>,
}

/// What the guard's steps keep from look to look of the two things
/// that hold, which a pass looks on from.
#[derive(Default)]
pub(super) struct Looked {
    /// When each mark holds from, and whether one too old to hold was
    /// said so.
    marks: WritersMarks,
    /// The calls the accounts' calls-heard say are on, so one that says
    /// nothing for a moment, or `off` as it starts again, ends none.
    call: Call,
}

/// What a mark's file says of itself.
#[derive(Clone, Copy, PartialEq)]
struct File {
    /// Which file it is, so another put in its place is told from the
    /// same one touched.
    inode: u64,
    /// Its own time, in wall seconds.
    modified: f64,
}

/// What a mark's file is read against: the guard's record of when the
/// machine was awake, and the clock's reading in wall seconds.
#[derive(Clone, Copy)]
pub(super) struct By<'a> {
    pub(super) awake: &'a Awake,
    pub(super) wall: f64,
}

/// A mark as last looked at.
#[derive(Clone)]
struct MarkSeen {
    file: File,
    /// The guard's own time at the last look.
    at: f64,
    /// How old it was then: how long the machine was awake between
    /// its file's time and the look that found it, or found it
    /// touched, and the guard's own time since. A file's time ahead
    /// of the clock says nothing, since it would else hold for as
    /// long as the clock took to pass it.
    aged: f64,
    /// Whether that age is by the file's own time, and not counted
    /// from the look alone.
    by_its_file: bool,
    /// Whether it was said to hold nothing, which is said once.
    said: bool,
}

/// A mark too old to hold anything, as it is first found so.
#[derive(Debug, PartialEq)]
pub(super) struct Aged<'a> {
    pub(super) mark: &'a Path,
    /// The seconds it has stood: what the machine was awake for since
    /// its file's time as it was found, and the guard's own time
    /// since.
    pub(super) age: f64,
    /// Whether that is by its file's own time, and not from when the
    /// guard first saw it.
    pub(super) by_its_file: bool,
}

impl WritersMarks {
    /// The first of the `marks` that holds at the guard's own time
    /// `now`, where one does, and each found too old to since the look
    /// before: once for a mark, and again only after it was touched to
    /// a time that holds, was gone and back, or another file was put
    /// in its place. A mark that is a link is as old as the link, never
    /// as what it names: that is a file whoever lays the link chooses,
    /// which something else may keep fresh for good. What a mark says
    /// counts for nothing.
    pub(super) fn look<'a>(
        &mut self,
        marks: &'a [PathBuf],
        by: By<'_>,
        now: f64,
    ) -> (Option<&'a Path>, Vec<Aged<'a>>) {
        let (mut holds, mut aged) = (None, Vec::new());
        for mark in marks {
            let found = match self.found(mark, by, now) {
                Ok(found) => found,
                // Only one that isn't there is forgotten. One that
                // won't read holds nothing at this look and is as old
                // as it was at the next that reads it: forgotten, it
                // would be said again, and one dated ahead of the
                // clock would hold from that look anew.
                Err(error) => {
                    if error.kind() == io::ErrorKind::NotFound {
                        self.seen.remove(mark);
                    }
                    continue;
                }
            };
            let (age, by_its_file) = (found.aged, found.by_its_file);
            let said = found.said || age > LONGEST;
            let unsaid = !found.said;
            self.seen.insert(mark.clone(), MarkSeen { said, ..found });
            if age <= LONGEST {
                holds = holds.or(Some(mark.as_path()));
            } else if unsaid {
                aged.push(Aged {
                    mark,
                    age,
                    by_its_file,
                });
            }
        }
        (holds, aged)
    }

    /// The first of the `marks` that holds at the guard's own time
    /// `now`, by a look that keeps nothing and says nothing: what it
    /// finds too old is the next step's to say.
    fn held<'a>(&self, marks: &'a [PathBuf], by: By<'_>, now: f64) -> Option<&'a Path> {
        let holds = |mark: &&PathBuf| {
            self.found(mark, by, now)
                .is_ok_and(|found| found.aged <= LONGEST)
        };
        marks.iter().find(holds).map(PathBuf::as_path)
    }

    /// Whether one of the `marks` holds as the last look left them:
    /// asked as at a time before every look, which adds to no age, so
    /// none is older for the asking.
    #[cfg(target_os = "linux")]
    fn holds_as_looked(&self, marks: &[PathBuf], by: By<'_>) -> bool {
        self.held(marks, by, f64::NEG_INFINITY).is_some()
    }

    /// `mark` as a look at the guard's own time `now` finds it: as it
    /// was seen and older by the guard's time since, or as found
    /// afresh where it wasn't seen, was touched, or is another file.
    fn found(&self, mark: &Path, by: By<'_>, now: f64) -> io::Result<MarkSeen> {
        let read = fs::symlink_metadata(mark)?;
        let file = File {
            inode: read.ino(),
            modified: crate::units::wall(read.mtime(), read.mtime_nsec()),
        };
        let afresh = MarkSeen::at(file, by, now);
        Ok(match self.seen.get(mark) {
            // Its age only grows: a guard's time that reads earlier
            // than it did takes none off, and moves no look back for
            // the next to count the same time twice.
            Some(seen) if seen.file == file => MarkSeen {
                at: seen.at.max(now),
                aged: seen.aged + (now - seen.at).max(0.0),
                ..seen.clone()
            },
            // The same file, set to a time itself too old, was renewed
            // by nobody: said already, it isn't said again.
            Some(seen) if seen.file.inode == file.inode => MarkSeen {
                said: seen.said && afresh.aged > LONGEST,
                ..afresh
            },
            _ => afresh,
        })
    }
}

impl MarkSeen {
    /// A mark first found at the guard's own time `now`, or found
    /// touched: as old as the machine was awake for since its `file`'s
    /// time.
    fn at(file: File, by: By<'_>, now: f64) -> MarkSeen {
        MarkSeen {
            file,
            at: now,
            // None where its time is ahead of the clock.
            aged: by.awake.since(file.modified, by.wall),
            by_its_file: file.modified <= by.wall,
            said: false,
        }
    }
}

/// What the log says of `aged`, once.
fn says(aged: &Aged) -> String {
    let (mark, hours) = (aged.mark.display(), aged.age / 3600.0);
    let since = if aged.by_its_file {
        format!("was last touched {hours:.1} hours ago")
    } else {
        format!(
            "has stood {hours:.1} hours since the guard first saw it, its file saying no \
             time the clock has reached"
        )
    };
    format!(
        "disk-guard: {mark} {since}, counting no time the guard knows the machine slept, \
         and a mark holds for {} hours, so it holds nothing until it is touched again",
        LONGEST / 3600.0
    )
}

/// The clock's reading now, in wall seconds: none before 1970, which
/// every file's time is then ahead of.
fn wall_now() -> f64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0.0, |since| since.as_secs_f64())
}

/// A pass's own look for a writers' hold: a step heeds holds as it
/// begins and looks at nothing while a pass runs, so a hold begun since
/// found the pass still reading and writing, for 20 minutes at the
/// longest. It reads what the step reads, the marks and the accounts'
/// word of a call, from the calls the step knew of.
pub(super) struct Looks {
    marks: Vec<PathBuf>,
    /// What the step had seen of the marks, so one too old for it is
    /// too old for its pass, and a mark whose time is ahead of the
    /// clock holds from when the guard first saw it.
    seen: WritersMarks,
    /// When the machine was awake, as the step knew it: the pass's own
    /// time isn't in it, so a file laid since with an old time is
    /// younger to the pass by that much than to the step after it.
    awake: Awake,
    /// The folder the accounts' runtime folders lie under.
    runtimes: Option<PathBuf>,
    call: RefCell<Call>,
    /// The step's monotonic time as the pass began, and when that was.
    began: (f64, Instant),
}

impl Looks {
    /// For a pass begun at the monotonic time `now`, the guard's steps
    /// having `seen` this of the marks and of a call, and the machine
    /// having been `awake` when this says.
    pub(super) fn new(
        marks: &[PathBuf],
        runtimes: Option<&Path>,
        (seen, awake): (&Looked, &Awake),
        now: f64,
    ) -> Self {
        Looks {
            marks: marks.to_vec(),
            seen: seen.marks.clone(),
            awake: awake.clone(),
            runtimes: runtimes.map(Path::to_owned),
            call: RefCell::new(seen.call.clone()),
            began: (now, Instant::now()),
        }
    }

    /// The hold that stands now, where one does, by the file that
    /// keeps it: a mark first, and else the account's file that says a
    /// call is on. A mark found too old is the next step's to say.
    pub(super) fn held(&self) -> Option<Way> {
        let now = self.began.0 + self.began.1.elapsed().as_secs_f64();
        let by = By {
            awake: &self.awake,
            wall: wall_now(),
        };
        if let Some(mark) = self.seen.held(&self.marks, by, now) {
            return Some(Way::Mark(mark.to_owned()));
        }
        let runtimes = self.runtimes.as_ref()?;
        let heard = crate::calls::heard(runtimes, SystemTime::now());
        let mut call = self.call.borrow_mut();
        call.look(&heard, now);
        let file = call.file(now).filter(|_| call.holds(now));
        file.map(|file| Way::Call(file.to_owned()))
    }
}

impl Guard {
    /// What a pass begun at the monotonic time `now` looks for a
    /// writers' hold with.
    pub(super) fn looks_for_holds(&self, now: f64) -> Looks {
        let runtimes = self.config.calls_heard.as_deref();
        let seen = (&self.holds_seen, &self.memory.awake);
        Looks::new(&self.config.writer_holds, runtimes, seen, now)
    }

    /// Whether a mark holds as this is asked, with the clock reading
    /// `wall`, by a look that says nothing: a mark it finds too old is
    /// still the next step's to say. It goes by what the steps had
    /// seen, so a mark too old for the step is too old for it. Asked by
    /// the night's count alone, which only Linux has.
    #[cfg(target_os = "linux")]
    pub(super) fn a_mark_holds(&self, wall: f64) -> bool {
        let by = By {
            awake: &self.memory.awake,
            wall,
        };
        let marks = &self.holds_seen.marks;
        marks.holds_as_looked(&self.config.writer_holds, by)
    }

    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, for as long as
    /// `WritersMarks` says one holds, or a call an account's calls-heard
    /// says is on, at the step's `tick`. A mark found too old to hold is
    /// said once, by its file and its age.
    pub(super) fn heed_holds(&mut self, tick: &Tick) {
        let now = tick.monotonic;
        let Looked { marks, call } = &mut self.holds_seen;
        let by = By {
            awake: &self.memory.awake,
            wall: tick.wall,
        };
        let (mark, aged) = marks.look(&self.config.writer_holds, by, now);
        for aged in &aged {
            say!("{}", says(aged));
        }
        let heard = self
            .config
            .calls_heard
            .as_ref()
            .map_or_else(Heard::default, |runtimes| {
                crate::calls::heard(runtimes, SystemTime::now())
            });
        call.look(&heard, now);
        let held = mark.is_some() || call.holds(now);
        if held != self.writers_held {
            let holds = "so no pass, listing, collection, measure or walk for the marks \
                         starts short of nearly full";
            match (mark, call.file(now)) {
                (Some(mark), _) => say!("disk-guard: {} stands, {holds}", mark.display()),
                (None, Some(file)) if held => {
                    say!(
                        "disk-guard: a call is on, as {} says, {holds}",
                        file.display()
                    );
                }
                (None, Some(file)) => say!(
                    "disk-guard: {} has said a call is on for {} hours, so the writers' hold \
                     is over until it has said otherwise",
                    file.display(),
                    LONGEST / 3600.0
                ),
                (None, None) => say!("disk-guard: the writers' hold is over"),
            }
        }
        self.writers_held = held;
    }
}

#[cfg(test)]
mod tests;
