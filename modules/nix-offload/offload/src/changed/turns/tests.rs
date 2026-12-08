//! What a turn does, case by case: how many run at once, to one builder
//! and here, and what a run past them is told.

use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

mod behind;

/// Starts `runs` runs at once, each to the host `host_of` gives it,
/// holding its turn a while, and gives the most that held one at once,
/// overall and to the busiest host, and how many ran.
fn started(runs: usize, host_of: fn(usize) -> String) -> (u32, u32, usize) {
    let turns = tempfile::tempdir().unwrap();
    let running = Arc::new(AtomicU32::new(0));
    let most = Arc::new(AtomicU32::new(0));
    let per_host = Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::<
        String,
        (u32, u32),
    >::new()));
    let ready = Arc::new(Barrier::new(runs));
    let handles: Vec<_> = (0..runs)
        .map(|run| {
            let turns = turns.path().to_owned();
            let (running, most, per_host, ready) = (
                running.clone(),
                most.clone(),
                per_host.clone(),
                ready.clone(),
            );
            thread::spawn(move || {
                let host = host_of(run);
                ready.wait();
                let turn = sending(&turns, &host, false, true);
                assert!(
                    matches!(turn, Turn::Had(_)),
                    "a run that waits had {turn:?}"
                );
                let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                {
                    let mut hosts = per_host.lock().unwrap();
                    let (now, most) = hosts.entry(host.clone()).or_default();
                    *now += 1;
                    *most = (*most).max(*now);
                }
                // Long enough that every run started meanwhile finds
                // the turns held, as a real run's minutes do.
                thread::sleep(Duration::from_millis(300));
                per_host.lock().unwrap().get_mut(&host).unwrap().0 -= 1;
                running.fetch_sub(1, Ordering::SeqCst);
                drop(turn);
            })
        })
        .collect();
    let ran = handles
        .into_iter()
        .flat_map(thread::JoinHandle::join)
        .count();
    let busiest = per_host
        .lock()
        .unwrap()
        .values()
        .map(|(_, most)| *most)
        .max()
        .unwrap_or(0);
    (most.load(Ordering::SeqCst), busiest, ran)
}

#[test]
fn twelve_runs_at_once_send_eight_and_the_rest_wait_their_turn() {
    let (most, busiest, ran) = started(12, |run| format!("builder-{}", run % 3));
    assert_eq!(most, AT_ONCE, "runs sent at once");
    assert!(busiest <= EACH, "{busiest} went to one builder at once");
    assert_eq!(ran, 12, "every run had its turn in the end");
}

#[test]
fn runs_to_one_builder_go_four_at_a_time() {
    let (most, busiest, ran) = started(6, |_| "builder".to_owned());
    assert_eq!(busiest, EACH, "runs sent to one builder at once");
    assert_eq!(most, EACH, "runs sent at once");
    assert_eq!(ran, 6, "every run had its turn in the end");
}

#[test]
fn runs_here_go_four_at_a_time_beside_whatever_goes_to_builders() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    assert!(
        matches!(sending(turns.path(), "here", true, true), Turn::Had(_)),
        "a builder's turns were taken by this machine's own"
    );
    // Told at once, never after a wait: a wait looks again each half
    // second, so one that's told has looked once.
    let fifth = here(turns.path(), None);
    assert!(
        matches!(&fifth, Here::Away(why) if why.contains(
            "already runs 4 changed-checks runs of its own, so this one isn't run here"
        )),
        "a fifth run here wasn't told the machine is full: {fifth:?}"
    );
    // One that asks to wait does, and has the turn one lets go.
    thread::scope(|scope| {
        let kept = scope.spawn(|| here(turns.path(), Some(LONG)));
        thread::sleep(Duration::from_millis(1200));
        assert!(
            !kept.is_finished(),
            "a run that waits here didn't wait for a turn here"
        );
        held.pop();
        let kept = kept.join().unwrap();
        assert!(
            held_one(&kept),
            "a run that waits here wasn't given the turn one let go: {kept:?}"
        );
    });
    held.pop();
    assert!(
        given_back(|| matches!(here(turns.path(), None), Here::Had(_))),
        "a run here wasn't given the turn one let go"
    );
}

