//! Where a node finds the work trees of its sessions' harness: under
//! the folder it is told the harness keeps its state in, or under
//! its own state home where it is told nothing; and what it says in
//! its log of what it was told and can't read as told.

use std::os::unix::fs::PermissionsExt;

use crate::node::Trees;

use super::*;

/// The machine whose node finds them.
const MACHINE: &str = "skiff";

/// Where skiff's node finds the work trees, told `told` and its own
/// state home being `own`, and what it said in its log as it did.
fn found(told: Option<&Path>, own: &Path) -> (Trees, Vec<String>) {
    // The node is told nothing yet: it finds them under the state
    // home it runs with, whatever these are, and says nothing.
    let _ = (told, own, MACHINE);
    (trees(), Vec::new())
}

/// The trees' three folders as `trees` names them: where they are
/// cut, their records and pi's records of its sessions.
fn folders(trees: &Trees) -> [PathBuf; 3] {
    [&trees.root, &trees.records, &trees.sessions].map(Clone::clone)
}

/// The three folders as the harness lays them under `harness`, its
/// own folder.
fn laid_under(harness: &Path) -> [PathBuf; 3] {
    let work = harness.join("work");
    let sessions = harness.join("quest-workflow").join("sessions");
    [work.join("trees"), work.join("cut"), sessions]
}

/// A folder kept closed until this is dropped, so the temporary
/// folder above it can be removed however its case ends.
struct Closed<'a>(&'a Path);

impl Drop for Closed<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o700));
    }
}

/// Closes `folder` to all but what `mode` lets its account do.
fn closed(folder: &Path, mode: u32) -> Closed<'_> {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("closed");
    Closed(folder)
}

/// What the log says of `told`, a folder that is there and whose
/// records list, or were cut for no tree yet.
fn taken(told: &Path) -> String {
    format!(
        "{MACHINE}'s node is told {} as where its sessions' harness keeps its state, and \
         judges a run another machine's agent asks by the work trees recorded there",
        told.display()
    )
}

/// How every line of the log about a folder told that is amiss ends.
fn told_by() -> String {
    format!(
        "It is told so by --harness-state, or by MYCELIUM_HARNESS_STATE in its unit, which \
         is for whoever keeps {MACHINE} to mend"
    )
}

/// What the log says of `told`, a folder whose records of work trees
/// fail to list as `error`.
fn unlisted(told: &Path, error: &io::Error) -> String {
    let [root, records, _] = laid_under(told);
    format!(
        "{MACHINE}'s node is told {} as where its sessions' harness keeps its state, and the \
         records of its work trees, {}, can't be read: {error}. While they can't, a run \
         another machine's agent asks in a tree the node can find under {} is refused, and \
         any other is judged as in no work tree. {}",
        told.display(),
        records.display(),
        root.display(),
        told_by()
    )
}

/// What the log says of `told`, where no folder is, as listing it
/// fails as `error`.
fn absent(told: &Path, error: &io::Error) -> String {
    format!(
        "{MACHINE}'s node is told {} as where its sessions' harness keeps its state, and no \
         folder is there: {error}. Until one is, a run another machine's agent asks of \
         {MACHINE} is judged as in no work tree. {}",
        told.display(),
        told_by()
    )
}

// A worker machine's node runs as an account of its own, whose state
// home holds none of what its sessions' harness records, so every run
// another machine's agent asked there was judged as in no work tree.
#[test]
fn a_node_told_where_its_sessions_harness_keeps_its_state_finds_the_trees_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let harness = dir.path().join("harness");
    fs::create_dir_all(harness.join("work")).expect("the folder told");
    let (trees, said) = found(Some(&harness), Path::new("/node/state"));
    assert_eq!(
        folders(&trees),
        laid_under(&harness),
        "the trees, their records and the sessions' quests, as the harness lays them"
    );
    assert_eq!(
        said,
        [taken(&harness)],
        "said once; no tree cut yet is no fault"
    );
}

// A folder the node's account may enter and not list is as a worker
// machine's home is to its node: what lies under it is read by name,
// so it is no fault, and is not said as a folder that isn't there.
#[test]
fn a_folder_told_that_the_node_may_enter_and_not_list_is_no_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let harness = dir.path().join("harness");
    let [_, records, _] = laid_under(&harness);
    fs::create_dir_all(&records).expect("made");
    let _entered = closed(&harness, 0o100);
    let unlisted = fs::read_dir(&harness).err().map(|error| error.kind());
    let (trees, said) = found(Some(&harness), Path::new("/node/state"));
    assert_eq!(
        unlisted,
        Some(io::ErrorKind::PermissionDenied),
        "the test's account may not list it"
    );
    assert_eq!(said, [taken(&harness)], "its records list, so it is taken");
    assert_eq!(folders(&trees), laid_under(&harness), "and found there");
}

