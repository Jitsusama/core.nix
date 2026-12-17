//! A night's count that a pass didn't end: one that met a disk another
//! count holds, and one a stop or a move cut short. What the pass
//! after goes on with, what is said and how often, and when a night
//! leaves a held disk until tomorrow. Linux only, as the cases beside
//! these are.

use crate::counting_by_night::{
    NIGHT, also, begins, declaring, found, heard_only, hearing, still, until, until_or,
};
use crate::counting_kinds::{
    Asked, OWN, REST, answering, found_on, on_its_own, taken_up, taken_up_at, two_roots,
};
use crate::daemon::{Home, walks};
use disk_guard::config::Config;
use disk_guard::counting::said::{NOTHING_COUNTED, under_way};
use disk_guard::daemon::{Counter, Guard, Placing};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// When a night's `pass`th pass begins, the first at `NIGHT` and each
/// 400 seconds after the one before: past the five minutes a held
/// disk is left.
pub(crate) fn pass(pass: u32) -> f64 {
    NIGHT + 400.0 * f64::from(pass - 1)
}

/// A guard of `config` with its night's first pass taken up, which
/// met `busy`'s disk under another count, as each pass after does
/// for as long as the flag that comes last is set. What it hears and
/// each root it asked through come with it, as `answering` gives them.
fn held_at_first(
    home: &Home,
    config: Config,
    busy: &Path,
) -> (Guard, Arc<Mutex<Vec<String>>>, Asked, Arc<AtomicBool>) {
    let held = Arc::new(AtomicBool::new(true));
    let (holds, on) = (Arc::clone(&held), busy.to_owned());
    let (mut guard, heard, asked) = answering(home, config, move |root| {
        if root == on && holds.load(Ordering::Relaxed) {
            return Err(under_way());
        }
        found_on(&on, root)
    });
    guard.count_placed_with(on_its_own(busy));
    until(&mut guard, NIGHT, &|| !walks(home, "account").is_empty());
    taken_up(&mut guard);
    (guard, heard, asked, held)
}

/// How many roots `asked` holds.
pub(crate) fn tried(asked: &Asked) -> usize {
    asked.lock().unwrap().len()
}

#[test]
fn a_disk_another_count_holds_is_left_five_minutes_and_no_disk_counted_is_read_again() {
    let home = Home::new();
    let (mut config, busy, sound) = two_roots(&home);
    // A second root on the disk that is counted: done with its disk,
    // at the first pass and at each after.
    let third = home.root.join("third");
    fs::create_dir(&third).unwrap();
    also(&mut config, "c third", &third);
    let (mut guard, heard, asked, held) = held_at_first(&home, config, &busy);
    assert_eq!(
        *asked.lock().unwrap(),
        [busy.clone(), sound.clone()],
        "the disk after the held one is counted all the same, through one root"
    );
    let walked = walks(&home, "account");
    assert_eq!(walked.len(), 1, "none for the disk held: {walked:?}");
    assert_eq!(walked[0].get("cut_short"), None, "{walked:?}");
    heard_only(&heard, &["waits for another count of it to end"]);
    assert!(
        !begins(&mut guard, NIGHT + 100.0),
        "not while it may hold it"
    );
    // Held still five minutes on: only its root is asked through
    // again, and nothing more is said or journalled.
    until(&mut guard, pass(2), &|| tried(&asked) == 3);
    taken_up_at(&mut guard, pass(2));
    assert_eq!(asked.lock().unwrap()[2], busy, "the one held alone");
    assert_eq!(walks(&home, "account").len(), 1, "nothing was read");
    heard_only(&heard, &["waits for another count"]);
    // Let go: its disk is counted, and the night is whole.
    held.store(false, Ordering::Relaxed);
    until(&mut guard, pass(3), &|| walks(&home, "account").len() > 1);
    taken_up_at(&mut guard, pass(3));
    let all = [busy.clone(), sound, busy.clone(), busy];
    assert_eq!(
        *asked.lock().unwrap(),
        all,
        "and the disk counted is read through neither of its roots again"
    );
    let walked = walks(&home, "account");
    assert_eq!(walked[1].get("cut_short"), None, "whole: {walked:?}");
    heard_only(&heard, &["waits for another count"]);
    assert!(!begins(&mut guard, pass(4)), "the night is done");
    let tomorrow = NIGHT + 20.0 * 3600.0;
    assert!(begins(&mut guard, tomorrow), "from when it first began");
}