/// A wait no test here outlasts, said again too seldom to be heard.
const LONG: Waits = Waits {
    longest: Duration::from_secs(120),
    says: Duration::from_secs(120),
    behind: None,
};

/// A wait behind the runs kept to this machine, no longer than
/// `longest`, by a run the second gate seat could take instead.
fn behind(longest: Duration) -> Waits {
    Waits { longest, ..LONG }.behind("the second gate seat".to_owned())
}

/// Whether a run here was given `turn` and holds it.
fn held_one(turn: &Here) -> bool {
    matches!(turn, Here::Had(files) if files.len() == 1)
}

/// Every turn here, held, their files under `turns`.
fn four_here(turns: &Path) -> Vec<Here> {
    let held: Vec<_> = (0..EACH).map(|_| here(turns, None)).collect();
    assert!(
        held.iter().all(held_one),
        "a run here among four held no turn: {held:?}"
    );
    held
}

/// [`four_here`], where a case let a turn under `turns` go just before:
/// that turn may stay taken for an instant, as `given_back` says, so a
/// run told the machine is full asks again, for 5 s at most. Any other
/// refusal fails at once. The case in `behind` of a run told not to
/// wait failed once without it in a loaded gate, its first turn still
/// taken and its fourth run turned away.
fn four_here_once_given_back(turns: &Path) -> Vec<Here> {
    let until = std::time::Instant::now() + Duration::from_secs(5);
    let mut held = Vec::new();
    while held.len() < EACH as usize {
        let turn = here(turns, None);
        if held_one(&turn) {
            held.push(turn);
            continue;
        }
        assert!(
            matches!(&turn, Here::Away(why) if why.contains("already runs")),
            "a run here among four held no turn: {held:?}, then {turn:?}"
        );
        assert!(
            std::time::Instant::now() < until,
            "a turn let go was still taken 5 s on: {held:?}, then {turn:?}"
        );
        // Long enough for a forked child to reach its exec.
        thread::sleep(Duration::from_millis(50));
    }
    held
}

#[test]
fn a_turn_let_go_stays_taken_while_a_copy_of_its_file_is_open() {
    let turns = tempfile::tempdir().unwrap();
    // What a child another test forks holds until it execs: a copy of
    // a turn's file, and its lock with it, past the run's own close.
    let Here::Had(files) = here(turns.path(), None) else {
        panic!("a run here with every turn free held none");
    };
    let copy = files[0]
        .try_clone()
        .expect("a turn's file couldn't be copied");
    drop(files);
    let full: Vec<_> = (0..EACH).map(|_| here(turns.path(), None)).collect();
    assert!(
        matches!(full.last(), Some(Here::Away(why)) if why.contains("already runs")),
        "a fourth run had a turn whose file's copy was still open: {full:?}"
    );
    drop(full);
    thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(300));
            drop(copy);
        });
        let held = four_here_once_given_back(turns.path());
        assert!(
            held.iter().all(held_one),
            "four runs didn't each hold a turn once the copy was closed: {held:?}"
        );
    });
}

/// What a run waiting here for `waits` was given and said, with every
/// turn held until `lets_go` has passed, when one is let go, or to
/// its end with none. It fails rather than hang when the run hasn't
/// ended 10 s on.
fn waited_here(waits: Waits, lets_go: Option<Duration>) -> (Here, Vec<String>) {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    let at = turns.path().to_owned();
    let asked = format!("{waits:?}");
    let waiter = thread::spawn(move || {
        let mut said = Vec::new();
        let had = here_saying(
            &at,
            Some(waits),
            &mut |line| said.push(line.to_owned()),
            &|| false,
        );
        (had, said)
    });
    if let Some(lets_go) = lets_go {
        thread::sleep(lets_go);
        held.pop();
    }
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while !waiter.is_finished() {
        assert!(
            std::time::Instant::now() < until,
            "a run waiting {asked} for a turn here hadn't ended 10 s on"
        );
        // Short beside the half second between a waiter's looks.
        thread::sleep(Duration::from_millis(50));
    }
    waiter.join().unwrap()
}

