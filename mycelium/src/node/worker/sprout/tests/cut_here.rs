//! A lane sprouted in a tree its asker's own machine cuts: a worker's
//! session that names a zone with its own machine, or with none,
//! begins a cell there in a fresh tree, as the person's session does
//! on theirs; the word for no repository named so begins it with
//! none; and what refuses one here, each in a line that fits and
//! says what does begin.

use super::super::super::super::Shared;
use super::beside::{a_machine, fenced_by, sprouts};
use super::*;

/// A machine's name as long as one is: 34 letters.
const LONGEST: &str = "skiff-with-a-name-of-34-letters-00";

/// Takes from what `machine` declares its way to cut a tree.
pub(super) fn cuts_none(machine: &Shared<Memory>) {
    let mut said = crate::declared::read(&machine.declared).expect("it declares");
    said.trees = None;
    fs::write(&machine.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
}

/// A lane naming the zone `areas/rows` and the machine `on`, if any.
fn in_a_zone(on: Option<&str>) -> Value {
    let mut asked = json!({"words": ["hello"], "zone": "areas/rows"});
    if let Some(on) = on {
        asked["on"] = json!(on);
    }
    asked
}

// A worker machine cuts a tree for the zone a start carries, whichever
// machine asked it. So a session on one that names a zone, with its
// own machine or with none, begins its lane there in a tree cut for
// the zone, in the agent fence, as the person's session does on the
// machine it sits on.
#[tokio::test]
async fn a_zone_named_with_its_own_machine_or_none_begins_there_in_a_tree_cut_for_it() {
    for on in [Some("skiff"), None] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, cut) = a_machine(dir.path(), "skiff");
        let sprouted = match sprouts(&skiff, in_a_zone(on)).await {
            Ok(sprouted) => sprouted,
            Err(why) => panic!("naming {on:?}, a lane begins in a tree cut here: {why}"),
        };
        assert_eq!(
            sprouted.machine, "skiff",
            "naming {on:?}, it begins on its asker's machine"
        );
        let words = fs::read_to_string(&given).expect("what its holder was given");
        assert!(
            words.contains(&*cut.display().to_string()) && words.contains("areas/rows"),
            "naming {on:?}, behind the cut of a tree for its zone: {words}"
        );
        assert_eq!(
            fenced_by(&given),
            Some("FENCED=fence"),
            "naming {on:?}, in the agent fence"
        );
    }
}

// A machine that declares no way to cut a tree would begin such a
// lane in its sessions' home, so it refuses the zone, in a line that
// fits at the longest name and ends on the two asks that do begin.
#[tokio::test]
async fn a_machine_that_cuts_no_tree_refuses_a_zone_named_on_it_saying_what_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _cut) = a_machine(dir.path(), LONGEST);
    cuts_none(&machine);
    let wanted = format!(
        "{LONGEST} declares no way to cut a tree, so 5e551011 sprouts nothing in a tree of \
         the zone: name a machine beside it with the zone, or leave the zone out and the \
         lane begins within its asker's tree"
    );
    for on in [Some(LONGEST), None] {
        let refused = sprouts(&machine, in_a_zone(on))
            .await
            .expect_err("no tree is cut here");
        assert_eq!(refused, wanted, "naming {on:?}, it is told what begins");
        assert!(
            refused.len() <= 240,
            "in 240 letters at the longest name: {}",
            refused.len()
        );
    }
    assert!(!given.exists(), "and nothing began");
}