#[test]
fn a_disk_held_at_each_of_a_nights_thirteen_passes_is_left_with_the_command_that_counts_it() {
    let home = Home::new();
    let (mut config, busy, _) = two_roots(&home);
    // A second root on the held disk, which a pass leaves out with
    // it: one disk held is one line said.
    let beside = busy.join("beside");
    fs::create_dir(&beside).unwrap();
    also(&mut config, "c beside", &beside);
    // The disk it does count is answered as the one the look named
    // for it: a disk is done by the number its count answers, and one
    // answered as the held disk's ends the night's asks through that.
    let on = busy.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root.starts_with(&on) {
            return Err(under_way());
        }
        found_on(&on, root)
    });
    guard.count_placed_with(on_its_own(&busy));
    // The first pass asks through both disks, each after the held one.
    for (passes, asks) in (1..=13).zip(2..) {
        heard_only(
            &heard,
            &["waits for another count"][..usize::from(passes > 1)],
        );
        let unmet = || {
            let through = asked.lock().unwrap();
            let (made, last) = (through.len(), through.last());
            format!("ask {asks} of the night, at pass {passes}: {made} made, the last {last:?}")
        };
        until_or(&mut guard, pass(passes), &|| tried(&asked) == asks, &unmet);
        taken_up_at(&mut guard, pass(passes));
    }
    // The thirteenth ends the night as the disk it did count has it,
    // whole, and no pass begins after.
    heard_only(&heard, &["12 times at most", "after the 13 passes"]);
    let left = heard.lock().unwrap()[1].clone();
    let by_hand = format!("account --count {}`", busy.display());
    assert!(left.contains(&by_hand), "what counts it now: {left}");
    assert!(!begins(&mut guard, pass(14)), "it isn't asked again");
    assert_eq!(tried(&asked), 14, "thirteen times in all");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
    // The one disk there is, held at each: nothing was counted.
    let lone = Home::new();
    let (mut guard, heard, asked) = answering(&lone, declaring(&lone), |_| Err(under_way()));
    for (passes, asks) in (1..=13).zip(1..) {
        until(&mut guard, pass(passes), &|| tried(&asked) == asks);
        taken_up_at(&mut guard, pass(passes));
    }
    assert!(!begins(&mut guard, pass(14)), "past the thirteenth");
    heard_only(
        &heard,
        &["waits for another count", "13 passes", NOTHING_COUNTED],
    );
}

// A disk is done by what a count answered and not by the look, so a
// root the look has on another disk, whose count answers as the held
// one, ends the wait for it: no pass asks through the held disk
// again, and the night is whole. Only a case run in a folder whose
// disk bore the held one's made-up number reached this, and hung
// waiting for the ask that isn't made.
#[test]
fn a_held_disk_another_roots_count_answers_for_is_asked_through_no_more() {
    let home = Home::new();
    let (config, busy, sound) = two_roots(&home);
    let on = busy.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root.starts_with(&on) {
            return Err(under_way());
        }
        let mut counted = found(root)?;
        if let Some(counted) = counted.as_mut() {
            counted.disk = OWN;
        }
        Ok(counted)
    });
    guard.count_placed_with(on_its_own(&busy));
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    heard_only(&heard, &["waits for another count of it to end"]);
    // Five minutes on the pass asks through nothing, and ends the
    // night.
    assert!(begins(&mut guard, pass(2)), "the held disk's pass began");
    taken_up_at(&mut guard, pass(2));
    assert_eq!(
        *asked.lock().unwrap(),
        [busy, sound],
        "a held disk another root's count answered for is asked through again"
    );
    assert!(!begins(&mut guard, pass(3)), "the night is done");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

#[test]
fn a_night_the_guard_couldnt_go_on_with_says_nothing_of_a_held_disk_it_never_tried_again() {
    let home = Home::new();
    let (mut config, busy, sound) = two_roots(&home);
    let mark = home.root.join("hold");
    config.writer_holds = vec![mark.clone()];
    let (mut guard, heard, asked, held) = held_at_first(&home, config, &busy);
    // A writers' hold stands from the first pass until past an hour
    // after it: no pass is made in it, so none has found the disk
    // held again, and the night neither leaves it nor says it did.
    crate::writers_marks::laid_at(&mark, NIGHT);
    assert!(!begins(&mut guard, pass(2)), "none in the hold");
    assert!(!begins(&mut guard, NIGHT + 3700.0), "nor past the hour");
    heard_only(&heard, &["waits for another count"]);
    // The hold over and the disk let go, the night goes on with it.
    fs::remove_file(&mark).unwrap();
    held.store(false, Ordering::Relaxed);
    let after = NIGHT + 3800.0;
    until(&mut guard, after, &|| walks(&home, "account").len() > 1);
    taken_up_at(&mut guard, after);
    assert_eq!(
        *asked.lock().unwrap(),
        [busy.clone(), sound, busy],
        "with it alone"
    );
    heard_only(&heard, &["waits for another count"]);
    assert!(!begins(&mut guard, after + 400.0), "and is done");
}