#[test]
fn a_run_waiting_here_names_who_holds_the_turns_and_says_so_again() {
    let waits = Waits {
        says: Duration::from_millis(600),
        ..LONG
    };
    let (had, said) = waited_here(waits, Some(Duration::from_millis(2000)));
    assert!(held_one(&had), "the waiting run had no turn: {had:?}");
    let us = format!("pid {} for ", std::process::id());
    assert!(
        said.iter()
            .any(|line| line.ends_with("so this waits its turn")),
        "it didn't say that it waits: {said:?}"
    );
    assert!(
        said.iter()
            .any(|line| line.starts_with("the turns are held by ") && line.contains(&us)),
        "it didn't name the runs holding the turns as it began to wait: {said:?}"
    );
    assert!(
        said.iter().any(|line| {
            line.starts_with("still waiting its turn after ") && line.contains(&us)
        }),
        "it didn't say again who holds the turns while it waited: {said:?}"
    );
}

#[test]
fn a_run_that_waited_its_longest_here_is_turned_away_naming_who_held_the_turns() {
    let waits = Waits {
        longest: Duration::from_millis(700),
        ..LONG
    };
    let (had, said) = waited_here(waits, None);
    let us = format!("pid {} for ", std::process::id());
    assert!(
        matches!(&had, Here::Away(why) if why.contains("waited")
                && why.contains("none was let go")
                && why.contains(&us)),
        "a run past its longest wait wasn't turned away naming the holders: {had:?}, \
             having said {said:?}"
    );
}

#[test]
fn a_run_waiting_here_is_ahead_of_a_sessions_for_the_turn_let_go() {
    let turns = tempfile::tempdir().unwrap();
    // A waiting run's mark, held as one holds it, with every turn free:
    // what a session's run finds in the instant between a turn let go
    // and the waiting run's next look.
    let mark = mark(turns.path(), WAITING).expect("a waiting run's mark couldn't be made");
    let behind = here(turns.path(), None);
    assert!(
        matches!(&behind, Here::Away(why) if why.contains("waits for the next")),
        "a session's run took a turn a waiting run was first in line for: {behind:?}"
    );
    let waiting = here(turns.path(), Some(LONG));
    assert!(
        held_one(&waiting),
        "a run that waits was kept from a free turn by another's mark: {waiting:?}"
    );
    drop(mark);
    assert!(
        given_back(|| matches!(here(turns.path(), None), Here::Had(_))),
        "a session's run was still turned away with nobody waiting"
    );
}

#[test]
fn a_run_holds_its_mark_only_while_it_waits_here() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    assert!(
        !someone_waits(turns.path(), WAITING),
        "a run was said to wait with none waiting"
    );
    thread::scope(|scope| {
        let kept = scope.spawn(|| here(turns.path(), Some(LONG)));
        let marked = given_back(|| someone_waits(turns.path(), WAITING));
        held.pop();
        let kept = kept.join().unwrap();
        assert!(marked, "a run waiting for a turn here held no mark");
        assert!(held_one(&kept), "the waiting run had no turn: {kept:?}");
    });
    assert!(
        given_back(|| !someone_waits(turns.path(), WAITING)),
        "a run that has its turn still held a waiting run's mark"
    );
}

