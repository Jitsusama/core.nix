//! A machine's day: the tally its lends are counted in as a file keeps
//! it, and what one more request is weighed against, for the machine
//! itself and for a room beside it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::plain_file;

use super::refusal::{Refusal, faulted, refused};
use super::spend::dollars;
use super::{BESIDE_PART, Lender, Spending, lock_file, write_whole};

/// Counts one more request in `machine`'s `tally` of the day, and what
/// it reserves, or refuses it where that would pass its `limits`.
pub(super) fn within_its_day(
    machine: &str,
    limits: Limits,
    tally: &mut Tally,
) -> Result<(), Refusal> {
    if tally.requests >= limits.requests {
        return Err(refused(
            429,
            format!("{machine} has made its {} requests today", limits.requests),
        ));
    }
    if let Some(spending) = limits.spending {
        if tally.spent.saturating_add(spending.reserved) > spending.most {
            return Err(refused(
                429,
                format!(
                    "{machine} has spent ${} of its ${} today, too little left for \
                     this request's most, ${}",
                    dollars(tally.spent),
                    dollars(spending.most),
                    dollars(spending.reserved)
                ),
            ));
        }
        tally.spent += spending.reserved;
    }
    tally.requests += 1;
    Ok(())
}

/// Why `machine` lends `sibling`, a room beside it, no more of its
/// hand for now, where one more request, or what this one reserves,
/// would take its day's `tally` past one part in [`BESIDE_PART`] of
/// what its `limits` let it make or spend: the request is weighed
/// with what the day holds, so the rest stays whole for `machine`'s
/// own sessions. For now and not for the day, since what a day holds
/// falls as its lends settle or are given back.
pub(super) fn kept_from_beside(
    machine: &str,
    sibling: &str,
    limits: Limits,
    tally: &Tally,
) -> Option<String> {
    let passes = |used: u64, most: u64| used.saturating_mul(BESIDE_PART) > most;
    let lends = format!("would pass the one part in {BESIDE_PART} it lends the rooms beside it");
    if passes(tally.requests.saturating_add(1), limits.requests) {
        return Some(format!(
            "{machine} lends {sibling}, a room beside it, no more for now: {} of its {} \
             requests a day are made, and one more {lends}",
            tally.requests, limits.requests
        ));
    }
    let spending = limits.spending?;
    passes(tally.spent.saturating_add(spending.reserved), spending.most).then(|| {
        format!(
            "{machine} lends {sibling}, a room beside it, no more for now: ${} of its ${} a \
             day is spent or held, and this request at its most {lends}",
            dollars(tally.spent),
            dollars(spending.most)
        )
    })
}