#[test]
fn a_clock_set_back_under_a_night_that_waits_begins_the_night_anew_and_leaves_no_disk() {
    let home = Home::new();
    let (config, busy, sound) = two_roots(&home);
    let on = busy.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root == on {
            return Err(under_way());
        }
        found_on(&on, root)
    });
    guard.count_placed_with(on_its_own(&busy));
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    // The night's first pass is after now: none to go on from, so a
    // night begins that asks through every disk and says its wait.
    let earlier = NIGHT - 10.0;
    until(&mut guard, earlier, &|| tried(&asked) == 4);
    taken_up_at(&mut guard, earlier);
    let all = [busy.clone(), sound.clone(), busy, sound];
    assert_eq!(*asked.lock().unwrap(), all, "each disk again");
    heard_only(
        &heard,
        &["waits for another count", "waits for another count"],
    );
}

#[test]
fn a_night_a_disk_s_move_cut_short_goes_on_once_it_is_still_with_what_is_left() {
    let home = Home::new();
    let (config, busy, sound) = two_roots(&home);
    // Held at the first pass, moved under the second, counted at the
    // third.
    let (times, on) = (AtomicUsize::new(0), busy.clone());
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root != on {
            return found_on(&on, root);
        }
        match times.fetch_add(1, Ordering::Relaxed) {
            0 => Err(under_way()),
            1 => Err(disk_guard::moving::moved("balance")),
            _ => found_on(&on, root),
        }
    });
    guard.count_placed_with(on_its_own(&busy));
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    until(&mut guard, pass(2), &|| walks(&home, "account").len() == 2);
    taken_up_at(&mut guard, pass(2));
    assert!(
        !begins(&mut guard, pass(2) + 299.0),
        "not until it is still"
    );
    until(&mut guard, pass(3), &|| walks(&home, "account").len() == 3);
    taken_up_at(&mut guard, pass(3));
    assert_eq!(
        *asked.lock().unwrap(),
        [busy.clone(), sound, busy.clone(), busy],
        "the disk counted before the move isn't read again"
    );
    let cut: Vec<_> = walks(&home, "account")
        .iter()
        .map(|walk| walk.get("cut_short").cloned())
        .collect();
    assert_eq!(cut, [None, Some(true.into()), None], "the move alone");
    heard_only(
        &heard,
        &["waits for another count", "once the disk is still"],
    );
    assert!(!begins(&mut guard, pass(4)), "and the night is done");
}

#[test]
fn a_night_stopped_for_a_writers_hold_goes_on_after_it_with_what_is_left() {
    let home = Home::new();
    let (mut config, first, second) = two_roots(&home);
    let mark = home.root.join("hold");
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    // The second disk's first count reads until it is told to stop.
    let asked = Asked::default();
    let (noted, own, reads) = (Arc::clone(&asked), first.clone(), AtomicBool::new(true));
    let counter: Counter = Arc::new(move |root, _, _, _, stop| {
        noted.lock().unwrap().push(root.to_owned());
        if root.starts_with(&own) || !reads.swap(false, Ordering::Relaxed) {
            return found_on(&own, root);
        }
        while !stop() {
            std::thread::yield_now();
        }
        Ok(None)
    });
    guard.count_with(counter);
    guard.count_placed_with(on_its_own(&first));
    still(&mut guard);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| tried(&asked) == 2);
    crate::writers_marks::laid_at(&mark, NIGHT);
    until(&mut guard, NIGHT, &|| walks(&home, "account").len() == 2);
    assert!(!begins(&mut guard, NIGHT), "none begins in the hold");
    fs::remove_file(&mark).unwrap();
    until(&mut guard, NIGHT, &|| walks(&home, "account").len() == 3);
    taken_up(&mut guard);
    assert_eq!(
        *asked.lock().unwrap(),
        [first, second.clone(), second],
        "the disk counted before the hold isn't read again"
    );
    heard_only(&heard, &["stands down for a writers' hold"]);
    assert!(!begins(&mut guard, pass(2)), "and the night is done");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "until tomorrow");
}

