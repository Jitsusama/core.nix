//! A session that ran in a tree its room cut, begun again in that
//! tree after a boot: its line keeps the tree's name and zone, and
//! the start that brings it back goes within the cut by that name,
//! so pi resumes it where its log lies. A line whose tree can't be
//! believed, or whose machine cuts none now, begins it nowhere, and
//! one marked as begun with no tree begins as it always did. The
//! lines are laid as JSON, as a node of any build keeps them, and
//! the holder is a stand-in that says what it was given.

use super::begins_again::{begun, booted, left_by_a_boot};
use super::*;

/// A name a start here gives a tree it has cut, and a zone.
const NAME: &str = "sprout-1796900000000-0a1b2c3d";
const ZONE: &str = "areas/rows";

/// Skiff's node over `dir` after a boot, as a room: its sessions run
/// apart, as the account its fences' launcher runs them as, so each
/// fenced start goes within that launcher, where alone a tree is cut.
fn booted_apart(dir: &Path) -> Shared<Memory> {
    let mut skiff = booted(dir);
    skiff.starts_apart = true;
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.join("worker");
    fs::create_dir_all(&theirs).expect("the worker's home");
    skiff.launches_home = Some(theirs);
    skiff
}

/// Has `skiff` declare that it cuts a start's tree by a program at
/// `dir`'s `cut`, which is answered.
fn cuts_trees(skiff: &Shared<Memory>, dir: &Path) -> PathBuf {
    let cut = dir.join("cut");
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees { cut: cut.clone() });
    fs::write(&skiff.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    cut
}

/// The launcher's words the holder was `given` to run each start
/// within, or none where it was given none.
fn within(given: &[String]) -> Vec<String> {
    if given.iter().any(|word| word == "--within") {
        serde_json::from_str(given_after(given, "--within")).expect("a launcher's words")
    } else {
        Vec::new()
    }
}

// A session whose first cut failed began where its launcher stood
// and keeps its log there: its hold was marked so, and its line
// keeps the mark. It is begun as it always was, in its hold's
// folder, within no cut, whatever tree its line names.
#[tokio::test]
async fn a_line_marked_as_begun_with_no_tree_is_begun_in_its_folder_within_no_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let cut = cuts_trees(&skiff, dir.path());
    let stood = json!({"ran": "fence", "treeless": true,
                       "tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-stood", "STOOD1"), &stood);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let within = within(&given[0]);
    assert!(
        !within.contains(&cut.display().to_string()) && !within.iter().any(|word| word == NAME),
        "no tree is cut for it: {within:?}"
    );
    assert!(
        given[0].contains(&dir.path().join("harbour").display().to_string()),
        "it is begun in its hold's folder: {:?}",
        given[0]
    );
    assert_eq!(given_after(&given[0], "--session"), "s-stood");
}