/// A day's tally by machine, as `file` keeps it; none where there is no
/// file yet.
pub(super) fn kept(file: &Path) -> Result<BTreeMap<String, u64>, Refusal> {
    let unread = |why: String| refused(503, format!("the day's tally can't be read: {why}"));
    match plain_file::read(file) {
        Ok(text) => serde_json::from_slice(&text).map_err(|error| unread(error.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(unread(error.to_string())),
    }
}

/// How long a lend waits for another node's hold on the day's counts,
/// a moment at a time, before refusing, so a node stopped holding them
/// never stops this one.
const COUNTS_WITHIN: Duration = Duration::from_millis(200);

/// The day's counts, held as a lock on the folder's `counts.lock` and
/// let go as this drops.
///
/// A lock on a file is the open file's, so a process the node starts
/// while a count is kept holds a copy of it until it runs its own
/// program, and under load that is longer than the next lend waits.
/// Unlocking as it drops lets go through every copy at once, so a
/// count kept leaves the counts free for the next.
struct Counts(fs::File);

impl Drop for Counts {
    fn drop(&mut self) {
        // Closing the file lets go anyway once every copy is closed.
        let _ = rustix::fs::flock(&self.0, rustix::fs::FlockOperation::Unlock);
    }
}

impl std::ops::Deref for Counts {
    type Target = fs::File;

    fn deref(&self) -> &fs::File {
        &self.0
    }
}

/// How many requests a lend's machine may make a day, and what a model's
/// may spend.
#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    pub(super) requests: u64,
    pub(super) spending: Option<Spending>,
}

/// One machine's day, as the lender keeps it.
#[derive(Debug, Default)]
pub(super) struct Tally {
    /// The requests it made.
    requests: u64,
    /// What it spent and holds reserved, in millionths of a dollar.
    spent: u64,
}

impl Lender {
    /// Counts a request of `machine`'s against its `limits`, refusing it
    /// once the day's requests are made or where what it may spend would
    /// pass what is left of the day's, and answering the day it counted
    /// in. A model's reserves the most it may spend, so requests asked at
    /// once can't pass the cap together. Where the counts themselves can't
    /// be kept, as where the state folder faults, another lender may lend
    /// it, since this one can't count it, though nothing refused it.
    pub(super) fn count(&self, machine: &str, limits: Limits) -> Result<String, Refusal> {
        let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
        self.counted(machine, &day, |tally| {
            within_its_day(machine, limits, tally)
        })
        .map_err(faulted)?;
        Ok(day)
    }

    /// Counts a request a room beside `machine`, `sibling`, borrows of
    /// what `machine` was handed: in `machine`'s own day against its
    /// `limits`, as [`Self::count`] does, and again under `sibling`'s
    /// name, which has no limits of its own, so the day's files say who
    /// used the hand. Refused where it would take `machine`'s day,
    /// every sibling's lends in it, past one part in [`BESIDE_PART`]
    /// of either, which the log says the first time a day it refuses
    /// `sibling` so, and no more that day: what a day holds falls as
    /// its lends settle, so one refused may be lent again.
    pub(super) fn count_beside(
        &self,
        machine: &str,
        sibling: &str,
        limits: Limits,
    ) -> Result<String, Refusal> {
        let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
        let mut kept_back = None;
        let counted = self.counted(machine, &day, |tally| {
            if let Some(why) = kept_from_beside(machine, sibling, limits, tally) {
                kept_back = Some(why.clone());
                return Err(refused(429, why));
            }
            within_its_day(machine, limits, tally)
        });
        if let Some(why) = kept_back {
            let said = (day.clone(), sibling.to_owned());
            let mut halved = self
                .halved
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            halved.retain(|(on, _)| *on == day);
            if halved.insert(said) {
                said!(
                    "mycelium: {why}; the log says so once a day for {sibling}, however often \
                     it is refused so"
                );
            }
        }
        counted.map_err(faulted)?;
        let reserved = limits.spending.map_or(0, |spending| spending.reserved);
        let under_its_name = self.counted(sibling, &day, |tally| {
            tally.requests += 1;
            tally.spent += reserved;
            Ok(())
        });
        if let Err(refusal) = under_its_name {
            self.uncount(machine, &day, reserved);
            return Err(faulted(refusal));
        }
        Ok(day)
    }

    /// Settles a model request of `machine`'s counted on `day` to what it
    /// was `charged` in place of what it `reserved`, answering what the
    /// machine has spent that day.
    pub(super) fn settle(
        &self,
        machine: &str,
        day: &str,
        reserved: u64,
        charged: u64,
    ) -> Option<u64> {
        let mut spent = None;
        match self.counted(machine, day, |tally| {
            tally.spent = tally.spent.saturating_sub(reserved).saturating_add(charged);
            spent = Some(tally.spent);
            Ok(())
        }) {
            Ok(()) => spent,
            Err(refusal) => {
                said!(
                    "mycelium: a request of {machine}'s can't be settled, so it stays charged \
                     its most: {}",
                    refusal.why
                );
                None
            }
        }
    }

    /// Gives back a request of `machine`'s counted on `day`, and what it
    /// `reserved`, which the lender couldn't carry for a fault of its
    /// own; to that day, though another has begun since.
    pub(super) fn uncount(&self, machine: &str, day: &str, reserved: u64) {
        if let Err(refusal) = self.counted(machine, day, |tally| {
            tally.requests = tally.requests.saturating_sub(1);
            tally.spent = tally.spent.saturating_sub(reserved);
            Ok(())
        }) {
            said!(
                "mycelium: a request of {machine}'s can't be given back: {}",
                refusal.why
            );
        }
    }

    /// Changes `machine`'s tally of `day` as `changing` says, keeping it
    /// whole: within this node by its lock, and across every node on the
    /// machine by a lock on the folder's `counts.lock`, so two lending
    /// nodes, which only one should be, lose no count. Its requests are
    /// kept in `counts-DAY.json` and what it spent in `spent-DAY.json`.
    fn counted(
        &self,
        machine: &str,
        day: &str,
        changing: impl FnOnce(&mut Tally) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let _held = self
            .counting
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _locked = self
            .locked()
            .map_err(|error| refused(503, format!("the day's counts can't be locked: {error}")))?;
        let counts_file = self.folder.join(format!("counts-{day}.json"));
        let spent_file = self.folder.join(format!("spent-{day}.json"));
        let mut counts = kept(&counts_file)?;
        let mut spent = kept(&spent_file)?;
        let mut tally = Tally {
            requests: counts.get(machine).copied().unwrap_or_default(),
            spent: spent.get(machine).copied().unwrap_or_default(),
        };
        changing(&mut tally)?;
        let was_spent = spent.get(machine).copied().unwrap_or_default();
        counts.insert(machine.to_owned(), tally.requests);
        spent.insert(machine.to_owned(), tally.spent);
        // What it spent first, so a count kept with no spend beside it
        // never lets a request through uncharged.
        if tally.spent != was_spent {
            write_whole(&self.folder, &spent_file, &spent)
                .map_err(|error| refused(503, format!("the day's spend can't be kept: {error}")))?;
        }
        write_whole(&self.folder, &counts_file, &counts)
            .map_err(|error| refused(503, format!("the day's count can't be kept: {error}")))
    }

    /// The folder's `counts.lock`, held for as long as what it answers
    /// lives, waiting at most [`COUNTS_WITHIN`] for another node holding
    /// it, since this runs on the node's only thread.
    fn locked(&self) -> io::Result<Counts> {
        let lock = lock_file(&self.folder, "counts.lock")?;
        let began = Instant::now();
        loop {
            match rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(Counts(lock)),
                Err(rustix::io::Errno::WOULDBLOCK) if began.elapsed() < COUNTS_WITHIN => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(rustix::io::Errno::WOULDBLOCK) => {
                    return Err(io::Error::other("another node holds them"));
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::AsFd as _;

    use super::*;

    /// A lender that keeps its counts under `dir`, of a lend that
    /// names nothing.
    fn lender_under(dir: &Path) -> Lender {
        Lender::new(dir.join("lend.json"), Vec::new(), dir.join("lend"), None)
    }

    // A lock on a file is the open file's, so a process the node starts
    // while a count is kept holds a copy of that lock until it runs its
    // own program, which under load is longer than a lend waits. A
    // count kept is let go through every copy, so the next lend is
    // counted and not refused as if another node held the day's counts.
    #[test]
    fn a_lend_is_counted_while_a_copy_of_the_lock_a_count_before_it_held_is_open() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = lender_under(dir.path());
        let held = lender.locked().expect("the day's counts are locked");
        let copy = held
            .as_fd()
            .try_clone_to_owned()
            .expect("a copy of the open lock, as a process started meanwhile holds");
        drop(held);

        let counted = lender.counted("wren", "2026-12-14", |tally| {
            tally.requests += 1;
            Ok(())
        });

        assert_eq!(
            counted.map_err(|refusal| refusal.why),
            Ok(()),
            "a lend is counted while a copy of the lock before it is open"
        );
        let kept = kept(&dir.path().join("lend").join("counts-2026-12-14.json"));
        assert_eq!(
            kept.map_err(|refusal| refusal.why),
            Ok(BTreeMap::from([("wren".to_owned(), 1)])),
            "wren's one request is kept"
        );
        drop(copy);
    }

    // Two nodes that count at once both keep their counts only where
    // the second is kept out while the first counts, so a second lock
    // is refused for as long as the first stands, and taken once it is
    // let go.
    #[test]
    fn a_second_lock_on_the_days_counts_is_refused_until_the_first_is_let_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = lender_under(dir.path());
        let held = lender.locked().expect("the day's counts are locked");

        let second = lender.locked().map(drop);

        assert_eq!(
            second.map_err(|error| error.to_string()),
            Err("another node holds them".to_owned()),
            "wanted a second lock refused while the first stands"
        );
        drop(held);
        assert_eq!(
            lender.locked().map(drop).map_err(|error| error.to_string()),
            Ok(()),
            "wanted the counts locked anew once the first is let go"
        );
    }
}
