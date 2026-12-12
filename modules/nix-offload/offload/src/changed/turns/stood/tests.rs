//! What the file of runs that stood holds, case by case: a line for a
//! run turned away and for one that waited, none for one that took a
//! free turn, and no more than the file may grow to.

use super::super::{EACH, Here, Turn, Waits, here, here_saying, sending};
use super::*;
use std::thread;
use std::time::Duration;

/// The lines written under `turns`, each as its words.
fn lines(turns: &Path) -> Vec<Vec<String>> {
    fs::read_to_string(turns.join(NAME))
        .unwrap_or_default()
        .lines()
        .map(|line| line.split(' ').map(str::to_owned).collect())
        .collect()
}

/// The one line written under `turns`, less the second its run came:
/// how long it stood, how it ended, where and its pid.
fn one_line(turns: &Path) -> Vec<String> {
    let lines = lines(turns);
    assert_eq!(
        lines.len(),
        1,
        "one run stood, and the file holds {lines:?}"
    );
    let came: u64 = lines[0][0]
        .parse()
        .unwrap_or_else(|error| panic!("a line began {:?}, no second: {error}", lines[0][0]));
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock read before 1970")
        .as_secs();
    assert!(
        (now.saturating_sub(60)..=now).contains(&came),
        "a run that came within the minute wrote that it came at {came}, and it is {now}"
    );
    lines[0][1..].to_vec()
}

/// What a line says after its second, of a run of this test's.
fn said(stood: u64, ended: &str, of: &str) -> Vec<String> {
    vec![
        stood.to_string(),
        ended.to_owned(),
        of.to_owned(),
        std::process::id().to_string(),
    ]
}

/// Every turn here, held by runs that found each free.
fn every_turn_here(turns: &Path) -> Vec<Here> {
    let held: Vec<_> = (0..EACH).map(|_| here(turns, None)).collect();
    assert!(
        held.iter()
            .all(|turn| matches!(turn, Here::Had(files) if files.len() == 1)),
        "a run here with a turn free held none: {held:?}"
    );
    held
}

/// Every turn of the builder `host`, held by runs that found each free.
fn every_turn_of(turns: &Path, host: &str) -> Vec<Turn> {
    let held: Vec<_> = (0..EACH)
        .map(|_| sending(turns, host, true, false))
        .collect();
    assert!(
        held.iter().all(|turn| matches!(turn, Turn::Had(_))),
        "a run to {host} with a turn free held none: {held:?}"
    );
    held
}

/// How a run waits in these cases: ten seconds at most, saying nothing
/// more than its first lines.
fn briefly() -> Waits {
    Waits {
        longest: Duration::from_secs(10),
        says: Duration::from_secs(60),
        behind: None,
    }
}

#[test]
fn a_run_that_finds_a_turn_free_writes_no_line() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _here = every_turn_here(turns.path());
    let _there = every_turn_of(turns.path(), "builder");
    let lines = lines(turns.path());
    assert!(
        lines.is_empty(),
        "no run stood, and the file holds {lines:?}"
    );
}

#[test]
fn a_run_turned_away_here_writes_that_it_was() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _held = every_turn_here(turns.path());
    let fifth = here(turns.path(), None);
    assert!(
        matches!(fifth, Here::Away(_)),
        "a fifth run here that doesn't wait had {fifth:?}"
    );
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", HERE),
        "what a run turned away here wrote"
    );
}

#[test]
fn a_run_that_waited_here_writes_how_long_it_stood() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let mut held = every_turn_here(turns.path());
    let first = held.remove(0);
    let had = thread::scope(|scope| {
        scope.spawn(move || {
            // Past a second, so the line's whole seconds say the run
            // stood, and short of two, so they say one.
            thread::sleep(Duration::from_millis(1200));
            drop(first);
        });
        here_saying(turns.path(), Some(briefly()), &mut |_| {}, &|| false)
    });
    assert!(
        matches!(&had, Here::Had(files) if files.len() == 1),
        "a run that waits here had {had:?} once a turn was let go"
    );
    assert_eq!(
        one_line(turns.path()),
        said(1, "ran", HERE),
        "what a run that waited 1.2 s for its turn here wrote"
    );
}

#[test]
fn a_run_that_gave_up_its_wait_here_writes_that_it_went_away() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _held = every_turn_here(turns.path());
    let at_once = Waits {
        longest: Duration::ZERO,
        ..briefly()
    };
    let had = here_saying(turns.path(), Some(at_once), &mut |_| {}, &|| false);
    assert!(
        matches!(had, Here::Away(_)),
        "a run that waits no time here, every turn held, had {had:?}"
    );
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", HERE),
        "what a run that gave up its wait here wrote"
    );
}

#[test]
fn a_run_that_moves_on_from_a_full_builder_writes_which() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _held = every_turn_of(turns.path(), "builder");
    let fifth = sending(turns.path(), "builder", true, false);
    assert!(
        matches!(fifth, Turn::Full),
        "a fifth run to one builder that moves on had {fifth:?}"
    );
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", "changed-builder"),
        "what a run that moved on from a full builder wrote"
    );
}

#[test]
fn a_run_that_waited_for_a_builder_writes_how_long_it_stood() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let mut held = every_turn_of(turns.path(), "builder");
    let first = held.remove(0);
    let had = thread::scope(|scope| {
        scope.spawn(move || {
            // Past a second and short of two, as the wait here is.
            thread::sleep(Duration::from_millis(1200));
            drop(first);
        });
        sending(turns.path(), "builder", false, false)
    });
    assert!(
        matches!(had, Turn::Had(_)),
        "a run that waits for a builder had {had:?} once a turn was let go"
    );
    assert_eq!(
        one_line(turns.path()),
        said(1, "ran", "changed-builder"),
        "what a run that waited 1.2 s for a builder's turn wrote"
    );
}

#[test]
fn a_full_file_is_put_aside_for_a_new_one() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let full = "1 0 away here 1\n".repeat(usize::try_from(FULL).expect("FULL fits") / 16);
    fs::write(turns.path().join(NAME), &full).expect("the full file couldn't be written");
    Came::now().wrote(turns.path(), HERE, false);
    let older = fs::read_to_string(turns.path().join(OLDER)).unwrap_or_default();
    assert!(
        older == full,
        "the full file's {} bytes were put aside as {} bytes",
        full.len(),
        older.len()
    );
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", HERE),
        "what the new file holds after the full one was put aside"
    );
}

#[test]
fn a_link_where_the_file_lies_is_given_no_line() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let elsewhere = turns.path().join("elsewhere");
    fs::write(&elsewhere, "").expect("the file elsewhere couldn't be written");
    std::os::unix::fs::symlink(&elsewhere, turns.path().join(NAME))
        .expect("the link couldn't be made");
    let written = Came::now().written(
        &turns.path().join(NAME),
        &turns.path().join(OLDER),
        HERE,
        false,
    );
    assert!(
        written.is_err(),
        "a line was written through a link: {written:?}"
    );
    let reached = fs::read_to_string(&elsewhere).unwrap_or_default();
    assert!(
        reached.is_empty(),
        "the file a link pointed at was given {reached:?}"
    );
}
