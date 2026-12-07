//! The tests of a node saying which build it runs: the build's
//! revision, the time of the commit it was made from, said in its
//! machine's facts.

use super::*;

/// A build of mycelium in the store beside the node on `socket`, in a
/// folder made here, saying `revision` where it says one, with the
/// program that node is pointed into it as a unit's link is.
fn runs_a_build(socket: &Path, revision: Option<&str>) {
    let folder = socket.parent().expect("its folder");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .expect("its folder is made, its own alone");
    let build = stand_in_nix(socket).join(store_entry("mycelium"));
    fs::create_dir_all(build.join("bin")).expect("a build");
    fs::write(build.join("bin/mycelium"), "").expect("its program");
    if let Some(revision) = revision {
        fs::create_dir_all(build.join("share/mycelium")).expect("its share");
        fs::write(build.join("share/mycelium/revision"), revision).expect("its revision");
    }
    std::os::unix::fs::symlink(
        build.join("bin/mycelium"),
        socket.with_file_name("mycelium"),
    )
    .expect("the program the node is names the build");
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
