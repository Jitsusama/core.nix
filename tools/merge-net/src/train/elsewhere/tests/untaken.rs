//! The ref of a run whose candidate no builder took, held to the
//! git the ride was given.

use super::*;

// A candidate no builder took ends its run, and the ref that said
// the run then says one to every other checkout that this state
// folder knows nothing of. The take-back there was reached by no
// case, and asked a git of its own making rather than the ride's,
// so nothing could count what it asked. Here the wait for a builder
// is over, so the candidate's riders fall and the train pauses for
// none: the ref is taken back with one push through the git given,
// unless the train holds the right of way, where it stays up as it
// did after the miss.
#[test]
fn a_candidate_no_builder_took_has_its_ref_taken_back_through_the_git_given() {
    for held in [false, true] {
        let (remote, state, [head, _]) = cloned_with_riders(&format!("elsewhere-untaken-{held}"));
        let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
        if held {
            way(&state, &Ended::Moved);
        }
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let put = put_up(&state, &takes, &main, NOW);
        asked.borrow_mut().clear();
        let (turn, merged) = (turn_of(&[&head]), [head.clone()]);
        let run = turn.run(&merged, NOW);
        let mut splitting = Splitting::default();
        let waited = splitting.untaken(1);
        let log = state.join("the-candidates-words");
        after_unsent(&state, &takes, &"c".repeat(40), &log, &run, &mut splitting);
        let asks = asked.borrow();
        let pushes = asks.iter().filter(|ask| ask.starts_with("push")).count();
        let (up, stands) = (names_up(&remote), usize::from(held));
        assert!(
            put.is_ok() && pushes == 1 - stands && up.len() == stands && names_kept(&state) == up,
            "after a candidate no builder took, the right of way {}, its ref {}, or the git \
             given wasn't the one asked: {pushes} pushes in {asks:?}, up {up:?}, kept {:?}",
            if held { "held" } else { "not held" },
            if held { "was taken back" } else { "stayed up" },
            names_kept(&state)
        );
        assert!(
            waited && rider_at(&state, &head).is_none() && splitting.clear(),
            "the wait for a builder wasn't over, so the case paused, or the rider of the \
             candidate didn't fall: {splitting:?}"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// The wait for a builder is the time since the first candidate none
// took, and before trains yielded nothing but a hold could put half
// an hour between two tries. A yield can: a candidate goes untaken,
// its ref comes down, another checkout's train cuts in that minute
// and runs for longer than the wait, and this train's next candidate
// goes untaken too. Counted through the yield, its riders fell told
// no builder took the train's candidates for 30 minutes, after two
// tries a yield apart. A train that yields tries no builder, so the
// wait stands still while it does, as the count of refusals does,
// and goes on after. It goes on from the cut that ends the yield:
// counted from the next candidate none took, what the train's own
// candidate waited for a builder after the yield went uncounted
// with it, however long that was.
#[test]
fn a_yield_between_two_candidates_no_builder_took_isnt_a_wait_for_a_builder() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-untaken-yield");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let (clock, asked) = (Cell::new(NOW), RefCell::new(Vec::new()));
    let (now, pause) = (|| clock.get(), |_: Duration| ());
    let git = asking(&state, &asked, |_| false);
    let (turn, merged) = (turn_of(&[&head]), [head.clone()]);
    let run = turn.run(&merged, NOW);
    let (mut splitting, mut unsaid) = (
        Splitting::default(),
        Unsaid::by(&now, &pause, &yielded::CLEAR),
    );
    let (log, candidate) = (state.join("the-candidates-words"), "c".repeat(40));
    let first = unsent(&state, &candidate, &log, &run, &mut splitting, NOW);
    let other = format!("{RUNS}{}-0000beef", NOW + 60);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let yields = [60, 60 + UNTAKEN_FOR].map(|after| {
        clock.set(NOW + after);
        cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting)
    });
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut_at = NOW + 120 + UNTAKEN_FOR;
    let mut cut_then_untaken = |cut_after: u64, untaken_after: u64| {
        clock.set(cut_at + cut_after);
        let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
        let now = cut_at + untaken_after;
        let tries = unsent(&state, &candidate, &log, &run, &mut splitting, now);
        (matches!(cut, Ok(Some(_))), tries)
    };
    // The minute before the yield is counted, and the time since
    // the cut that ended it. The cut after that ends no yield, and
    // takes nothing more off the wait.
    let tries = [(0, 600), (700, UNTAKEN_FOR - 61)]
        .map(|(cut_after, untaken_after)| cut_then_untaken(cut_after, untaken_after));
    assert!(
        first
            && yields.iter().all(|cut| matches!(cut, Ok(None)))
            && tries == [(true, true); 2]
            && rider_at(&state, &head).is_some(),
        "a train that yielded for longer than the wait for a builder, between two \
         candidates none took, didn't try again with its rider aboard: first {first}, \
         yields {yields:?}, cut and tried again {tries:?}, fell as {:?}",
        fell(&state, &head)
    );
    let now = cut_at + UNTAKEN_FOR - 60;
    assert!(
        !unsent(&state, &candidate, &log, &run, &mut splitting, now)
            && rider_at(&state, &head).is_none(),
        "the wait for a builder didn't go on from the cut that ended a yield, or the cut \
         after it took the time yielded off again, so what the train's own candidates \
         waited went uncounted and a train no builder takes kept its rider past the wait"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
