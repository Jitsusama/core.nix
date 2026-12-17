//! Since when each host has been read none of by programs that each
//! said what they ask isn't answering, kept between rounds so a
//! daemon that is only starting ends no round short.
//!
//! A reader's program often asks a daemon of the machine's own, as the
//! calendar's asks the one that holds the meetings. A machine takes
//! new daemons at each update, and one that has just started answers
//! nothing yet or says to try again: three seconds after one began it
//! still did, as seen. A round made meanwhile reads none of that host,
//! which is no failure of the reader's, and a unit that failed at each
//! update would be read as one that needs looking at. So a host whose
//! every program ended [`AWAY`] leaves its round no shorter while its
//! next read still comes within [`STARTS_WITHIN`] of the round that
//! first met it so, as a node that gave no answer does (silent.rs):
//! a daemon down for good is said by the first round past that time.
//! A program that ended any other way, or was stopped at its time,
//! is given nothing: only those two ends say that what it asks may
//! answer a moment on.
//!
//! The first round that reads some of a host lets its count go
//! ([`Away::heard`]), so a later outage is given the same time and no
//! more. A host flapping between the two is so never said, which is
//! left: each read between says what it holds.
//!
//! When a host was first met so is known only from the reader's state
//! folder (`away.json`). Where that can't be read or kept, or the
//! reader wasn't told how far apart its rounds come, no host is given
//! any time: a reader that could never write the file would otherwise
//! take a daemon down for good as one forever starting.

use std::path::{Path, PathBuf};

use crate::silent::{STARTS_WITHIN, Silent, starts};

/// How a program ends where what it asks gave no answer, and where it
/// said to try again: the shared table's `unavailable` and
/// `try-again`, as a reader's program ends where its daemon didn't
/// answer or hasn't yet heard its source.
pub const AWAY: [i32; 2] = [69, 75];

/// The count's file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("away.json")
}

/// The hosts' count, for one round.
#[derive(Debug)]
pub struct Away {
    met: Silent,
    file: PathBuf,
    /// Whether the count was read as the last round kept it.
    read: bool,
    /// How far apart the reader's rounds come, where it was told.
    apart: Option<u64>,
}

impl Away {
    /// The count kept in the reader's `state` folder as it stands at
    /// `now`, for a reader whose rounds come `apart` seconds apart and
    /// whose hosts are each read at most `widest` seconds apart, and
    /// why it couldn't be read, where it couldn't: it then counts
    /// anew, the file put right at once where it can be so the next
    /// round reads it, and gives no host a start's time this round. A
    /// host last
    /// met longer ago than its widest wait and [`STARTS_WITHIN`] more
    /// is let go, as one nothing wants any more is never tried again.
    pub fn read(state: &Path, now: u64, apart: Option<u64>, widest: u64) -> (Self, Option<String>) {
        let file = file(state);
        let (mut met, unread) = match Silent::read(&file) {
            Ok(met) => (met, None),
            Err(why) => (Silent::default(), Some(why)),
        };
        met.turn(now, widest.max(apart.unwrap_or(0)));
        let read = unread.is_none();
        if !read {
            // Left as it is, every round after would say it unread.
            let _ = met.keep(&file);
        }
        let away = Self {
            met,
            file,
            read,
            apart,
        };
        (away, unread)
    }

    /// Takes that `host`, read at most each `every` seconds, was read
    /// none of at `now` by programs that each ended [`AWAY`], and says
    /// how many seconds since it was first met so where it may be one
    /// whose daemon is starting: where its next read still comes
    /// within [`STARTS_WITHIN`] of the first. None where it is past
    /// that, the count wasn't read, or the reader wasn't told how far
    /// apart its rounds come. Why the count couldn't be kept, where it
    /// couldn't, which gives the host no time either.
    pub fn met(&mut self, host: &str, every: u64, now: u64) -> Result<Option<u64>, String> {
        let lasted = self.met.met(host, now);
        self.met.keep(&self.file).map_err(|why| why.to_string())?;
        let waits = self.apart.filter(|_| self.read);
        Ok(waits
            .filter(|&apart| starts(lasted, apart.max(every)))
            .map(|_| lasted))
    }

    /// Lets go of `host`'s count, some of it having been read, or
    /// says why that couldn't be kept.
    pub fn heard(&mut self, host: &str) -> Result<(), String> {
        if !self.met.heard(host) {
            return Ok(());
        }
        self.met.keep(&self.file).map_err(|why| why.to_string())
    }

