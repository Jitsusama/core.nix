//! The tests of a recall whose asker's start the node read none of as
//! it took the connection up: what the asker is told, what the node's
//! log says where the read was the node's own to fail, and that only
//! a new connection is read afresh.

use super::recalled::{Node, began, line, reader_saying, recalls, seeks, skiff, socket_in};
use super::*;

/// What a recall is refused with on a connection whose asker's start
/// was never read.
const UNREAD: &str = "when the process that asked began wasn't read as its connection was \
                      taken up, so it can't be told from one that took its number: connect \
                      again, and where the node's own read failed its log says why";

/// What opens the log's line of a start the node's own read failed
/// at, as a client of the node's socket is taken up.
fn unread_opens() -> String {
    let pid = std::process::id();
    format!(
        "when process {pid}, a client just taken up, began wasn't read, so what it asks that \
         is held to its process is refused until it connects again: "
    )
}

/// Skiff's node in `dir`, its reader answering one line of `s-a`, and
/// where it listens.
async fn skiff_read(dir: &Path) -> (Node, PathBuf) {
    let said = json!({"recalled": [{"id": "s-a", "lines": [line(4, "the tide turns")],
                                    "older": 0}], "unread": []});
    reader_saying(dir, &said.to_string());
    let (_client, node) = skiff(dir).await;
    (node, socket_in(dir))
}

/// The asker's stat in the stand-in for /proc beside `socket`.
fn stat_of(socket: &Path) -> PathBuf {
    let asker = procs_of(socket).join(std::process::id().to_string());
    asker.join("stat")
}

// One the node read no start of as it took its connection up is told
// so, its start unread still or read since, and told to connect
// again, which is all that reads it afresh: the words said that
// connecting again mends it, which a node still short of files
// makes false (our council on the unread start, 9 December 2026).
#[tokio::test]
async fn a_recall_whose_askers_start_was_never_read_is_told_to_connect_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;

    for reads_now in [false, true] {
        if reads_now {
            began(&socket, 4242);
        }
        let refused = recalls(&mut late, json!([seeks("s-a")])).await;
        assert_eq!(
            refused["error"],
            json!({"code": "refused", "message": UNREAD}),
            "one whose start was never read is refused, read now or not: {reads_now}"
        );
    }
    assert!(
        !dir.path().join("skiff").join("asked").exists(),
        "and the reader is handed nothing for either"
    );

    let mut again = Speaking::greeted(&socket).await;
    let answered = recalls(&mut again, json!([seeks("s-a")])).await;
    assert_eq!(
        answered["unread"],
        json!([]),
        "a connection made again, its asker's start read, is answered: {answered}"
    );
}

// The same council: a read of the node's own that fails, as where it
// is out of files, left the same unread start as a process that had
// gone, and nothing said so anywhere: the person was told to connect
// again and nobody learned the node was short of files. A stat that
// is a folder stands in for a read that fails.
#[tokio::test]
async fn a_start_the_nodes_own_read_failed_at_is_said_in_its_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    let stat = stat_of(&socket);
    fs::remove_file(&stat).expect("its stat is taken away");
    fs::create_dir(&stat).expect("and is a folder, which no read reads");

    let before = crate::lines::said().len();
    let mut late = Speaking::greeted(&socket).await;
    let said = crate::lines::said().split_off(before);
    let opens = unread_opens();
    let unread: Vec<&String> = said
        .iter()
        .filter(|line| line.starts_with(&opens))
        .collect();
    assert_eq!(
        unread.len(),
        1,
        "said once as the connection is taken up, naming its process: {said:?}"
    );
    assert!(
        unread[0].len() > opens.len(),
        "with the error its read ended in: {unread:?}"
    );

    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message": UNREAD}),
        "and its recall is refused, pointing at that line"
    );
    let since = crate::lines::said().split_off(before);
    assert_eq!(
        since.iter().filter(|line| line.starts_with(&opens)).count(),
        1,
        "the ask says it no second time: {since:?}"
    );
}

// The unread words are said only once both judgements have passed:
// said ahead of them, an agent's process on such a connection would
// be told to connect again, which mends nothing for it.
#[tokio::test]
async fn an_agents_process_whose_start_was_never_read_is_refused_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;

    asks_below(&socket, P7003);
    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message":
            "this asks from mycelium-pi-f3d9.scope, an agent's, so it can't recall what \
             sessions wrote: only the person's own login does"}),
        "an agent is refused as one, its start read or not"
    );
}

// A process that had gone as its connection was taken up is no fault
// of the node's, and a client that leaves early is an everyday thing:
// the log says nothing of its start.
#[tokio::test]
async fn a_start_gone_as_its_connection_was_taken_up_is_not_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");

    let before = crate::lines::said().len();
    let mut late = Speaking::greeted(&socket).await;
    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"]["code"],
        json!("refused"),
        "its recall is refused: {refused}"
    );
    let said = crate::lines::said().split_off(before);
    let opens = unread_opens();
    assert!(
        !said.iter().any(|line| line.starts_with(&opens)),
        "a start there was none of to read is no failed read: {said:?}"
    );
}

// A connection the kernel names no process of is refused before any
// start is weighed, in the first judgement's words: there is no
// number to hold a start to, and connecting again changes nothing.
#[tokio::test]
async fn a_recall_the_kernel_names_no_process_of_is_refused_in_the_first_judgements_words() {
    let mut shared = listening_here(&[]);
    (shared.client, shared.client_started) = (None, None);

    let refused = shared
        .recall(&json!({"sessions": [seeks("s-a")]}))
        .await
        .expect_err("nothing names who asks");
    assert_eq!(
        refused,
        "nothing names the process that asks, so it can't recall what sessions wrote: only \
         the person's own login does"
    );
}