#[test]
fn each_disk_another_count_holds_is_said_to_wait_once_and_counted_when_let_go() {
    let home = Home::new();
    let (mut config, first, second) = two_roots(&home);
    let third = home.root.join("third");
    fs::create_dir(&third).unwrap();
    also(&mut config, "c third", &third);
    // Each root on a disk of its own, the first two held.
    let (one, two) = (first.clone(), second.clone());
    let disk_of = move |root: &Path| match root {
        root if root.starts_with(&one) => OWN,
        root if root.starts_with(&two) => OWN + 1,
        _ => REST,
    };
    let numbered = disk_of.clone();
    let apart: Placing = Arc::new(move |root| Ok(Some(numbered(root))));
    let held = Arc::new(AtomicBool::new(true));
    let holds = Arc::clone(&held);
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if disk_of(root) != REST && holds.load(Ordering::Relaxed) {
            return Err(under_way());
        }
        let mut counted = found(root)?;
        if let Some(counted) = counted.as_mut() {
            counted.disk = disk_of(root);
        }
        Ok(counted)
    });
    guard.count_placed_with(apart);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    let waits = heard.lock().unwrap().clone();
    assert_eq!(waits.len(), 2, "each held disk is said: {waits:?}");
    assert!(waits[0].contains(&first.display().to_string()), "{waits:?}");
    assert!(
        waits[1].contains(&second.display().to_string()),
        "{waits:?}"
    );
    // Held still at the next pass: neither is said again.
    until(&mut guard, pass(2), &|| tried(&asked) == 5);
    taken_up_at(&mut guard, pass(2));
    assert_eq!(heard.lock().unwrap().len(), 2, "once each");
    held.store(false, Ordering::Relaxed);
    until(&mut guard, pass(3), &|| walks(&home, "account").len() == 3);
    taken_up_at(&mut guard, pass(3));
    assert_eq!(heard.lock().unwrap().len(), 2, "and both are counted");
    assert!(!begins(&mut guard, pass(4)), "the night is done");
}

// A disk too large to count in the hours a night has is cut short
// each night. Begun first each time, it would keep every disk after
// it from ever being counted, so it goes last: on the night it was
// cut short, and on those after until a count of it is kept, however
// the nights between ended. Once one is, it goes first again.
#[test]
fn a_disk_whose_count_a_stop_cut_short_is_asked_through_after_every_other_the_night_after() {
    let home = Home::new();
    let (mut config, first, second) = two_roots(&home);
    let mark = home.root.join("hold");
    config.writer_holds = vec![mark.clone()];
    let mut guard = home.guard(config);
    // The first disk's first count reads until it is told to stop.
    let asked = Asked::default();
    let (noted, own, reads) = (Arc::clone(&asked), first.clone(), AtomicBool::new(true));
    let counter: Counter = Arc::new(move |root, _, _, _, stop| {
        noted.lock().unwrap().push(root.to_owned());
        if !root.starts_with(&own) || !reads.swap(false, Ordering::Relaxed) {
            return found_on(&own, root);
        }
        while !stop() {
            std::thread::yield_now();
        }
        Ok(None)
    });
    guard.count_with(counter);
    guard.count_placed_with(on_its_own(&first));
    still(&mut guard);
    until(&mut guard, NIGHT, &|| tried(&asked) == 1);
    crate::writers_marks::laid_at(&mark, NIGHT);
    until(&mut guard, NIGHT, &|| walks(&home, "account").len() == 1);
    assert!(!begins(&mut guard, NIGHT), "none begins in the hold");
    fs::remove_file(&mark).unwrap();
    // Most of a day on, the night begins anew.
    let tomorrow = NIGHT + 20.0 * 3600.0;
    until(&mut guard, tomorrow, &|| walks(&home, "account").len() == 3);
    taken_up_at(&mut guard, tomorrow);
    let after = tomorrow + 20.0 * 3600.0;
    until(&mut guard, after, &|| walks(&home, "account").len() == 5);
    taken_up_at(&mut guard, after);
    assert_eq!(
        *asked.lock().unwrap(),
        [&first, &second, &first, &first, &second].map(Clone::clone),
        "the disk whose count was cut short wasn't asked through after the other the \
         night after, or was still once a count of it was kept"
    );
}
