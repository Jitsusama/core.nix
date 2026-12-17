//! Which disks the guard watches, and for how long: a disk whose
//! folder can't be looked up stays watched, and one whose folder is
//! gone doesn't.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::room;
use crate::surveying::after;
use crate::unmeasured::watching;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const SAYING: &str = "DISK_GUARD_TEST_WATCHING_SAYS";

/// What a line says of a folder whose lookup fails with no disk held
/// for it.
const UNWATCHED: &str =
    "; the guard knows no disk it lies on, so watches none for it until it is found";

/// Puts at `folder` a link to itself, which is there and leads
/// nowhere: looking it up fails, and not as a folder that is gone.
fn unfound(folder: &Path) {
    fs::remove_dir(folder).unwrap();
    std::os::unix::fs::symlink(folder, folder).unwrap();
}

/// What a status says of its disks: how many, and of the first its
/// free bytes and since when it is unmeasured.
fn told(status: &serde_json::Value) -> (Option<usize>, Option<u64>, Option<f64>) {
    let disk = &status["filesystems"][0];
    (
        status["filesystems"].as_array().map(Vec::len),
        disk["free"].as_u64(),
        disk["unmeasured"]["since"].as_f64(),
    )
}

// A failing device fails the lookup of a folder as readily as its
// measure, and the guard watched only the disks whose folders it
// could look up at the step: such a disk left the status with what
// was held of it, a step before its measure could fail and be said.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_stays_in_the_status_as_last_measured() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    unfound(&home.root.join("scratch"));
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(10).free), Some(start + 5.0)),
        "a disk whose folder couldn't be looked up, and whose measure failed, isn't \
         held as last measured: {}",
        home.status()
    );
}

// Its measure mostly reads still, as it asks the mount and not the
// folder: the disk is then measured as at any step, and keeps what
// was held of it. The measure here reads only a path it can look up,
// as the true one does.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_is_measured_as_before() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let free = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&free);
    guard.measure_with(Arc::new(move |at: &Path| {
        fs::metadata(at).map(|_| room(read.load(Ordering::Relaxed)))
    }));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    unfound(&home.root.join("scratch"));
    free.store(12, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(12).free), None),
        "a disk whose folder couldn't be looked up isn't watched and measured as it \
         was: {}",
        home.status()
    );
}

// A folder that isn't there, or is no folder, lies on no disk, and a
// disk with no folder left on it is watched no longer, held before
// or not: held like one that can't be looked up, a disk taken away
// would stay for good.
#[test]
fn a_disk_whose_folder_is_gone_is_watched_no_longer() {
    // How many disks the status holds at the start and after each
    // of `ways` the folder is left.
    let gone = |ways: &[fn(&Path)]| {
        let (home, start) = (Home::new(), wall());
        let (mut guard, _) = watching(&home);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let mut watched = vec![told(&home.status()).0];
        for (step, leave) in (1_u32..).zip(ways) {
            leave(&home.root.join("scratch"));
            let tick = after(start, f64::from(step) * 5.0);
            guard.step(&tick, &CALM).unwrap();
            watched.push(told(&home.status()).0);
        }
        watched
    };
    let removed = gone(&[|folder| fs::remove_dir(folder).unwrap()]);
    let a_file = gone(&[|folder| {
        fs::remove_dir(folder).unwrap();
        fs::write(folder, "").unwrap();
    }]);
    let held_first = gone(&[unfound, |folder| fs::remove_file(folder).unwrap()]);
    assert_eq!(
        (removed, a_file, held_first),
        (
            vec![Some(1), Some(0)],
            vec![Some(1), Some(0)],
            vec![Some(1), Some(1), Some(0)]
        ),
        "a disk wasn't watched, or is watched still though its one folder was removed, \
         became a file, or couldn't be looked up and then was removed"
    );
}

// What lies on a disk is remembered folder by folder: with one gone
// and the other not to be looked up, the disk is held by the second.
#[test]
fn a_disk_is_held_by_any_folder_on_it_that_cant_be_looked_up() {
    let (home, start) = (Home::new(), wall());
    fs::create_dir_all(home.root.join("Trash")).unwrap();
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    fs::remove_dir(home.root.join("scratch")).unwrap();
    unfound(&home.root.join("Trash"));
    free.store(12, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home.status()),
        (Some(1), Some(room(12).free), None),
        "a disk with one folder gone and another that can't be looked up isn't held \
         by the second: {}",
        home.status()
    );
}

