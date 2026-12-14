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
    /// What the disk had free as the pass ended.
    pub(crate) free: u64,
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
    passed_keeping(disk, candidates, goal, stops_after, frees, Vec::new())
}

/// As `passed`, its reclaimer keeping each of `kept` where asked for it.
pub(crate) fn passed_keeping(
    disk: FakeDisk,
    candidates: &[Candidate],
    goal: Goal,
    stops_after: Option<usize>,
    frees: BTreeMap<PathBuf, u64>,
    kept: Vec<PathBuf>,
) -> Ran {
    let disk = std::cell::RefCell::new(disk);
    let mut reclaimer = FakeReclaimer {
        disk: &disk,
        frees,
        kept,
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
    let taken = reclaimer.taken;
    let disk = disk.into_inner();
    Ran {
        report,
        settles: disk.settles,
        free: disk.free,
        taken,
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

/// `count` builds of `size` each, idle so many `days`: due on a healthy
/// disk past a week, and judged after every temp file.
fn builds(count: usize, size: u64, days: f64) -> Vec<Candidate> {
    let mut builds = temps(count, size);
    for (n, build) in builds.iter_mut().enumerate() {
        build.path = PathBuf::from(format!("/home/u/t{n:02}/target"));
        build.class = Class::Target;
        build.idle = days * 86_400.0;
    }
    builds
}

/// An upkeep on `disk` over ten temp files of 16 MiB that free whole:
/// at a second a take, two batches of 80 MiB.
fn upkeep_of_ten(disk: FakeDisk) -> Ran {
    passed(
        disk,
        &temps(10, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    )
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
            (ran.settles, ran.report.settles, ran.report.settled),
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
    let candidates = temps(14, 256 * MIB);
    let halves = candidates
        .iter()
        .map(|candidate| (candidate.path.clone(), candidate.size / 2))
        .collect();
    let ran = passed(disk, &candidates, Goal::Upkeep, None, halves);
    // Two batches of 512 MiB reach a gigabyte and teach that a temp
    // file frees half, so the next four do; the seventh is measured as
    // the pass ends. Measured only past a gigabyte they'd settle twice.
    assert_eq!(
        (ran.settles, ran.report.freed, ran.report.unmeasured),
        (3, 7 * GIB / 4, 0),
        "seven batches of two takes were measured other than two, then four, then the \
         last as the pass ended"
    );
    // A kind never measured is taken as freeing its size.
    crate::assert_exactly(ran.learned.ratio(Class::Temp), 0.5);
}

// A batch that could stall its group by itself is judged by its own
// measure: pooled with small takes that freed before it, what those
// freed would pass for its own, and its group would never stall. Five
// temp files fill the first batch's five seconds: with fewer, the
// first build would join them in one batch, measured as one batch is.
#[test]
fn a_take_of_a_gigabyte_is_measured_apart_from_small_ones_held_before_it() {
    let mut candidates = temps(5, 180 * MIB);
    candidates.extend(builds(11, GIB, 60.0));
    let ran = passed(
        a_take_a_second(),
        &candidates,
        Goal::Upkeep,
        None,
        nothing(&candidates[5..]),
    );
    assert_eq!(
        (ran.report.end, ran.taken.len(), ran.settles),
        (End::Stalled, 16, 4),
        "five temp files that freed whole and three batches of builds that freed nothing \
         weren't measured each apart, the builds stalling"
    );
    assert_eq!(ran.report.freed, 900 * MIB, "the temp files' measure");
    // Builds taught by the temp files' measure would be learned as
    // freeing something, and the temp files as freeing less than whole.
    for class in [Class::Temp, Class::Target] {
        crate::assert_exactly(ran.learned.ratio(class), 1.0);
    }
}

// What a routine pass holds is measured as it reaches a gigabyte, the
// batch that brings it there ending at once: run on to its five
// seconds, the batch would be one that could stall measured beside
// what freed before it. The two kinds so measured together are taught
// as one, as the kinds of one batch always were.
#[test]
fn a_routine_batch_ends_where_what_is_held_reaches_a_gigabyte() {
    let mut disk = a_take_a_second();
    // Eight takes to a batch.
    disk.each = 0.625;
    let mut candidates = temps(8, 64 * MIB);
    candidates.extend(builds(25, 512 * MIB, 60.0));
    let ran = passed(
        disk,
        &candidates,
        Goal::Upkeep,
        None,
        nothing(&candidates[8..]),
    );
    assert_eq!(
        (ran.report.end, ran.taken.len(), ran.settles),
        (End::Stalled, 33, 4),
        "eight temp files and one build weren't measured together, and three batches of \
         eight builds that freed nothing each apart"
    );
    for class in [Class::Temp, Class::Target] {
        crate::assert_exactly(ran.learned.ratio(class), 0.5);
    }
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
    let ran = upkeep_of_ten(disk);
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
    let ran = upkeep_of_ten(disk);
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
    let mut candidates = temps(20, 16 * MIB);
    // Builds a day idle are offered and not due on a healthy disk.
    candidates.extend(builds(3, GIB, 1.0));
    let ran = passed(disk, &candidates, Goal::Upkeep, None, BTreeMap::new());
    assert_eq!(ran.report.end, End::Unfinished, "took {:?}", ran.taken);
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.settles),
        (192 * MIB, 0, 1),
        "a pass cut with twelve takes unmeasured ended without measuring them once"
    );
    assert_eq!(
        (ran.report.due, ran.report.actions.len()),
        (20, 12),
        "a pass cut having judged twelve of the twenty its windows made due, beside \
         three they didn't, said otherwise"
    );
}

// A pass its length cut leaves the rest due at the next step, and one
// that failed leaves it for the next upkeep, six hours on: so a cut
// pass stays unfinished though its closing measure fails.
#[test]
fn a_routine_pass_cut_at_twenty_minutes_stays_unfinished_though_its_settle_fails() {
    let mut disk = a_take_a_second();
    disk.each = 100.0;
    disk.unsettled = Some((1, "it was stopped with the guard"));
    let ran = passed(
        disk,
        &temps(20, 16 * MIB),
        Goal::Upkeep,
        None,
        BTreeMap::new(),
    );
    assert_eq!(
        (ran.report.end, ran.report.freed, ran.report.unmeasured),
        (End::Unfinished, 0, 192 * MIB),
        "a pass cut whose closing settle failed didn't stay unfinished with its twelve \
         takes unmeasured"
    );
    // Its end no longer says the failure, so the report keeps why.
    assert_eq!(
        ran.report.unmeasured_for.as_deref(),
        Some("it was stopped with the guard"),
        "a pass cut whose closing settle failed kept nothing of why"
    );
}

#[test]
fn a_routine_pass_whose_last_settle_fails_says_all_it_took_unmeasured() {
    let mut disk = a_take_a_second();
    disk.unsettled = Some((1, "it was stopped with the guard"));
    let ran = upkeep_of_ten(disk);
    assert_eq!(
        ran.report.end,
        End::Failed("it was stopped with the guard".to_owned()),
        "a settle that failed as the pass ended didn't end it as failed"
    );
    assert_eq!(
        (ran.report.freed, ran.report.unmeasured, ran.report.settles),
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
    // Five temp files end their batch on its clock, so the command is
    // met with them held; four leave it met in their own batch.
    for before in [4, 5] {
        // Temp files go before a command, and builds long idle after it.
        let mut candidates = temps(before, 16 * MIB);
        candidates.extend(builds(3, 16 * MIB, 60.0));
        let mut frees = nothing(&candidates);
        frees.insert(producer.path.clone(), 4 * GIB);
        candidates.push(producer.clone());
        let ran = passed(a_take_a_second(), &candidates, Goal::Upkeep, None, frees);
        let command = ran.taken.iter().position(|path| *path == producer.path);
        assert_eq!(
            (ran.taken.len(), command),
            (before + 4, Some(before)),
            "the pass didn't take {before} temp files, the command, then three builds: {:?}",
            ran.taken
        );
        assert_eq!(
            (ran.settles, ran.report.freed),
            (3, 4 * GIB),
            "what went before the command after {before} temp files, the command and what \
             went after weren't each settled and measured"
        );
        // What freed nothing teaches nothing; credited the command's 4
        // GiB either kind would be learned as freeing twice its size.
        for class in [Class::Temp, Class::Target] {
            crate::assert_exactly(ran.learned.ratio(class), 1.0);
        }
    }
}

// A stop can't wait for a commit, so one that comes with takes held
// and a command next ends the pass stopped, the takes unmeasured, where
// settling them for the command would wait and then fail on the stop.
#[test]
fn a_stop_before_a_command_ends_a_routine_pass_with_its_takes_unmeasured() {
    let mut candidates = temps(5, 16 * MIB);
    candidates.push(Candidate {
        path: PathBuf::from("/home/u/src#gc"),
        class: Class::Producer {
            every: None,
            from: Some(Band::Healthy),
        },
        idle: f64::INFINITY,
        size: 0,
        ..candidates[0].clone()
    });
    let ran = passed(
        a_take_a_second(),
        &candidates,
        Goal::Upkeep,
        Some(5),
        BTreeMap::new(),
    );
    assert_eq!(
        (ran.report.end, ran.settles, ran.report.unmeasured),
        (End::Stopped, 0, 80 * MIB),
        "a pass stopped with five takes held and a command next said otherwise"
    );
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
    // The two it gave up on are due still, though its plan dropped them.
    assert_eq!(
        ran.report.due, 8,
        "a pass that gave up on a group said other than all eight of it due"
    );
}
