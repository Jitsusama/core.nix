//! A lane that names nothing, where the launcher of its asker's
//! machine begins none in its asker's hold's folder: its sessions'
//! home, or the folder that launcher began a hold in whose own tree
//! its start cut, where the machine cuts the lane none or the lane is
//! strict. It is held to no folder, so it begins with no repository,
//! as one asked for so does, and its answer says that and where.

use super::beside::{a_machine, fenced_by, sprouts};
use super::cut_as_its_asker::cut_a_zone;
use super::cut_here::cuts_none;
use super::ended::asks_socket;
use super::placed::at_home_and_full;
use super::repository::cut_as;
use super::*;
use crate::declared::Kind;

/// A lane that names nothing but its words.
fn naming_nothing() -> Value {
    json!({"words": ["plan the trip"]})
}

/// Asks that `started` began on skiff in a folder of its own under
/// `home`, by a sprout's id, and that the stand-in holder, by the
/// words it kept in `given`, was told the lane has no repository.
pub(super) fn began_with_no_repository(started: &Started, home: &Path, given: &Path) {
    assert_eq!(started.machine, "skiff", "on its asker's machine");
    let own = started.folder.strip_prefix(home).map(Path::to_owned);
    assert!(
        own.is_ok_and(|own| crate::sprout::own_id(&own).is_some()),
        "in a folder of its own, by a sprout's id, under its sessions' home: {}",
        started.folder.display()
    );
    let ran = fs::read_to_string(given).expect("the holder was started");
    assert!(
        ran.contains("plan the trip") && ran.contains("This work has no repository"),
        "told its words, and after them that it has no repository: {ran}"
    );
}

// A hold that stands in its sessions' home was cut no tree, and a
// launcher that runs sessions as an account of their own begins a
// lane's command only in a tree or in a folder of its own: begun in
// that home, the lane ends at once. The node knows the folder for
// that home as the lane is asked, so a lane that names nothing, which
// is held to no folder, begins with no repository there.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_in_its_sessions_home_begins_with_no_repository() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = a_machine(dir.path(), "skiff");
    at_home_and_full(&mut skiff, dir.path());
    let started = match sprouts(&skiff, naming_nothing()).await {
        Ok(started) => started,
        Err(why) => panic!("a lane with no folder to begin in begins in its own: {why}"),
    };
    began_with_no_repository(&started, dir.path(), &given);
}

// A strict hold's lane is held to no folder either, and its fence
// won't let it write that home. Refused there, a strict cell in its
// sessions' home starts no cell that names nothing, so it begins
// with no repository too, strict.
#[tokio::test]
async fn a_strict_holds_lane_naming_nothing_from_its_sessions_home_begins_with_no_repository() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = a_machine(dir.path(), "skiff");
    at_home_and_full(&mut skiff, dir.path());
    let said = skiff.held.join("5e551011.fenced");
    fs::remove_file(said).expect("its fence is said no more");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let started = match sprouts(&skiff, naming_nothing()).await {
        Ok(started) => started,
        Err(why) => panic!("a strict lane refused its sessions' home begins in its own: {why}"),
    };
    began_with_no_repository(&started, dir.path(), &given);
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "and it is begun in the strict fence"
    );
}

// A hold whose start cut its tree stands where its launcher began it,
// no tree, and a lane this machine cuts none begins nothing there
// either. It begins with no repository, and no tree is cut.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_cut_a_tree_begins_with_no_repository_where_none_is_cut()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    cut_a_zone(&mut skiff, dir.path());
    cuts_none(&skiff);
    let started = match sprouts(&skiff, naming_nothing()).await {
        Ok(started) => started,
        Err(why) => panic!("a lane no tree is cut for begins in a folder of its own: {why}"),
    };
    began_with_no_repository(&started, &dir.path().join("worker"), &given);
    assert_eq!(cut_as(&given, &cut), None, "and no tree is cut");
}

// A strict lane begins in no tree a machine cuts, so a strict hold's
// lane that names nothing began in its hold's folder though that
// hold's tree was cut by its start, and ended there at once. It
// begins with no repository too, strict, and no tree is cut.
#[tokio::test]
async fn a_strict_holds_lane_naming_nothing_from_a_hold_cut_a_tree_begins_with_no_repository() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    cut_a_zone(&mut skiff, dir.path());
    let said = skiff.held.join("5e551011.fenced");
    fs::remove_file(said).expect("its fence is said no more");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let started = match sprouts(&skiff, naming_nothing()).await {
        Ok(started) => started,
        Err(why) => panic!("a strict hold's lane begins in a folder of its own: {why}"),
    };
    began_with_no_repository(&started, &dir.path().join("worker"), &given);
    assert_eq!(cut_as(&given, &cut), None, "and no tree is cut");
    assert_eq!(fenced_by(&given), Some("FENCED=strict"), "strict");
}

// The cell that asked named nothing, so only the answer can tell it
// that its lane stands in no tree of its own hold's: a lane begun
// with no repository says so, and the folder its start answered it
// began in, and a lane begun in its asker's hold's folder says
// neither word.
#[tokio::test]
async fn a_lane_begun_with_no_repository_is_answered_so_with_its_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _) = a_machine(dir.path(), "skiff");
    let asked = json!({"Sprout": naming_nothing()});
    let in_its_folder = asks_socket(&skiff, &asked).await;
    let lane = &in_its_folder["Ok"]["Sprouted"];
    assert_eq!(lane["machine"], "skiff", "it begins: {in_its_folder}");
    assert_eq!(
        (lane.get("no_repository"), lane.get("folder")),
        (None, None),
        "a lane in its asker's hold's folder says neither word: {in_its_folder}"
    );
    at_home_and_full(&mut skiff, dir.path());
    let with_none = asks_socket(&skiff, &asked).await;
    let lane = &with_none["Ok"]["Sprouted"];
    assert_eq!(lane["machine"], "skiff", "it begins: {with_none}");
    assert_eq!(
        lane["no_repository"], true,
        "it says it has no repository: {with_none}"
    );
    let own = (lane["folder"].as_str().map(Path::new))
        .and_then(|folder| folder.strip_prefix(dir.path()).ok())
        .and_then(crate::sprout::own_id);
    assert!(
        own.is_some(),
        "it says the folder of its own it began in, under its sessions' home: {with_none}"
    );
}