#[test]
fn a_run_waiting_behind_takes_no_turn_while_one_kept_to_the_machine_waits() {
    let turns = tempfile::tempdir().unwrap();
    // A kept run's mark with every turn free: what a run behind finds
    // in the instant between a turn let go and the kept run's next look.
    let kept = mark(turns.path(), WAITING).expect("a kept run's mark couldn't be made");
    let mut said = Vec::new();
    let passed = here_saying(
        turns.path(),
        Some(behind(Duration::from_millis(700))),
        &mut |line| said.push(line.to_owned()),
        &|| false,
    );
    assert!(
        matches!(&passed, Here::Away(why) if why.contains("none came to it")),
        "a run behind took the turn a kept run was first in line for: {passed:?}"
    );
    assert!(
        said.iter().any(|line| {
            line.contains("so this waits its turn behind any kept to it")
                && line.contains("the second gate seat could take it instead")
                && line.contains("with NIX_OFFLOAD_WAITS_HERE=0 set it is turned away at once")
        }),
        "it didn't say that it waits behind, where else it could go and how to be turned \
         away instead: {said:?}"
    );
    drop(kept);
    let after = here(turns.path(), Some(behind(LONG.longest)));
    assert!(
        held_one(&after),
        "a run behind had no turn with one free and no kept run waiting: {after:?}"
    );
}

#[test]
fn a_run_that_doesnt_wait_takes_a_free_turn_though_one_waits_behind() {
    let turns = tempfile::tempdir().unwrap();
    // As above, for a run behind: its mark with every turn free.
    // Council 000046, F3: turned away for this mark, `merge-net needs`
    // and the net's comparison had no answer while any gate queued.
    let waiting = marked_behind(turns.path(), 1).expect("a mark behind couldn't be made");
    let asked = here(turns.path(), None);
    assert!(
        held_one(&asked),
        "a run that doesn't wait was turned away from a free turn for a gate queued behind: \
         {asked:?}"
    );
    let kept = here(turns.path(), Some(LONG));
    assert!(
        held_one(&kept),
        "a run kept to the machine was held back by one waiting behind it: {kept:?}"
    );
    drop(waiting);
}

/// How many marks behind are held, their files under `turns`.
fn marks_behind(turns: &Path) -> usize {
    (1..=EACH)
        .filter(|mark| {
            let at = turns.join(format!("{BEHIND}-{mark}"));
            crate::there::open_turn(&at, false)
                .is_ok_and(|file| crate::there::taken_elsewhere(&file))
        })
        .count()
}

/// A time no run here began to wait before: a mark holding it came
/// after every run a test starts.
const LATER: u128 = u128::MAX - 1;

#[test]
fn a_run_behind_takes_no_turn_while_one_that_came_before_it_waits() {
    let turns = tempfile::tempdir().unwrap();
    // An earlier run's mark with every turn free: what a later one finds
    // between a turn let go and the earlier run's next look.
    let earlier = marked_behind(turns.path(), 1).expect("a mark behind couldn't be made");
    let passed = here_saying(
        turns.path(),
        Some(behind(Duration::from_millis(1200))),
        &mut |_| {},
        &|| false,
    );
    assert!(
        matches!(&passed, Here::Away(why) if why.contains("none came to it")),
        "a run behind took the turn one that came before it was in line for: {passed:?}"
    );
    drop(earlier);
    // A mark that says no time passes nobody: its run loses its place
    // rather than the line its turn. In a folder of its own, since a
    // mark let go keeps the time its last holder wrote.
    let turns = tempfile::tempdir().unwrap();
    let _unsaid = mark(turns.path(), BEHIND).expect("a mark behind couldn't be made");
    let after = here(turns.path(), Some(behind(LONG.longest)));
    assert!(
        held_one(&after),
        "a run behind was held back by a mark that says no time: {after:?}"
    );
}

