//! The tests of a node saying which build it runs: the build's
//! revision, the time of the commit it was made from, said in its
//! machine's facts.

use super::*;

/// The folder the node on `socket` keeps its socket in, made here and
/// its own alone, as a node asks of it.
fn its_folder(socket: &Path) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("its folder is made, its own alone");
}

/// A build of mycelium in `store`, told from another by `mark`,
/// saying `revision` where it says one: the program inside it.
fn a_build(store: &Path, mark: char, revision: Option<&str>) -> PathBuf {
    let build = store.join(format!("{}-mycelium", mark.to_string().repeat(32)));
    fs::create_dir_all(build.join("bin")).expect("a build");
    fs::write(build.join("bin/mycelium"), "").expect("its program");
    if let Some(revision) = revision {
        fs::create_dir_all(build.join("share/mycelium")).expect("its share");
        fs::write(build.join("share/mycelium/revision"), revision).expect("its revision");
    }
    build.join("bin/mycelium")
}

/// A build of mycelium in the store beside the node on `socket`, in a
/// folder made here, saying `revision` where it says one, with the
/// program that node is pointed into it as a unit's link is.
fn runs_a_build(socket: &Path, revision: Option<&str>) {
    its_folder(socket);
    let program = a_build(&stand_in_nix(socket), 'a', revision);
    // In place of the build the stand-ins for nix laid for it to run.
    let named = socket.with_file_name("mycelium");
    fs::remove_file(&named).expect("the build laid for it is let go");
    std::os::unix::fs::symlink(program, named).expect("the program the node is names the build");
}

/// What the node on `socket` says of its machine, as it is written.
async fn says_of_its_machine(socket: &Path) -> Value {
    let Ok(Response::Machine(machine)) = ask(socket.to_owned(), Request::Machine).await else {
        panic!("the node says its machine")
    };
    serde_json::to_value(&machine).expect("its facts write")
}

// Which rooms run which main was asked on 6 December and nothing a
// machine says answered it: `taken` names only a build a node was
// asked to take, and a room made of an image has taken none. A build
// says its revision inside itself, which a take already reads, so the
// node says the one it runs.
#[tokio::test]
async fn a_node_says_the_revision_of_the_build_it_runs_in_its_machine_s_facts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    runs_a_build(&socket, Some("1796605410\n"));
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = says_of_its_machine(&socket).await;
    assert_eq!(
        said["revision"],
        json!(1_796_605_410_u64),
        "the build the node runs says when it was committed, and the node says it: {said}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// The node read its build through its program's path at every measure.
// A take points the unit's link at the new build and the node goes on
// for up to 90 seconds before it restarts, longer where the restart
// never comes: asked then, it said the new build's revision from the
// old program, which is the one thing the fact is for.
#[tokio::test]
async fn a_node_says_the_build_it_started_as_though_its_link_names_another_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    runs_a_build(&socket, Some("1796605410\n"));
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = says_of_its_machine(&socket).await;
    assert_eq!(said["revision"], json!(1_796_605_410_u64), "{said}");

    // As a take points it, before the node restarts.
    let newer = a_build(&socket.with_file_name("store"), 'b', Some("1796609999\n"));
    let link = socket.with_file_name("mycelium");
    fs::remove_file(&link).expect("the link is taken away");
    std::os::unix::fs::symlink(newer, &link).expect("and names the newer build");
    let said = says_of_its_machine(&socket).await;
    assert_eq!(
        said["revision"],
        json!(1_796_605_410_u64),
        "the program running is the build it started as, whatever its link names now: {said}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// Whoever would write a machine a hypha's id under HYPH asks the
// machine first whether its node reads one. A node of this build
// does, so it says so in its machine's facts, as true.
#[tokio::test]
async fn a_node_says_in_its_machine_s_facts_that_it_reads_a_hyphas_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    its_folder(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = says_of_its_machine(&socket).await;
    assert_eq!(
        said["takes_hyph"],
        json!(true),
        "the node's build reads a hypha's id, and the node says so: {said}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// A node a person built by hand, or one run from a checkout, lies in
// no build of its store: it says no revision, and the view counts it
// among those that say none.
#[tokio::test]
async fn a_node_whose_program_lies_in_no_build_of_its_store_says_no_revision() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    its_folder(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = says_of_its_machine(&socket).await;
    assert_eq!(said["revision"], Value::Null, "{said}");
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// A build made before builds said their revision holds no such file.
#[tokio::test]
async fn a_node_whose_build_says_no_revision_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    runs_a_build(&socket, None);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = says_of_its_machine(&socket).await;
    assert_eq!(said["revision"], Value::Null, "{said}");
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}
