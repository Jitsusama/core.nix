//! Which session asked a sprout, as its start says it: the id of the
//! one session the node lists in the hold the kernel named the asker
//! in, at a worker socket, and of the session the kernel and pi's
//! records prove asks, at the node's own. It is said whether or not
//! the asking hold counts its terminals, so the machine a lane lands
//! on can hold a later ask made as a session against who asked.

use super::beside::{skiff_beside_machines, sprouts};
use super::typed::{line_of, stands};
use super::*;
use crate::node::asking_hold::{Asking, said_asking};

/// Holds that `line`, a start's own in the book of the node that
/// counted it, keeps who asked with the session `01b2` that asked,
/// and no key beside those of who asked, when, in which words and as
/// which session: nothing of how a hold stood, of what was said
/// typed or of who is behind its asker.
pub(super) fn keeps_which_session_asked_alone(line: &Value) {
    let asked = line
        .get("asked")
        .and_then(Value::as_object)
        .expect("wanted who asked kept on its line");
    assert_eq!(
        asked.get("asker"),
        Some(&json!("01b2")),
        "wanted the session that asked kept: {line}"
    );
    let mut keys: Vec<&str> = asked.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["asker", "at", "by", "words"],
        "wanted no key kept beside who asked of a hold that counts no terminals: {line}"
    );
}

// An agent reads what a session it started said only where a node
// can hold that read against which session asked the start, so a
// start has to say it. At a worker socket the kernel names the
// asker's hold and the node lists one session in it: that one.
#[tokio::test]
async fn a_sprouts_line_says_which_session_asked_it() {
    let store = Memory::default();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    stands(dir.path(), 1, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;

    let sprouted = asks(&worker, json!({"Sprout": {"words": ["Read the change"]}})).await;

    let line = line_of(&socket, &sprouted);
    assert_eq!(
        line["asked"]["asker"], "01b2",
        "the one session listed in the asking hold: {line}"
    );
    assert_eq!(
        line["asked"]["by"],
        json!({"cell": "7WRKR1"}),
        "beside the cell it answers to: {line}"
    );
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A hold whose holder is from before the count says nothing of its
// terminals. Which session asks is the node's own reading whatever
// the hold counts, so the start a machine beside is asked says it
// all the same, and the machine the lane lands on is told its asker.
#[tokio::test]
async fn a_sprout_beside_says_which_session_asked_it_though_its_hold_counts_no_terminals() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["Read the change"], "on": "tern", "zone": "areas/rows"});

    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on tern");

    assert_eq!(sprouted.held, "7e7e7e7e", "where tern says it began");
    let asked = tern.lock().expect("what tern was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("tern is asked one start: {asked:?}");
    };
    let said = start.asked.as_ref().expect("the start says who asked it");
    assert_eq!(
        said.asking_session.as_deref(),
        Some("01a1"),
        "the one session listed in the asking hold: {said:?}"
    );
    assert_eq!(
        said.asker, None,
        "and nothing of terminals no holder counted: {said:?}"
    );
}

/// Says under `dir`, and in `store`, what backs the claim `01b2`'s
/// presence makes of the hold's pi, `4242`: that pi started when the
/// presence now says, as the kernel tells it, and holds open the log
/// pi keeps of that session in `logs`. So the kernel and pi's records
/// prove a process below that pi asks as `01b2`, once the node at
/// `socket` lists the presence that says so.
#[cfg(target_os = "linux")]
pub(super) async fn proved_as_its_pis(dir: &Path, socket: &Path, store: &Memory, logs: &Path) {
    const TICKS: u64 = 700;
    let process = dir.join("proc").join(P4242.to_string());
    let zeros = "0 ".repeat(17);
    let stat = format!("{P4242} (pi) S 1 {zeros}{TICKS} 0 0\n");
    fs::write(process.join("stat"), stat).expect("when it started is written");
    let folder = logs.join("--harbour--");
    fs::create_dir_all(&folder).expect("pi's logs are made");
    let log = folder.join("2026-11-15T12-00-00-000Z_01b2.jsonl");
    fs::write(&log, "{\"type\":\"session\",\"id\":\"01b2\"}\n").expect("its log is written");
    crate::stand_in::holds_open(&process.join("fd"), "3", &log);
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": P4242, "startTicks": TICKS});
    store.start_here("01b2", said, true);
    let says_when = |one: &Session| one.presence["owner"]["startTicks"] == TICKS;
    let listed = crate::node::tests::listed_as(socket.to_owned(), "01b2", says_when).await;
    assert_eq!(
        listed.held.as_deref(),
        Some("5e551011"),
        "wanted it listed in its hold still: {listed:?}"
    );
}

