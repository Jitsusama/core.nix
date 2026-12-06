//! A change that would merge alone beside the train, where the user's
//! manager gives no answer: at the ask whether a marked run still goes,
//! or at the boarding after it. Run against stand-ins for the manager,
//! from what `ready` calls down to the ask that is stopped at its bound.

use std::fs;
use std::path::Path;

use super::super::manager::stand_ins::{REFUSED, StandIns, nothing};
use super::super::{folder, rider_at, riders};
use super::tests::{aboard, root};
use super::*;

/// The change asked of, which no train has aboard.
const HEAD: &str = "464ae7c55946bdf6cd961a0fc7767d029578deb9";

/// What each ask of a stand-in manager runs under: long enough for
/// one that answers to answer on a loaded builder, and shorter than
/// the five seconds a slow one takes.
const BOUND: [&str; 4] = ["timeout", "-k", "1", "3"];

/// The change asked of at 1000, from its branch, with no run of its own
/// waited on for the kit.
fn asked() -> Asked<impl FnOnce() -> bool, impl FnOnce() -> String> {
    Asked {
        now: 1000,
        kit_held: || false,
        branch: || "its-branch".to_owned(),
    }
}

/// What the manager shows of a train going in the state folder `root`.
fn going_in(root: &Path) -> String {
    format!(
        "ActiveState=active\nWorkingDirectory={}\n",
        folder(root).display()
    )
}

// A manager too busy to answer in time, as it is while a run builds,
// hasn't said the train was killed: the run's mark stands, the
// change neither merges alone beside it nor boards, and it is told
// why and to ask again. Before each ask had a bound a slow manager
// was waited out and read truly. A manager that answers that no
// train goes voids the mark, as ever.
#[test]
fn a_runs_mark_stands_where_the_manager_gave_no_answer_and_the_change_is_told() {
    let root = root("unheard");
    run_begins(&root, 700, &root.join("gone.log"));
    aboard(&root, 2);
    let silent = "systemctl gave no answer in time and was stopped";
    let unheard = || Err(Failed::Silent(silent.to_owned()));
    let Some((why, Some(refused))) = why_heard(&root, 1000, unheard) else {
        panic!("a run's mark didn't stand where the manager gave no answer");
    };
    assert_eq!(
        why,
        Yields::Runs(2),
        "the run that stands wasn't the one marked"
    );
    let said = waits_unheard(HEAD, &why, 1000, &refused);
    assert!(
        said.starts_with("the merge train runs with 2 riders aboard, by its own files")
            && said.contains("gave no answer in time")
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready again"),
        "a change beside a run no manager vouched for wasn't told what and why: {said}"
    );
    assert_eq!(
        why_heard(&root, 1000, || Ok(false)),
        None,
        "a manager that said no train goes didn't void the mark"
    );
    let _ = fs::remove_dir_all(&root);
}