/// How a folder lies as a step comes.
#[derive(Clone, Copy)]
enum Lies {
    Found,
    Unfound,
    Gone,
}

/// Where the disk of a case's home is watched, as a status names it.
fn mount() -> String {
    let home = Home::new();
    let (mut guard, _) = watching(&home);
    guard.step(&after(wall(), 0.0), &CALM).unwrap();
    let status = home.status();
    status["filesystems"][0]["path"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// What a guard's process says of its folders' lookups, and of its
/// going, in the case `named`, as it steps at each of `steps`, the
/// seconds it comes at, how `folder` lies then and the room the
/// measure reads, none failing it: each line by its kind, with the
/// steps it counts, no date, and whether it warns, naming the folder
/// and the disk by where it is watched where it holds one. None in
/// the process that does the stepping.
fn said_over(named: &str, folder: &str, steps: &[(f64, Lies, u64)]) -> Option<Vec<String>> {
    if std::env::var(SAYING).is_ok_and(|asked| asked == named) {
        let (home, start) = (Home::new(), wall());
        let at = home.root.join(folder);
        fs::create_dir_all(&at).unwrap();
        let (mut guard, free) = watching(&home);
        let mut lay = Lies::Found;
        for &(seconds, lies, reads) in steps {
            free.store(reads, Ordering::Relaxed);
            match lay {
                Lies::Found => fs::remove_dir(&at).unwrap(),
                Lies::Unfound => fs::remove_file(&at).unwrap(),
                Lies::Gone => {}
            }
            match lies {
                Lies::Found => fs::create_dir(&at).unwrap(),
                Lies::Unfound => std::os::unix::fs::symlink(&at, &at).unwrap(),
                Lies::Gone => {}
            }
            lay = lies;
            guard.step(&after(start, seconds), &CALM).unwrap();
        }
        return None;
    }
    let said = crate::quests_unread::said_in(&format!("watching::{named}"), SAYING, named);
    let warns = format!("{}disk-guard: ", disk_guard::WARNING_LEVEL);
    let mount = mount();
    // What a line counts, without the date after it.
    let counted = |told: &str| match told.split_once(" went unread") {
        Some((counted, _)) => format!("{counted} went unread"),
        None => told.to_owned(),
    };
    let kind = |line: &str| {
        let warned = line.starts_with(&warns);
        if let Some((_, lasts)) = line.split_once(" stays watched as the disk it lay on") {
            let warned = warned
                && line.contains(&format!("/{folder}: "))
                && line.contains(&format!("; {mount} stays watched"));
            let lasts = lasts.split(" since ").next().unwrap_or(lasts);
            Some(format!("held{lasts}, warned {warned}"))
        } else if let Some((looked, lasts)) = line.split_once(UNWATCHED) {
            let warned = warned && looked.contains(&format!("/{folder}: "));
            let lasts = lasts.split(" since ").next().unwrap_or(lasts);
            Some(format!("unwatched{lasts}, warned {warned}"))
        } else if let Some((looked, _)) = line.split_once(" fails again, with the disk ") {
            let named = looked.ends_with(&format!("/{folder}"));
            Some(format!("handed on, named {named}, warned {warned}"))
        } else if let Some((disk, over)) = line.split_once(" fails no longer: ") {
            let named = disk.ends_with(&format!("looking up the folders on {mount}"));
            let over = counted(over);
            let whose = ["again", "again of the folder"];
            let whose = whose[usize::from(disk.ends_with(&format!("/{folder}")))];
            Some(format!("{whose}, named {named}: {over}, warned {warned}"))
        } else {
            let gone = " is watched no longer, with failures still open: ";
            let Some((disk, over)) = line.split_once(gone) else {
                let plain = " is watched no longer: none of the guard's folders lies on it now";
                if let Some(disk) = line.strip_suffix(plain) {
                    let named = disk.ends_with(&format!("the disk watched at {mount}"));
                    return Some(format!(
                        "gone with nothing open, named {named}, warned {warned}"
                    ));
                }
                let back = " again: a folder of the guard's lies on it";
                if let Some(disk) = line.strip_suffix(back) {
                    let named = disk.ends_with(&format!("a disk is watched at {mount}"));
                    return Some(format!("watched again, named {named}, warned {warned}"));
                }
                // A going said in any other words is one still.
                let goes = line.contains("watched no longer");
                return goes.then(|| format!("gone in other words: {line}"));
            };
            let named = disk.ends_with(&format!("the disk watched at {mount}"));
            let over: Vec<_> = over.split("; ").map(counted).collect();
            Some(format!(
                "gone, named {named}: {}, warned {warned}",
                over.join("; ")
            ))
        }
    };
    Some(said.lines().filter_map(kind).collect())
}

// Held with a measure that reads, the disk looks as any other, so
// the journal is the one place that says its folder went unread:
// once as it begins, with a failure after a first read part of the
// same telling, and once when it has been found for a minute.
#[test]
fn a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_a_minute() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (10.0, Unfound, 10),
        (15.0, Found, 10),
        (20.0, Unfound, 10),
        (25.0, Found, 10),
        (30.0, Found, 10),
        (80.0, Found, 10),
        (85.0, Found, 10),
        (90.0, Found, 10),
    ];
    let Some(said) = said_over(
        "a_folder_that_cant_be_looked_up_is_said_as_it_begins_and_once_found_a_minute",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "held, warned true",
            "again, named true: 3 steps went unread, warned false"
        ],
        "the failing lookup isn't said once as a warning naming the folder, or its end \
         once and plainly, naming the disk, after a minute found, with every step it \
         failed"
    );
}

