//! What a list of the sessions says each held session's work trees
//! hold on its machine's disk. Nothing a node answered said what one
//! session's trees take, so a page of a cell could say no disk of
//! its own. A machine's disk guard counts each work tree apart, by
//! night, and keeps the counts in one file; the broker records who
//! holds each tree. These hold the node to joining the two, walking
//! no tree: the bytes of each folder counted that is a session's
//! tree or holds it, once each, dated by the count and said as a
//! floor where the count holds less than the session's trees.

use super::*;
use crate::hold::uses::trees::{Looking, later, look_at};

/// When the count these cases keep ended, in seconds since the
/// epoch as a guard writes it, and as a reading says it.
pub(super) const ENDED: f64 = 1_797_552_000.25;

/// [`ENDED`], as a reading says it.
const ENDED_AT: &str = "2026-12-18T00:00:00Z";

/// Past how long a reading of the trees is kept.
const PAST_KEPT: Duration = Duration::from_secs(61);

/// Skiff's node over `dir`, two sessions each the program of a hold
/// in a scope of its own, `s-1` of `ab12` and `s-2` of `cd34`, the
/// node knowing the broker's trees under `dir`: cut in its `trees`
/// and recorded in its `cut`. With it, each hold's holder.
pub(super) fn two_knowing_trees(dir: &Path) -> (Shared<Memory>, [Process; 2]) {
    let store = Memory::default();
    let held = [
        ("ab12", "s-1", "OAR001", 7001),
        ("cd34", "s-2", "OAR002", 7002),
    ];
    let holders = held.map(|(id, session, address, pid)| {
        let holds = holder();
        held_by(dir, id, (holds.pid(), pid), SINCE, &["pi"]);
        runs_in(dir, holds.pid(), &scope(id));
        counted(dir, id);
        store.start_here(session, says(session, address, pid), true);
        holds
    });
    let mut skiff = skiff_over(dir, &store);
    let mut given = (*skiff.runs).clone();
    given.trees = Trees {
        root: dir.join("trees"),
        records: dir.join("cut"),
        sessions: dir.join("sessions"),
        told: None,
    };
    skiff.runs = Arc::new(given);
    (skiff, holders)
}

/// Cuts the work tree `tree`, a folder below `dir`, and records
/// `sessions` as holding it, as the broker does.
pub(super) fn cut(dir: &Path, tree: &str, sessions: &[&str]) {
    let folder = dir.join(tree);
    fs::create_dir_all(&folder).expect("the tree's folder");
    let records = dir.join("cut");
    fs::create_dir_all(&records).expect("the records' folder");
    let record = json!({"path": folder, "sessions": sessions});
    let name = format!("{}.json", tree.replace('/', "-"));
    fs::write(records.join(name), record.to_string()).expect("its record");
}

/// One disk's count as a guard keeps it, ended at `at`: its class of
/// work trees counting each of `items` apart, by its name and the
/// bytes only it holds, under `root`; and a class of no part that
/// counts `root` itself apart, as the folder above the trees is
/// counted on a machine.
pub(super) fn disk(root: &Path, at: f64, items: &[(&str, u64)]) -> Value {
    let item = |(name, own): &(&str, u64)| json!({"name": name, "own": own, "shared": 7});
    let trees: Vec<Value> = items.iter().map(item).collect();
    let (above, last) = (root.parent(), root.file_name());
    let last = last.map(|last| last.to_string_lossy().into_owned());
    json!({"disk": 1, "at": at, "between": 0, "runs": 0, "subvolumes": 0, "read": 0,
    "seconds": 0.5, "disk_read": null, "kept_bytes": 0,
    "classes": [
        {"name": "agents' work trees", "part": "trees", "own": 0, "shared": 0,
         "roots": [root], "items": trees},
        {"name": "pi's other state", "own": 0, "shared": 0, "roots": [above],
         "items": [{"name": last, "own": 4096, "shared": 0}]},
    ]})
}

/// Keeps `counted`, each a disk's count, in the file a guard keeps
/// its counts in under `dir`, and has this thread's node look for
/// its machine's there for as long as what this answers is kept.
pub(super) fn kept(dir: &Path, counted: &Value) -> Looking {
    let file = dir.join("account.json");
    fs::write(&file, counted.to_string()).expect("the guard's file");
    look_at(file)
}

/// What a list of skiff's sessions says `session`'s work trees
/// hold, or null where it says none.
fn trees(skiff: &Shared<Memory>, session: &str) -> Value {
    uses(skiff, session)["trees"].clone()
}

