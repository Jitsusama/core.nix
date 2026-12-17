//! What a hold's program uses of the processor while nothing
//! presents in it, by which the judge tells one that stands still
//! from one that works.
//!
//! A program in which nothing presents for the judge's bound is one
//! of two things. It stands at a question on a terminal nobody has,
//! or it is a start that runs late, as a pi does on a loaded
//! machine. Measured on 16 December 2026: a pi that began itself
//! again used over a second of the processor in every second of the
//! 29 it took to present, and one standing at pi's own question used
//! none in 75 seconds. That day a start that took over 45 seconds
//! was told to its web as not presenting, which it was not.
//!
//! So the judge reads what the hold's program and every process
//! below it have used, as the kernel keeps it ([`Read::below`]), and
//! holds each count to the bound that fits what it reads
//! ([`Works::found`]). A program that has used no more than
//! [`STILL_MOST`] for [`STILL_FOR`] by the judge's bound is judged
//! at that bound, and said to use no processor. One that works is
//! read again [`STILL_FOR`] after each read that found it moved, and
//! judged at the first that finds it still; at [`WORKING_MOST`] it
//! is judged whatever it uses, and said to be working still, so none
//! is hidden for good. A program whose number changed between two
//! reads was begun again, and has worked. Where the kernel says
//! nothing of the program, as on a machine with no `/proc`, or of a
//! hold that names no process, the count is judged at the judge's
//! bound as it was before this file, and nothing is said of the
//! processor.
//!
//! The first read is made [`STILL_FOR`] before the judge's bound, so
//! the read at the bound has one to hold against. A count is read
//! seven times at the most, and all the counts due at one look by
//! one listing of the kernel's processes; nothing is read where no
//! count waits.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;

use super::super::Holdings;
use super::judge::{Counted, NOT_PRESENTING_AFTER};
use crate::node::{Processes, Shared};
use crate::store::Store;

/// How long a program in which nothing presents uses no processor
/// before it is taken as standing still: twice the fifteen seconds a
/// start on a loaded worker machine takes to present.
pub(super) const STILL_FOR: Duration = Duration::from_secs(30);

/// The most clock ticks a program that stands still uses over
/// [`STILL_FOR`], a twentieth of a second where a second has a
/// hundred: a pi at a question used none, and one that starts uses
/// twenty times that in each second.
pub(super) const STILL_MOST: u64 = 5;

/// How long a program that works may run with nothing presenting in
/// it before it is judged all the same: six times the 29 seconds a
/// start with the machine to itself took to present.
const WORKING_MOST: Duration = Duration::from_secs(3 * 60);

/// What the judge found of a count, as it judged it.
#[derive(Clone, Copy)]
pub(in crate::node::worker) enum Found {
    /// The kernel said nothing of the hold's program.
    Unread,
    /// Its program had used no processor for this many seconds.
    Still(u64),
    /// Its program was working still at [`WORKING_MOST`].
    Working,
}

/// What a hold's program was last seen to have used.
struct Seen {
    /// The count it is of, by when that began.
    of: Instant,
    /// The program's number, and what it and every process below it
    /// had used, in clock ticks, when it was last seen to move; none
    /// where the kernel said nothing of it.
    used: Option<(u32, u64)>,
    /// When that was.
    at: Instant,
}

/// What each hold's program that is counted was last seen to have
/// used, by the hold's wake.
#[derive(Default)]
pub(super) struct Works {
    seen: HashMap<String, Seen>,
}

impl Works {
    /// What is kept of the hold `wake` wakes for the count `counted`.
    fn of(&self, wake: &str, counted: Counted) -> Option<&Seen> {
        (self.seen.get(wake)).filter(|seen| seen.of == counted.since())
    }

    /// When the hold `wake` wakes is next read, and judged where it
    /// is found still, for the count `counted`.
    pub(super) fn next(&self, wake: &str, counted: Counted) -> Instant {
        let since = counted.since();
        let Some(seen) = self.of(wake, counted) else {
            return since + NOT_PRESENTING_AFTER.saturating_sub(STILL_FOR);
        };
        let still = (seen.at + STILL_FOR).max(since + NOT_PRESENTING_AFTER);
        still.min(since + WORKING_MOST)
    }

    /// What the judge finds of the count `counted` of the hold
    /// `wake` wakes, where it is to be judged now.
    pub(super) fn found(&self, wake: &str, counted: Counted) -> Option<Found> {
        let (now, since) = (Instant::now(), counted.since());
        if now < since + NOT_PRESENTING_AFTER {
            return None;
        }
        let Some(seen) = self.of(wake, counted).filter(|seen| seen.used.is_some()) else {
            return Some(Found::Unread);
        };
        if now >= seen.at + STILL_FOR {
            return Some(Found::Still(now.duration_since(seen.at).as_secs()));
        }
        (now >= since + WORKING_MOST).then_some(Found::Working)
    }

