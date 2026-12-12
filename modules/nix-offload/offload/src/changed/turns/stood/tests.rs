//! What the file of runs that stood holds, case by case: a line for a
//! run turned away, two for one that waited, none for one that took a
//! free turn or moved on, each after the last, and no more than the
//! file may grow to.

use super::super::{EACH, Here, Turn, Waits, declined, here, here_saying, marked_behind, sending};
use super::*;

/// The lines written under `turns`, each as its words.
fn lines(turns: &Path) -> Vec<Vec<String>> {
    fs::read_to_string(turns.join(NAME))
        .unwrap_or_default()
        .lines()
        .map(|line| line.split(' ').map(str::to_owned).collect())
        .collect()
}

/// The second a line of this test's says its run came, held to the
/// minute before now.
fn came(line: &[String]) -> u64 {
    let came: u64 = line[0]
        .parse()
        .unwrap_or_else(|error| panic!("a line began {:?}, no second: {error}", line[0]));
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock read before 1970")
        .as_secs();
    assert!(
        (now.saturating_sub(60)..=now).contains(&came),
        "a run that came within the minute wrote that it came at {came}, and it is {now}"
    );
    came
}

/// The one line written under `turns`, less the second its run came:
/// how long it stood, how it stands, where and its pid.
fn one_line(turns: &Path) -> Vec<String> {
    let lines = lines(turns);
    assert_eq!(
        lines.len(),
        1,
        "one run stood and never waited, and the file holds {lines:?}"
    );
    came(&lines[0]);
    lines[0][1..].to_vec()
}

/// What a line says after its second, of a run of this test's.
fn said(stood: u64, stand: &str, of: &str) -> Vec<String> {
    vec![
        stood.to_string(),
        stand.to_owned(),
        of.to_owned(),
        std::process::id().to_string(),
    ]
}

/// The seconds the one run that waited under `turns` stood, by its two
/// lines: `waits` at no seconds, then `ended`, both at the turns `of`
/// and from the same second.
fn waited_then(turns: &Path, ended: &str, of: &str) -> u64 {
    let lines = lines(turns);
    assert_eq!(
        lines.len(),
        2,
        "one run waited, and the file holds {lines:?}"
    );
    assert_eq!(
        lines[0][1..],
        said(0, "waits", of),
        "what a run wrote as its wait began"
    );
    let stood: u64 = lines[1][1]
        .parse()
        .unwrap_or_else(|error| panic!("a line's seconds read {:?}: {error}", lines[1][1]));
    assert_eq!(
        lines[1][1..],
        said(stood, ended, of),
        "what a run wrote as its wait ended"
    );
    assert_eq!(
        came(&lines[0]),
        came(&lines[1]),
        "a run's two lines name two seconds it came"
    );
    stood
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

/// How a run waits in these cases: thirty seconds at most, saying
/// nothing more than its first lines.
fn briefly() -> Waits {
    Waits {
        longest: Duration::from_secs(30),
        says: Duration::from_secs(60),
        behind: None,
    }
}

/// A run that came at the second `at` after 1970.
fn came_at(at: u64) -> Came {
    Came {
        at: UNIX_EPOCH + Duration::from_secs(at),
        clock: Instant::now(),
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
fn a_run_told_not_to_wait_writes_that_a_run_behind_turned_it_away() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _waiting = marked_behind(turns.path(), 1).expect("a mark behind couldn't be made");
    let turned = declined(turns.path());
    assert!(
        matches!(&turned, Here::Away(why) if why.contains("a run waits behind")),
        "a run told not to wait, a run behind in line, had {turned:?}"
    );
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", HERE),
        "what a run turned away for a run behind wrote"
    );
}

#[test]
fn a_run_that_waited_here_writes_as_it_begins_and_how_long_it_stood() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let mut held = every_turn_here(turns.path());
    let first = held.remove(0);
    let had = thread::scope(|scope| {
        scope.spawn(move || {
            // Past a second, so the line's whole seconds say the run
            // stood: nothing lets the turn go sooner.
            thread::sleep(Duration::from_millis(1200));
            drop(first);
        });
        here_saying(turns.path(), Some(briefly()), &mut |_| {}, &|| false)
    });
    assert!(
        matches!(&had, Here::Had(files) if files.len() == 1),
        "a run that waits here had {had:?} once a turn was let go"
    );
    let stood = waited_then(turns.path(), "ran", HERE);
    assert!(
        (1..30).contains(&stood),
        "a run whose turn was let go after 1.2 s wrote that it stood {stood} s"
    );
}

#[test]
fn a_run_that_gave_up_its_wait_here_writes_that_it_left() {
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
    let stood = waited_then(turns.path(), "left", HERE);
    assert!(
        stood < 30,
        "a run that gave its wait up at once wrote that it stood {stood} s"
    );
}

#[test]
fn a_run_that_moves_on_from_a_full_builder_writes_no_line() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let _held = every_turn_of(turns.path(), "builder");
    let fifth = sending(turns.path(), "builder", true, false);
    assert!(
        matches!(fifth, Turn::Full),
        "a fifth run to one builder that moves on had {fifth:?}"
    );
    let lines = lines(turns.path());
    assert!(
        lines.is_empty(),
        "a run that moved on to ask the next builder stood nowhere, and the file holds {lines:?}"
    );
}

