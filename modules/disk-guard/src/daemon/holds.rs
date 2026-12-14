//! The writers' hold: the mark and the call that keep the guard's own
//! reading and writing off the disk while its owner is using it.

use super::Guard;
use crate::calls::{Call, Heard, LONGEST};
use crate::giving_way::Way;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// What the guard has seen of each mark that stands: a mark another
/// program leaves while it reads or writes the disk hard. One holds
/// for the longest a call holds for from its file's own time, and
/// past that holds nothing: a holder that died before it took its
/// mark down left it for good, the one hold with no end, and a
/// filling disk waited on it until nearly full. A holder at work for
/// longer touches its mark.
///
/// Its file's time is read against the clock once, as the mark is
/// found or found touched, and from there its age runs on the guard's
/// own time, which no setting of the clock moves and the machine's
/// sleep adds nothing to. So a mark holds through a night asleep as
/// a call does, and a clock set back under one holds it no longer.
#[derive(Clone, Default)]
pub(super) struct Marks(BTreeMap<PathBuf, Seen>);

/// What the guard's steps keep from look to look of the two things
/// that hold, which a pass looks on from.
#[derive(Default)]
pub(super) struct Looked {
    /// When each mark holds from, and whether one too old to hold was
    /// said so.
    marks: Marks,
    /// The calls the accounts' calls-heard say are on, so one that says
    /// nothing for a moment, or `off` as it starts again, ends none.
    call: Call,
}

/// A mark as last looked at.
#[derive(Clone)]
struct Seen {
    /// Its file's own time, where the filesystem gives one.
    modified: Option<SystemTime>,
    /// The guard's own time at the last look.
    at: f64,
    /// How old it was then: what its file's time said as it was found,
    /// or found touched, and the guard's own time since. A file that
    /// gives no time, or one ahead of the clock, says nothing, since
    /// it would else hold for as long as the clock took to pass it.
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
    /// The seconds it has stood: what its file's time said as it was
    /// found, and the guard's own time since.
    pub(super) age: f64,
    /// Whether that is by its file's own time, and not from when the
    /// guard first saw it.
    pub(super) by_its_file: bool,
}

impl Marks {
    /// The first of the `marks` that holds at the guard's own time
    /// `now`, the clock reading `wall`, where one does, and each found
    /// too old to since the look before: once for a mark, and again
    /// only after it was touched to a time that holds, or gone and
    /// back. A mark that is a link is as old as the link, never as
    /// what it names: that is a file whoever lays the link chooses,
    /// which something else may keep fresh for good. What a mark says
    /// counts for nothing.
    pub(super) fn look<'a>(
        &mut self,
        marks: &'a [PathBuf],
        wall: SystemTime,
        now: f64,
    ) -> (Option<&'a Path>, Vec<Aged<'a>>) {
        let (mut holds, mut aged) = (None, Vec::new());
        for mark in marks {
            let Ok(file) = fs::symlink_metadata(mark) else {
                self.0.remove(mark);
                continue;
            };
            let found = Seen::at(file.modified().ok(), wall, now);
            let seen = match self.0.entry(mark.clone()) {
                Entry::Vacant(new) => new.insert(found),
                Entry::Occupied(known) => {
                    let seen = known.into_mut();
                    if seen.modified != found.modified {
                        // Set to a time itself too old, it was renewed
                        // by nobody: said already, it isn't said again.
                        let said = seen.said && found.aged > LONGEST;
                        *seen = Seen { said, ..found };
                    }
                    seen
                }
            };
            // Its age only grows: a guard's time that reads earlier
            // than it did takes none off.
            seen.aged += (now - seen.at).max(0.0);
            seen.at = now;
            let age = seen.aged;
            if age <= LONGEST {
                holds = holds.or(Some(mark.as_path()));
            } else if !std::mem::replace(&mut seen.said, true) {
                aged.push(Aged {
                    mark,
                    age,
                    by_its_file: seen.by_its_file,
                });
            }
        }
        (holds, aged)
    }
}