// Whether the train goes is asked of the user's manager only where
// the answer bears: no ask beside no run, beside a run with no one
// aboard, or while the right of way is held, which holds whatever
// the unit does. A `ready` that would pass asks every time, and
// through the machine's door each ask may be one put to a person.
#[test]
fn the_manager_is_asked_whether_the_train_goes_only_beside_a_run_with_riders() {
    let unasked = || -> Result<bool, Failed> { panic!("the manager was asked") };
    let root = root("unasked");
    assert_eq!(why_heard(&root, 1000, unasked), None, "beside no run");
    run_begins(&root, 700, &root.join("gone.log"));
    assert_eq!(
        why_heard(&root, 1000, unasked),
        None,
        "beside a run with no one aboard"
    );
    aboard(&root, 1);
    give(&root, 900);
    assert_eq!(
        why_heard(&root, 1000, unasked),
        Some((Yields::Held(900), None)),
        "while the right of way is held"
    );
    take_back(&root);
    let mut asked = 0;
    let going = || {
        asked += 1;
        Ok(true)
    };
    assert_eq!(
        (why_heard(&root, 1000, going), asked),
        (Some((Yields::Runs(1), None)), 1),
        "beside a run with a rider aboard the manager wasn't asked once"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Whether `said` holds the change and tells it to ask again, beside a
/// train that `yields` so.
fn held_and_told(said: Option<&str>, yields: &str) -> bool {
    said.is_some_and(|said| {
        said.starts_with(yields)
            && said.contains("gave no answer in time")
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready again")
    })
}

// While the right of way is held the manager is first asked at the
// boarding, and a manager that gives no answer there, as one busy
// beside the train's next run does, has not said that no train can
// take the change. Read so, the change was told it may merge alone,
// and main moved beside the run the right of way was given for: the
// loop of 16 November. It neither merges alone nor boards, and is told
// to ask again.
#[test]
fn a_change_neither_merges_alone_nor_boards_where_the_boarding_ask_got_no_answer() {
    let root = root("held-unheard");
    aboard(&root, 1);
    give(&root, 900);
    let stand_ins = StandIns::new("way-held-unheard", "plain");
    stand_ins.answers_slowly();
    let said = stand_ins.within(&BOUND, nothing, |manager| {
        gives_way_as(&root, manager, HEAD, asked())
    });
    assert!(
        held_and_told(
            said.as_deref(),
            "the merge train has held the right of way for 1 minutes"
        ),
        "a change beside a held right of way wasn't held where no manager answered: {said:?}"
    );
    assert_eq!(
        (
            rider_at(&root, HEAD).is_some(),
            riders(&root).len(),
            stand_ins.heard().len()
        ),
        (false, 1, 0),
        "a change no manager spoke of was put aboard, or a train started for it"
    );
    let _ = fs::remove_dir_all(&root);
}

// Beside a marked run the manager is asked twice: whether the run
// still goes, and then for the boarding. One that answers the first
// and gives none to the second has vouched for the run a moment
// before, and the change beside it is held all the same.
#[test]
fn a_change_is_held_where_the_second_of_two_asks_is_the_one_that_got_no_answer() {
    let root = root("second-unheard");
    run_begins(&root, 700, &root.join("gone.log"));
    aboard(&root, 2);
    let stand_ins = StandIns::new("way-second-unheard", "plain");
    stand_ins.shows(&going_in(&root));
    stand_ins.answers_slowly_after_one();
    let said = stand_ins.within(&BOUND, nothing, |manager| {
        gives_way_as(&root, manager, HEAD, asked())
    });
    assert!(
        held_and_told(said.as_deref(), "the merge train runs with 2 riders aboard"),
        "a change beside a run its manager vouched for wasn't held at the boarding: {said:?}"
    );
    assert_eq!(
        (
            stand_ins.asked().len(),
            rider_at(&root, HEAD).is_some(),
            riders(&root).len()
        ),
        (2, false, 2),
        "the manager wasn't asked twice, or the change was put aboard unheard"
    );
    let _ = fs::remove_dir_all(&root);
}

// What `ready` calls, from the mark to what the change is told: a
// manager that gives no answer to the first ask holds the change
// there, with no boarding tried and no second ask to wait out.
#[test]
fn a_change_beside_a_marked_run_is_held_at_the_first_ask_that_got_no_answer() {
    let root = root("first-unheard");
    run_begins(&root, 700, &root.join("gone.log"));
    aboard(&root, 2);
    let stand_ins = StandIns::new("way-first-unheard", "plain");
    stand_ins.answers_slowly();
    let said = stand_ins.within(&BOUND, nothing, |manager| {
        gives_way_as(&root, manager, HEAD, asked())
    });
    assert!(
        held_and_told(said.as_deref(), "the merge train runs with 2 riders aboard"),
        "a change beside a marked run wasn't held where no manager answered: {said:?}"
    );
    assert_eq!(
        stand_ins.asked().len(),
        1,
        "a manager that gave the first ask no answer was asked again for a boarding"
    );
    let _ = fs::remove_dir_all(&root);
}

// A shell no door reaches can't ask whether the train goes, and
// asking again from it never will: the change beside the train is
// held all the same, as the train may well go on, and told the step
// that does end its wait, in the door's own words, not that the
// manager gave no answer.
#[test]
fn a_change_no_door_reaches_the_manager_for_is_held_and_told_to_ask_from_a_shell_that_does() {
    let root = root("refused");
    aboard(&root, 1);
    give(&root, 900);
    let stand_ins = StandIns::new("way-refused", "neither");
    let said = stand_ins
        .with(nothing, |manager| {
            gives_way_as(&root, manager, HEAD, asked())
        })
        .unwrap_or_default();
    assert!(
        said.starts_with("the merge train has held the right of way for 1 minutes")
            && said.contains("no door reached the user's manager from this shell")
            && said.contains(REFUSED)
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready from a shell that reaches the user's manager")
            && !said.contains("gave no answer"),
        "a change whose shell reaches no door wasn't held and told its own step: {said}"
    );
    assert_eq!(
        (rider_at(&root, HEAD).is_some(), stand_ins.heard().len()),
        (false, 0),
        "a change no door reached the manager for was put aboard, or a train started"
    );
    let _ = fs::remove_dir_all(&root);
}

// A manager that answers is another matter, as ever: a train that
// can't take the change, here one going in another state folder,
// leaves it to merge alone, and so does a run of its own it waits on
// for the kit.
#[test]
fn a_change_the_train_cant_take_merges_alone_where_the_manager_answered() {
    let root = root("answered-off");
    aboard(&root, 1);
    give(&root, 900);
    let stand_ins = StandIns::new("way-answered-off", "plain");
    stand_ins.shows("ActiveState=active\nWorkingDirectory=/another/net/train\n");
    let said = stand_ins.within(&BOUND, nothing, |manager| {
        gives_way_as(&root, manager, HEAD, asked())
    });
    assert_eq!(
        (said, rider_at(&root, HEAD).is_some()),
        (None, false),
        "a change another folder's train can't take didn't merge alone"
    );
    stand_ins.answers_slowly();
    let waits_on_the_kit = Asked {
        now: 1000,
        kit_held: || true,
        branch: || -> String { panic!("a change that waits on the kit was asked its branch") },
    };
    let said = stand_ins.within(&BOUND, nothing, |manager| {
        gives_way_as(&root, manager, HEAD, waits_on_the_kit)
    });
    assert_eq!(
        (said, stand_ins.asked().len()),
        (None, 1),
        "a change that waits on a run of its own for the kit was held, or asked of"
    );
    let _ = fs::remove_dir_all(&root);
}

// Beside a marked run the refusal is met at the first ask, whether
// the run still goes, and not at the boarding: a shell no door
// reaches has learned nothing of the train there either, so the
// run's mark stands and the change is held and told its own step.
// Read as "a shell that can't ask has no train", the mark was void
// and the change merged alone beside a run with riders aboard.
#[test]
fn a_change_no_door_reaches_the_manager_for_is_held_beside_a_running_train_too() {
    let root = root("refused-runs");
    run_begins(&root, 700, &root.join("gone.log"));
    aboard(&root, 2);
    let stand_ins = StandIns::new("way-refused-runs", "neither");
    let said = stand_ins
        .with(nothing, |manager| {
            gives_way_as(&root, manager, HEAD, asked())
        })
        .unwrap_or_default();
    assert!(
        said.starts_with("the merge train runs with 2 riders aboard, by its own files")
            && said.contains("no door reached the user's manager from this shell")
            && said.contains(REFUSED)
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready from a shell that reaches the user's manager")
            && !said.contains("gave no answer"),
        "a change beside a running train wasn't held where no door reached the manager: {said}"
    );
    assert_eq!(
        (
            stand_ins.asked().len(),
            stand_ins.heard().len(),
            rider_at(&root, HEAD).is_some(),
            riders(&root).len()
        ),
        (2, 0, false, 2),
        "each door wasn't asked once of the run, or a boarding was tried after its refusal"
    );
    let _ = fs::remove_dir_all(&root);
}

// A change's place on the train is a file, and one that can't be
// written, as on a full disk, has learned nothing of the train: no
// manager was asked and no train refused it. Read as a train that
// can't take the change, it merged alone beside one holding the
// right of way. It neither merges alone nor boards, and is told what
// couldn't be written.
#[test]
fn a_change_whose_place_on_the_train_cant_be_written_neither_merges_alone_nor_boards() {
    let root = root("unwritten");
    give(&root, 900);
    // Where the riders' folder would be made there is a file, which
    // no user may make a folder of, root included.
    fs::write(folder(&root).join("riders"), "").unwrap();
    let stand_ins = StandIns::new("way-unwritten", "plain");
    stand_ins.shows(&going_in(&root));
    let said = stand_ins
        .with(nothing, |manager| {
            gives_way_as(&root, manager, HEAD, asked())
        })
        .unwrap_or_default();
    assert!(
        said.starts_with("the merge train has held the right of way for 1 minutes")
            && said.contains("couldn't be written")
            && said.contains(&folder(&root).join("riders").display().to_string())
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready again once that folder can be written"),
        "a change whose place couldn't be written wasn't held and told why: {said:?}"
    );
    assert_eq!(
        stand_ins.order(),
        Vec::<String>::new(),
        "the manager was asked of a train for a change that had no place written on it"
    );
    let _ = fs::remove_dir_all(&root);
}

// A train's unit still stopping is there, and no train: systemd
// takes no start of a unit while one of its name is there, and takes
// one the moment it has gone. That passes by itself, so it is no
// train that can't take the change: read so, the change merged alone
// beside the right of way the train's next run holds. It is held and
// told to ask again, and no start is tried that would only be
// refused.
#[test]
fn a_change_beside_a_train_whose_unit_is_still_stopping_is_held_and_told_to_ask_again() {
    let root = root("stopping");
    aboard(&root, 1);
    give(&root, 900);
    let stand_ins = StandIns::new("way-stopping", "plain");
    stand_ins.shows(&format!(
        "ActiveState=deactivating\nWorkingDirectory={}\n",
        folder(&root).display()
    ));
    stand_ins.refuses_starts();
    let said = stand_ins
        .with(nothing, |manager| {
            gives_way_as(&root, manager, HEAD, asked())
        })
        .unwrap_or_default();
    assert!(
        said.starts_with("the merge train has held the right of way for 1 minutes")
            && said.contains("still stopping")
            && said.contains("464ae7c55946 neither merges alone")
            && said.ends_with("ask merge-net ready again")
            && !said.contains("gave no answer")
            && !said.contains("no door reached"),
        "a change beside a train still stopping wasn't held and told to ask again: {said:?}"
    );
    assert_eq!(
        (
            rider_at(&root, HEAD).is_some(),
            riders(&root).len(),
            stand_ins.heard().len()
        ),
        (false, 1, 0),
        "a change was put aboard a train still stopping, or a start tried over its unit"
    );
    let _ = fs::remove_dir_all(&root);
}

// What a boarder every door refused is told of the train comes from
// the train's own files, with no manager to ask: a run its files mark
// is taken to go. Taken not to, such a boarder behind main was sent
// to rebase and push beside a train that ran, and its run ended held.
// A mark with no rider aboard, or past its time, yields nothing, and
// neither does a right of way whose time is up.
#[test]
fn what_a_train_yields_by_its_files_alone_takes_a_marked_run_to_go() {
    let root = root("by-its-files");
    assert_eq!(
        yields_at(&root, 1000),
        None,
        "a train with no run marked and no right of way held yielded"
    );
    run_begins(&root, 700, &root.join("gone.log"));
    assert_eq!(
        yields_at(&root, 1000),
        None,
        "a run marked with no rider aboard yielded"
    );
    aboard(&root, 2);
    assert_eq!(
        yields_at(&root, 1000).as_deref(),
        Some("runs with 2 riders aboard"),
        "a run marked with riders aboard wasn't taken to go"
    );
    assert_eq!(
        yields_at(&root, 700 + RIGHT_OF_WAY),
        None,
        "a mark past its time, its log unwritten, still yielded"
    );
    give(&root, 900);
    assert_eq!(
        yields_at(&root, 1000).as_deref(),
        Some(
            "has held the right of way for 1 minutes, since main moved beside a run of it \
             that passed"
        ),
        "a right of way held wasn't what the train yields by"
    );
    assert_eq!(
        yields_at(&root, 900 + RIGHT_OF_WAY),
        None,
        "a right of way whose time is up, beside a mark past its own, still yielded"
    );
    let _ = fs::remove_dir_all(&root);
}

// Beside a run's mark with no right of way held, a unit still
// stopping is a train that was killed. The ride heeds no signal, so
// a unit that stops has no ride left to land anything, and the mark
// it left is as void as it is a moment on, once the unit has gone:
// the change merges alone. Held, it would only be told to ask again
// and merge alone at that ask. Nothing is started for it, and the
// riders stay for their next ask to start a train afresh.
#[test]
fn a_runs_mark_left_by_a_train_whose_unit_is_stopping_is_void_as_a_killed_trains_is() {
    let root = root("stopping-marked");
    run_begins(&root, 700, &root.join("gone.log"));
    aboard(&root, 2);
    let stand_ins = StandIns::new("way-stopping-marked", "plain");
    stand_ins.shows(&format!(
        "ActiveState=deactivating\nWorkingDirectory={}\n",
        folder(&root).display()
    ));
    let said = stand_ins.with(nothing, |manager| {
        gives_way_as(&root, manager, HEAD, asked())
    });
    assert_eq!(
        said, None,
        "a change beside a mark whose train's unit is stopping didn't merge alone"
    );
    assert_eq!(
        (
            riders(&root).len(),
            stand_ins.asked().len(),
            stand_ins.heard().len()
        ),
        (2, 1, 0),
        "a rider left, the manager was asked more than whether the run goes, or a start \
         was tried"
    );
    let _ = fs::remove_dir_all(&root);
}