// A guard started while a folder's lookup fails has no disk to hold
// for it: the failure was thrown away, and the guard watched no disk
// for the folder at every step with no line. It is said of the
// folder itself, once as it begins, and once, plainly, when the
// folder has been looked up for a minute.
#[test]
fn a_folder_that_cant_be_looked_up_at_a_guards_start_is_said_with_no_disk_held() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Unfound, 10),
        (5.0, Unfound, 10),
        (10.0, Found, 10),
        (15.0, Found, 10),
        (70.0, Found, 10),
        (75.0, Found, 10),
    ];
    let Some(said) = said_over(
        "a_folder_that_cant_be_looked_up_at_a_guards_start_is_said_with_no_disk_held",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "unwatched, warned true",
            "again of the folder, named false: 2 steps went unread, warned false"
        ],
        "a lookup that failed from a guard's start, no disk held for its folder, isn't \
         said once as a warning naming the folder, or its end once and plainly, naming \
         the folder, after a minute looked up, with every step it failed"
    );
}

// A folder said so that is found and fails again has a disk held
// for it, and that disk's outage says the lookup from then: the
// folder's own telling ends as the hold begins, with one plain line
// after the disk's. Left open, it read each held failure as the
// folder looked up, and said the lookup failed no longer a minute
// into one that failed still.
#[test]
fn a_folder_said_with_no_disk_held_is_handed_to_the_disk_it_comes_to_be_held_on() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Unfound, 10),
        (5.0, Found, 10),
        (10.0, Unfound, 10),
        (15.0, Unfound, 10),
        (70.0, Unfound, 10),
        (75.0, Unfound, 10),
    ];
    let Some(said) = said_over(
        "a_folder_said_with_no_disk_held_is_handed_to_the_disk_it_comes_to_be_held_on",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "unwatched, warned true",
            "held, warned true",
            "handed on, named true, warned false"
        ],
        "a folder said to have no disk held, found and then failing with its disk \
         held, wasn't handed to the disk's own telling with one plain line after the \
         disk's; or was said to fail no longer while its lookup failed still"
    );
}

