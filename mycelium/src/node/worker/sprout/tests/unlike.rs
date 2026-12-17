//! What a sprout or a run refused the machine it names, a sprout
//! refused for its hold's fence and one refused its folder are
//! counted as: each a difference between a worker's session and one
//! on a machine made for the person ([`crate::unlike`]), in the file
//! of the node's realm.

use std::path::Path;
use std::sync::Arc;

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::what_works::WITHIN_ITS_TREE;
use super::*;
use crate::declared::Kind;

/// Has `skiff` keep `state` as mycelium's own folder, as a node's
/// start does, so what it counts is kept there.
pub(in crate::node::worker) fn keeps_in(skiff: &mut Shared<Memory>, state: &Path) {
    let keeps = (*skiff.keeps).clone().expect("the folders its node keeps");
    skiff.keeps = Arc::new(Ok(crate::wire::Keeps {
        state: state.to_owned(),
        ..keeps
    }));
}

/// What the node of `work` whose folder is `state` counted, each kind
/// by its name with how often: the day's, and the day before's where
/// midnight fell between a refusal and this reading.
pub(in crate::node::worker) fn counted(state: &Path) -> Vec<(String, u64)> {
    let kept = crate::unlike::kept_in(state, "work");
    let unlike = crate::unlike::read(&kept, jiff::Timestamp::now().as_second());
    let before = unlike.before.map(|before| before.kinds).unwrap_or_default();
    let mut counted = BTreeMap::new();
    for (name, kind) in unlike.kinds.into_iter().chain(before) {
        *counted.entry(name).or_default() += kind.count;
    }
    counted.into_iter().collect()
}

// A session on a machine made for the person starts a session on any
// machine; a worker's names only a worker machine beside its own, and
// what it was refused for naming another was told to that session
// and counted nowhere. Each such refusal is counted as it is made,
// and a sprout that begins is counted as none.
#[tokio::test]
async fn a_sprout_refused_the_machine_it_names_is_counted_each_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let on = |machine: &str| json!({"words": ["hello"], "on": machine, "zone": "areas/rows"});
    sprouts(&skiff, on("tern"))
        .await
        .expect("it sprouts on tern");
    assert!(counted(&state).is_empty(), "one that begins is no refusal");
    for machine in ["kestrel", "gull"] {
        let refused = sprouts(&skiff, on(machine)).await;
        assert!(refused.is_err(), "{machine} is no machine a sprout names");
    }
    // Its own machine is one the person's session names too: a
    // sprout that names it is judged here, and counted as none.
    let refused = sprouts(&skiff, on("skiff"))
        .await
        .expect_err("skiff cuts no tree");
    assert!(
        refused.contains("skiff declares no way to cut a tree"),
        "it is refused for the tree, not for the machine it names: {refused}"
    );
    assert_eq!(
        counted(&state),
        [("socket:sprout-there".to_owned(), 2)],
        "its maker and a machine unknown here, each as it is refused, and never itself"
    );
}

// A hold its node doesn't say it started looser than strict sprouts
// nothing beside its machine: it was told so and that was counted
// nowhere. A session on a machine made for the person asks its node's
// own socket, which asks no such word of its hold.
#[tokio::test]
async fn a_sprout_beside_refused_for_its_holds_fence_is_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let said = skiff.held.join("5e551011.fenced");
    fs::remove_file(said).expect("its fence is said no more");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let on_tern = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    assert_eq!(
        sprouts(&skiff, on_tern).await.map(|started| started.folder),
        Err(
            "this node says 5e551011 runs strictly fenced, so its lane would be strict, \
             which no room begins in a tree it cuts: 5e551011 sprouts nothing beside skiff, \
             only below itself"
                .to_owned()
        ),
    );
    assert_eq!(
        counted(&state),
        [("socket:sprout-fence".to_owned(), 1)],
        "as its fence's, and not as the machine's it named"
    );
}

// A session on a machine made for the person starts one in any folder
// there; a worker's lane begins only within its asker's tree. A
// folder outside it is counted as that difference, and one that is no
// folder at all is counted as none, since no session starts one there.
#[tokio::test]
async fn a_sprout_refused_a_folder_outside_its_holds_tree_is_counted_and_no_other_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let tree = fs::canonicalize(dir.path()).expect("its tree is there");
    fs::write(dir.path().join("notes"), "a file").expect("a file in its tree");
    let nothing_there = format!(", so 5e551011 sprouts nothing there{WITHIN_ITS_TREE}");
    let in_folder = |folder: &str| sprouts(&skiff, json!({"words": ["hello"], "folder": folder}));
    assert_eq!(
        in_folder("notes").await.map(|started| started.folder),
        Err(format!(
            "{} isn't a folder{nothing_there}",
            tree.join("notes").display()
        )),
    );
    assert!(counted(&state).is_empty(), "a file is nobody's to begin in");
    assert_eq!(
        in_folder("/").await.map(|started| started.folder),
        Err(format!(
            "/ isn't within its hold's tree, {}{nothing_there}",
            tree.display()
        )),
    );
    assert_eq!(counted(&state), [("socket:sprout-folder".to_owned(), 1)]);
}
