//! What the line of a plain start a cell's session asks at the
//! node's own socket keeps of who asked it. Nothing, of one that
//! says nothing of the person: its command hands its session no
//! seed to say the hash of.

use super::typed::{at_its_own_socket, stands};
use super::*;

/// A plain start to begin in `dir`'s harbour, as a session asks it
/// at the node's own socket, saying whether the person is `behind`
/// it where it says.
fn start_here(dir: &Path, behind: Option<bool>) -> Value {
    let mut start = json!({"work": {}, "command": ["pi"], "folder": dir.join("harbour")});
    if let Some(behind) = behind {
        start["behind"] = json!(behind);
    }
    json!({"Start": start})
}

/// The starts the book beside `socket` keeps. A session's naming
/// of a hold is a line of its own there, and is passed over.
fn booked(socket: &Path) -> Vec<Value> {
    let book = fs::read_to_string(socket.with_file_name("starts.jsonl")).unwrap_or_default();
    let read = |line| serde_json::from_str::<Value>(line).ok();
    let starts = |line: &Value| line.get("names").is_none();
    book.lines().filter_map(read).filter(starts).collect()
}

/// The start that book gains past its first `before`, waited for.
async fn gained(socket: &Path, before: usize) -> Value {
    // A wait for the node to keep the start, not a bound on a step.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(line) = booked(socket).into_iter().nth(before) {
            return line;
        }
        assert!(Instant::now() < deadline, "a start is kept");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The line the book beside `socket` gains of the plain start
/// `asked` there by this process. The node answers a plain start
/// as soon as it keeps it, so its answer is no refusal and isn't
/// read; the line is.
async fn kept_of_start(socket: &Path, asked: &Value) -> Value {
    use tokio::io::AsyncWriteExt as _;
    let before = booked(socket).len();
    let mut asking = tokio::net::UnixStream::connect(socket)
        .await
        .expect("the node's socket");
    let line = format!("{asked}\n");
    asking
        .write_all(line.as_bytes())
        .await
        .expect("the node is asked");
    gained(socket, before).await
}

/// How many of `logged` say something of the person being behind
/// a start's asker.
fn said_of_the_person(logged: &[String]) -> usize {
    let of_it = |line: &&String| line.contains("the person is behind it");
    logged.iter().filter(of_it).count()
}

// A cell's plain start hands its session no seed, so there is no
// hash to say and its line says nothing of who asked; one that says
// no of the person is such a start, and the log is told nothing of
// either.
#[tokio::test]
async fn a_cells_start_at_the_nodes_own_socket_that_says_nobody_is_behind_it_keeps_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);

    for (how, behind) in [("nothing", None), ("no", Some(false))] {
        let before = crate::lines::said().len();
        let line = kept_of_start(&socket, &start_here(dir.path(), behind)).await;
        let logged = crate::lines::said().split_off(before);
        assert_eq!(
            line["started_by"], "7WRKR1",
            "said {how}, it counts to its cell: {line}"
        );
        assert_eq!(
            line["asked"],
            Value::Null,
            "said {how}, nothing is kept of who asked: {line}"
        );
        assert_eq!(
            said_of_the_person(&logged),
            0,
            "said {how}, the log is told of no word dropped: {logged:?}"
        );
    }
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