// The word that asks for no repository is said as a zone on a
// machine beside, so it is taken as that here too: named with its
// own machine, or with none, the lane begins here with none, and no
// tree is cut for a zone of that name.
#[tokio::test]
async fn the_word_for_no_repository_named_as_a_zone_here_begins_a_lane_with_none() {
    for on in [Some("skiff"), None] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _cut) = a_machine(dir.path(), "skiff");
        let mut asked = in_a_zone(on);
        asked["zone"] = json!("none");
        let before = crate::lines::said().len();
        let sprouted = match sprouts(&skiff, asked).await {
            Ok(sprouted) => sprouted,
            Err(why) => panic!("naming {on:?}, a lane with no repository begins here: {why}"),
        };
        assert_eq!(
            sprouted.machine, "skiff",
            "naming {on:?}, it begins on its asker's machine"
        );
        let logged = crate::lines::said().split_off(before);
        let wanted = "4UHC5Q in 5e551011 sprouts a lane with no repository";
        assert!(
            logged.iter().any(|line| line == wanted),
            "naming {on:?}, the log says it begins with no repository: {logged:?}"
        );
    }
}

// A folder is within its asker's tree and a zone begins a tree of
// its own, so a lane names one of them: both are refused, saying
// what leaving either out begins.
#[tokio::test]
async fn a_zone_and_a_folder_named_together_are_refused_saying_what_each_alone_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _cut) = a_machine(dir.path(), LONGEST);
    let wanted = format!(
        "{LONGEST} takes a sprout's zone or its folder, not both, so 5e551011 sprouts \
         nothing: leave the folder out and the lane begins in a tree cut for the zone, or the \
         zone out and it begins within its asker's tree"
    );
    for on in [Some(LONGEST), None] {
        let mut asked = in_a_zone(on);
        asked["folder"] = json!(".");
        let refused = sprouts(&machine, asked).await.expect_err("both named");
        assert_eq!(
            refused, wanted,
            "naming {on:?}, it is told what each begins"
        );
        assert!(
            refused.len() <= 240,
            "in 240 letters at the longest name: {}",
            refused.len()
        );
    }
    assert!(!given.exists(), "and nothing began");
}

// A zone that is no path of plain parts is handed to no cut, on this
// machine as on one beside: named here it is refused as that word,
// and never as a machine no sprout may name.
#[tokio::test]
async fn a_zone_no_cut_may_be_given_is_refused_here_as_the_word_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _cut) = a_machine(dir.path(), "skiff");
    for on in [Some("skiff"), None] {
        let mut asked = in_a_zone(on);
        asked["zone"] = json!("areas/../rows");
        let refused = sprouts(&skiff, asked)
            .await
            .expect_err("no zone a cut is given");
        assert_eq!(
            refused,
            "a sprout on skiff names a zone, a path of plain parts within its checkout, a \
             repository, as <host>:<owner>/<repo>, or no repository, as `none`, so 5e551011 \
             sprouts nothing there",
            "naming {on:?}, it is told the three things a sprout names there"
        );
    }
    assert!(!given.exists(), "and nothing began");
}

// A lane in a tree a machine cuts begins in the agent fence, so a
// hold its node says runs strictly fenced sprouts none, here as on a
// machine beside: it is refused before any start, in the words that
// say where it does sprout.
#[tokio::test]
async fn a_hold_said_strict_sprouts_nothing_in_a_tree_cut_here_as_none_beside() {
    for on in [Some("skiff"), None] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _cut) = a_machine(dir.path(), "skiff");
        let said = skiff.held.join("5e551011.fenced");
        fs::remove_file(said).expect("its fence is said no more");
        let strict = crate::declared::Kind::Strict;
        crate::hold::say_fenced(&skiff.held, "5e551011", strict).expect("said strict");
        let refused = sprouts(&skiff, in_a_zone(on))
            .await
            .expect_err("a strict lane, a zone");
        let (start, end) = (
            "this node says 5e551011 runs strictly fenced, so its lane would be strict",
            "in a tree it cuts: 5e551011 sprouts nothing beside skiff, only below itself",
        );
        assert!(
            refused.starts_with(start) && refused.ends_with(end),
            "naming {on:?}, it is told its lane is strict and where it sprouts: {refused}"
        );
        assert!(!given.exists(), "naming {on:?}, nothing began");
    }
}
