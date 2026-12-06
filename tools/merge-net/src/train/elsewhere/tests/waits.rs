//! A train that waits with no run says none on the remote.

use super::*;

/// The train under `state` after a miss: its run's ref up on the
/// remote, put up through `git` on `main`, and the right of way
/// given it for its next run. The ref's name.
fn missed(state: &Path, git: Git, main: &str) -> String {
    let name = put_up(state, git, main, NOW).unwrap();
    way_by(state, &Ended::Moved, git);
    name
}

/// Whether the train under `state` holds the right of way now.
fn holds_the_way(state: &Path) -> bool {
    right_of_way::holds(state, crate::state::now()).is_some()
}

// After a miss the run's ref stays up for the next run's to replace,
// and the train holds the right of way. That was left so through a
// hold of the net, however long: free while nothing read a ref, but
// every other checkout's train now reads it as a run and yields,
// each minute, for up to three hours, to a train that runs nothing.
// One paused net stalled every train. So a held train takes its ref
// back as the hold begins, whatever right of way it holds, which
// lapses by itself, and says its run again at its next cut. A
// push that fails then is asked again at each look while the name
// is kept, and once it is gone the remote is asked nothing. A train
// nothing holds waits for nothing, and its ref stays for its run.
#[test]
fn a_held_train_takes_its_ref_back_and_asks_again_at_each_look_until_it_is_gone() {
    let (remote, state, main) = cloned("elsewhere-waits-held");
    let (asked, pushes) = (RefCell::new(Vec::new()), Cell::new(0));
    // The first push of the hold is stopped at its bound.
    let git = asking(&state, &asked, |arguments| {
        arguments[0] == "push"
            && arguments[4].starts_with(':')
            && pushes.replace(pushes.get() + 1) == 0
    });
    let name = missed(&state, &git, &main);
    assert!(
        !waits_while_held(&state, &git, || None) && names_up(&remote) == [name.clone()],
        "a train nothing held waited, or took back the ref of the run it is about to cut"
    );
    let looks = Cell::new(0);
    let held = || {
        looks.set(looks.get() + 1);
        (looks.get() <= 4).then(|| crate::holds::Held {
            why: "a switch holds the net".to_owned(),
            from: None,
        })
    };
    asked.borrow_mut().clear();
    let waited = waits_while_held(&state, &git, held);
    let asks = asked.borrow();
    assert!(
        waited && names_up(&remote).is_empty() && names_kept(&state).is_empty(),
        "a held train left the ref of its last run up on the remote, or kept its name: \
         up {:?}, kept {:?}",
        names_up(&remote),
        names_kept(&state)
    );
    let takes = format!("push --quiet --atomic origin :{name}");
    assert!(
        *asks == [takes.clone(), takes] && holds_the_way(&state),
        "a held train didn't ask again at its next look for the push that failed, or \
         asked the remote on once its ref was gone, or gave back the right of way: {asks:?}"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The train waits with no run in two more places: where a turn takes
// no rider, as while each waits on GitHub, and while a fall can't be
// kept. Each pauses and looks again, for as long as that lasts, and
// the ref left up said a run all the while. So each takes it back
// before its pause, the pause of a train that cut nothing, and with
// no name kept asks the remote nothing.
#[test]
fn a_train_that_pauses_with_no_run_takes_its_ref_back_first() {
    let (remote, state, main) = cloned("elsewhere-waits-pause");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let name = missed(&state, &git, &main);
    let pauses = RefCell::new(Vec::new());
    let pause = |paused: Duration| {
        pauses.borrow_mut().push((paused, names_up(&remote).len()));
    };
    asked.borrow_mut().clear();
    waits_unsaid(&state, &git, &pause);
    waits_unsaid(&state, &git, &pause);
    assert!(
        *pauses.borrow() == [(UNTAKEN_PAUSE, 0); 2] && names_kept(&state).is_empty(),
        "a train that paused with no run didn't take its ref back before the pause, or \
         paused for other than a train that cut nothing does: {:?}, kept {:?}",
        pauses.borrow(),
        names_kept(&state)
    );
    assert!(
        *asked.borrow() == [format!("push --quiet --atomic origin :{name}")]
            && holds_the_way(&state),
        "a train that paused with no run asked the remote more than the one push that \
         takes its ref away, or gave back the right of way: {:?}",
        asked.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