// Told nothing, a node is as it was: it reads its own state home and
// says nothing, whatever it finds of its own records there.
#[test]
fn a_node_told_nothing_finds_the_trees_under_its_own_state_home_and_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let own = dir.path().join("state");
    let harness = own.join("pi").join("agentic-harness.pi");
    fs::create_dir_all(&harness).expect("its own harness's folder");
    // A file where the broker's folder would be: its own records
    // can't be listed, and not as ones no tree was cut for yet.
    fs::write(harness.join("work"), "").expect("a file at its name");
    let (trees, said) = found(None, &own);
    assert_eq!(folders(&trees), laid_under(&harness), "told nothing");
    assert!(said.is_empty(), "and it says nothing of them: {said:?}");
}

// The trees are found there all the same, and the log says once what
// the node was told, what failed and what a run meets meanwhile, for
// whoever keeps the machine. The records are closed to the account
// and the trees' own folder stands, so what is said is of the folder
// that was listed and no other, and of listing it, which a look at
// what it is would pass.
#[test]
fn a_folder_told_whose_records_cant_be_listed_is_said_once_and_the_trees_found_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let harness = dir.path().join("harness");
    let [root, records, _] = laid_under(&harness);
    for folder in [&root, &records] {
        fs::create_dir_all(folder).expect("made");
    }
    let _unlisted = closed(&records, 0o000);
    let error = fs::read_dir(&records).expect_err("the test's account may not list them");
    let (trees, said) = found(Some(&harness), Path::new("/node/state"));
    assert_eq!(said, [unlisted(&harness, &error)], "said once");
    assert_eq!(
        folders(&trees),
        laid_under(&harness),
        "and they are found there still"
    );
    // A file at the records' name is listed no more than a folder
    // closed to the account is.
    let other = dir.path().join("other");
    let [_, records, _] = laid_under(&other);
    fs::create_dir_all(other.join("work")).expect("made");
    fs::write(&records, "").expect("a file at its name");
    let error = fs::read_dir(&records).expect_err("a file lists nothing");
    let (_, said) = found(Some(&other), Path::new("/node/state"));
    assert_eq!(said, [unlisted(&other, &error)], "and so is a file there");
}

// A name mistyped in a unit names no folder: read as one no tree was
// cut for yet, the node would judge every run as in no work tree and
// say nothing, as it did before it could be told.
#[test]
fn a_folder_told_that_isnt_there_is_said_and_the_trees_are_sought_under_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = dir.path().join("gone");
    let error = fs::read_dir(&gone).expect_err("it isn't there");
    let (trees, said) = found(Some(&gone), Path::new("/node/state"));
    assert_eq!(said, [absent(&gone, &error)], "said once, as no folder");
    assert_eq!(
        folders(&trees),
        laid_under(&gone),
        "the trees are sought where it was told, for the day one is there"
    );
    let file = dir.path().join("file");
    fs::write(&file, "").expect("a file at its name");
    let error = fs::read_dir(&file).expect_err("a file is no folder");
    let (_, said) = found(Some(&file), Path::new("/node/state"));
    assert_eq!(said, [absent(&file, &error)], "and a file there is none");
}

// A name not whole from the root would be read from wherever the node
// was started, so whoever could write there would lay its records.
#[test]
fn a_name_told_that_isnt_whole_from_the_root_is_said_and_the_node_reads_its_own() {
    let own = Path::new("/node/state");
    let (trees, said) = found(Some(Path::new("state/harness")), own);
    let line = format!(
        "{MACHINE}'s node is told of no folder its sessions' harness keeps its state in: \
         state/harness isn't named whole from the root, as --harness-state, or \
         MYCELIUM_HARNESS_STATE in its unit, must name it. It reads its own state home, as \
         a node told nothing does, which is for whoever keeps {MACHINE} to mend"
    );
    assert_eq!(said, [line], "said once, with the name it was given");
    assert_eq!(
        folders(&trees),
        laid_under(&own.join("pi").join("agentic-harness.pi")),
        "and its trees are its own"
    );
}