// The settled key: when the count ended, the bytes only the
// session's trees hold and whether that is all of them. A tree is
// the folder counted or lies in it, as a checkout below a tree's
// own folder does, and a folder two of a session's trees lie in is
// counted once, as is a tree two records name. A tree two sessions
// hold is each one's. What a tree shares with another is in
// neither, and no folder no session of the list holds is in any.
// Asked by its machine's name of the sessions named, the node says
// the same of each.
#[tokio::test]
async fn a_list_says_what_each_sessions_work_trees_hold_as_the_guard_last_counted_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    cut(dir.path(), "trees/keel", &["s-1", "s-2"]);
    cut(dir.path(), "trees/hull/src", &["s-2"]);
    cut(dir.path(), "trees/hull/docs", &["s-2"]);
    cut(dir.path(), "trees/mast", &["s-9"]);
    let again = json!({"path": dir.path().join("trees/oar"), "sessions": ["s-1"]});
    fs::write(dir.path().join("cut/oar-again.json"), again.to_string()).expect("a record");
    let items = [("oar", 1000), ("keel", 200), ("hull", 30_000), ("mast", 5)];
    let _looks = kept(
        dir.path(),
        &json!([disk(&dir.path().join("trees"), ENDED, &items)]),
    );

    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 1200, "whole": true}),
        "the two trees it holds, dated by the count"
    );
    assert_eq!(
        trees(&skiff, "s-2"),
        json!({"at": ENDED_AT, "bytes": 30_200, "whole": true}),
        "the tree it shares, and the folder its two checkouts lie in once"
    );
    let named = skiff.uses_of(&["s-2".to_owned()]);
    let named = serde_json::to_value(&named["s-2"]).expect("what it uses is said");
    assert_eq!(
        named["trees"],
        trees(&skiff, "s-2"),
        "and the same of a session asked by name"
    );
}

// A tree cut since the count is in no count, and a count that says
// it isn't whole may hold less of a tree than there is: either makes
// the figure a floor, said as not whole, and so does a record in no
// shape read, which may name a tree of any session's. A tree the
// count holds none of is never read as the folder above the trees,
// which a class of another part counts.
#[tokio::test]
async fn a_tree_the_count_holds_less_of_makes_the_figure_a_floor() {
    let newer = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(newer.path());
    cut(newer.path(), "trees/oar", &["s-1"]);
    cut(newer.path(), "trees/cut-since", &["s-1"]);
    let counted = disk(&newer.path().join("trees"), ENDED, &[("oar", 1000)]);
    let looks = kept(newer.path(), &json!([counted]));
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 1000, "whole": false}),
        "the tree counted, and not whole for the one cut since"
    );
    drop(looks);

    let short = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(short.path());
    cut(short.path(), "trees/oar", &["s-1"]);
    let mut counted = disk(&short.path().join("trees"), ENDED, &[("oar", 1000)]);
    counted["whole"] = json!(false);
    let looks = kept(short.path(), &json!([counted]));
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 1000, "whole": false}),
        "a count that isn't whole says a floor of each tree it holds"
    );
    drop(looks);

    let torn = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(torn.path());
    cut(torn.path(), "trees/oar", &["s-1"]);
    fs::write(torn.path().join("cut/torn.json"), "{\"path\": ").expect("half a record");
    let counted = disk(&torn.path().join("trees"), ENDED, &[("oar", 1000)]);
    let _looks = kept(torn.path(), &json!([counted]));
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 1000, "whole": false}),
        "a record that names nothing may be of a tree it holds"
    );
    assert_eq!(
        trees(&skiff, "s-2"),
        json!({"at": ENDED_AT, "bytes": 0, "whole": false}),
        "or of one a session no record names holds"
    );
}

// A guard's file is read as far as it is in the shape a count of
// trees has. A name that is no one folder's names none, a count
// that ended at no time is no count, and a class of several roots
// says of no folder which root it lies in: a tree only such a word
// counts is in no count. Of a folder two counts name, the one that
// ended last is believed.
#[tokio::test]
async fn what_a_count_says_of_trees_in_no_shape_read_is_left_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    cut(dir.path(), "trees/keel", &["s-2"]);
    let root = dir.path().join("trees");
    let last = disk(&root, ENDED, &[("oar", 1000), ("../trees/keel", 77)]);
    let mut older = disk(&root, ENDED - 3600.0, &[("oar", 5)]);
    older["disk"] = json!(2);
    let mut timeless = disk(&root, 1e300, &[("oar", 9), ("keel", 9)]);
    timeless["disk"] = json!(3);
    let looks = kept(dir.path(), &json!([last, older, timeless]));
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 1000, "whole": true}),
        "the count that ended last, and none that ended at no time"
    );
    assert_eq!(
        trees(&skiff, "s-2"),
        json!({"at": "2026-12-17T23:00:00Z", "bytes": 0, "whole": false}),
        "a name that climbs out of its root names no folder"
    );
    drop(looks);

    let two = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(two.path());
    cut(two.path(), "trees/oar", &["s-1"]);
    let mut rooted = disk(&two.path().join("trees"), ENDED, &[("oar", 1000)]);
    rooted["classes"][0]["roots"] = json!([two.path().join("trees"), two.path().join("world")]);
    let _looks = kept(two.path(), &json!([rooted]));
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 0, "whole": false}),
        "a folder of a class of two roots lies in neither for sure"
    );
}