// A command's guard looks once and has found no folder before, so
// each lookup of its that fails has no disk held: said there, the
// line told whoever ran `plan` or `explain` that no disk was watched
// for a folder the running guard held one for. A guard that steps
// over the same folder says it, once.
#[test]
fn a_commands_one_look_says_nothing_of_a_folder_it_cant_look_up() {
    const NAMED: &str = "a_commands_one_look_says_nothing_of_a_folder_it_cant_look_up";
    if std::env::var(SAYING).is_ok_and(|asked| asked == NAMED) {
        let (planned, explained, stepped) = (Home::new(), Home::new(), Home::new());
        let start = wall();
        // Whatever each answers of a folder it can't read, its look
        // comes first. A guard for each, as a command has: what one
        // look began unsaid, the same guard's next says nothing of.
        let (mut plans, _) = watching(&planned);
        unfound(&planned.root.join("scratch"));
        let _ = plans.preview(&after(start, 0.0), None, None, true);
        let (mut explains, _) = watching(&explained);
        let scratch = explained.root.join("scratch");
        unfound(&scratch);
        let _ = explains.explain(&after(start, 5.0), &scratch);
        let (mut guard, _) = watching(&stepped);
        unfound(&stepped.root.join("scratch"));
        guard.step(&after(start, 10.0), &CALM).unwrap();
        return;
    }
    let said = crate::quests_unread::said_in(&format!("watching::{NAMED}"), SAYING, NAMED);
    assert_eq!(
        said.matches(UNWATCHED).count(),
        1,
        "a plan's or an explain's one look said a lookup failed with no disk held, as \
         only a step does; or the step didn't: {said}"
    );
}

// The minute is counted from the first lookup that finds it after
// the last that failed: found for less, nothing says it is over, or
// a lookup that fails at every other try was said at each.
#[test]
fn a_folder_found_for_under_a_minute_isnt_said_to_be_looked_up_again() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (15.0, Found, 10),
        (20.0, Unfound, 10),
        (25.0, Found, 10),
        (30.0, Found, 10),
        (80.0, Found, 10),
    ];
    let Some(said) = said_over(
        "a_folder_found_for_under_a_minute_isnt_said_to_be_looked_up_again",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true"],
        "a lookup found for 55 seconds since its last failure was said to be over, or \
         its failing wasn't said the once"
    );
}

// A lookup may fail for as long as its device does, and a line a day
// keeps that in a journal read by the day.
#[test]
fn a_folder_that_still_cant_be_looked_up_is_said_again_a_day_on() {
    use Lies::{Found, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (10.0, Unfound, 10),
        (86_410.0, Unfound, 10),
        (86_415.0, Unfound, 10),
    ];
    let Some(said) = said_over(
        "a_folder_that_still_cant_be_looked_up_is_said_again_a_day_on",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true", "held, 3 steps, warned true"],
        "a lookup failing for a day wasn't said as it began and once more a day on, \
         with the steps it had failed"
    );
}

// The last said of a held disk is that it stays watched, so its going
// is said too, or the journal ends on a disk the status no longer
// has: as a warning, which is where the line before it is read.
#[test]
fn a_held_disk_watched_no_longer_is_said_to_go() {
    use Lies::{Found, Gone, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (10.0, Unfound, 10),
        (15.0, Gone, 10),
    ];
    let Some(said) = said_over(
        "a_held_disk_watched_no_longer_is_said_to_go",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "held, warned true",
            "gone, named true: looking up its folders, 2 steps went unread, warned true"
        ],
        "a disk held for a folder that then went wasn't said to be watched no longer, \
         as a warning naming where it was watched, with the steps its lookup had failed"
    );
}

// A disk mostly has several folders, and the one that fails comes
// after one that is found: the disk is watched either way, and what
// fails is still held to lie on it, and said.
#[test]
fn a_folder_that_cant_be_looked_up_on_a_disk_another_is_found_on_is_said() {
    use Lies::{Found, Unfound};
    let steps = [(0.0, Found, 10), (5.0, Unfound, 10), (10.0, Unfound, 10)];
    let Some(said) = said_over(
        "a_folder_that_cant_be_looked_up_on_a_disk_another_is_found_on_is_said",
        "Trash",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["held, warned true"],
        "a folder that couldn't be looked up, on a disk watched for another, wasn't \
         said once as a warning naming it"
    );
}

// A folder that went fails no lookup, so it ends the telling as one
// found does where another folder keeps the disk watched: held open,
// the journal said a lookup failed of a folder that is no longer there.
#[test]
fn a_folder_that_went_ends_its_failing_lookup_as_one_found_does() {
    use Lies::{Found, Gone, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (10.0, Gone, 10),
        (15.0, Gone, 10),
        (70.0, Gone, 10),
        (75.0, Gone, 10),
    ];
    let Some(said) = said_over(
        "a_folder_that_went_ends_its_failing_lookup_as_one_found_does",
        "Trash",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "held, warned true",
            "again, named true: 1 step went unread, warned false"
        ],
        "a folder that went, on a disk watched for another, didn't end its failing \
         lookup once and plainly after a minute, as one found does"
    );
}

