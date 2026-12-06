//! A change held by a run said elsewhere, boarding the train of its
//! own state folder.

use super::*;
use crate::train::manager::Failed;
use crate::train::manager::stand_ins::{StandIns, nothing};

/// The change asked of, which no train has aboard.
const HEAD: &str = "464ae7c55946bdf6cd961a0fc7767d029578deb9";

/// What a `ready` is told of the change at `HEAD`, which would merge
/// alone, asked at `NOW` of the state folder `state` through `git`,
/// where boarding its train ends as `board` gives.
fn held(state: &Path, git: Git, board: impl FnOnce() -> Option<Offered>) -> Option<String> {
    let mut tell = |line: String| panic!("a change no train of its own left a ref for: {line}");
    held_alone(state, HEAD, NOW, git, || None, &mut tell, board)
}

// A change held by a run said elsewhere was told to ask again once
// the ref was gone, so somebody had to watch a ref and ask. It
// boards the train of its own state folder instead, from its
// branch, as a change does beside that train's own run: the train
// reads the same ref, cuts nothing while it is up, and lands the
// change once it is gone. The change is still told the ref, its age
// and how it lets go, as that is what its train waits on.
#[test]
fn a_change_held_by_a_run_said_elsewhere_boards_its_own_train_which_waits_on_the_ref() {
    let (remote, state, main) = cloned("elsewhere-boards");
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let stand_ins = StandIns::new("elsewhere-boards", "plain");
    let said = stand_ins
        .with(nothing, |manager| {
            let board = || boarding(&state, manager, HEAD, || false, || "its-branch".to_owned());
            held(&state, &git, board)
        })
        .unwrap_or_default();
    let wanted = [
        other.as_str(),
        "put up 2 minutes ago",
        "464ae7c55946 rides this checkout's train rather than merge alone",
        "merge-net put 464ae7c55946 on the merge train with 0 others",
        "The ref lets go by itself: that name says so for at most 178 more minutes",
        &format!("`git push origin :{other}` takes it away"),
    ];
    assert!(
        wanted.iter().all(|words| said.contains(words)),
        "a change held by a run said elsewhere wasn't told it rides its own train, or \
         which ref that train waits on, its age and how it lets go: {said:?}"
    );
    let rider = rider_at(&state, HEAD);
    assert!(
        rider.is_some_and(|rider| rider.branch == "its-branch" && !rider.shares)
            && stand_ins.heard().len() == 1,
        "the change wasn't put aboard from its branch as one main moved no file of, or \
         its train wasn't started once: {:?}",
        stand_ins.order()
    );
    assert!(
        matches!(say(&state, &git, &main, NOW), Ok(Said::Yields(_))),
        "the train the change boarded said a run of its own beside the one said elsewhere"
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    assert!(
        matches!(say(&state, &git, &main, NOW), Ok(Said::Up(_)))
            && rider_at(&state, HEAD).is_some(),
        "with the ref gone the train the change boarded said no run, or lost its rider"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A change that can't board is still held: the run said elsewhere
// is no less a run for a manager that gave no answer or a folder
// that took no rider. Each is told what kept it off the train and
// the steps that end its wait, beside the ref, its age and how it
// lets go: the step that boards it, and asking again once the ref
// is gone, which always ends it and is the one step a fenced shell,
// a tree on no branch or a full folder can take. And no train is asked to take a change that no ref
// holds, or where the listing failed, which says nothing of a run.
#[test]
fn a_held_change_that_cant_board_is_told_why_and_what_ends_its_wait() {
    let (remote, state, main) = cloned("elsewhere-boards-not");
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let silent = Failed::Silent("systemctl gave no answer in time and was stopped".to_owned());
    let refused = Failed::Refused("every door was shut".to_owned());
    let unwritten = "/net/train/riders: no room left".to_owned();
    let rows: [(Option<Offered>, [&str; 3]); 5] = [
        (
            Some(Offered::Unheard(silent)),
            [
                "(systemctl gave no answer in time and was stopped)",
                "464ae7c55946 neither merges alone",
                "nor boards. Either ends its wait: ask merge-net ready again, which boards \
                 it, or ask merge-net ready again once that ref is gone. The ref lets go",
            ],
        ),
        (
            Some(Offered::Unheard(refused)),
            [
                "no door reached the user's manager from this shell",
                "464ae7c55946 neither merges alone",
                "nor boards. Either ends its wait: ask merge-net ready from a shell that \
                 reaches the user's manager, which boards it, or ask merge-net ready again \
                 once that ref is gone. The ref lets go",
            ],
        ),
        (
            Some(Offered::Unwritten(unwritten)),
            [
                "couldn't be written (/net/train/riders: no room left)",
                "464ae7c55946 neither merges alone",
                "nor boards. Either ends its wait: ask merge-net ready again once that \
                 folder can be written, which boards it, or ask merge-net ready again once \
                 that ref is gone. The ref lets go",
            ],
        ),
        (
            Some(Offered::Off),
            [
                "464ae7c55946 doesn't merge alone",
                "this checkout's train can't take it",
                "ask merge-net ready again once that ref is gone",
            ],
        ),
        (
            None,
            [
                "464ae7c55946 doesn't merge alone",
                "this was asked on no branch",
                "Either ends its wait: ask merge-net ready from a checkout on its pull \
                 request's branch, which boards it, or ask merge-net ready again once that \
                 ref is gone. The ref lets go",
            ],
        ),
    ];
    for (boarded, wanted) in rows {
        let ended = format!("{boarded:?}");
        let said = held(&state, &git, || boarded).unwrap_or_default();
        let lets_go = "The ref lets go by itself: that name says so for at most 178 more minutes";
        let taken = format!("no such checkout is left, `git push origin :{other}` takes it away");
        assert!(
            said.starts_with(&format!("{other} on the remote, put up 2 minutes ago"))
                && said.contains(lets_go)
                && said.ends_with(&taken)
                && wanted.iter().all(|words| said.contains(words)),
            "a held change whose boarding ended {ended} wasn't told so, the step that ends \
             its wait, or the ref, its age and how it lets go: {said:?}"
        );
    }
    let unasked = || -> Option<Offered> { panic!("a train was asked to take the change") };
    let silent = asking(&state, &asked, reaches);
    let said = held(&state, &silent, unasked).unwrap_or_default();
    assert!(
        said.contains("couldn't be read") && said.ends_with("ask merge-net ready again"),
        "a listing that failed didn't hold the change and tell it to ask again: {said:?}"
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    assert_eq!(
        held(&state, &git, unasked),
        None,
        "a change no run said elsewhere holds didn't merge alone"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A change boards only from a branch, as its pull request merges
// from one, and none while it waits on a run of its own for the
// kit: a `ready` boards none for it beside its own train either.
// Neither is put aboard, and no manager is asked of a train.
#[test]
fn a_held_change_boards_only_from_a_branch_and_none_while_it_waits_on_the_kit() {
    let state = root("elsewhere-boarding");
    let stand_ins = StandIns::new("elsewhere-boarding", "plain");
    let unasked = || -> String { panic!("a change that waits on the kit was asked its branch") };
    let ended = stand_ins.with(nothing, |manager| {
        (
            boarding(&state, manager, HEAD, || true, unasked),
            boarding(&state, manager, HEAD, || false, String::new),
        )
    });
    assert_eq!(
        ended,
        (Some(Offered::Off), None),
        "a change that waits on the kit, then one asked on no branch, boarded"
    );
    assert!(
        rider_at(&state, HEAD).is_none() && stand_ins.order().is_empty(),
        "a change that can't board was put aboard, or a manager was asked: {:?}",
        stand_ins.order()
    );
    let _ = fs::remove_dir_all(&state);
}