// A session that holds no tree says nought of them, whole, which is
// not none: its machine counts trees and none is its own. A tree
// let go whose record is still there is no tree.
#[tokio::test]
async fn a_session_that_holds_no_tree_says_nought_and_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    cut(dir.path(), "trees/let-go", &["s-2"]);
    fs::remove_dir(dir.path().join("trees/let-go")).expect("the tree goes");
    let counted = disk(&dir.path().join("trees"), ENDED, &[("oar", 1000)]);
    let _looks = kept(dir.path(), &json!([counted]));

    assert_eq!(
        trees(&skiff, "s-2"),
        json!({"at": ENDED_AT, "bytes": 0, "whole": true}),
        "nought, of a machine whose guard counts trees, a tree gone leaving nothing out"
    );
}

// A machine may have several disks, each counted at its own time,
// and one may hold the node's trees and another the harness's. A
// session's trees are dated by the oldest count that holds one of
// them, so the figure is never said younger than its oldest part.
#[tokio::test]
async fn a_sessions_trees_are_dated_by_the_oldest_count_that_holds_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    cut(dir.path(), "world/hull/src", &["s-1", "s-2"]);
    let harness = disk(&dir.path().join("trees"), ENDED, &[("oar", 1000)]);
    let mut nodes = disk(
        &dir.path().join("world"),
        ENDED + 3600.0,
        &[("hull", 30_000)],
    );
    nodes["disk"] = json!(2);
    let _looks = kept(dir.path(), &json!([nodes, harness]));

    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": ENDED_AT, "bytes": 31_000, "whole": true}),
        "a tree on each disk, dated by the older count"
    );
    assert_eq!(
        trees(&skiff, "s-2"),
        json!({"at": "2026-12-18T01:00:00Z", "bytes": 30_000, "whole": true}),
        "a tree on the disk counted later alone, dated by that count"
    );
}

// A guard that keeps no count of trees says nothing a node could
// pass on: the figure is null, never nought, where the machine keeps
// no such file, where the file is in no shape read here and where no
// class it counts is the trees'.
#[tokio::test]
async fn a_machine_whose_guard_counts_no_trees_says_none_of_a_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    let counted = disk(&dir.path().join("trees"), ENDED, &[("oar", 1000)]);
    let looks = kept(dir.path(), &json!([counted.clone()]));
    assert_eq!(trees(&skiff, "s-1")["bytes"], json!(1000), "counted, said");

    let file = dir.path().join("account.json");
    fs::remove_file(&file).expect("the guard's file goes");
    later(PAST_KEPT);
    assert_eq!(trees(&skiff, "s-1"), Value::Null, "no file, no figure");
    fs::write(&file, json!([counted.clone()]).to_string()).expect("counted again");
    assert_eq!(
        trees(&skiff, "s-1"),
        Value::Null,
        "and none inside its minute"
    );

    fs::write(&file, "[{\"disk\": 1, \"at\": ").expect("half a file");
    later(PAST_KEPT);
    assert_eq!(trees(&skiff, "s-1"), Value::Null, "a file in no shape read");

    let mut partless = counted;
    partless["classes"][0]
        .as_object_mut()
        .expect("a class")
        .remove("part");
    fs::write(&file, json!([partless]).to_string()).expect("a count of no trees");
    later(PAST_KEPT);
    assert_eq!(trees(&skiff, "s-1"), Value::Null, "no class of the trees");

    drop(looks);
    later(PAST_KEPT);
    assert_eq!(
        trees(&skiff, "s-1"),
        Value::Null,
        "and none where no file is looked for"
    );
    let said = uses(&skiff, "s-1");
    assert_eq!(
        said,
        all_counted(&said["at"], SINCE),
        "beside every count of its scope"
    );
}

// The guard counts by night and a list is asked many times a
// second where a view polls: a reading of the guard's file and the
// broker's records is kept a minute and said again to each list
// inside it, and made anew past it.
#[tokio::test]
async fn a_reading_of_the_trees_is_kept_a_minute_and_made_anew_past_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    let root = dir.path().join("trees");
    let _looks = kept(dir.path(), &json!([disk(&root, ENDED, &[("oar", 1000)])]));
    let first = json!({"at": ENDED_AT, "bytes": 1000, "whole": true});
    assert_eq!(trees(&skiff, "s-1"), first, "as first read");

    let again = json!([disk(&root, ENDED + 3600.0, &[("oar", 2000)])]);
    fs::write(dir.path().join("account.json"), again.to_string()).expect("counted again");
    assert_eq!(trees(&skiff, "s-1"), first, "said again inside the minute");
    later(Duration::from_secs(59));
    assert_eq!(trees(&skiff, "s-1"), first, "and at its end");

    later(PAST_KEPT);
    assert_eq!(
        trees(&skiff, "s-1"),
        json!({"at": "2026-12-18T01:00:00Z", "bytes": 2000, "whole": true}),
        "and read anew past it"
    );
}