// So with a disk whose measure failed still as its folder went: the
// last said of it was that it is held as last measured.
#[test]
fn a_disk_unmeasured_still_is_said_to_go() {
    use Lies::{Found, Gone};
    let steps = [
        (0.0, Found, 10),
        (5.0, Found, 0),
        (10.0, Found, 0),
        (15.0, Gone, 0),
    ];
    let Some(said) = said_over("a_disk_unmeasured_still_is_said_to_go", "scratch", &steps) else {
        return;
    };
    assert_eq!(
        said,
        ["gone, named true: unmeasured still, 2 steps went unread, warned true"],
        "a disk whose measure failed still as its folder went wasn't said once to be \
         watched no longer, with the steps it went unmeasured"
    );
}

// A device that fails does so for the lookup and the measure both,
// and its disk goes once: one line says it, with what each missed,
// the measure failing a step after the lookup here.
#[test]
fn a_disk_unfound_and_unmeasured_is_said_to_go_in_one_line() {
    use Lies::{Found, Gone, Unfound};
    let steps = [
        (0.0, Found, 10),
        (5.0, Unfound, 10),
        (10.0, Unfound, 0),
        (15.0, Unfound, 0),
        (20.0, Gone, 0),
    ];
    let Some(said) = said_over(
        "a_disk_unfound_and_unmeasured_is_said_to_go_in_one_line",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "held, warned true",
            "gone, named true: looking up its folders, 3 steps went unread; unmeasured \
             still, 2 steps went unread, warned true"
        ],
        "a disk whose lookup and measure both failed as its folder went wasn't said to \
         go in one line, with the steps each had failed"
    );
}

// A folder removed takes its disk with it on any day: with nothing
// of the disk failing, its going is no warning, and one plain line
// says when the disk stopped being measured, forecast and cleared,
// at the step it goes and at none after.
#[test]
fn a_disk_watched_no_longer_with_nothing_failing_is_said_to_go_in_a_plain_line() {
    use Lies::{Found, Gone};
    let steps = [
        (0.0, Found, 10),
        (5.0, Found, 10),
        (10.0, Gone, 10),
        (15.0, Gone, 10),
    ];
    let Some(said) = said_over(
        "a_disk_watched_no_longer_with_nothing_failing_is_said_to_go_in_a_plain_line",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["gone with nothing open, named true, warned false"],
        "a disk whose folder went, with no lookup or measure of it failing, wasn't \
         said once, in a plain line, to be watched no longer"
    );
}

// A folder made again brings its disk back into the watch, and the
// status shows it: unsaid, the log's last word on the disk was that
// it is watched no longer. It is said once, as each going after is.
#[test]
fn a_disk_watched_again_where_one_was_said_to_go_is_said_to_be_once() {
    use Lies::{Found, Gone};
    let steps = [
        (0.0, Found, 10),
        (5.0, Gone, 10),
        (10.0, Found, 10),
        (15.0, Found, 10),
        (20.0, Gone, 10),
    ];
    let Some(said) = said_over(
        "a_disk_watched_again_where_one_was_said_to_go_is_said_to_be_once",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        [
            "gone with nothing open, named true, warned false",
            "watched again, named true, warned false",
            "gone with nothing open, named true, warned false"
        ],
        "a disk whose folder went, was made again and went again wasn't said to go, \
         to be watched again and to go, each once and in a plain line"
    );
}

// A measure that read since left the disk's room new, though the
// telling of its failure waits a minute to end: gone inside that
// minute, the disk isn't said to be unmeasured still.
#[test]
fn a_disk_measured_again_as_it_goes_isnt_said_to_be_unmeasured_still() {
    use Lies::{Found, Gone};
    let steps = [
        (0.0, Found, 10),
        (5.0, Found, 0),
        (10.0, Found, 12),
        (15.0, Gone, 12),
    ];
    let Some(said) = said_over(
        "a_disk_measured_again_as_it_goes_isnt_said_to_be_unmeasured_still",
        "scratch",
        &steps,
    ) else {
        return;
    };
    assert_eq!(
        said,
        ["gone, named true: measuring it, 1 step went unread, warned true"],
        "a disk that went a step after its measure read again was said to be \
         unmeasured still, or its going wasn't said with the step that failed"
    );
}
