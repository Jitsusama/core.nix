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
