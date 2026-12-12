//! What a sprout's line keeps of its asking where the asking
//! session is a conversation a pi host holds. Such a one runs in
//! no hold, so no holder counts its terminals. Held to Linux, as
//! every case that reads a start kept at that socket.

use super::typed::{asks_as, at_its_own_socket, kept_of, sprout_here};
use super::*;

/// The pi host's process, which runs in no hold here.
const HOST: i32 = crate::stand_in::pid(7171);

/// What the node's log says of a sprout that said what was typed,
/// asked by a process the node can place in no one hold.
const IN_NO_HOLD: &str = "a sprout at the node's own socket said what was typed, and none of it \
                          is kept: this process runs in no hold here; it goes on as one that \
                          said nothing typed";

/// The conversation `01h1` a pi host here holds, answering to
/// `7HOST1`, present in `store` as its host says it: owned by that
/// host's process, a pi no hold's program started, once the node at
/// `socket` lists it.
async fn hosted_here(dir: &Path, socket: &Path, store: &Memory) {
    let process = dir.join("proc").join(HOST.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(process.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    let mut said = presence("01h1", "7HOST1");
    said["owner"] = json!({"pid": HOST});
    said["hosted"] = json!({"host": "work-attended", "conversation": "c-01h1"});
    store.start_here("01h1", said, true);
    crate::node::tests::listed_as(socket.to_owned(), "01h1", |_| true).await;
}

/// Says the kernel's word of this process: one the host started by
/// itself and fenced in nothing, as a harness starts its own
/// tool's.
fn asks_as_its_hosts(dir: &Path) {
    asks_as(
        dir,
        &format!("Name:\tmycelium\nPPid:\t{HOST}\nNoNewPrivs:\t0\n"),
    );
}

// Until a join of a hosted conversation says its own, the node
// can't tell one nobody views from one viewed by a join that says
// nothing, as every join from before this is. So of a conversation
// no join here ever told it of, it keeps nothing of how it stood,
// as it kept nothing before, and says what it dropped in the
// words it had.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_keeps_nothing_of_a_conversation_no_join_ever_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    asks_as_its_hosts(dir.path());
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let told = logged.iter().filter(|line| **line == IN_NO_HOLD).count();
    assert_eq!(told, 1, "said once of one in no hold: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
