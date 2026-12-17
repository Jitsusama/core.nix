//! Since when each realm's node has given no answer, kept between
//! rounds so a node that is only starting ends no round short.
//!
//! A machine takes a new node now and then, and the node answers
//! nothing while it starts: fourteen seconds after one began it still
//! hadn't, as seen. A round made meanwhile reads nothing for that
//! realm, which is no failure of the reader's, and a unit that failed
//! at each such start would be read as one that needs looking at. So a
//! silence ends no round short while the round after it still comes
//! within [`STARTS_WITHIN`] of the round that first met it
//! ([`starts`]): a node down for good is said by the first round
//! past that time, and where rounds come further apart than it, at
//! the first, since no round would come to say it sooner. Only the
//! ask of what a node's cells sense is given that: it is made every
//! round, so a silence there is met again at the next.
//!
//! A start is one silence, not a run of them, so an answer forgets
//! nothing: a node that dies and comes back is counted from its first
//! silence until it has gone unmet silent for a round's wait and
//! [`STARTS_WITHIN`] more ([`Silent::turn`]), counted from the end of
//! the round that last met it ([`Silent::until`]), which is where the
//! next round's wait begins: however long a round runs, it lets go of
//! nothing by its own length. That lets go as well of a silence met
//! before the reader itself was away, as over a shutdown or a
//! suspend, which says nothing of how long the node gave no answer:
//! a machine that wakes is given a start's time anew.
//!
//! A round that never reaches its end, stopped with its unit, or
//! that can't keep the count as it ends, holds its silences as met
//! at its start alone. Had it run longer than [`STARTS_WITHIN`] by
//! then, the next round lets them go and gives a node long silent a
//! start's time once more. That is left so: it takes a round of
//! more than five minutes that is then cut short, it costs that one
//! start's time and no more, since the node is said by the first
//! round past it, and holding a silence ahead to where a round may
//! end needs how long a round may run, which only its unit knows.
//!
//! When a silence began is known only from the reader's state folder
//! (`silent.json`). Where that can't be read or kept, no silence is
//! given any time: a reader that could never write the file would
//! otherwise take a node down for good as one forever starting.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::kept;

/// How long after a node's first silent round a later one may still
/// end no round short, in seconds: several times what a node takes to
/// start.
pub const STARTS_WITHIN: u64 = 300;

/// Whether a silence that has `lasted` so many seconds is one a node
/// that is starting may give, the reader's rounds coming `every`
/// seconds apart: whether the next round still comes within
/// [`STARTS_WITHIN`] of the first that met it.
#[must_use]
pub fn starts(lasted: u64, every: u64) -> bool {
    lasted.saturating_add(every) <= STARTS_WITHIN
}

/// When each realm's node was first and last met giving no answer, in
/// seconds since the epoch, by the realm.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Silent {
    met: BTreeMap<String, (u64, u64)>,
}

/// The silences' file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("silent.json")
}

