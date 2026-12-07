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

/// What a turn of the ride of the train under `state` comes to, its
/// net held for `held_for` looks and GitHub answering for no rider:
/// what the ride does next, how many refs stood on `remote` at each
/// pause, and whether it went on as the build installed.
fn stepped(state: &Path, remote: &Path, git: Git, held_for: usize) -> Stepped {
    let (looks, pauses, went_on) = (Cell::new(0), RefCell::new(Vec::new()), Cell::new(false));
    let held = || {
        looks.set(looks.get() + 1);
        (looks.get() <= held_for).then(|| crate::holds::Held {
            why: "a switch holds the net".to_owned(),
            from: None,
        })
    };
    let ride = Ride {
        git,
        pause: &|_| pauses.borrow_mut().push(names_up(remote).len()),
        held: &held,
        go_on: &|| went_on.set(true),
        ask: &|_| Err("gh pr: unexpected EOF".to_owned()),
        owner: "o",
    };
    let (mut splitting, mut waits) = (Splitting::default(), pulls::Waits::new());
    let next = match next_turn(state, &ride, &mut splitting, &mut waits) {
        Next::Ends => "ends",
        Next::Again => "looks again",
        Next::Cuts(_) => "cuts",
    };
    (next, pauses.into_inner(), went_on.get())
}

/// What `stepped` gives.
type Stepped = (&'static str, Vec<usize>, bool);

// The two cases above hold the waits themselves, and nothing held
// that the ride calls them: a plain pause put back where its riders
// wait on GitHub or a fall left no trace, or a held train handed a
// git that does nothing, passed every case, and the ref then said a
// run through each wait as before. So the head of the ride's loop
// is a turn a case can step. Each of its three waits with no run
// leaves no ref up: before the pause where it pauses, and by the
// time the hold is seen gone. Only a turn past the first two goes
// on as the build installed, and a train with no rider ends its
// ride.
#[test]
fn each_wait_of_the_ride_with_no_run_takes_its_ref_back() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-waits-ride");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    missed(&state, &git, &main);
    let on_github = stepped(&state, &remote, &git, 0);
    missed(&state, &git, &main);
    let paused = (stepped(&state, &remote, &git, 1), names_up(&remote).len());
    // A fall that can keep neither its reason nor its line leaves no
    // trace, and the ride starts no run until one is kept.
    fs::write(fell_folder(&state), "").unwrap();
    fs::create_dir_all(folder(&state).join("landed.jsonl")).unwrap();
    let merged = [merging(&head, 7)];
    let untraced = fall(&state, &head, "it fell", Fell::of(&merged)).is_err();
    missed(&state, &git, &main);
    let after_a_fall = stepped(&state, &remote, &git, 0);
    assert!(
        untraced
            && on_github == ("looks again", vec![0], true)
            && paused == (("looks again", vec![], false), 0)
            && after_a_fall == ("looks again", vec![0], false),
        "a turn of the ride that waited with no run left the train's ref up, or didn't \
         wait as a train does there: riders waiting on GitHub {on_github:?}, a held net \
         {paused:?}, a fall that left no trace ({untraced}) {after_a_fall:?}"
    );
    let (empty_remote, empty, _) = cloned("elsewhere-waits-ride-empty");
    assert_eq!(
        stepped(&empty, &empty_remote, &git, 0),
        ("ends", vec![], false),
        "the ride of a train no one waits on didn't end"
    );
    for folder in [&remote, &state, &empty_remote, &empty] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The ride read its riders by a listing that dropped what it
// couldn't read, so a riders' folder that can't be listed was a
// train no one waits on: the ride ended, well, beneath each change
// `ready` had boarded since a rider may be in that folder. A train
// that can't list its riders can't know that nobody waits: it says
// what the listing said, takes its ref back, pauses and looks again.
#[test]
fn a_train_whose_riders_cant_be_listed_starts_no_run_and_looks_again() {
    let (remote, state, main) = cloned("elsewhere-waits-unlisted");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    // A file where the riders' folder goes can't be listed.
    fs::write(folder(&state).join("riders"), "").unwrap();
    missed(&state, &git, &main);
    assert_eq!(
        stepped(&state, &remote, &git, 0),
        ("looks again", vec![0], false),
        "the ride of a train whose riders can't be listed ended, or waited with its \
         ref up, or went on to a cut"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The ref goes up before the cut, so it is up before anything says
// a run follows. Where the cut merges no rider none does: the ref
// then said a run to every other checkout that this one's own state
// folder knew nothing of, until a later run replaced it or the ride
// ended. So it is taken back there. Not where the train holds the
// right of way, which it was given after a miss to keep main still
// for its next run: the ref stays up with it, as after the miss.
// Whether it holds one is read by the clock the train is given, as
// its cut is. It was read by the machine's own, so a right of way
// that had lapsed by the one read as held by the other. And a
// search for a red stands as it stood: no run ended.
#[test]
fn a_ref_no_run_follows_is_taken_back_unless_the_train_holds_the_right_of_way() {
    for ago in [None, Some(60), Some(right_of_way::RIGHT_OF_WAY)] {
        let name = format!("elsewhere-no-run-{}", ago.unwrap_or(0));
        let (remote, state, _) = cloned_with_riders(&name);
        if let Some(ago) = ago {
            right_of_way::give(&state, NOW - ago);
        }
        let held = ago == Some(60);
        let (clock, asked) = (Cell::new(NOW), RefCell::default());
        let (now, pause) = (|| clock.get(), |_: Duration| ());
        let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
        let takes = asking(&state, &asked, |_| false);
        let searching = || {
            let mut splitting = Splitting::default();
            let _ = splitting.red(&["a".repeat(40), "b".repeat(40)]);
            splitting
        };
        let mut splitting = searching();
        let cut = cut_for_a_run(&state, &takes, &turn_of(&[]), &mut unsaid, &mut splitting);
        let (up, stands) = (names_up(&remote), usize::from(held));
        assert!(
            matches!(cut, Ok(None)) && up.len() == stands && names_kept(&state) == up,
            "after a cut that merged no rider, the right of way {}, the ref put up for it \
             {}: given {ago:?} s before, {cut:?}, up {up:?}, kept {:?}",
            if held { "held" } else { "not held" },
            if held { "was taken back" } else { "stayed up" },
            names_kept(&state)
        );
        assert!(
            splitting == searching(),
            "a cut that merged no rider changed the search it was given: {splitting:?}"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}