/// A node run at `socket` over `store` as
/// [`super::typed::at_its_own_socket_given`] runs one, keeping pi's
/// logs under `dir`, once what [`proved_as_its_pis`] says is said
/// there: the node, and the file its starter's words are written to.
#[cfg(target_os = "linux")]
pub(super) async fn proved_at_its_own_socket(
    dir: &Path,
    socket: &Path,
    store: &Memory,
) -> (super::typed::Running, PathBuf) {
    let (mut node_given, given) = sprouting(dir, socket, None);
    let logs = dir.join("logs");
    node_given.logs.clone_from(&logs);
    let running = super::typed::at_its_own_socket_given(dir, socket, store, node_given).await;
    proved_as_its_pis(dir, socket, store, &logs).await;
    (running, given)
}

/// The line a node keeps of a start it counts for a sprout asked at
/// its own socket by a process the kernel and pi's records prove is
/// `01b2`'s, said with what was typed; the node is stopped once the
/// line is read. With a `joined`, the hold that session sits in says
/// so many terminals joined it; with none it counts no terminals.
#[cfg(target_os = "linux")]
async fn kept_at_its_own_socket(joined: Option<u32>) -> Value {
    use super::typed::{kept_of, sprout_here};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let ((stop, node), _given) = proved_at_its_own_socket(dir.path(), &socket, &store).await;
    if let Some(joined) = joined {
        stands(dir.path(), joined, None);
    }
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    stop.send(())
        .expect("wanted the node running still, to be stopped");
    node.await.expect("the node's task").expect("the node ends");
    line
}

// Every session on the person's own machine asks its node's own
// socket, where no hold is named for it by a worker socket: the node
// proves which session asks by the kernel and pi's records, as it
// does of a session that ends a hold, and says that one. Held to
// Linux, as every case that reads a start kept at the node's own
// socket: off it no such sprout starts.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_says_which_session_asked_it() {
    let line = kept_at_its_own_socket(Some(1)).await;

    assert_eq!(
        line["asked"]["asker"], "01b2",
        "the session the kernel and pi's records prove asks: {line}"
    );
    assert_eq!(
        line["asked"]["by"],
        json!({"cell": "7WRKR1"}),
        "beside the cell it answers to: {line}"
    );
}

// A hold whose holder is from before the count says nothing of its
// terminals, at the node's own socket as at a worker socket. Which
// session asks is proved there by the kernel and pi's records
// whatever the hold counts, so the start's own line keeps that
// session and nothing of how the hold stood or of what was said
// typed. Held to Linux, as every case that reads a start kept at the
// node's own socket.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_its_own_socket_keeps_the_asking_session_alone_of_a_hold_nothing_counts() {
    let line = kept_at_its_own_socket(None).await;

    keeps_which_session_asked_alone(&line);
}

/// What a node read of a sprout's asking where it proved the session
/// `01b2` asks and that session answers to `cell`: neither how a hold
/// stood nor a surface, as an agent's sprout from no hold it reads.
fn proved_of(cell: &str) -> Asking {
    Asking {
        stood: None,
        surface: None,
        session: Some(("01b2".to_owned(), cell.to_owned())),
        no_machine: false.into(),
        fed: None,
    }
}

// The cell a start counts toward is read of the sessions' claims, and
// which session asks of the kernel and pi's records. A line that put
// one cell beside another cell's session would say two askers, so a
// session that answers to another cell than the start counts toward
// is left out, and the rest of who asked stands.
#[test]
fn a_start_says_no_session_that_answers_to_another_cell_than_it_counts_toward() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let command = [r#"QUEST_WORKFLOW_SPROUT={"v":1,"words":"read the change"}"#.to_owned()];
    let said = |cell: &str| {
        let read = proved_of(cell);
        said_asking((agent, Some("7WRKR1")), 7, &command, None, Some(&read))
            .expect("a cell's seeded start says who asked it")
    };

    let its_own = said("7WRKR1");
    let anothers = said("4UHC5Q");

    assert_eq!(
        its_own.asking_session.as_deref(),
        Some("01b2"),
        "the session that answers to the cell the start counts toward: {its_own:?}"
    );
    assert_eq!(
        anothers.asking_session, None,
        "no session that answers to another cell: {anothers:?}"
    );
    assert_eq!(
        anothers.by,
        Maker::Cell("7WRKR1".to_owned()),
        "and who asked stands without it: {anothers:?}"
    );
}
