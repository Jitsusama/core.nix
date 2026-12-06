//! What `ready` does with the user's manager, run against stand-ins for
//! `systemctl` and `systemd-run`, so the door that answers is seen to be
//! the door the train starts through, and not only what a door is.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::manager::stand_ins::{REFUSED, StandIns, fenced, nothing};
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
// another's, and is neither boarded nor taken for stopped.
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
        ("deactivating", "/net/train", Goes::Stopped),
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
        (Ok(()), true),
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
    let said = went.expect_err("a train going in another state folder was boarded");
    assert!(
        said.contains("/another/net/train")
            && said.contains(&root.0.join("train").display().to_string()),
        "the asker wasn't told which folder the train rides and which is its own: {said}"
    );
    assert!(
        !going,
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
    let said = went.expect_err("a train systemd refused to start was said to go");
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

// Where no door answers there is no train: nothing is started, and the
// asker, told only that its change runs again alone, reads why in what
// the last door said.
#[test]
fn a_manager_no_door_reaches_boards_no_train_and_says_what_it_refused_with() {
    let root = Root::new("unreached");
    let stand_ins = StandIns::new("going-unreached", "neither");
    let (went, going) = stand_ins.with(nothing, |manager| {
        (
            goes_or_starts_with(&root.0, manager),
            going_with(&root.0, manager),
        )
    });
    let said = went.expect_err("a manager no door reaches was said to have a train going");
    assert!(
        said.contains("through no door") && said.contains(REFUSED),
        "the asker wasn't told no door answered, in the manager's own words: {said}"
    );
    assert!(!going, "a train no door reaches was given the right of way");
    assert_eq!(
        stand_ins.heard(),
        Vec::<Vec<String>>::new(),
        "a train was started through a door that didn't answer"
    );
}