impl Seen {
    /// A mark first found at the guard's own time `now`, or found
    /// touched, its file's time `modified` and the clock reading `wall`.
    fn at(modified: Option<SystemTime>, wall: SystemTime, now: f64) -> Seen {
        let aged = modified.and_then(|at| wall.duration_since(at).ok());
        Seen {
            modified,
            at: now,
            aged: aged.map_or(0.0, |aged| aged.as_secs_f64()),
            by_its_file: aged.is_some(),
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
        "disk-guard: {mark} {since}, counting no sleep since the guard found it, and a mark \
         holds for {} hours, so it holds nothing until it is touched again",
        LONGEST / 3600.0
    )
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
    seen: RefCell<Marks>,
    /// The folder the accounts' runtime folders lie under.
    runtimes: Option<PathBuf>,
    call: RefCell<Call>,
    /// The step's monotonic time as the pass began, and when that was.
    began: (f64, Instant),
}

impl Looks {
    /// For a pass begun at the monotonic time `now`, the guard's steps
    /// having `seen` this of the marks and of a call.
    pub(super) fn new(marks: &[PathBuf], runtimes: Option<&Path>, seen: &Looked, now: f64) -> Self {
        Looks {
            marks: marks.to_vec(),
            seen: RefCell::new(seen.marks.clone()),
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
        let mut seen = self.seen.borrow_mut();
        let (mark, _) = seen.look(&self.marks, SystemTime::now(), now);
        if let Some(mark) = mark {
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
        Looks::new(&self.config.writer_holds, runtimes, &self.holds_seen, now)
    }

    /// Whether a mark holds as this is asked, by a look that says
    /// nothing: a mark it finds too old is still the next step's to say.
    /// It goes by what the steps had seen, so a mark too old for the
    /// step is too old for it. Asked by the night's count alone, which
    /// only Linux has.
    #[cfg(target_os = "linux")]
    pub(super) fn a_mark_holds(&self) -> bool {
        let marked = &self.config.writer_holds;
        // The guard's own time as it started, before every look: an
        // age only grows, so this look adds none to what the step saw.
        let started = 0.0;
        let mut seen = self.holds_seen.marks.clone();
        let (mark, _) = seen.look(marked, SystemTime::now(), started);
        mark.is_some()
    }

    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, for as long as `Marks`
    /// says one holds, or a call an account's calls-heard says is on, at
    /// the monotonic time `now`. A mark found too old to hold is said
    /// once, by its file and its age.
    pub(super) fn heed_holds(&mut self, now: f64) {
        let Looked { marks, call } = &mut self.holds_seen;
        let (mark, aged) = marks.look(&self.config.writer_holds, SystemTime::now(), now);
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
mod tests {
    use super::{Aged, Looked, Looks, Marks, says};
    use crate::calls::{Call, LONGEST, heard};
    use crate::giving_way::Way;
    use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    /// Some moment, and the moment `seconds` after it: whole seconds
    /// from a whole one, so an age between two is said exactly.
    fn at(seconds: f64) -> SystemTime {
        let some = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        some + Duration::from_secs_f64(seconds)
    }

    /// What a guard's steps had seen, where a case says: of the marks
    /// and of a call.
    fn having(marks: Marks, call: Call) -> Looked {
        Looked { marks, call }
    }

    /// Sets the time of `mark`'s file, as touching it does.
    fn touch(mark: &Path, time: SystemTime) {
        let file = fs::File::options().write(true).open(mark).unwrap();
        file.set_modified(time).unwrap();
    }

    /// Sets the time of the link at `mark` itself, which a touch of
    /// what it names leaves as it was.
    fn laid(mark: &Path, time: SystemTime) {
        let since = time.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let at = Timespec {
            tv_sec: i64::try_from(since.as_secs()).unwrap(),
            tv_nsec: 0,
        };
        let times = Timestamps {
            last_access: at,
            last_modification: at,
        };
        utimensat(CWD, mark, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
    }

    // A holder that died before it took its mark down left the mark for
    // good, and a filling disk waited on it until nearly full. A mark
    // holds as long as a call does, by its file's own time as the
    // guard finds it and the guard's own time from there, and the
    // guard says once that it holds nothing more.
    #[test]
    fn a_mark_holds_four_hours_from_its_file_s_time_and_is_said_too_old_once() {
        let dir = tempfile::tempdir().unwrap();
        let marks = [dir.path().join("mark")];
        let mark = marks[0].as_path();
        fs::write(mark, "").unwrap();
        touch(mark, at(0.0));
        let mut seen = Marks::default();
        // Found a minute after its touch, at the guard's own time 500.
        assert_eq!(
            seen.look(&marks, at(60.0), 500.0),
            (Some(mark), Vec::new()),
            "a mark touched a minute ago held nothing"
        );
        let last = 500.0 + LONGEST - 60.0;
        assert_eq!(
            seen.look(&marks, at(9.0 * LONGEST), last),
            (Some(mark), Vec::new()),
            "a mark four hours old, the longest it holds, held nothing: a clock stepped \
             forward since it was found aged it"
        );
        let aged = |age| Aged {
            mark,
            age,
            by_its_file: true,
        };
        assert_eq!(
            seen.look(&marks, at(0.0), last + 1.0),
            (None, vec![aged(LONGEST + 1.0)]),
            "a mark a second older than one holds still held, or wasn't said: a clock set \
             back under it kept it"
        );
        assert_eq!(
            seen.look(&marks, at(0.0), last + 2.0),
            (None, Vec::new()),
            "a mark already said too old was said again, or held"
        );
        assert_eq!(
            seen.look(&marks, at(0.0), 0.0),
            (None, Vec::new()),
            "a guard's time that read earlier than it had took a mark's age off it"
        );
        // Its holder, longer at work than a mark holds, touches it.
        touch(mark, at(LONGEST + 60.0));
        assert_eq!(
            seen.look(&marks, at(LONGEST + 70.0), last + 10.0),
            (Some(mark), Vec::new()),
            "a mark touched again held nothing"
        );
        assert_eq!(
            seen.look(&marks, at(0.0), last + LONGEST + 1.0),
            (None, vec![aged(LONGEST + 1.0)]),
            "a mark touched again and grown too old wasn't said so again"
        );
        // Its time set to another too old to hold renews nothing.
        touch(mark, at(30.0));
        let then = last + 2.0 * LONGEST;
        assert_eq!(
            seen.look(&marks, at(LONGEST + 31.0), then),
            (None, Vec::new()),
            "a mark said too old, its time set to another too old, was said again or held"
        );
        // Taken down and left again as old as it was: another holder's,
        // for all the guard knows, so it is said again.
        fs::remove_file(mark).unwrap();
        assert_eq!(
            seen.look(&marks, at(0.0), then + 1.0),
            (None, Vec::new()),
            "a mark taken down held, or was said"
        );
        fs::write(mark, "").unwrap();
        touch(mark, at(30.0));
        assert_eq!(
            seen.look(&marks, at(LONGEST + 33.0), then + 2.0),
            (None, vec![aged(LONGEST + 3.0)]),
            "a mark gone and back, too old, wasn't said so again"
        );
    }

    // A file's time is whatever its writer set, and one ahead of the
    // clock would hold for as long as the clock took to reach it and
    // four hours more: such a mark holds from when the guard first saw
    // it, and its line says that this is what its age is counted from.
    #[test]
    fn a_mark_whose_time_is_ahead_of_the_clock_holds_from_when_it_was_first_seen() {
        let dir = tempfile::tempdir().unwrap();
        let marks = [dir.path().join("mark")];
        let mark = marks[0].as_path();
        fs::write(mark, "").unwrap();
        touch(mark, at(10.0 * LONGEST));
        let mut seen = Marks::default();
        for now in [100.0, 100.0 + LONGEST] {
            assert!(
                seen.look(&marks, at(now), now).0.is_some(),
                "a mark dated ahead of the clock, first seen at 100 seconds, held nothing at {now}"
            );
        }
        let aged = Aged {
            mark,
            age: LONGEST + 1.0,
            by_its_file: false,
        };
        assert_eq!(
            seen.look(&marks, at(101.0 + LONGEST), 101.0 + LONGEST),
            (None, vec![aged]),
            "a mark dated ahead of the clock still held four hours after it was first seen"
        );
        assert_eq!(
            seen.look(&marks, at(11.0 * LONGEST), 102.0 + LONGEST),
            (None, Vec::new()),
            "a mark dated ahead of the clock held again once the clock had passed its time"
        );
    }

    // The first that holds is the hold, whatever stands before it too
    // old to; and a mark that is a link is as old as the link, whatever
    // it names and whether it names anything.
    #[test]
    fn the_first_mark_that_holds_is_the_hold_and_a_link_is_as_old_as_itself() {
        let dir = tempfile::tempdir().unwrap();
        let named = dir.path().join("named");
        let marks = ["old", "link", "none", "fresh"].map(|mark| dir.path().join(mark));
        let held = |seen: &mut Marks, wall| {
            let (holds, aged) = seen.look(&marks, wall, 0.0);
            (holds.map(Path::to_owned), aged.len())
        };
        fs::write(&marks[0], "").unwrap();
        touch(&marks[0], at(0.0));
        fs::write(&named, "").unwrap();
        touch(&named, at(0.0));
        std::os::unix::fs::symlink(&named, &marks[1]).unwrap();
        std::os::unix::fs::symlink(dir.path().join("nothing"), &marks[2]).unwrap();
        fs::write(&marks[3], "").unwrap();
        let now = SystemTime::now();
        assert_eq!(
            held(&mut Marks::default(), now),
            (Some(marks[1].clone()), 1),
            "a link just laid to a file touched long ago is the hold, and the mark before it, \
             too old, is the one said"
        );
        // The link laid long ago, and what it names touched just now.
        laid(&marks[1], at(0.0));
        touch(&named, now);
        assert_eq!(
            held(&mut Marks::default(), now),
            (Some(marks[2].clone()), 2),
            "a link laid long ago held by a touch of what it names, or one just laid that \
             names nothing didn't"
        );
        laid(&marks[2], at(0.0));
        assert_eq!(
            held(&mut Marks::default(), now),
            (Some(marks[3].clone()), 3),
            "a link that names nothing, laid long ago, still held"
        );
    }

    #[test]
    fn a_mark_too_old_is_said_by_its_file_its_age_and_what_its_age_counts_from() {
        let mark = Path::new("/run/holds/build");
        let aged = |age, by_its_file| Aged {
            mark,
            age,
            by_its_file,
        };
        assert_eq!(
            says(&aged(5.0 * 3600.0, true)),
            "disk-guard: /run/holds/build was last touched 5.0 hours ago, counting no sleep \
             since the guard found it, and a mark holds for 4 hours, so it holds nothing \
             until it is touched again"
        );
        assert_eq!(
            says(&aged(4.5 * 3600.0, false)),
            "disk-guard: /run/holds/build has stood 4.5 hours since the guard first saw it, \
             its file saying no time the clock has reached, counting no sleep since the \
             guard found it, and a mark holds for 4 hours, so it holds nothing until it is \
             touched again"
        );
    }

    // A pass looks with what its step had seen of the marks: a mark
    // the guard found four hours of its own time ago holds no pass,
    // where one that looked afresh would count it from its own first
    // look and give way to it. What the pass finds too old stays the
    // step's to say.
    #[test]
    fn a_pass_finds_no_hold_in_a_mark_its_step_had_seen_grow_too_old() {
        let dir = tempfile::tempdir().unwrap();
        let marks = [dir.path().join("mark")];
        fs::write(&marks[0], "").unwrap();
        let now = SystemTime::now();
        let mut seen = Marks::default();
        seen.look(&marks, now, 0.0);
        let began = LONGEST + 60.0;
        let afresh = Looks::new(&marks, None, &Looked::default(), began);
        assert_eq!(
            afresh.held(),
            Some(Way::Mark(marks[0].clone())),
            "a pass that had seen nothing of a mark just laid found no hold"
        );
        let mut looked = having(seen, Call::default());
        let looks = Looks::new(&marks, None, &looked, began);
        assert_eq!(
            looks.held(),
            None,
            "a pass gave way to a mark its step had seen stand past four hours"
        );
        let (_, aged) = looked.marks.look(&marks, now, began);
        assert_eq!(
            aged.len(),
            1,
            "a pass's look took the line its step says of a mark too old"
        );
        // One touched five hours ago holds none either way.
        touch(&marks[0], now - Duration::from_hours(5));
        let afresh = Looks::new(&marks, None, &Looked::default(), 0.0);
        assert_eq!(afresh.held(), None, "a pass found a hold in a mark too old");
    }

    // A step heeds holds as it begins, so a pass under way was the one
    // thing a hold begun since still found at work.
    #[test]
    fn a_pass_finds_a_mark_made_since_it_began_by_the_mark_s_file() {
        let dir = tempfile::tempdir().unwrap();
        let marks = [dir.path().join("first"), dir.path().join("second")];
        let looks = Looks::new(&marks, None, &Looked::default(), 0.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a hold where no mark stood"
        );
        fs::write(&marks[1], "").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Mark(marks[1].clone())),
            "a pass didn't find the mark made since it began"
        );
        // Of two that hold, the hold is the first the guard was told of.
        fs::write(&marks[0], "").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Mark(marks[0].clone())),
            "a pass under two marks named the second"
        );
        fs::remove_file(&marks[0]).unwrap();
        fs::remove_file(&marks[1]).unwrap();
        assert_eq!(looks.held(), None, "a pass found a mark since taken down");
    }

    #[test]
    fn a_pass_finds_a_call_begun_since_it_began_by_the_account_s_file() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let file = account.join("calls-heard");
        let looks = Looks::new(&[], Some(dir.path()), &Looked::default(), 0.0);
        assert_eq!(looks.held(), None, "a pass found a call no account said");
        fs::write(&file, "off\n").unwrap();
        assert_eq!(
            looks.held(),
            None,
            "a pass found a call its account says is off"
        );
        fs::write(&file, "on\n").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Call(file.clone())),
            "a pass didn't find the call begun since it began, as a call"
        );
    }

    // A mark is somebody's word that writers work, and a call is only
    // what an account's file says: where both stand, the pass names
    // the mark, and its reader says a writers' hold and not a call.
    #[test]
    fn a_pass_under_a_mark_and_a_call_names_the_mark() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let marks = [dir.path().join("mark")];
        let looks = Looks::new(&marks, Some(dir.path()), &Looked::default(), 0.0);
        fs::write(account.join("calls-heard"), "on\n").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Call(account.join("calls-heard"))),
            "a pass under a call alone didn't name it"
        );
        fs::write(&marks[0], "").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Mark(marks[0].clone())),
            "a pass under a mark and a call named the call"
        );
    }

    // A call gone on past the longest one holds anything keeps no pass
    // from starting, so a pass under way gives it no way either, though
    // its account's file still says it is on.
    #[test]
    fn a_pass_finds_no_hold_in_a_call_gone_on_past_what_a_call_holds() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let file = account.join("calls-heard");
        fs::write(&file, "on\n").unwrap();
        let mut call = Call::default();
        call.look(&heard(dir.path(), SystemTime::now()), 0.0);
        let known = having(Marks::default(), call);
        let looks = Looks::new(&[], Some(dir.path()), &known, LONGEST - 60.0);
        assert_eq!(
            looks.held(),
            Some(Way::Call(file.clone())),
            "a pass didn't find a call that still holds"
        );
        let looks = Looks::new(&[], Some(dir.path()), &known, LONGEST + 60.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a hold in a call gone on past what a call holds"
        );
    }

    // A pass that asks nobody of calls, as a guard told of no accounts'
    // folders does, finds none whatever a folder says.
    #[test]
    fn a_pass_told_of_no_accounts_folders_finds_no_call() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        fs::write(account.join("calls-heard"), "on\n").unwrap();
        let looks = Looks::new(&[], None, &Looked::default(), 0.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a call it was told to ask nobody of"
        );
    }
}
