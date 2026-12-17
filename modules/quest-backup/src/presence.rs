//! Whether Joel is at the machine, which is when nothing heavy goes up.
//!
//! A checkpoint is the machine's whole history in one bundle, 940 MiB by
//! December 2026, and on 4 December one went up his home line at 14:00,
//! in his working day. So a chain starts again, and a bundle
//! too heavy for one push lands, only while he is away (chain/, publish/).
//!
//! He is at the machine by the signs core's session-log backup paces its
//! copies by, so the two agree: while swayidle-away's mark is there, which
//! it keeps for two minutes after a key or a touch; while rhythm's last
//! minute of him there is within `within`; and while a call is on, as the
//! call program says by exiting 1 for none. A machine given none of the
//! signs, as a Mac is, never counts him there, and sends as it did before.
//!
//! The signs are of the machine watching him, and a machine asleep or
//! off watches nothing: the run at waking finds no mark and minutes a
//! night old as he sits down. So the first run after the machine slept or
//! started counts him there too (`woke`, which away.rs says), and so does
//! the rest of a run the machine slept in the middle of (`began`).
//!
//! A sign that can't be read keeps the line his, which costs only a wait,
//! and a bounded one (held.rs). A mark that can't be looked at counts as
//! there. A call program that won't start, answers
//! anything but yes or no, or doesn't answer within `CALL_ANSWERS_WITHIN`
//! counts as a call. rhythm's minutes, given and gone or unreadable, count
//! as him there: without them he would count as away two minutes after a
//! key, which is a pause to read, and nothing could say he has been away
//! an hour. Minutes that read and hold none are rhythm never having seen
//! him, which is away. What held a run is named in its line (`Sign`), so
//! a sign stuck on reads differently from a day at the desk.
//!
//! What nothing here bounds is the signs' one writer stopping: rhythm
//! keeps its minutes by the mark, so with swayidle-away dead and the mark
//! down both say he is away, as they do for core's own backup, and only a
//! call holds anything. The screen then never locks either, which shows.

use std::fmt;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::system::{Clocks, stop_group};

/// How long the call program may take before it counts as a call and is
/// stopped.
const CALL_ANSWERS_WITHIN: Duration = Duration::from_secs(10);

/// How often a call program still running is looked at.
const CALL_LOOKED_AT_EVERY: Duration = Duration::from_millis(50);

/// A sign of Joel at the machine, as a run's line names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// swayidle-away's mark is there.
    Mark,
    /// The mark was given and can't be looked at, so nothing says whether
    /// it is there.
    MarkUnread,
    /// rhythm saw him there lately enough.
    Seen,
    /// rhythm's minutes were given and are gone or can't be read, so
    /// nothing says how long he has been away.
    Unread,
    /// No sign of him, but the machine hasn't yet been awake long enough
    /// since a run first found him away to say he has been away an hour
    /// (away.rs).
    Unwatched,
    /// The machine slept or started since the last run looked, so nothing
    /// watched him away and he is likely sitting down (away.rs).
    Woke,
    /// The call program says a call is on.
    Call,
    /// The call program didn't start, answered neither yes nor no, or was
    /// stopped for taking too long.
    CallUnsure,
}

impl fmt::Display for Sign {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Sign::Mark => "a key or a touch just now",
            Sign::MarkUnread => "the mark of him can't be looked at",
            Sign::Seen => "rhythm saw him lately",
            Sign::Unread => "rhythm's minutes can't be read",
            Sign::Unwatched => "away, but not yet an hour of the machine awake",
            Sign::Woke => "the machine slept or started since the last run",
            Sign::Call => "a call is on",
            Sign::CallUnsure => "the call program didn't say",
        })
    }
}

/// What waits for Joel to be away, and the sign of him that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waiting {
    /// How many bundles: a chain's length, or the bundles not yet up.
    pub bundles: usize,
    pub sign: Sign,
}

/// A heavy bundle that went up with Joel at the machine, for having
/// waited its most: how many runs in a row held it, and the sign of him
/// the last of them met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waited {
    pub runs: u32,
    pub sign: Sign,
}

/// What one look at the signs finds: him there, by a sign, or away, with
/// how long ago rhythm last saw him where its minutes say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Here(Sign),
    Away(Option<Duration>),
}

