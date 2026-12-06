//! What `ready` does with the user's manager, run against stand-ins for
//! `systemctl` and `systemd-run`, so the door that answers is seen to be
//! the door the train starts through, and not only what a door is.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::manager::stand_ins::{REFUSED, StandIns, fenced, nothing};
use super::super::{Rider, board, fell, rider_at};
use super::*;

/// A state folder of a case's own, gone when this goes.
struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("merge-net-going-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What the manager shows of a train going in the folder `train`.
fn active_in(train: &Path) -> String {
    format!("ActiveState=active\nWorkingDirectory={}\n", train.display())
}

// What the manager shows, read: a train goes while it is active or
// starting, and is the asker's where it was started in the asker's own
// train folder. One started in another, or in none the manager shows, is
// another's, and is neither boarded nor taken for stopped. One still
// stopping is told apart from one that has, whichever folder it went in.
#[test]
fn a_train_goes_for_its_asker_where_it_was_started_in_the_askers_folder() {
    let train = Path::new("/net/train");
    let shown =
        |state: &str, folder: &str| format!("WorkingDirectory={folder}\nActiveState={state}\n");
    for (state, folder, stands) in [
        ("active", "/net/train", Goes::Ours),
        ("activating", "/net/train", Goes::Ours),
        (
            "active",
            "/other/net/train",
            Goes::Anothers("/other/net/train".to_owned()),
        ),
        (
            "activating",
            "/net/train/checkout",
            Goes::Anothers("/net/train/checkout".to_owned()),
        ),
        ("active", "", Goes::Anothers(String::new())),
        ("inactive", "", Goes::Stopped),
        ("failed", "/net/train", Goes::Stopped),
        ("deactivating", "/net/train", Goes::Stopping),
        ("deactivating", "/other/net/train", Goes::Stopping),
    ] {
        assert_eq!(
            goes(&shown(state, folder), train),
            stands,
            "a unit shown {state} in {folder:?} was read wrongly"
        );
    }
    assert_eq!(
        goes("", train),
        Goes::Stopped,
        "a manager that showed nothing was said to show a train going"
    );
    assert_eq!(
        goes("ActiveState=active\n", train),
        Goes::Anothers(String::new()),
        "a train whose folder the manager didn't show was taken for the asker's"
    );
}

// The folder a state folder's link names is that state folder: a train
// started by an asker naming it one way goes for an asker naming it the
// other.
#[cfg(unix)]
#[test]
fn a_train_started_in_the_askers_folder_by_another_name_is_the_askers() {
    let root = Root::new("linked");
    let (kept, named) = (root.0.join("kept"), root.0.join("named"));
    fs::create_dir_all(kept.join("train")).unwrap();
    std::os::unix::fs::symlink(&kept, &named).unwrap();
    assert_eq!(
        goes(&active_in(&kept.join("train")), &named.join("train")),
        Goes::Ours,
        "a train started in the folder a link names wasn't the asker's who names the link"
    );
    assert_eq!(
        goes(&active_in(&named.join("train")), &kept.join("train")),
        Goes::Ours,
        "a train started by a link's name wasn't the asker's who names the folder"
    );
}

// The whole of what `ready` does from inside a fence: the plain door
// refuses, the machine's shows no train, and the train is started
// through the machine's door, in the asker's train folder and told the
// asker's state folder whole and what else its environment names.
#[test]
fn a_fenced_asker_starts_its_train_through_the_machines_door() {
    let root = Root::new("fenced");
    let stand_ins = StandIns::new("going-fenced", "machine");
    let went = stand_ins.with(fenced, |manager| goes_or_starts_with(&root.0, manager));
    assert_eq!(went, Ok(()), "a train systemd took wasn't said to go");
    let shown = "show merge-net-train.service --property=ActiveState,WorkingDirectory";
    assert_eq!(
        stand_ins.order(),
        [
            format!("--user {shown}"),
            format!("--user --machine=1001@.host {shown}"),
            "systemd-run".to_owned(),
        ],
        "the train wasn't asked of through each door and then started once"
    );
    let heard = &stand_ins.heard()[0];
    let train = root.0.join("train");
    assert_eq!(
        heard[..6],
        [
            "--user".to_owned(),
            "--machine=1001@.host".to_owned(),
            format!("--setenv=MERGE_NET_STATE={}", root.0.display()),
            "--setenv=NIX_REMOTE=unix:///run/fenced.sock".to_owned(),
            "--setenv=GIT_CONFIG_GLOBAL=/fenced/gitconfig".to_owned(),
            "--setenv=TMPDIR=/fenced/tmp".to_owned(),
        ],
        "the train wasn't started through the door that answered, told its asker's own"
    );
    for word in [
        "--unit=merge-net-train.service".to_owned(),
        format!("--working-directory={}", train.display()),
        format!(
            "--property=StandardOutput=append:{}",
            train.join("train.log").display()
        ),
    ] {
        assert!(
            heard.contains(&word),
            "the train's start lacked {word}: {heard:?}"
        );
    }
    assert_eq!(
        heard.last().map(String::as_str),
        Some("ride"),
        "what was started wasn't the train's ride"
    );
}

// Outside a fence the train starts as it did, by the session's own bus,
// but for the state folder it is told: an asker whose shell names one
// the manager's environment doesn't would otherwise board in one folder
// and start a train that rides another.
#[test]
fn an_asker_the_plain_door_answers_starts_its_train_through_it_told_its_state_folder() {
    let root = Root::new("plain");
    let stand_ins = StandIns::new("going-plain", "plain");
    let went = stand_ins.with(fenced, |manager| goes_or_starts_with(&root.0, manager));
    assert_eq!(went, Ok(()), "a train systemd took wasn't said to go");
    assert_eq!(
        stand_ins.heard()[0][..3],
        [
            "--user".to_owned(),
            format!("--setenv=MERGE_NET_STATE={}", root.0.display()),
            "--quiet".to_owned(),
        ],
        "the plain door's start wasn't told the asker's state folder, and that alone"
    );
    assert_eq!(
        stand_ins.asked().len(),
        1,
        "a manager that answered the plain door was asked again: {:?}",
        stand_ins.asked()
    );
}

// A train going in the asker's own folder is boarded as it is: nothing
// is started, and it has the right of way it had.
#[test]
fn a_train_going_in_the_askers_folder_is_boarded_and_started_no_more() {
    let root = Root::new("ours");
    let stand_ins = StandIns::new("going-ours", "machine");
    stand_ins.shows(&active_in(&root.0.join("train")));
    let went = stand_ins.with(nothing, |manager| {
        (
            goes_or_starts_with(&root.0, manager),
            going_with(&root.0, manager),
        )
    });
    assert_eq!(
        went,
        (Ok(()), Ok(true)),
        "a train going in the asker's folder wasn't said to go for it"
    );
    assert_eq!(
        stand_ins.heard(),
        Vec::<Vec<String>>::new(),
        "a train that goes was started again"
    );
}

// A user has one train's unit. One going in another state folder reads
// that folder's riders alone, so a change boarded here would wait on a
// ride that never reads it: no train is boarded, the asker is told
// which folder the train rides, the change runs alone as `ready` does
// for it then, and the other's train is neither stopped nor started
// over.
#[test]
fn a_train_going_in_another_state_folder_boards_no_change_and_is_left_going() {
    let root = Root::new("anothers");
    let stand_ins = StandIns::new("going-anothers", "machine");
    stand_ins.shows(&active_in(Path::new("/another/net/train")));
    let (went, going) = stand_ins.with(nothing, |manager| {
        (
            goes_or_starts_with(&root.0, manager),
            going_with(&root.0, manager),
        )
    });
    let Err(Kept::Off(said)) = went else {
        panic!("a train going in another state folder was boarded, or unheard: {went:?}");
    };
    assert!(
        said.contains("/another/net/train")
            && said.contains(&root.0.join("train").display().to_string()),
        "the asker wasn't told which folder the train rides and which is its own: {said}"
    );
    assert_eq!(
        going,
        Ok(false),
        "a train going in another state folder was given the right of way here"
    );
    assert_eq!(
        stand_ins.heard(),
        Vec::<Vec<String>>::new(),
        "a train was started over another's"
    );
    assert!(
        stand_ins.asked().iter().all(|ask| !ask.contains("stop")),
        "another's train was stopped: {:?}",
        stand_ins.asked()
    );
}

// Two readies at once both find the train stopped, and the one whose
// start the manager refuses, the unit being there by then, asks again
// through the same door and finds the other's start going.
#[test]
fn a_start_that_lost_the_race_finds_the_train_going_through_the_same_door() {
    let root = Root::new("raced");
    let stand_ins = StandIns::new("going-raced", "machine");
    stand_ins.refuses_starts();
    stand_ins.shows_once_tried(&active_in(&root.0.join("train")));
    let went = stand_ins.with(nothing, |manager| goes_or_starts_with(&root.0, manager));
    assert_eq!(
        went,
        Ok(()),
        "a train another's start set going wasn't boarded"
    );
    assert_eq!(
        stand_ins.order()[2..],
        [
            "systemd-run",
            "--user --machine=1001@.host show merge-net-train.service \
             --property=ActiveState,WorkingDirectory",
        ],
        "the train wasn't asked of again, after the start, through the door that answered"
    );
}

// A start the manager refuses, with no train going after it, is final:
// it is tried once, through the door that answered, and through no
// other, as both doors lead to the one manager.
#[test]
fn a_start_the_manager_refuses_is_tried_once_and_said() {
    let root = Root::new("refused");
    let stand_ins = StandIns::new("going-refused", "plain");
    stand_ins.refuses_starts();
    let went = stand_ins.with(nothing, |manager| goes_or_starts_with(&root.0, manager));
    let Err(Kept::Off(said)) = went else {
        panic!("a train systemd refused to start was said to go, or unheard: {went:?}");
    };
    assert!(
        said.contains("merge-net-train.service") && said.contains("couldn't be started"),
        "the asker wasn't told the train's unit couldn't be started: {said}"
    );
    assert_eq!(
        (stand_ins.heard().len(), stand_ins.asked().len()),
        (1, 2),
        "a refused start was tried again, or through another door: {:?}",
        stand_ins.order()
    );
    assert!(
        stand_ins
            .asked()
            .iter()
            .all(|ask| !ask.contains("--machine")),
        "a manager that answered the plain door was asked through the machine's"
    );
}

// Where no door answers nothing is known of the train: nothing is
// started, the answer is kept apart from a train that is stopped, and
// the asker reads why in what the last door said.
#[test]
fn a_manager_no_door_reaches_is_unheard_and_says_what_it_refused_with() {
    let root = Root::new("unreached");
    let stand_ins = StandIns::new("going-unreached", "neither");
    let (went, going) = stand_ins.with(nothing, |manager| {
        (
            goes_or_starts_with(&root.0, manager),
            going_with(&root.0, manager),
        )
    });
    let Err(unheard @ Kept::Unheard(_)) = went else {
        panic!("a manager no door reaches wasn't kept apart as unheard: {went:?}");
    };
    let said = unheard.why();
    assert!(
        said.contains("no door reached the user's manager") && said.contains(REFUSED),
        "the asker wasn't told no door answered, in the manager's own words: {said}"
    );
    assert_eq!(
        going,
        Err(Failed::Refused(REFUSED.to_owned())),
        "a manager no door reaches was taken to say whether the train goes"
    );
    assert_eq!(
        stand_ins.heard(),
        Vec::<Vec<String>>::new(),
        "a train was started through a door that didn't answer"
    );
}

// Two readies in two state folders both find the unit stopped, and the
// other's start wins: this one's is refused, the unit being there by
// then, and asked of again it goes in the other's folder. It is
// another's train, as it would have been found a moment later, and
// boards nothing here; it is neither started over nor stopped.
#[test]
fn a_start_that_lost_the_race_to_another_folders_train_boards_nothing() {
    let root = Root::new("raced-anothers");
    let stand_ins = StandIns::new("going-raced-anothers", "machine");
    stand_ins.refuses_starts();
    stand_ins.shows_once_tried(&active_in(Path::new("/another/net/train")));
    let went = stand_ins.with(nothing, |manager| goes_or_starts_with(&root.0, manager));
    let Err(Kept::Off(said)) = went else {
        panic!("a train another folder's start set going was boarded, or unheard: {went:?}");
    };
    assert!(
        said.contains("/another/net/train")
            && said.contains(&root.0.join("train").display().to_string()),
        "the asker wasn't told which folder the train rides and which is its own: {said}"
    );
    assert_eq!(
        stand_ins.heard().len(),
        1,
        "a start was tried again over another's train"
    );
    assert!(
        stand_ins.asked().iter().all(|ask| !ask.contains("stop")),
        "another's train was stopped: {:?}",
        stand_ins.asked()
    );
}

// The folder a train was started in is another unit's word, whoever
// started it: it is said on to the asker as a refusal is, without
// control characters and cut short.
#[test]
fn another_trains_folder_is_said_on_cleaned_and_cut_short() {
    let root = Root::new("anothers-words");
    let stand_ins = StandIns::new("going-anothers-words", "plain");
    let named = format!("/a\u{1b}[31m/folder/{}", "x".repeat(400));
    stand_ins.shows(&active_in(Path::new(&named)));
    let went = stand_ins.with(nothing, |manager| goes_or_starts_with(&root.0, manager));
    let Err(Kept::Off(said)) = went else {
        panic!("a train going in another state folder was boarded, or unheard: {went:?}");
    };
    assert!(
        said.contains("started in /a[31m/folder/xxx") && !said.contains(&"x".repeat(301)),
        "another unit's folder was said on as it was written: {said}"
    );
}

/// A rider at `head` put aboard the train under `root`.
fn aboard(root: &Path, head: &str) {
    let rider = Rider {
        head: head.to_owned(),
        branch: format!("jitsusama/{head}"),
        at: 1,
        shares: false,
        tell: None,
    };
    board(root, &rider).unwrap();
}

// A manager that gave no answer said nothing of the train, so a rider
// aboard stays aboard and is told why it waits: taken off, `ready`
// would judge it as if it never rode, and a push it was then told to
// make would send it to the back. Before each ask had a bound a slow
// manager was waited out and read truly. A head that boarded only by
// this ask waited on no train, and is put on none unheard, which its
// asker is told apart from a train that doesn't go.
#[test]
fn a_rider_stays_aboard_where_the_manager_gave_no_answer_and_none_is_put_on() {
    let root = Root::new("stays");
    let stand_ins = StandIns::new("going-stays", "plain");
    stand_ins.answers_slowly();
    let bound = ["timeout", "-k", "1", "0.3"];
    aboard(&root.0, "aaaa");
    aboard(&root.0, "bbbb");
    let (stayed, new) = stand_ins.within(&bound, nothing, |manager| {
        (
            rides(&root.0, "aaaa", true, manager),
            rides(&root.0, "bbbb", false, manager),
        )
    });
    let Rides::Stays(said) = stayed else {
        panic!("a rider whose manager gave no answer didn't stay aboard: {stayed:?}");
    };
    assert!(
        said.contains("stays on the train")
            && said.contains("gave no answer or was asked nothing (timeout -k 1 0.3 /bin/sh ")
            && said.contains("systemctl gave no answer in time and was stopped), so")
            && said.contains("ask merge-net ready again"),
        "a rider that stays wasn't told it does, why, and to ask again: {said}"
    );
    assert_eq!(
        (
            rider_at(&root.0, "aaaa").is_some(),
            fell(&root.0, "aaaa"),
            rider_at(&root.0, "bbbb").is_some(),
        ),
        (true, None, false),
        "a rider was taken off by a manager that gave no answer, or a head put on by one"
    );
    assert!(
        matches!(&new, Rides::Unheard(Failed::Silent(said)) if said.contains("gave no answer")),
        "a head no manager spoke of was said to be off a train that doesn't go: {new:?}"
    );
    assert_eq!(
        stand_ins.heard(),
        Vec::<Vec<String>>::new(),
        "a train was started through a door that gave no answer"
    );
}

// The manager answers that the train is stopped and then gives no
// answer, as one busy just after a login or beside a build does: a
// start stopped at its bound may be taken yet, and an ask that got no
// answer after a start systemd refused says nothing of the train. In
// neither was the train said to be stopped, so a rider aboard stays
// aboard. Taken off, it lost its place on a train that may come up a
// moment later without it.
#[test]
fn a_start_or_the_ask_after_it_that_gets_no_answer_is_unheard_and_takes_no_rider_off() {
    let bound = ["timeout", "-k", "1", "3"];
    let root = Root::new("start-silent");
    let stand_ins = StandIns::new("going-start-silent", "plain");
    stand_ins.starts_slowly();
    aboard(&root.0, "aaaa");
    let stayed = stand_ins.within(&bound, nothing, |manager| {
        rides(&root.0, "aaaa", true, manager)
    });
    assert!(
        matches!(stayed, Rides::Stays(_)) && rider_at(&root.0, "aaaa").is_some(),
        "a rider was taken off by a start that got no answer: {stayed:?}"
    );
    assert_eq!(
        (stand_ins.heard().len(), fell(&root.0, "aaaa")),
        (1, None),
        "a start stopped at its bound was tried again, or its rider said to have fallen"
    );

    let root = Root::new("ask-silent");
    let stand_ins = StandIns::new("going-ask-silent", "plain");
    stand_ins.refuses_starts();
    stand_ins.answers_slowly_once_tried();
    let went = stand_ins.within(&bound, nothing, |manager| {
        goes_or_starts_with(&root.0, manager)
    });
    let Err(Kept::Unheard(Failed::Silent(unheard))) = went else {
        panic!("an ask that got no answer after a refused start read as a stopped train: {went:?}");
    };
    assert!(
        unheard.contains("gave no answer") && unheard.contains("was refused"),
        "what kept the manager unheard after a refused start wasn't said: {unheard}"
    );
}

// A rider whose asker no door reaches stays aboard too: the shell
// that couldn't ask has learned nothing of the train, and taken off
// by its word the rider lost its place on one that may well go. But
// asking again from that shell never ends its wait, so it is told
// the step that does, in the door's own words, and not that the
// manager gave no answer.
#[test]
fn a_rider_whose_asker_no_door_reaches_stays_and_is_told_to_ask_from_a_shell_that_does() {
    let root = Root::new("refused-stays");
    let stand_ins = StandIns::new("going-refused-stays", "neither");
    aboard(&root.0, "aaaa");
    let stayed = stand_ins.with(nothing, |manager| rides(&root.0, "aaaa", true, manager));
    let Rides::Stays(said) = stayed else {
        panic!("a rider whose asker no door reaches didn't stay aboard: {stayed:?}");
    };
    assert!(
        said.contains("stays on the train")
            && said.contains("no door reached the user's manager from this shell")
            && said.contains(REFUSED)
            && said.contains("ask merge-net ready from a shell that reaches the user's manager")
            && !said.contains("gave no answer")
            && !said.contains("ready again"),
        "a rider no door reached the manager for wasn't told its own step: {said}"
    );
    assert!(
        rider_at(&root.0, "aaaa").is_some() && stand_ins.heard().is_empty(),
        "a rider was taken off, or a train started, through doors that refused"
    );
}

// A shell that finds `systemctl` and may not run it is such a shell,
// under the bound each ask runs in as without one: `timeout` ends
// 126 there at every ask, which was read as a silence, and a rider
// and a head that boards were told to ask again with nothing to end
// it. The rider is told the step that does end it, and the head is
// refused, so it runs its own as it always has.
#[test]
fn a_shell_that_may_not_run_systemctl_is_one_no_door_reaches_under_its_bound_too() {
    let root = Root::new("may-not-run");
    let found = format!("{}-systemctl", root.0.display());
    fs::write(&found, "").unwrap();
    let manager = Manager {
        within: &["timeout", "-k", "1", "3"],
        stops_within: &[],
        systemctl: &[&found],
        systemd_run: &[&found],
        user: None,
        named: nothing,
    };
    aboard(&root.0, "aaaa");
    aboard(&root.0, "bbbb");
    let stayed = rides(&root.0, "aaaa", true, &manager);
    let new = rides(&root.0, "bbbb", false, &manager);
    fs::remove_file(&found).unwrap();
    assert!(
        matches!(&stayed, Rides::Stays(said)
            if said.contains("systemctl couldn't be run: ")
                && said.contains("ask merge-net ready from a shell that reaches"))
            && matches!(&new, Rides::Unheard(Failed::Refused(_))),
        "a shell that may not run systemctl wasn't told as one no door reaches: \
         {stayed:?}, {new:?}"
    );
}

// A manager that answers and has no train for the asker is another
// matter: the rider is taken off, as it would wait on a ride that
// never reads it, and `ready` judges it alone.
#[test]
fn a_rider_is_taken_off_where_the_manager_answers_and_no_train_of_its_own_goes() {
    let root = Root::new("taken-off");
    let stand_ins = StandIns::new("going-taken-off", "plain");
    stand_ins.shows(&active_in(Path::new("/another/net/train")));
    aboard(&root.0, "aaaa");
    let off = stand_ins.with(nothing, |manager| rides(&root.0, "aaaa", true, manager));
    assert_eq!(
        (off, rider_at(&root.0, "aaaa").is_some()),
        (Rides::Off, false),
        "a rider no train of its own goes for was left aboard"
    );
    stand_ins.shows(&active_in(&root.0.join("train")));
    aboard(&root.0, "cccc");
    let goes = stand_ins.with(nothing, |manager| rides(&root.0, "cccc", true, manager));
    assert_eq!(
        (goes, rider_at(&root.0, "cccc").is_some()),
        (Rides::Goes, true),
        "a rider whose train goes wasn't left riding it"
    );
}

// The right of way asks whether the train goes, and a manager that
// gave no answer hasn't said it doesn't: the ask is kept apart as
// unheard, in the last door's words, for the run's mark to stand on.
#[test]
fn a_manager_that_gives_no_answer_in_time_is_unheard_of_whether_the_train_goes() {
    let root = Root::new("unheard");
    let stand_ins = StandIns::new("going-unheard", "plain");
    stand_ins.answers_slowly();
    let going = stand_ins.within(&["timeout", "-k", "1", "0.3"], nothing, |manager| {
        going_with(&root.0, manager)
    });
    let said = going.expect_err("a manager that gave no answer was taken to have answered");
    assert!(
        matches!(&said, Failed::Silent(said) if said.contains("gave no answer in time")),
        "what kept the manager unheard wasn't given: {said}"
    );
}

// A unit is started in its train's folder named from the root, as
// systemd names a working directory, wherever the asker stands: a
// state folder named from there would match no unit's, and its log
// would be appended to a path systemd reads from elsewhere.
#[test]
fn a_train_folder_named_from_where_the_asker_stands_is_made_whole() {
    let here = std::env::current_dir().unwrap();
    assert_eq!(
        (
            whole(Path::new("net/train")),
            whole(Path::new("/whole/net/train"))
        ),
        (here.join("net/train"), PathBuf::from("/whole/net/train")),
        "a train's folder wasn't named from the root, or one that was got renamed"
    );
}

/// What the manager shows of a train's unit still stopping in the
/// folder `train`.
fn stopping_in(train: &Path) -> String {
    format!(
        "ActiveState=deactivating\nWorkingDirectory={}\n",
        train.display()
    )
}

// A train stopped by hand, or whose ride died, leaves its unit
// stopping for as long as its gate's ender takes, ten seconds and
// more, with its riders aboard. systemd takes no start of a unit
// while one of its name is there, so a `ready` in that window had
// its start refused, read the train as one that couldn't be started,
// and took the rider off: judged alone, one behind main was told to
// rebase and push. The unit is gone a moment on and a start is then
// taken, so the rider stays, told to ask again, and no start is
// tried that would only be refused. A head that boarded only now is
// put on no train, and told the same apart from one that doesn't go.
#[test]
fn a_rider_stays_aboard_a_train_whose_unit_is_still_stopping_and_is_told_to_ask_again() {
    let root = Root::new("stopping");
    let stand_ins = StandIns::new("going-stopping", "plain");
    stand_ins.shows(&stopping_in(&root.0.join("train")));
    stand_ins.refuses_starts();
    aboard(&root.0, "aaaa");
    aboard(&root.0, "bbbb");
    let (stayed, new) = stand_ins.with(nothing, |manager| {
        (
            rides(&root.0, "aaaa", true, manager),
            rides(&root.0, "bbbb", false, manager),
        )
    });
    let Rides::Stays(said) = stayed else {
        panic!("a rider whose train's unit was still stopping didn't stay aboard: {stayed:?}");
    };
    assert!(
        said.contains("stays on the train")
            && said.contains("still stopping")
            && said.contains("ask merge-net ready again")
            && !said.contains("gave no answer"),
        "a rider that stays wasn't told its train's unit is still stopping: {said}"
    );
    assert!(
        matches!(&new, Rides::Unheard(kept @ Failed::Stopping(_))
            if kept.step() == "ask merge-net ready again"
                && kept.to_string().contains("deactivating")),
        "a head that boarded beside a unit still stopping wasn't told to ask again: {new:?}"
    );
    assert_eq!(
        (
            rider_at(&root.0, "aaaa").is_some(),
            fell(&root.0, "aaaa"),
            rider_at(&root.0, "bbbb").is_some(),
            stand_ins.heard().len(),
        ),
        (true, None, false, 0),
        "a rider was taken off by a unit still stopping, a head put on, or a start tried"
    );
}

// The unit may be found stopping only once a start was refused: the
// ask before it read a train that had stopped, and by the ask after
// it another's start had come and gone. That is no refusal to start
// a train either, and the rider stays.
#[test]
fn a_refused_start_that_then_finds_the_unit_stopping_takes_no_rider_off() {
    let root = Root::new("stopping-once-tried");
    let stand_ins = StandIns::new("going-stopping-once-tried", "plain");
    stand_ins.refuses_starts();
    stand_ins.shows_once_tried(&stopping_in(&root.0.join("train")));
    aboard(&root.0, "aaaa");
    let stayed = stand_ins.with(nothing, |manager| rides(&root.0, "aaaa", true, manager));
    assert!(
        matches!(&stayed, Rides::Stays(said) if said.contains("still stopping")),
        "a rider was taken off by a start refused over a unit still stopping: {stayed:?}"
    );
    assert_eq!(
        (rider_at(&root.0, "aaaa").is_some(), stand_ins.heard().len()),
        (true, 1),
        "the rider didn't stay aboard, or the refused start was tried again"
    );
}

// What `ready` hears of a rider is what `rides` answered, handed on:
// a rider that stays under a manager that gave no answer, or under
// doors that refused, ends `ready` there, told its step, and is
// judged no further. Handed on as nothing, `ready` went on to judge
// a head still aboard as one that never rode: where the train
// neither held the way nor ran at that moment it was told it may
// merge alone, and behind a main that moved its files, to rebase.
#[test]
fn a_rider_that_stays_is_what_ready_is_told_and_it_is_judged_no_further() {
    let root = Root::new("riding-stays");
    aboard(&root.0, "aaaa");
    let slow = StandIns::new("going-riding-slow", "plain");
    slow.answers_slowly();
    let bound = ["timeout", "-k", "1", "0.3"];
    let said = slow.within(&bound, nothing, |manager| {
        riding_with(&root.0, "aaaa", manager)
    });
    assert!(
        said.as_deref().is_some_and(|said| {
            said.contains("stays on the train")
                && said.ends_with("push nothing to this branch meanwhile")
                && said.contains("ask merge-net ready again")
        }),
        "a rider under a manager that gave no answer wasn't what ready was told: {said:?}"
    );
    let refusing = StandIns::new("going-riding-refused", "neither");
    let said = refusing.with(nothing, |manager| riding_with(&root.0, "aaaa", manager));
    assert!(
        said.as_deref().is_some_and(|said| {
            said.contains("stays on the train")
                && said.contains("ask merge-net ready from a shell that reaches the user's manager")
        }),
        "a rider whose asker no door reaches wasn't what ready was told: {said:?}"
    );
    assert!(
        rider_at(&root.0, "aaaa").is_some(),
        "a rider that stays was taken off on the way to ready"
    );
}

// The rest of what `ready` hears: a rider whose train goes is told it
// waits, one the manager answered has no train is told nothing and
// judged alone, and a head that doesn't ride asks the manager
// nothing at all.
#[test]
fn a_rider_whose_train_goes_waits_and_a_head_that_doesnt_ride_asks_nothing() {
    let root = Root::new("riding");
    let stand_ins = StandIns::new("going-riding", "plain");
    stand_ins.shows(&active_in(&root.0.join("train")));
    let riding =
        |head: &str| stand_ins.with(nothing, |manager| riding_with(&root.0, head, manager));
    assert_eq!(
        (riding("aaaa"), stand_ins.asked().len()),
        (None, 0),
        "a head that doesn't ride was said to, or the manager asked of its train"
    );
    aboard(&root.0, "aaaa");
    let said = riding("aaaa").unwrap_or_default();
    assert!(
        said.starts_with("it waits on the train, 1 riders in all"),
        "a rider whose train goes wasn't told it waits: {said}"
    );
    stand_ins.shows(&active_in(Path::new("/another/net/train")));
    assert_eq!(
        (riding("aaaa"), rider_at(&root.0, "aaaa").is_some()),
        (None, false),
        "a rider no train of its own goes for wasn't taken off and left to be judged alone"
    );
}

// No rider aboard before its ask is answered unheard today, as
// `rides` keeps each such rider aboard itself. Were one ever, it is
// kept as a rider that stays is: judged as one that never rode, a
// slow manager would take its place away again.
#[test]
fn a_rider_answered_unheard_is_told_it_stays_and_never_judged_alone() {
    let root = Root::new("riding-unheard");
    aboard(&root.0, "aaaa");
    let unheard = Failed::Silent("systemctl gave no answer in time and was stopped".to_owned());
    let said = told(&root.0, Rides::Unheard(unheard)).unwrap_or_default();
    assert!(
        said.contains("stays on the train")
            && said.contains("the user's manager gave no answer")
            && said
                .ends_with("ask merge-net ready again, and push nothing to this branch meanwhile"),
        "a rider answered unheard wasn't kept as one that stays: {said}"
    );
}