#[test]
fn a_run_that_waited_for_a_builder_writes_as_it_begins_and_how_long_it_stood() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let mut held = every_turn_of(turns.path(), "builder");
    let first = held.remove(0);
    let had = thread::scope(|scope| {
        scope.spawn(move || {
            // Past a second, as the wait here is.
            thread::sleep(Duration::from_millis(1200));
            drop(first);
        });
        sending(turns.path(), "builder", false, false)
    });
    assert!(
        matches!(had, Turn::Had(_)),
        "a run that waits for a builder had {had:?} once a turn was let go"
    );
    let stood = waited_then(turns.path(), "ran", "changed-builder");
    assert!(
        (1..30).contains(&stood),
        "a run whose builder's turn was let go after 1.2 s wrote that it stood {stood} s"
    );
}

#[test]
fn a_line_goes_after_the_last_and_says_when_its_run_came() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    came_at(1000).wrote(turns.path(), HERE, Stand::Waits);
    came_at(2000).wrote(turns.path(), "changed", Stand::Away);
    let lines = lines(turns.path());
    let wanted = [
        [vec!["1000".to_owned()], said(0, "waits", HERE)].concat(),
        [vec!["2000".to_owned()], said(0, "away", "changed")].concat(),
    ];
    assert_eq!(
        lines, wanted,
        "two runs that came at 1000 and at 2000 wrote, one after the other"
    );
}

#[test]
fn a_full_file_is_put_aside_for_a_new_one() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let full = "1 0 away here 1\n".repeat(usize::try_from(FULL).expect("FULL fits") / 16);
    fs::write(turns.path().join(NAME), &full).expect("the full file couldn't be written");
    Came::now().wrote(turns.path(), HERE, Stand::Away);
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
fn a_run_that_opened_the_full_file_before_it_was_put_aside_moves_nothing() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let (at, older) = (turns.path().join(NAME), turns.path().join(OLDER));
    let full = "1 0 away here 1\n".repeat(usize::try_from(FULL).expect("FULL fits") / 16);
    fs::write(&at, &full).expect("the full file couldn't be written");
    let opened = crate::there::open_turn(&at, true).expect("the full file couldn't be opened");
    // What another run does between this one's open and its hold: puts
    // the full file aside and begins the new one.
    fs::rename(&at, &older).expect("the full file couldn't be put aside");
    fs::write(&at, "2 0 away here 2\n").expect("the new file couldn't be written");
    let laid = came_at(3000).laid(opened, &at, &older, HERE, Stand::Away);
    assert!(laid.is_ok(), "the late run's line wasn't written: {laid:?}");
    let newer = fs::read_to_string(&at).unwrap_or_default();
    assert_eq!(
        newer, "2 0 away here 2\n",
        "the new file after a run that opened the one before it wrote"
    );
    let aside = fs::read_to_string(&older).unwrap_or_default();
    let line = format!("3000 0 away here {}\n", std::process::id());
    assert!(
        aside.len() == full.len() + line.len() && aside.ends_with(&line),
        "the file put aside holds {} bytes, not the full one's {} and the late run's line: \
         it ends {:?}",
        aside.len(),
        full.len(),
        aside.lines().last()
    );
}

#[test]
fn a_file_another_holds_is_given_up_and_said() {
    let turns = tempfile::tempdir().expect("no folder for the turns");
    let at = turns.path().join(NAME);
    let holder = crate::there::open_turn(&at, true).expect("the file couldn't be opened");
    holder.lock().expect("the file couldn't be held");
    let asked = Instant::now();
    let written = Came::now().written(&at, &turns.path().join(OLDER), HERE, Stand::Away);
    assert!(
        matches!(&written, Err(why) if why.contains("another run held it")),
        "a line for a file another holds was {written:?}"
    );
    assert!(
        asked.elapsed() < Duration::from_secs(30),
        "a run asked {:?} for a file another holds",
        asked.elapsed()
    );
    drop(holder);
    Came::now().wrote(turns.path(), HERE, Stand::Away);
    assert_eq!(
        one_line(turns.path()),
        said(0, "away", HERE),
        "what the file holds once it was let go"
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
        Stand::Away,
    );
    assert!(
        written.is_err(),
        "a line was written through a link: {written:?}"
    );
    // A run is answered as it would be with its line written.
    let _held = every_turn_here(turns.path());
    let fifth = here(turns.path(), None);
    assert!(
        matches!(fifth, Here::Away(_)),
        "a fifth run here whose line can't be written had {fifth:?}"
    );
    let waited = here_saying(
        turns.path(),
        Some(Waits {
            longest: Duration::ZERO,
            ..briefly()
        }),
        &mut |_| {},
        &|| false,
    );
    assert!(
        matches!(waited, Here::Away(_)),
        "a run that gave its wait up, its lines unwritten, had {waited:?}"
    );
    let reached = fs::read_to_string(&elsewhere).unwrap_or_default();
    assert!(
        reached.is_empty(),
        "the file a link pointed at was given {reached:?}"
    );
}