impl Silent {
    /// The silences `file` keeps: none where no round has kept any, and
    /// otherwise why they can't be read.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(why) => return Err(why.to_string()),
        };
        let met = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        Ok(Self { met })
    }

    /// Lets go, at `now`, of each silence last met longer ago than a
    /// round's wait of `every` seconds and [`STARTS_WITHIN`] more: its
    /// node has answered since for as long as one is given to start,
    /// or no round was made to ask it. One stamped ahead of the clock
    /// is held as met now, so a clock set back gives it
    /// [`STARTS_WITHIN`] more and never holds it short of that for
    /// good.
    pub fn turn(&mut self, now: u64, every: u64) {
        let kept = every.saturating_add(STARTS_WITHIN);
        for (since, last) in self.met.values_mut() {
            (*since, *last) = ((*since).min(now), (*last).min(now));
        }
        self.met.retain(|_, (_, last)| now - *last <= kept);
    }

    /// Takes that `realm`'s node gave no answer at `now`, and says how
    /// many seconds since it was first met giving none: nought at the
    /// first.
    pub fn met(&mut self, realm: &str, now: u64) -> u64 {
        let (since, last) = self.met.entry(realm.to_owned()).or_insert((now, now));
        *since = (*since).min(now);
        *last = now;
        now - *since
    }

    /// Holds each silence last met at `met`, a round's start, as met
    /// until `ended`, that round's end, and says whether any was moved
    /// on.
    pub fn until(&mut self, met: u64, ended: u64) -> bool {
        let mut moved = false;
        for (_, last) in self.met.values_mut() {
            if *last == met && ended > met {
                *last = ended;
                moved = true;
            }
        }
        moved
    }

    /// Lets go of `name`'s silence, an answer having come where one
    /// ends it (away.rs), and says whether it held one.
    pub fn heard(&mut self, name: &str) -> bool {
        self.met.remove(name).is_some()
    }

    /// Forgets every realm `named` doesn't hold, so a realm the machine
    /// left leaves no silence behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.met.retain(|realm, _| named(realm));
    }

    /// Keeps the silences at `file`, its owner's alone, or leaves no
    /// file where there are none.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        if self.met.is_empty() {
            return match fs::remove_file(file) {
                Err(why) if why.kind() != io::ErrorKind::NotFound => Err(why),
                _ => Ok(()),
            };
        }
        kept::write(
            file,
            &serde_json::to_vec(&self.met).map_err(io::Error::other)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_silence_is_counted_from_its_first_round_whatever_answered_between() {
        let mut silent = Silent::default();
        for (now, lasted) in [(1000, 0), (1060, 60), (1300, 300)] {
            assert_eq!(silent.met("work", now), lasted, "at {now}");
        }
        assert_eq!(
            silent.met("home", 1300),
            0,
            "another realm's silence is its own"
        );
        // Rounds its node answered say nothing of it until it has gone
        // unmet a round's wait and five minutes more.
        silent.turn(1660, 60);
        assert_eq!(
            silent.met("work", 1660),
            660,
            "one last met six minutes ago is the same silence still"
        );
        silent.turn(2021, 60);
        assert_eq!(
            (silent.met("work", 2021), silent.met("home", 2021)),
            (0, 0),
            "and one second past that it is let go, so the next is new"
        );
    }

    #[test]
    fn a_silence_stamped_ahead_of_the_clock_is_held_as_met_now() {
        let mut silent = Silent::default();
        silent.met("work", 5000);
        silent.turn(900, 60);
        assert_eq!(
            (silent.met("work", 900), silent.met("work", 960)),
            (0, 60),
            "it is counted from now, and on from there"
        );
        silent.met("home", 5000);
        assert_eq!(
            silent.met("home", 4000),
            0,
            "as is one met before the clock was turned"
        );
    }

    #[test]
    fn a_silence_stamped_ahead_is_counted_from_the_round_that_found_it_so() {
        let mut silent = Silent::default();
        silent.met("work", 5000);
        silent.turn(900, 60);
        silent.turn(1000, 60);
        assert_eq!(
            silent.met("work", 1000),
            100,
            "a round that didn't meet it again counts it from the round that found it \
             stamped ahead, at 900, not from its own time"
        );
        let mut silent = Silent::default();
        silent.met("work", 5000);
        silent.turn(900, 60);
        silent.turn(1261, 60);
        assert_eq!(
            silent,
            Silent::default(),
            "and it is let go a round's wait and five minutes after that round, not held \
             until the clock passes its stamp"
        );
    }

    #[test]
    fn only_a_silence_its_round_met_is_held_to_that_rounds_end() {
        let mut silent = Silent::default();
        silent.met("home", 1000);
        silent.met("work", 1060);
        let as_met = silent.clone();
        assert!(
            !silent.until(1060, 1060),
            "a round that ended as it began moves none on"
        );
        assert!(
            !silent.until(1060, 1000),
            "nor does an end said before its start, which no round's is"
        );
        assert_eq!(silent, as_met, "and each leaves all as it was met");

        assert!(
            silent.until(1060, 1090),
            "a round that ran moves on what it met"
        );

        // Rounds 60 s apart let go what was last met more than 360 s
        // ago: 1421 is 331 s past 1090, 361 s past 1060 and 421 s
        // past 1000.
        silent.turn(1421, 60);
        assert_eq!(
            (silent.met("home", 1421), silent.met("work", 1421)),
            (0, 361),
            "the one it met is held as met at its end, at 1090 and not at 1060, so it \
             stands, silent since 1060; the one an earlier round met stays as last met \
             at 1000, so it is let go and met anew"
        );
    }

    #[test]
    fn a_silence_may_be_a_start_only_while_the_next_round_comes_within_five_minutes() {
        for (lasted, every, may) in [
            (0, 60, true),
            (240, 60, true),
            (241, 60, false),
            (0, 300, true),
            (1, 300, false),
            (0, 301, false),
            (0, u64::MAX, false),
        ] {
            assert_eq!(
                starts(lasted, every),
                may,
                "{lasted} s silent, rounds {every} s apart"
            );
        }
    }

    #[test]
    fn silences_are_kept_for_their_owner_alone_and_none_leaves_no_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        assert_eq!(
            Silent::read(&file),
            Ok(Silent::default()),
            "none kept is none"
        );
        let mut silent = Silent::default();
        silent.met("work", 1000);
        silent.met("work", 1060);
        silent.met("gone", 1000);
        silent.keep_only(|realm| realm == "work");
        silent.keep(&file).expect("they are kept");
        assert_eq!(
            Silent::read(&file),
            Ok(silent.clone()),
            "what was kept is read back as it was"
        );
        let mode = fs::metadata(&file)
            .expect("the file is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the silences are their owner's alone");
        silent.keep_only(|_| false);
        silent.keep(&file).expect("none are kept");
        assert_eq!(
            fs::read_dir(folder.path())
                .expect("the folder is read")
                .count(),
            0,
            "with none to keep neither the file nor its draft is left"
        );
    }

    #[test]
    fn silences_that_cant_be_read_say_why() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        fs::write(&file, "{\"work\": ").expect("half a file is written");
        let why = Silent::read(&file).expect_err("half a file is no silences");
        assert!(why.contains("EOF"), "{why}");
    }
}
