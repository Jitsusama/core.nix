//! The line behind the runs kept to this machine, case by case, where
//! more than one run waits in it at once: who takes the turn let go,
//! what a run in it says, and what one that declined to wait is told.

use super::*;

/// The clock now, as a mark behind says when its run began to wait.
fn clock() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_nanos()
}

/// When the run of each mark behind that is held began to wait, as the
/// mark says it, their files under `turns`.
fn began_behind(turns: &Path) -> Vec<u128> {
    use std::io::Read;
    (1..=EACH)
        .filter_map(|mark| {
            let at = turns.join(format!("{BEHIND}-{mark}"));
            let mut file = crate::there::open_turn(&at, false).ok()?;
            let mut words = String::new();
            file.read_to_string(&mut words).ok()?;
            let began = words.split_whitespace().next()?.parse().ok()?;
            crate::there::taken_elsewhere(&file).then_some(began)
        })
        .collect()
}

/// Whether one of `runs` has ended within 5 s.
fn one_ended<T>(runs: &[&thread::ScopedJoinHandle<'_, T>]) -> bool {
    given_back(|| runs.iter().any(|run| run.is_finished()))
}

#[test]
fn two_runs_behind_take_the_turns_let_go_in_the_order_they_came() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    thread::scope(|scope| {
        // Both wait as a gate does, each with a mark of its own making:
        // council 000050, F28, since a mark laid by the test's own hand
        // can't show that the second to come never looks first.
        let first = scope.spawn(|| here(turns.path(), Some(behind(LONG.longest))));
        assert!(
            given_back(|| marks_behind(turns.path()) == 1),
            "the first run behind held no mark"
        );
        let second = scope.spawn(|| here(turns.path(), Some(behind(LONG.longest))));
        assert!(
            given_back(|| marks_behind(turns.path()) == 2),
            "the second run behind held no mark beside the first's"
        );
        held.pop();
        assert!(
            one_ended(&[&first, &second]),
            "neither run behind took the turn let go"
        );
        // Three looks of a waiting run's, any of which would have taken
        // a turn were one free.
        thread::sleep(Duration::from_millis(1500));
        assert!(
            first.is_finished() && !second.is_finished(),
            "the turn let go went to the run that came second, or to both: the first ended \
             {}, the second {}",
            first.is_finished(),
            second.is_finished()
        );
        let first = first.join().unwrap();
        assert!(
            held_one(&first),
            "the run that came first had no turn: {first:?}"
        );
        held.pop();
        let second = second.join().unwrap();
        assert!(
            held_one(&second),
            "the run that came second had no turn, a second let go: {second:?}"
        );
    });
}

#[test]
fn a_fifth_run_behind_takes_the_mark_let_go_with_the_time_it_came() {
    let turns = tempfile::tempdir().unwrap();
    let mut held = four_here(turns.path());
    let mut marks: Vec<_> = (0..EACH)
        .map(|_| marked_behind(turns.path(), LATER).expect("a mark behind couldn't be made"))
        .collect();
    thread::scope(|scope| {
        let fifth = scope.spawn(|| here(turns.path(), Some(behind(LONG.longest))));
        // Two looks of its, unmarked, before a mark is let go.
        thread::sleep(Duration::from_millis(1000));
        let let_go = clock();
        marks.pop();
        // The one mark that says a time no test's hand wrote is the
        // fifth's own.
        let retaken = || {
            began_behind(turns.path())
                .into_iter()
                .find(|began| *began != LATER)
        };
        assert!(
            given_back(|| marks_behind(turns.path()) == EACH as usize && retaken().is_some()),
            "a fifth run behind left the mark let go untaken, or unwritten"
        );
        // Council 000050, F29: taken with the time it was taken at, the
        // mark would pass every run that came while the fifth waited
        // unmarked, and the turn below would still come to it.
        let began = retaken();
        assert!(
            began.is_some_and(|began| began < let_go),
            "the mark a fifth run took says it began to wait at {began:?}, where it came \
             before {let_go}, when the mark was let go"
        );
        held.pop();
        let fifth = fifth.join().unwrap();
        assert!(
            held_one(&fifth),
            "the fifth, which came before every time the marks say, had no turn: {fifth:?}"
        );
    });
}

#[test]
fn a_run_behind_holds_its_mark_before_it_says_a_word() {
    let turns = tempfile::tempdir().unwrap();
    let _held = four_here(turns.path());
    let mut marked = Vec::new();
    let away = here_saying(
        turns.path(),
        Some(behind(Duration::from_millis(700))),
        &mut |_| marked.push(marks_behind(turns.path())),
        &|| false,
    );
    assert!(
        matches!(&away, Here::Away(_)),
        "a run behind had a turn with all four held: {away:?}"
    );
    assert!(
        !marked.is_empty() && marked.iter().all(|count| *count == 1),
        "a run behind said a line holding no mark, or more than its own: the marks held at \
         each line were {marked:?}"
    );
}

#[test]
fn a_run_behind_says_how_many_came_before_it() {
    let turns = tempfile::tempdir().unwrap();
    let _held = four_here(turns.path());
    let _earlier = marked_behind(turns.path(), 1).expect("a mark behind couldn't be made");
    let mut said = Vec::new();
    let away = here_saying(
        turns.path(),
        Some(behind(Duration::from_millis(700))),
        &mut |line| said.push(line.to_owned()),
        &|| false,
    );
    let line = format!(
        "1 waiting behind came before this one (pid {})",
        std::process::id()
    );
    assert!(
        said.iter()
            .any(|words| words.starts_with("the turns are held by ") && words.ends_with(&line)),
        "it didn't say, as it began to wait, the run in line before it: {said:?}"
    );
    assert!(
        matches!(&away, Here::Away(why) if why.contains(&line)),
        "turned away, it didn't say the run that was in line before it: {away:?}"
    );
}

#[test]
fn a_run_told_not_to_wait_takes_no_turn_a_run_behind_waits_for() {
    let turns = tempfile::tempdir().unwrap();
    // A run behind's mark with every turn free: what a run finds in the
    // instant between a turn let go and the waiting run's next look.
    // Council 000050, F44: taking that turn, a gate that set the
    // variable to be turned away went ahead of every gate that waited.
    let waiting = marked_behind(turns.path(), 1).expect("a mark behind couldn't be made");
    let turned = declined(turns.path());
    assert!(
        matches!(&turned, Here::Away(why) if why.contains("a run waits behind")),
        "a run told not to wait took the turn a run behind was in line for: {turned:?}"
    );
    drop(waiting);
    assert!(
        given_back(|| matches!(declined(turns.path()), Here::Had(_))),
        "a run told not to wait was still turned away with a turn free and nobody waiting"
    );
    // With every turn held it is turned away as any run that doesn't
    // wait is.
    let _held = four_here_once_given_back(turns.path());
    let full = declined(turns.path());
    assert!(
        matches!(&full, Here::Away(_)),
        "a run told not to wait had a turn with all four held: {full:?}"
    );
}