    /// What a round says of `host`, `wanted` units of which it was
    /// asked, where it is given a start's time `lasted` seconds after
    /// it was first met so.
    pub fn said(host: &str, wanted: usize, lasted: u64) -> String {
        format!(
            "nothing was read of {host}, which {wanted} wanted units are of, by programs that \
             each ended saying what they ask isn't answering, as one whose daemon is starting \
             does, so the round is no shorter for it while its next read comes within \
             {STARTS_WITHIN} s of the first such, {lasted} s ago"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> tempfile::TempDir {
        tempfile::tempdir().expect("a folder")
    }

    #[test]
    fn a_host_is_given_a_starts_time_from_the_first_round_that_met_it_away() {
        let state = state();
        let at = |now: u64| {
            let (mut away, unread) = Away::read(state.path(), now, Some(60), 60);
            assert_eq!(unread, None, "the count is read at {now}");
            away.met("work", 30, now)
        };

        assert_eq!(at(1000), Ok(Some(0)), "the first round");
        assert_eq!(at(1060), Ok(Some(60)), "a minute on");
        assert_eq!(at(1240), Ok(Some(240)), "its last round within the time");
        assert_eq!(at(1300), Ok(None), "the next would come past five minutes");
        assert_eq!(at(1360), Ok(None), "and it stays said after");
    }

    #[test]
    fn a_host_heard_is_let_go_so_a_later_outage_is_given_the_same_time() {
        let state = state();
        let (mut away, _) = Away::read(state.path(), 1000, Some(60), 60);
        assert_eq!(away.met("work", 30, 1000), Ok(Some(0)));
        let (mut away, _) = Away::read(state.path(), 1300, Some(60), 60);
        assert_eq!(away.met("work", 30, 1300), Ok(None), "past its time");

        let (mut away, _) = Away::read(state.path(), 1360, Some(60), 60);
        assert_eq!(away.heard("work"), Ok(()));
        assert!(
            !file(state.path()).exists(),
            "no file is left where no host is counted"
        );
        assert_eq!(away.heard("work"), Ok(()), "one not counted is no failure");

        let (mut away, _) = Away::read(state.path(), 1420, Some(60), 60);
        assert_eq!(away.met("work", 30, 1420), Ok(Some(0)), "counted anew");
    }

    #[test]
    fn a_host_read_seldom_is_counted_by_its_own_wait() {
        let state = state();
        let (mut away, _) = Away::read(state.path(), 1000, Some(10), 300);
        assert_eq!(
            away.met("slow", 300, 1000),
            Ok(Some(0)),
            "its next read comes five minutes on, just within a start's time"
        );
        // Counted by the rounds' wait alone it would have been let go
        // by now, and be given a start's time at every read.
        let (mut away, _) = Away::read(state.path(), 1320, Some(10), 300);
        assert_eq!(
            away.met("slow", 300, 1320),
            Ok(None),
            "and that read meets the same outage still, not one counted anew"
        );
    }

    #[test]
    fn no_host_is_given_time_where_the_count_cant_be_trusted() {
        let untold = state();
        let (mut away, _) = Away::read(untold.path(), 1000, None, 60);
        assert_eq!(
            away.met("work", 30, 1000),
            Ok(None),
            "a reader not told how far apart its rounds come"
        );

        let unread = state();
        std::fs::write(file(unread.path()), "not a count").expect("a file that is no count");
        let (mut away, why) = Away::read(unread.path(), 1000, Some(60), 60);
        assert!(why.is_some(), "why it couldn't be read is said");
        assert!(
            !file(unread.path()).exists(),
            "and it is put right though no host is counted"
        );
        assert_eq!(
            away.met("work", 30, 1000),
            Ok(None),
            "counted anew, no time"
        );
        let (mut away, why) = Away::read(unread.path(), 1060, Some(60), 60);
        assert_eq!(why, None, "and kept so the next round reads it");
        assert_eq!(away.met("work", 30, 1060), Ok(Some(60)));

        let unkept = state();
        let (mut away, _) = Away::read(unkept.path(), 1000, Some(60), 60);
        std::fs::create_dir(file(unkept.path())).expect("a folder in the file's place");
        assert!(
            away.met("work", 30, 1000).is_err(),
            "one that can't be kept is said, and gives no time"
        );
    }
}