    /// Keeps that the program of the hold `wake` wakes has `used`
    /// this much by now, for the count `counted`: as moved now,
    /// unless it is the program last seen and has used no more than
    /// [`STILL_MOST`] since.
    fn sees(&mut self, wake: String, counted: Counted, used: Option<(u32, u64)>) {
        let still = self.of(&wake, counted).is_some_and(|seen| {
            (seen.used.zip(used)).is_some_and(|((program, was), (now, is))| {
                program == now && is.abs_diff(was) <= STILL_MOST
            })
        });
        if !still {
            let (of, at) = (counted.since(), Instant::now());
            self.seen.insert(wake, Seen { of, used, at });
        }
    }

    /// Forgets each hold that is none of `waits`, the counts still
    /// to be judged.
    pub(super) fn keeps(&mut self, waits: &[(String, Counted)]) {
        (self.seen).retain(|wake, seen| {
            (waits.iter()).any(|(waits, counted)| waits == wake && counted.since() == seen.of)
        });
    }
}

/// What each process has used, as one listing of the kernel's says.
struct Read(HashMap<u32, (u32, u64)>);

impl Read {
    /// Each process `procs` lists, Linux's `/proc` or a stand-in:
    /// its parent, and the processor time it has used and waited out
    /// of its children, in clock ticks, as its `stat` says in its
    /// fourth field and its fourteenth to seventeenth.
    fn of(procs: &Path) -> Self {
        let mut all = HashMap::new();
        let listed = fs::read_dir(procs).into_iter().flatten();
        for entry in listed.filter_map(Result::ok) {
            let Some(one) = (entry.file_name().to_str()).and_then(|name| name.parse::<u32>().ok())
            else {
                continue;
            };
            // A process that ended since it was listed has no
            // `stat` left, and one gone has used nothing to count.
            let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            // The name may hold a bracket or a space, so what follows
            // its last closing bracket is read.
            let Some((_, after)) = stat.rsplit_once(')') else {
                continue;
            };
            let fields: Vec<&str> = after.split_whitespace().collect();
            let parent = fields.get(1).and_then(|parent| parent.parse::<u32>().ok());
            let used: u64 = (fields.iter().skip(11).take(4))
                .filter_map(|ticks| ticks.parse::<u64>().ok())
                .sum();
            if let Some(parent) = parent {
                all.insert(one, (parent, used));
            }
        }
        Self(all)
    }

    /// What the process `pid` and each process below it have used.
    /// None where `pid` is not listed.
    fn below(&self, pid: u32) -> Option<u64> {
        let (_, mut used) = *self.0.get(&pid)?;
        let (mut above, mut taken) = (vec![pid], vec![pid]);
        // Each process is taken once, so a parent that names itself
        // ends the walk.
        while let Some(parent) = above.pop() {
            for (child, (of, ticks)) in &self.0 {
                if *of == parent && !taken.contains(child) {
                    used = used.saturating_add(*ticks);
                    above.push(*child);
                    taken.push(*child);
                }
            }
        }
        Some(used)
    }
}

/// What says, of a hold by its wake, the number of its program and
/// what that program and each process below it have used, by one
/// listing of the kernel's made as this is called. It says nothing
/// of a hold not kept, and of none where the kernel says no such
/// time.
pub(super) fn used_now<S: Store>(shared: &Shared<S>) -> impl Fn(&str) -> Option<(u32, u64)> {
    let holds = crate::hold::held(&shared.held);
    let read = match shared.processes.kernel() {
        Processes::Folder(procs) => Some(Read::of(procs)),
        _ => None,
    };
    move |wake: &str| {
        let id = Path::new(wake).file_stem()?.to_str()?;
        let program = holds.iter().find(|one| one.id == id)?.pid;
        Some((program, read.as_ref()?.below(program)?))
    }
}

impl Holdings {
    /// Reads what the program of each hold that is counted has used,
    /// where its next read has come ([`Works::next`]), as a look is
    /// made and before it judges. Nothing is read of the kernel
    /// where no read has come.
    pub(in crate::node::worker) fn reads_work<S: Store>(&self, shared: &Shared<S>) {
        let now = Instant::now();
        let due: Vec<(String, Counted)> = {
            let held = self.lock();
            let waits = held.waits().into_iter();
            waits
                .filter(|(wake, counted)| held.judge.works.next(wake, *counted) <= now)
                .collect()
        };
        // A folder of holds that can't be read names no program, so
        // what was seen stands as it was.
        if due.is_empty() || !crate::hold::can_be_read(&shared.held) {
            return;
        }
        let used = used_now(shared);
        let seen: Vec<_> = (due.into_iter())
            .map(|(wake, counted)| {
                let used = used(&wake);
                (wake, counted, used)
            })
            .collect();
        let mut held = self.lock();
        for (wake, counted, used) in seen {
            held.judge.works.sees(wake, counted, used);
        }
    }
}