/// The signs of Joel at the machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Presence {
    /// swayidle-away's mark of someone at the machine.
    pub mark: Option<PathBuf>,
    /// rhythm's minutes he was at the machine, the last line the latest,
    /// in seconds since 1970.
    pub seen: Option<PathBuf>,
    /// How long after rhythm last saw him he still counts as there.
    pub within: Duration,
    /// A program and its arguments, exiting 0 while a call is on and 1
    /// without one. Empty asks about no call.
    pub call: Vec<String>,
    /// Whether the machine slept or started since the last run looked
    /// (away.rs), which no sign of him would show.
    pub woke: bool,
    /// What the machine's clocks read when this run began, where the run
    /// asked (cli/): one it has slept through since has woken too.
    pub began: Option<Clocks>,
}

impl Presence {
    /// No sign of him: a machine that keeps none.
    pub fn unknown() -> Presence {
        Presence::default()
    }

    /// Whether this machine keeps any sign of him.
    pub fn known(&self) -> bool {
        self.mark.is_some() || self.seen.is_some() || !self.call.is_empty()
    }

    /// The sign that he is at the machine now, or None when he isn't: no
    /// mark, rhythm's last minute of him older than `within`, a machine
    /// awake since the last run, and no call.
    pub fn here(&self) -> Option<Sign> {
        match self.look() {
            Look::Here(sign) => Some(sign),
            Look::Away(_) => None,
        }
    }

    /// One look at every sign, the minutes read once: the sign that he is
    /// there, or that he is away and how long ago rhythm last saw him,
    /// which is nothing when it never has or this machine keeps no
    /// minutes.
    pub fn look(&self) -> Look {
        if let Some(sign) = self.marked() {
            return Look::Here(sign);
        }
        let seen_ago = match self.minutes() {
            Minutes::Unread => return Look::Here(Sign::Unread),
            Minutes::Last(ago) if ago <= self.within => return Look::Here(Sign::Seen),
            Minutes::Last(ago) => Some(ago),
            Minutes::Never | Minutes::NotKept => None,
        };
        if self.woke || self.began.is_some_and(|began| began.slept_since()) {
            return Look::Here(Sign::Woke);
        }
        self.call_says(CALL_ANSWERS_WITHIN)
            .map_or(Look::Away(seen_ago), Look::Here)
    }

    /// What the mark says: there, or not to be looked at, as one in a
    /// folder this run may not search.
    fn marked(&self) -> Option<Sign> {
        match self.mark.as_ref()?.try_exists() {
            Ok(true) => Some(Sign::Mark),
            Ok(false) => None,
            Err(_) => Some(Sign::MarkUnread),
        }
    }

    /// What rhythm's minutes say: the last line that holds anything is
    /// the latest minute.
    fn minutes(&self) -> Minutes {
        let Some(seen) = &self.seen else {
            return Minutes::NotKept;
        };
        let Ok(text) = fs::read_to_string(seen) else {
            // Unread says it couldn't read, and counts him there (`look`).
            return Minutes::Unread;
        };
        let Some(last) = text
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
        else {
            return Minutes::Never;
        };
        let Ok(last) = last.parse::<u64>() else {
            return Minutes::Unread;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        Minutes::Last(Duration::from_secs(now.saturating_sub(last)))
    }

    /// What the call program says, given this long to answer: a call for
    /// anything but a plain no, and nothing when no program is asked.
    fn call_says(&self, within: Duration) -> Option<Sign> {
        let (program, arguments) = self.call.split_first()?;
        // In a group of its own, so one that hangs is stopped with
        // whatever it started.
        let Ok(mut child) = Command::new(program)
            .args(arguments)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return Some(Sign::CallUnsure);
        };
        let asked = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return match status.code() {
                        Some(0) => Some(Sign::Call),
                        Some(1) => None,
                        _ => Some(Sign::CallUnsure),
                    };
                }
                Ok(None) if asked.elapsed() < within => {
                    thread::sleep(CALL_LOOKED_AT_EVERY);
                }
                _ => {
                    // A call program that hangs is stopped and counts as a
                    // call; one already gone by the kill has nothing left
                    // to stop.
                    stop_group(child.id());
                    let _ = child.kill();
                    let _ = child.wait();
                    return Some(Sign::CallUnsure);
                }
            }
        }
    }
}