#[test]
fn a_run_behind_is_not_passed_by_one_that_came_after_it() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    thread::scope(|scope| {
        let first = scope.spawn(|| here(turns.path(), Some(behind(LONG.longest))));
        assert!(
            given_back(|| marks_behind(turns.path()) == 1),
            "a run waiting behind held no mark"
        );
        let _later = marked_behind(turns.path(), LATER).expect("a second mark couldn't be made");
        held.pop();
        let first = first.join().unwrap();
        assert!(
            held_one(&first),
            "the run that came first had no turn, one let go and only a later run's mark \
             beside its own: {first:?}"
        );
    });
}

#[test]
fn the_turn_let_go_is_the_kept_runs_and_the_next_is_the_run_behinds() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    thread::scope(|scope| {
        // The run behind waits first, so only its place gives the kept
        // run the turn.
        let after = scope.spawn(|| here(turns.path(), Some(behind(LONG.longest))));
        assert!(
            given_back(|| someone_waits(turns.path(), BEHIND)),
            "a run waiting behind held no mark"
        );
        let kept = scope.spawn(|| here(turns.path(), Some(LONG)));
        assert!(
            given_back(|| someone_waits(turns.path(), WAITING)),
            "a kept run waiting held no mark"
        );
        held.pop();
        let kept = kept.join().unwrap();
        assert!(
            held_one(&kept),
            "the kept run had no turn, one let go: {kept:?}"
        );
        // Three looks of a waiting run's, any of which would have taken
        // a turn were one free: no event says a run still waits.
        thread::sleep(Duration::from_millis(1500));
        assert!(
            !after.is_finished(),
            "the run behind ended with all four turns held, the kept run's among them"
        );
        held.pop();
        let after = after.join().unwrap();
        assert!(
            held_one(&after),
            "the run behind had no turn, a second let go: {after:?}"
        );
    });
}

#[test]
fn a_run_waiting_behind_gives_up_once_its_asker_has_ended() {
    let turns = tempfile::tempdir().unwrap();
    let _held = four_here(turns.path());
    let orphan = here_saying(
        turns.path(),
        Some(behind(LONG.longest)),
        &mut |_| {},
        &|| true,
    );
    assert!(
        matches!(&orphan, Here::Away(why) if why.contains("ended while it waited its turn")),
        "a run behind waited on for a turn nobody asks for any more: {orphan:?}"
    );
    // One kept to the machine is asked for by a script that may end
    // before it: it waits its longest all the same.
    let waits = Waits {
        longest: Duration::from_millis(700),
        ..LONG
    };
    let kept = here_saying(turns.path(), Some(waits), &mut |_| {}, &|| true);
    assert!(
        matches!(&kept, Here::Away(why) if why.contains("none was let go")),
        "a kept run gave up for its asker's ending rather than at its longest: {kept:?}"
    );
}

#[test]
fn a_run_here_writes_into_its_turn_who_holds_it() {
    let turns = tempfile::tempdir().unwrap();
    let held = here(turns.path(), None);
    assert!(held_one(&held), "a run here had no turn: {held:?}");
    let words = fs::read_to_string(turns.path().join(format!("{HERE}-1"))).unwrap();
    let ours = format!(
        "pid {}, a changed-checks run here from ",
        std::process::id()
    );
    assert!(
        words.starts_with(&ours) && words.trim_end()[ours.len()..].parse::<u64>().is_ok(),
        "a held turn's file names its holder as {words:?}"
    );
    let named = holders(turns.path());
    assert!(
        named.starts_with(&format!("pid {} for ", std::process::id())),
        "the holder of the one held turn was named as {named:?}"
    );
    drop(held);
    assert!(
        given_back(|| holders(turns.path()) == "none of them named"),
        "a turn let go still named a holder: {}",
        holders(turns.path())
    );
}

#[test]
fn a_run_that_may_move_is_told_a_full_builder_is_full() {
    let turns = tempfile::tempdir().unwrap();
    let held: Vec<_> = (0..EACH)
        .map(|_| sending(turns.path(), "builder", false, true))
        .collect();
    assert!(
        matches!(sending(turns.path(), "builder", true, true), Turn::Full),
        "a fifth run to a builder running four wasn't told it's full"
    );
    assert!(
        matches!(sending(turns.path(), "other", true, true), Turn::Had(_)),
        "a run to another builder wasn't given its turn"
    );
    drop(held);
    assert!(
        given_back(|| matches!(sending(turns.path(), "builder", true, true), Turn::Had(_))),
        "a builder's turns weren't given back"
    );
}

