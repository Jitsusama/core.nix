//! The fall of the riders of a train that can't say it runs, held to
//! the riders it takes, the git it asks and the search it leaves.

use super::*;

// While a red is searched a turn takes fewer riders than it knows,
// and each rider it knows was told to push nothing: taking only
// those it would have cut, the fall left the rest aboard to wait
// the bound out again, half by half. In a ride the fall follows a
// run that missed, whose ref is up and whose right of way the train
// holds, against a remote that has refused every push since: the
// take-back is asked of that same remote, through the git the train
// was given, and a ref it refuses to let go stays kept, said with
// the command that takes it away. And the search starts afresh, as
// after every other end where each rider falls for a cause not its
// own: left standing, a rider that fell alone before the outage
// would make the next red after it fell every rider aboard.
// A remote that refuses every push left the ref where it stood with
// or without the fall's take-back, so nothing here held that the
// fall asks it. One that refuses only a push that puts a ref up
// does: the ref left up comes down by the fall and no other way.
#[test]
fn the_fall_takes_each_rider_the_turn_knew_through_the_git_given_and_starts_afresh() {
    for lets_go in [false, true] {
        falls_through_a_git_that_refuses(lets_go);
    }
}

/// The fall, against a remote that refuses every push, or, where it
/// `lets_go`, only one that puts a ref up.
fn falls_through_a_git_that_refuses(lets_go: bool) {
    let name = format!("elsewhere-fall-known-{lets_go}");
    let (remote, state, [head, unknown]) = cloned_with_riders(&name);
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let other = "e".repeat(40);
    aboard(&state, &other);
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let left_up = put_up(&state, &takes, &main, NOW - 60).unwrap();
    way_by(&state, &Ended::Moved, &takes);
    let clock = Cell::new(NOW);
    let (now, pause) = (|| clock.get(), |_: Duration| ());
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let mut splitting = Splitting::default();
    let _ = splitting.red(std::slice::from_ref(&unknown));
    let denied = |arguments: &[&str]| {
        let puts = |word: &&str| !word.starts_with(':') && word.contains(RUNS);
        arguments[0] == "push" && (!lets_go || arguments.iter().any(puts))
    };
    let refuses = asking_as(&state, &asked, denied, DENIED);
    let known = vec![merging(&head, 1), merging(&other, 7)];
    let turn = Turn {
        takes: known[..1].to_vec(),
        known,
        ahead: None,
    };
    for after in [0, UNTAKEN_FOR] {
        clock.set(NOW + after);
        let cut = cut_for_a_run(&state, &refuses, &turn, &mut unsaid, &mut splitting);
        assert!(
            matches!(cut, Ok(None)),
            "a train that couldn't say it runs cut all the same, {after} s on: {cut:?}"
        );
        assert!(
            after > 0 || !splitting.clear(),
            "a try that failed before the wait was over started the search afresh, which \
             forgets the rider that fell alone: {splitting:?}"
        );
    }
    let aboard_now = [&head, &other, &unknown].map(|rider| rider_at(&state, rider).is_some());
    let whys = [&head, &other].map(|rider| fell(&state, rider).unwrap_or_default());
    let record = fs::read_to_string(folder(&state).join("landed.jsonl")).unwrap();
    assert!(
        aboard_now == [false, false, true]
            && whys
                .iter()
                .all(|why| why.contains("30 minutes") && why.contains(DENIED))
            && record.contains("\"pulls\":[7]"),
        "the riders the turn knew, the one it took and the one it didn't, didn't both fall \
         with the reason and their pull requests kept, the one it knew nothing of staying: \
         aboard {aboard_now:?}, fell as {whys:?}, kept {record}"
    );
    let stands = right_of_way::holds(&state, crate::state::now()).is_some();
    let (up, names) = (names_up(&remote), names_kept(&state));
    let stays: Vec<String> = [left_up].into_iter().filter(|_| !lets_go).collect();
    assert!(
        !stands && up == stays && names == up,
        "the fall didn't give back the right of way, or didn't ask the git it was given to \
         take back the ref left up, which stays up and kept only where that git refuses \
         to let it go ({}): held {stands}, up {up:?}, kept {names:?}",
        !lets_go
    );
    assert!(
        splitting.clear(),
        "the search wasn't started afresh after the fall: {splitting:?}"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