/// What rhythm's minutes of him at the machine say.
enum Minutes {
    /// This machine keeps none.
    NotKept,
    /// The file is gone, can't be read or ends in no time.
    Unread,
    /// The file reads and holds no minute: rhythm has never seen him.
    Never,
    /// How long ago the latest minute was.
    Last(Duration),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use crate::testing::seen_last;

    const TEN_MINUTES: Duration = Duration::from_mins(10);

    /// The signs with a call program that answers as this shell line does.
    fn call_answering(script: &str) -> Presence {
        Presence {
            call: vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()],
            ..Presence::unknown()
        }
    }

    #[test]
    fn test_a_machine_with_no_signs_never_counts_him_there() {
        let presence = Presence::unknown();

        assert!(
            !presence.known(),
            "a machine with no signs read as knowing where he is"
        );
        assert_eq!(presence.here(), None);
        assert_eq!(presence.look(), Look::Away(None));
    }

    #[test]
    fn test_he_is_there_while_the_mark_is() {
        let scratch = Scratch::new().unwrap();
        let mark = scratch.join("someone-at-the-machine");
        let presence = Presence {
            mark: Some(mark.clone()),
            ..Presence::unknown()
        };
        assert_eq!(presence.here(), None);

        fs::write(&mark, "").unwrap();

        assert_eq!(presence.here(), Some(Sign::Mark));
    }

    #[test]
    fn test_a_mark_that_cant_be_looked_at_counts_as_him_there_and_says_so() {
        let scratch = Scratch::new().unwrap();
        // A runtime folder that is no folder: nothing in it can be asked
        // after.
        let no_folder = crate::testing::write(&scratch.join("runtime"), "");
        let presence = Presence {
            mark: Some(no_folder.join("someone-at-the-machine")),
            ..Presence::unknown()
        };

        assert_eq!(presence.here(), Some(Sign::MarkUnread));
    }

    #[test]
    fn test_the_first_run_after_the_machine_woke_counts_him_there() {
        let scratch = Scratch::new().unwrap();
        let woke = Presence {
            seen: Some(seen_last(scratch.path(), Duration::from_hours(9))),
            within: TEN_MINUTES,
            woke: true,
            ..Presence::unknown()
        };

        assert_eq!(woke.here(), Some(Sign::Woke));
        assert_eq!(
            Presence {
                woke: false,
                ..woke
            }
            .here(),
            None
        );
    }

    /// A run that began as the machine's clocks read this, with rhythm's
    /// last minute of him nine hours old.
    #[cfg(target_os = "linux")]
    fn began_at(scratch: &Scratch, began: Clocks) -> Presence {
        Presence {
            seen: Some(seen_last(scratch.path(), Duration::from_hours(9))),
            within: TEN_MINUTES,
            began: Some(began),
            ..Presence::unknown()
        }
    }

    // Only Linux says how long a machine has slept (system.rs), and only
    // a machine that does is given the clocks a run began with.
    #[cfg(target_os = "linux")]
    #[test]
    fn test_a_run_the_machine_slept_in_the_middle_of_counts_him_there_from_then() {
        let scratch = Scratch::new().unwrap();
        let now = Clocks::now().unwrap();
        assert_eq!(began_at(&scratch, now).here(), None);

        // The run began with the machine a night less asleep than it is.
        let slept = Clocks {
            asleep: now.asleep - 8 * 60 * 60,
            ..now
        };
        let dozed = Clocks {
            asleep: now.asleep - 58,
            ..now
        };

        assert_eq!(began_at(&scratch, slept).here(), Some(Sign::Woke));
        assert_eq!(
            began_at(&scratch, dozed).here(),
            None,
            "its two clocks read a second apart"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_a_sleep_in_the_middle_of_a_run_the_kernel_doesnt_tell_of_is_read_off_the_time() {
        let scratch = Scratch::new().unwrap();
        let now = Clocks::now().unwrap();

        // The run began a night ago by the time, and the machine has been
        // awake for none of it.
        let slept = Clocks {
            time: now.time - 8 * 60 * 60,
            ..now
        };
        let dozed = Clocks {
            time: now.time - 58,
            ..now
        };
        // A time set back is no sleep.
        let set_back = Clocks {
            time: now.time + 8 * 60 * 60,
            ..now
        };
        // An hour of the run, the machine awake for all of it.
        let ran = Clocks {
            time: now.time - 60 * 60,
            awake: now.awake - 60 * 60,
            ..now
        };

        assert_eq!(began_at(&scratch, slept).here(), Some(Sign::Woke));
        assert_eq!(began_at(&scratch, dozed).here(), None);
        assert_eq!(began_at(&scratch, set_back).here(), None);
        assert_eq!(began_at(&scratch, ran).here(), None);
    }

    #[test]
    fn test_he_is_there_within_ten_minutes_of_rhythms_last_minute() {
        let scratch = Scratch::new().unwrap();
        let lately = Presence {
            seen: Some(seen_last(scratch.path(), Duration::from_mins(9))),
            within: TEN_MINUTES,
            ..Presence::unknown()
        };
        assert_eq!(lately.here(), Some(Sign::Seen));

        let longer = Presence {
            seen: Some(seen_last(scratch.path(), Duration::from_mins(11))),
            ..lately
        };

        assert_eq!(longer.here(), None);
    }

    #[test]
    fn test_past_ten_minutes_he_is_away_and_rhythm_says_since_when() {
        let scratch = Scratch::new().unwrap();
        let presence = Presence {
            seen: Some(seen_last(scratch.path(), Duration::from_mins(30))),
            within: TEN_MINUTES,
            ..Presence::unknown()
        };
        assert_eq!(presence.here(), None);
        let Look::Away(Some(ago)) = presence.look() else {
            panic!("{:?}", presence.look());
        };
        assert_eq!(ago.as_secs() / 60, 30);
    }

    #[test]
    fn test_minutes_gone_or_unreadable_count_as_him_there_and_say_so() {
        let scratch = Scratch::new().unwrap();
        let unreadable = scratch.join("seen");
        fs::write(&unreadable, "1796400000\nnot a time\n").unwrap();

        for seen in [scratch.join("gone"), unreadable] {
            let presence = Presence {
                seen: Some(seen),
                within: TEN_MINUTES,
                ..Presence::unknown()
            };
            assert_eq!(presence.here(), Some(Sign::Unread));
            assert_eq!(presence.look(), Look::Here(Sign::Unread));
        }
    }

    #[test]
    fn test_minutes_that_read_and_hold_none_are_him_never_seen() {
        let scratch = Scratch::new().unwrap();
        let presence = Presence {
            seen: Some(crate::testing::write(&scratch.join("seen"), "\n")),
            within: TEN_MINUTES,
            ..Presence::unknown()
        };

        assert_eq!(presence.here(), None);
        assert_eq!(presence.look(), Look::Away(None));
    }

    #[test]
    fn test_the_latest_minute_is_the_last_line_that_holds_anything() {
        let scratch = Scratch::new().unwrap();
        let seen = seen_last(scratch.path(), Duration::from_mins(3));
        let kept = fs::read_to_string(&seen).unwrap();
        fs::write(&seen, format!("{kept}\n  \n")).unwrap();
        let presence = Presence {
            seen: Some(seen),
            within: TEN_MINUTES,
            ..Presence::unknown()
        };

        assert_eq!(presence.here(), Some(Sign::Seen));
    }

    #[test]
    fn test_a_call_keeps_him_there_and_only_a_plain_no_ends_it() {
        assert_eq!(call_answering("exit 0").here(), Some(Sign::Call));
        assert_eq!(call_answering("exit 1").here(), None);
        assert_eq!(call_answering("exit 2").here(), Some(Sign::CallUnsure));
        assert_eq!(
            Presence {
                call: vec!["/no/such/call-program".to_owned()],
                ..Presence::unknown()
            }
            .here(),
            Some(Sign::CallUnsure)
        );
    }

    #[test]
    fn test_a_call_program_that_hangs_is_stopped_and_counts_as_a_call() {
        let scratch = Scratch::new().unwrap();
        let stopped = scratch.join("outlived");
        // What it starts would leave a file had it been left to finish,
        // as it would be were the program alone stopped.
        let hangs = call_answering(&format!("(sleep 1; : > '{}') & wait", stopped.display()));
        let asked = Instant::now();

        let said = hangs.call_says(Duration::from_millis(200));

        assert_eq!(said, Some(Sign::CallUnsure));
        assert!(
            asked.elapsed() < Duration::from_secs(1),
            "it waited {:?} for a program given 200 ms",
            asked.elapsed()
        );
        thread::sleep(Duration::from_millis(1300));
        assert!(!stopped.exists(), "the call program was left running");
    }
}