/// Whether `ask` is so within 5 s, as that a turn was had: a child
/// another test forks holds copies of the turns' files, and their
/// locks, until it execs, so one given back may stay taken for that
/// instant.
fn given_back(ask: impl Fn() -> bool) -> bool {
    let until = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if ask() {
            return true;
        }
        if std::time::Instant::now() > until {
            return false;
        }
        // Long enough for a forked child to reach its exec.
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_run_that_may_move_goes_on_while_the_machines_eight_are_out() {
    let turns = tempfile::tempdir().unwrap();
    let held: Vec<_> = (0..AT_ONCE)
        .map(|run| sending(turns.path(), &format!("builder-{}", run % 2), false, true))
        .collect();
    assert!(
        matches!(sending(turns.path(), "builder-2", true, true), Turn::Full),
        "a ninth run that may move wasn't told the machine's turns are out"
    );
    drop(held);
}

// A link among the turns is left out, never followed, and the run
// waits on the rest, rather than going out counted by nothing; a
// builder whose every turn is unusable leaves the run the machine's.
#[test]
fn a_turn_that_cant_be_used_is_left_out_and_the_rest_still_count() {
    let turns = tempfile::tempdir().unwrap();
    let elsewhere = turns.path().join("elsewhere");
    std::os::unix::fs::symlink(&elsewhere, turns.path().join("changed-builder-1")).unwrap();
    let held: Vec<_> = (1..EACH)
        .map(|_| sending(turns.path(), "builder", false, true))
        .collect();
    assert!(
        held.iter()
            .all(|turn| matches!(turn, Turn::Had(files) if files.len() == 2)),
        "a run lost its turns to one link among them: {held:?}"
    );
    assert!(
        matches!(sending(turns.path(), "builder", true, true), Turn::Full),
        "a run went beside the three turns held, past the link"
    );
    assert!(!elsewhere.exists(), "the link was followed");
    drop(held);
    for turn in 1..=EACH {
        let at = turns.path().join(format!("changed-gone-{turn}"));
        std::os::unix::fs::symlink(&elsewhere, at).unwrap();
    }
    assert!(
        matches!(
            sending(turns.path(), "gone", false, true),
            Turn::Had(files) if files.len() == 1
        ),
        "a run to a builder whose turns are all unusable lost the machine's"
    );
    assert!(
        matches!(
            sending(turns.path(), "gone", false, false),
            Turn::Had(files) if files.is_empty()
        ),
        "an uncounted run to a builder whose turns are all unusable held a turn"
    );
}

// With a link among a builder's turns and the rest held, a run waits,
// rather than going out or giving up, and takes the turn given back.
#[test]
fn a_run_waits_past_a_link_for_a_turn_given_back() {
    let turns = tempfile::tempdir().unwrap();
    let elsewhere = turns.path().join("elsewhere");
    std::os::unix::fs::symlink(&elsewhere, turns.path().join("changed-builder-1")).unwrap();
    let mut held: Vec<_> = (1..EACH)
        .map(|_| sending(turns.path(), "builder", false, true))
        .collect();
    let (told, heard) = std::sync::mpsc::channel();
    let path = turns.path().to_owned();
    let waiting = thread::spawn(move || {
        let turn = sending(&path, "builder", false, true);
        let _ = told.send(matches!(&turn, Turn::Had(files) if files.len() == 2));
        turn
    });
    assert!(
        heard.recv_timeout(Duration::from_secs(1)).is_err(),
        "a run past a link went out beside three held turns"
    );
    held.pop();
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(10)),
        Ok(true),
        "a waiting run didn't take the turn given back, with the machine's"
    );
    drop(waiting.join());
    assert!(!elsewhere.exists(), "the link was followed");
}

