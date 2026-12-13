//! When a pass settles to measure what it took: a routine pass once what
//! has gone unmeasured predicts enough for a measure to mean anything or
//! as it ends, a command alone, and a pass reaching for room after every
//! batch. Apart from `pass`'s scenarios so neither file passes 800 lines.

use crate::pass::{FakeDisk, FakeReclaimer, Shared, temps, thresholds};
use disk_guard::band::Band;
use disk_guard::pass::{End, Goal, Learned, Report, pass};
use disk_guard::plan::{Candidate, Class};
use std::collections::BTreeMap;
use std::path::PathBuf;

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

/// What a pass left behind it.
pub(crate) struct Ran {
    pub(crate) report: Report,
    /// How many times it settled the disk.
    pub(crate) settles: usize,
    pub(crate) taken: Vec<PathBuf>,
    pub(crate) learned: Learned,
}

/// A pass with `goal` over `candidates` on `disk`, healthy before it,
/// stopped once it has taken `stops_after` where that says. `frees` says
/// what a path frees where that isn't its size.
pub(crate) fn passed(
    disk: FakeDisk,
    candidates: &[Candidate],
    goal: Goal,
    stops_after: Option<usize>,
    frees: BTreeMap<PathBuf, u64>,
) -> Ran {
    let disk = std::cell::RefCell::new(disk);
    let mut reclaimer = FakeReclaimer {
        disk: &disk,
        frees,
        kept: Vec::new(),
        taken: Vec::new(),
        stops_after,
        waits: false,
        held: 0,
    };
    let mut learned = Learned::default();
    let report = pass(
        &mut Shared(&disk),
        &mut reclaimer,
        candidates,
        &thresholds(),
        Band::Healthy,
        goal,
        &mut learned,
    );
    Ran {
        report,
        settles: disk.borrow().settles,
        taken: reclaimer.taken,
        learned,
    }
}

/// A disk with half its room free, where each take is a second, so a
/// batch of five seconds ends at its fifth, and each settle half a minute.
fn a_take_a_second() -> FakeDisk {
    let mut disk = FakeDisk::new(50 * GIB);
    disk.each = 1.0;
    disk.settling = 30.0;
    disk
}

/// Every path of `candidates` freeing nothing.
fn nothing(candidates: &[Candidate]) -> BTreeMap<PathBuf, u64> {
    candidates
        .iter()
        .map(|candidate| (candidate.path.clone(), 0))
        .collect()
}

// On 13 December a healthy laptop's upkeep took 285 temp folders of 133
// MiB in 1,257 s: 632 s of it resting and 569 s settling 21 batches of
// 6 MiB each, whose measures nothing but its figure used, with 12,000
// more folders due.
#[test]
fn a_routine_pass_settles_once_for_batches_too_small_to_measure() {
    for goal in [Goal::Upkeep, Goal::Produce] {
        let ran = passed(
            a_take_a_second(),
            &temps(40, 16 * MIB),
            goal,
            None,
            BTreeMap::new(),
        );
        assert_eq!(
            ran.report.end,
            End::Exhausted,
            "a pass for {goal:?} didn't run its course"
        );
        assert_eq!(
            (ran.settles, ran.report.batches, ran.report.settled),
            (1, 1, 30.0),
            "a pass for {goal:?} of eight batches of 80 MiB settled other than once, as it ended"
        );
        assert_eq!(
            (ran.report.freed, ran.report.unmeasured),
            (640 * MIB, 0),
            "a pass for {goal:?} that measured all it took at its end said otherwise"
        );
    }
}

