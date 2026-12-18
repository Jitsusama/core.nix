//! A lane that names nothing, from a hold whose own tree its start
//! cut, where it stays on its asker's machine. Such a hold stands
//! where its launcher began it, the folder its machine begins every
//! such start in, which is no folder of its work: its session works
//! in the tree. So the lane begins in a tree this machine cuts for
//! what its asker's tree was cut of, the zone or the repository the
//! node keeps with that hold's lines, as one placed on a machine
//! beside does. Where the hold was cut no tree it begins in its
//! asker's hold's folder. Where this machine declares no way to cut
//! one of that, or the lane would be strict, it begins there too on
//! a machine whose node runs its sessions itself, and with no
//! repository where a launcher runs them (`begins_own.rs`).

use super::super::super::super::Shared;
use super::super::super::super::tree_again::Tree;
use super::beside::{a_machine, fenced_by, sprouts};
use super::cut_here::cuts_none;
use super::repository::{cut_as, declares_one_here};
use super::*;
use crate::declared::Kind;

/// The repository a hold's tree is cut of, as a start carries one.
const CARRIED: &str = "github.com:owner/skiff";

/// A lane that names nothing but its words.
fn naming_nothing() -> Value {
    json!({"words": ["plan the trip"]})
}

/// Has `skiff` keep, with the lines of its holds, that the runs of
/// hold `5e551011` are cut the tree `lane-of-skiff` of the zone
/// `areas/rows`.
pub(super) fn cut_a_zone(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.holds_kept = Some(dir.join("kept"));
    let cut = Tree::of_zone("lane-of-skiff".to_owned(), PathBuf::from("areas/rows"));
    (skiff.kept_holds().say_tree("5e551011", &cut)).expect("the hold's tree is kept");
}

/// As [`cut_a_zone`], the tree cut of the repository [`CARRIED`].
fn cut_a_repository(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.holds_kept = Some(dir.join("kept"));
    let cut = Tree::of_repository("lane-of-skiff".to_owned(), CARRIED.to_owned());
    (skiff.kept_holds().say_tree("5e551011", &cut)).expect("the hold's tree is kept");
}

/// Asks that the stand-in holder was given `program` with a tree's
/// name the node made afresh and `of`, what the tree is cut of.
fn cut_afresh(given: &Path, program: &Path, of: &str) {
    let Some((name, cut_of)) = cut_as(given, program) else {
        let words = fs::read_to_string(given).unwrap_or_default();
        panic!("its start cuts a tree by {}: {words}", program.display());
    };
    assert!(
        crate::sprout::is_sprout_id(&name) && name != "lane-of-skiff",
        "a tree of its own, by a name the node made, never its asker's: {name}"
    );
    assert_eq!(cut_of, of, "cut of what its asker's tree was cut of");
}

// A hold whose start cut its tree stands where its launcher began
// it, and a lane begun there stands in no tree: a launcher that
// begins a sprout's own command only in a tree or in a folder of its
// own ends it at once, and its asker is told only that it exited. So
// a lane that names nothing begins in a tree cut here for its asker's
// zone, in the agent fence, a sprout of its asker's hold.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_cut_a_tree_begins_here_in_a_tree_cut_for_its_zone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    cut_a_zone(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane begins in a tree cut here: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "on its asker's machine");
    cut_afresh(&given, &cut, "areas/rows");
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "in the agent fence"
    );
    assert_eq!(
        skiff.starts.sprouted("skiff").get(&sprouted.held),
        Some(&"5e551011".to_owned()),
        "a sprout of its asker's hold, which a sweep ends with it"
    );
}

// A hold's tree cut of a repository is kept by that repository, and
// its lane that names nothing begins here in a tree of the same one,
// by the program this machine declares for a repository.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_cut_a_repositorys_tree_begins_here_in_one_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    let program = dir.path().join("cut-of");
    declares_one_here(&skiff, &program);
    cut_a_repository(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane begins in a tree cut here: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "on its asker's machine");
    cut_afresh(&given, &program, CARRIED);
    assert_eq!(
        cut_as(&given, &cut),
        None,
        "and not by the program that cuts a zone's"
    );
}

// A hold that stands in its sessions' home has its lane placed among
// the cloud machines, and one the placing leaves on its own machine,
// here for want of a machine beside, has a tree cut too: it begins in
// a tree of its asker's zone, not in that home.
#[tokio::test]
async fn a_lane_the_placing_leaves_here_begins_in_a_tree_cut_for_its_askers_zone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    skiff.launches_home = Some(dir.path().to_owned());
    cut_a_zone(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane with nowhere else to begin begins on skiff: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "on the one machine");
    cut_afresh(&given, &cut, "areas/rows");
}

// A machine that declares no way to cut a tree can cut the lane
// none, so it begins in its asker's hold's folder, where the node
// runs its sessions itself and says no home of another account's.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_cut_a_tree_begins_in_its_folder_where_none_is_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    skiff.launches_home = None;
    cut_a_zone(&mut skiff, dir.path());
    cuts_none(&skiff);
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane begins in its asker's hold's folder: {why}"),
    };
    let folder = fs::canonicalize(dir.path()).expect("the hold's folder");
    assert_eq!(
        (sprouted.machine.as_str(), sprouted.folder.as_path()),
        ("skiff", folder.as_path()),
        "in its asker's hold's folder, on its asker's machine"
    );
    assert_eq!(cut_as(&given, &cut), None, "and no tree is cut");
}

// A machine that cuts a zone's tree and declares no program for a
// repository cuts no tree of one, so the lane of a hold whose tree
// is of a repository begins in its asker's hold's folder, where the
// node runs its sessions itself.
#[tokio::test]
async fn a_lane_of_a_hold_cut_a_repositorys_tree_begins_in_its_folder_where_none_is_cut_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    skiff.launches_home = None;
    cut_a_repository(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane begins in its asker's hold's folder: {why}"),
    };
    let folder = fs::canonicalize(dir.path()).expect("the hold's folder");
    assert_eq!(
        (sprouted.machine.as_str(), sprouted.folder.as_path()),
        ("skiff", folder.as_path()),
        "in its asker's hold's folder, on its asker's machine"
    );
    assert_eq!(cut_as(&given, &cut), None, "and no zone's tree is cut");
}

// A lane in a tree a machine cuts begins in the agent fence, and a
// hold its node says runs strictly fenced sprouts none there. Its
// lane that names nothing is not refused for the tree its hold was
// cut: it begins strict below that hold, and no tree is cut.
#[tokio::test]
async fn a_strict_holds_lane_naming_nothing_begins_below_it_though_its_hold_was_cut_a_tree() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    cut_a_zone(&mut skiff, dir.path());
    let said = skiff.held.join("5e551011.fenced");
    fs::remove_file(said).expect("its fence is said no more");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a strict hold's lane begins below it: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "on its asker's machine");
    assert_eq!(cut_as(&given, &cut), None, "and no tree is cut");
    assert_eq!(fenced_by(&given), Some("FENCED=strict"), "strict");
}