// Where none of the machine's eight can be used, a run is still
// counted by its builder's four, which still hold.
#[test]
fn a_machine_whose_turns_are_all_unusable_still_counts_each_builders_four() {
    let turns = tempfile::tempdir().unwrap();
    let elsewhere = turns.path().join("elsewhere");
    for turn in 1..=AT_ONCE {
        let at = turns.path().join(format!("changed-{turn}"));
        std::os::unix::fs::symlink(&elsewhere, at).unwrap();
    }
    let held: Vec<_> = (0..EACH)
        .map(|_| sending(turns.path(), "builder", false, true))
        .collect();
    assert!(
        held.iter()
            .all(|turn| matches!(turn, Turn::Had(files) if files.len() == 1)),
        "a run lost its builder's turn to the machine's links: {held:?}"
    );
    assert!(
        matches!(sending(turns.path(), "builder", true, true), Turn::Full),
        "a fifth run went to a builder running four"
    );
    drop(held);
}

// Where neither side's turns can be had, a counted run goes on with
// none, rather than waiting for ever or giving up.
#[test]
fn a_counted_run_whose_every_turn_is_unusable_goes_on_without_one() {
    let turns = tempfile::tempdir().unwrap();
    let elsewhere = turns.path().join("elsewhere");
    let names = (1..=AT_ONCE)
        .map(|turn| format!("changed-{turn}"))
        .chain((1..=EACH).map(|turn| format!("changed-builder-{turn}")));
    for name in names {
        std::os::unix::fs::symlink(&elsewhere, turns.path().join(name)).unwrap();
    }
    assert!(
        matches!(
            sending(turns.path(), "builder", false, true),
            Turn::Had(files) if files.is_empty()
        ),
        "a counted run whose every turn is unusable held one, or none was given"
    );
    assert!(!elsewhere.exists(), "a link was followed");
}

// Each side that can't be had is said once, in one line that holds
// with the other side's, so no line says a run is counted by what the
// next says can't be had.
#[test]
fn a_turn_that_cant_be_had_is_said_once_with_what_still_counts() {
    let (machines, builders) = (io::Error::other("m"), io::Error::other("b"));
    let said = |counted, machines, builders| unhad("builder", counted, machines, builders);
    assert_eq!(
        said(true, None, None),
        None,
        "a run with both turns said one"
    );
    assert_eq!(
        said(true, Some(&machines), None).as_deref(),
        Some(
            "this machine's turns can't be had (m), so this run is counted only by its \
                 builder's"
        ),
        "a run without the machine's turn didn't say its builder's still counts"
    );
    assert_eq!(
        said(true, None, Some(&builders)).as_deref(),
        Some("builder's turns can't be had (b), so this run holds only the machine's"),
        "a counted run without its builder's turn didn't say the machine's holds"
    );
    assert_eq!(
        said(false, None, Some(&builders)).as_deref(),
        Some("builder's turns can't be had (b), so this run goes on without one"),
        "an uncounted run without its builder's turn said something holds it"
    );
    assert_eq!(
        said(true, Some(&machines), Some(&builders)).as_deref(),
        Some(
            "neither this machine's turns (m) nor builder's (b) can be had, so this run \
                 goes on without one"
        ),
        "a run with neither turn didn't say so in one line"
    );
}

#[test]
fn a_warm_vm_builder_takes_none_of_the_machines_eight() {
    let turns = tempfile::tempdir().unwrap();
    let held: Vec<_> = (0..AT_ONCE)
        .map(|run| sending(turns.path(), &format!("builder-{}", run % 2), false, true))
        .collect();
    assert!(
        matches!(sending(turns.path(), "vm", true, false), Turn::Had(_)),
        "a warm VM builder waited on the lent builders' turns"
    );
    drop(held);
}