// What goes unmeasured is measured once it predicts what a measure
// needs to mean anything, so a long pass still learns as it goes.
#[test]
fn a_routine_pass_measures_once_what_it_took_predicts_a_gigabyte() {
    let mut disk = a_take_a_second();
    // Three seconds a take ends a batch of five seconds at its second.
    disk.each = 3.0;
    let ran = passed(
        disk,
        &temps(8, 256 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(
        (ran.settles, ran.report.freed, ran.report.unmeasured),
        (2, 2 * GIB, 0),
        "four batches of 512 MiB were measured other than two at a time"
    );
    crate::assert_exactly(ran.learned.ratio(Class::Temp), 1.0);
}

// A pass reaching for room plans its next batch by what the last freed,
// and one a person asked for says what each freed, so both measure
// each, however small.
#[test]
fn a_pass_for_room_or_asked_for_measures_every_batch_however_small() {
    for goal in [Goal::Reach, Goal::Clear] {
        let mut disk = a_take_a_second();
        disk.free = 19 * GIB;
        let ran = passed(disk, &temps(10, 16 * MIB), goal, None, BTreeMap::new());
        assert_eq!(
            (ran.settles, ran.report.freed),
            (2, 160 * MIB),
            "a pass for {goal:?} didn't settle and measure each of its two batches of 80 MiB"
        );
    }
}

// What a routine pass freed is what came free since before the first
// batch it left unmeasured, whatever another writer took meanwhile.
#[test]
fn what_a_routine_pass_freed_is_measured_from_before_its_first_unmeasured_batch() {
    let mut disk = a_take_a_second();
    disk.written = MIB;
    let ran = passed(
        disk,
        &temps(10, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(
        (ran.settles, ran.report.freed),
        (1, 150 * MIB),
        "ten takes of 16 MiB beside a writer of 1 MiB a take were measured otherwise"
    );
}

#[test]
fn a_routine_pass_that_cant_read_its_space_says_all_it_took_unmeasured() {
    let mut disk = a_take_a_second();
    // Its second read is the one before its second batch.
    disk.unread_from = Some(2);
    let ran = passed(
        disk,
        &temps(10, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(
        ran.report.end,
        End::Failed("its space can't be read".to_owned()),
        "a space that couldn't be read didn't end the pass as failed"
    );
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.settles),
        (0, 80 * MIB, 0),
        "a pass that failed with a batch unmeasured didn't say that batch as unmeasured"
    );
}

// A stop can't wait for a commit, so what a routine pass took since it
// last measured is said as taken and unmeasured, all of it.
#[test]
fn a_routine_pass_stopped_says_all_it_took_since_it_last_measured() {
    let ran = passed(
        a_take_a_second(),
        &temps(10, 16 * MIB),
        Goal::Upkeep,
        Some(7),
        BTreeMap::new(),
    );
    assert_eq!(ran.report.end, End::Stopped, "a stop didn't end the pass");
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.settles),
        (0, 112 * MIB, 0),
        "a pass stopped two takes into its second batch said other than all seven unmeasured"
    );
}

#[test]
fn a_routine_pass_cut_at_twenty_minutes_measures_what_it_took_first() {
    let mut disk = a_take_a_second();
    disk.each = 100.0;
    let ran = passed(
        disk,
        &temps(20, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(ran.report.end, End::Unfinished, "took {:?}", ran.taken);
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.settles),
        (192 * MIB, 0, 1),
        "a pass cut with twelve takes unmeasured ended without measuring them once"
    );
}

#[test]
fn a_routine_pass_whose_last_settle_fails_says_all_it_took_unmeasured() {
    let mut disk = a_take_a_second();
    disk.unsettled = Some((1, "it was stopped with the guard"));
    let ran = passed(
        disk,
        &temps(10, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(
        ran.report.end,
        End::Failed("it was stopped with the guard".to_owned()),
        "a settle that failed as the pass ended didn't end it as failed"
    );
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.report.batches),
        (0, 160 * MIB, 1),
        "a pass cut as it settled at its end didn't say both its batches as unmeasured"
    );
}

// A command's measure is its own, so what was taken before it is
// measured before it runs, and it before anything after.
#[test]
fn a_command_in_a_routine_pass_is_still_measured_alone() {
    let producer = Candidate {
        path: PathBuf::from("/home/u/src#gc"),
        class: Class::Producer {
            every: None,
            from: Some(Band::Healthy),
        },
        idle: f64::INFINITY,
        size: 0,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    };
    // Temp files go before a command, and builds long idle after it.
    let mut candidates = temps(5, 16 * MIB);
    candidates.extend((0..3).map(|n| Candidate {
        path: PathBuf::from(format!("/home/u/t{n}/target")),
        class: Class::Target,
        idle: 60.0 * 86_400.0,
        size: 16 * MIB,
        ..producer.clone()
    }));
    let mut frees = nothing(&candidates);
    frees.insert(producer.path.clone(), 4 * GIB);
    candidates.push(producer.clone());
    let ran = passed(a_take_a_second(), &candidates, Goal::Upkeep, None, frees);
    let command = ran.taken.iter().position(|path| *path == producer.path);
    assert_eq!(
        (ran.taken.len(), command),
        (9, Some(5)),
        "the pass didn't take five temp files, the command, then three builds: {:?}",
        ran.taken
    );
    assert_eq!(
        (ran.settles, ran.report.freed),
        (3, 4 * GIB),
        "what went before the command, the command and what went after weren't each \
         settled and measured"
    );
    // What freed nothing teaches nothing; credited the command's 4 GiB
    // either kind would be learned as freeing twice its size.
    for class in [Class::Temp, Class::Target] {
        crate::assert_exactly(ran.learned.ratio(class), 1.0);
    }
}

// Batches too small to measure were never counted as stalled, since a
// writer swamps them; measured together over minutes a writer swamps
// them the more, so together they're counted no more than apart.
#[test]
fn small_routine_batches_that_free_nothing_together_stall_no_group() {
    let candidates = temps(200, 16 * MIB);
    let mut disk = a_take_a_second();
    disk.settling = 0.0;
    let ran = passed(disk, &candidates, Goal::Upkeep, None, nothing(&candidates));
    assert_eq!(
        (ran.report.end, ran.taken.len()),
        (End::Exhausted, 200),
        "forty batches of 80 MiB that freed nothing had the pass give up on their group"
    );
}

#[test]
fn a_routine_batch_that_predicts_a_gigabyte_by_itself_still_stalls_its_group() {
    let candidates = temps(8, GIB);
    let mut disk = a_take_a_second();
    disk.each = 3.0;
    let ran = passed(disk, &candidates, Goal::Upkeep, None, nothing(&candidates));
    assert_eq!(
        (ran.report.end, ran.taken.len()),
        (End::Stalled, 6),
        "three batches of 2 GiB that freed nothing didn't have the pass give up on their group"
    );
}
