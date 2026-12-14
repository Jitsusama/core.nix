//! What a sprout's line keeps of its asker's word that the person
//! is behind it: kept beside how the asking hold stood, as the node
//! counted it, only from a process the asking session's pi started
//! itself, at a worker socket and at the node's own; and what the
//! node's log says where it keeps none of it.

use super::typed::{DROPPED, UNCOUNTED, asks_as, its_harness, line_of, stands};
#[cfg(target_os = "linux")]
use super::typed::{at_its_own_socket, kept_of};
use super::*;

/// What the node's log says, after naming the asker, of that word
/// said by a process it can't tell is its session's harness.
const BEHIND_DROPPED: &str = "said that the person is behind it, and none of it is kept: the \
                              node can't tell the asking process is one its pi started \
                              itself that may still gain privileges, which it can tell of \
                              no fenced command, and of no process where the kernel doesn't \
                              say; its sprout goes on as one that said nothing of who is \
                              behind it";

/// What it says, after naming the asker, of that word and what was
/// typed, said together by such a process.
const BOTH_DROPPED: &str = "said what was typed and that the person is behind it, and none \
                            of it is kept: the node can't tell the asking process is one \
                            its pi started itself that may still gain privileges, which it \
                            can tell of no fenced command, and of no process where the \
                            kernel doesn't say; its sprout goes on as one that said neither";

/// What a line that keeps nothing of how a hold stood says after it
/// of that word.
const NOR_BEHIND: &str = ", nor of its word that the person is behind it";

/// What such a line says after it of that word and what was typed.
const NOR_BOTH: &str =
    ", nor of what it said was typed or of its word that the person is behind it";

/// The status the kernel keeps of a process barred from gaining
/// privileges, as each command a session fences is.
fn fenced() -> String {
    format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t1\n")
}

/// How many of `logged` are `line`.
fn times(logged: &[String], line: &str) -> usize {
    logged.iter().filter(|said| *said == line).count()
}

/// A node alone in a folder of its own, with the session `01b2`
/// present in its hold through the worker socket.
struct Alone {
    /// The folder it keeps everything in.
    dir: tempfile::TempDir,
    /// The node's own socket.
    socket: PathBuf,
    /// Its worker socket.
    worker: PathBuf,
    /// The session's presence, held while it stays.
    present: Client,
    /// What stops the node.
    stop: tokio::sync::oneshot::Sender<()>,
    /// The node's task.
    node: tokio::task::JoinHandle<io::Result<()>>,
}

impl Alone {
    /// Begins one whose hold counts `joined` terminals, or whose
    /// holder is from before the count where none is said.
    async fn with(joined: Option<u32>) -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("mycelium").join("work.sock");
        let worker = dir.path().join("worker").join("socket");
        let (given, _) = sprouting(dir.path(), &socket, None);
        if let Some(joined) = joined {
            stands(dir.path(), joined, None);
        }
        let (stop, node) = alone_with(&Memory::default(), &socket, given);
        let present = present_in_its_hold(&worker, &socket).await;
        Self {
            dir,
            socket,
            worker,
            present,
            stop,
            node,
        }
    }

    /// Ends it, the session leaving first.
    async fn ends(self) {
        drop(self.present);
        let _ = self.stop.send(());
        let ended = self.node.await.expect("the node's task");
        ended.expect("the node ends");
    }
}

// The person's word, 14 December 2026: a session he was behind
// started another to publish a review he asked for, and that one was
// held from it, since a start a cell makes carried nothing of who
// was behind its asker. The node keeps that session's word with the
// start, beside its own count of the asking hold's terminals, for
// the session it starts to weigh.
#[tokio::test]
async fn a_sprouts_line_keeps_its_askers_word_that_the_person_is_behind_it() {
    let alone = Alone::with(Some(1)).await;
    let (dir, socket, worker) = (alone.dir.path(), &alone.socket, &alone.worker);
    asks_as(dir, &its_harness());

    let said = json!({"Sprout": {"words": ["Publish the review"], "behind": true}});
    let line = line_of(socket, &asks(worker, said).await);
    let asked = &line["asked"];
    assert_eq!(
        asked.get("behind"),
        Some(&json!(true)),
        "its asker's word is kept: {line}"
    );
    assert_eq!(asked["joined"], 1, "beside the node's own count: {line}");
    assert_eq!(
        asked.get("typed"),
        None,
        "and it said nothing typed: {line}"
    );

    // One that says no, or nothing, keeps no such word and starts.
    for unsaid in [
        json!({"words": ["Read on"], "behind": false}),
        json!({"words": ["Read on"]}),
    ] {
        let line = line_of(socket, &asks(worker, json!({"Sprout": unsaid})).await);
        assert_eq!(
            line["asked"].get("behind"),
            None,
            "no word said, none kept: {line}"
        );
        assert_eq!(
            line["asked"]["joined"], 1,
            "its hold's count stands: {line}"
        );
    }
    alone.ends().await;
}

// A command a session fenced reaches the socket as its harness
// does, and a model writes its commands, so the word is kept only
// of a process that session's pi started itself and fenced in
// nothing, as what was typed is: of any other the sprout starts
// with the word dropped, and the log says which words went.
#[tokio::test]
async fn a_sprout_keeps_that_word_only_from_a_process_its_pi_started_unfenced() {
    let alone = Alone::with(Some(1)).await;
    let (dir, socket, worker) = (alone.dir.path(), &alone.socket, &alone.worker);
    let said = json!({"Sprout": {"words": ["Publish the review"], "behind": true}});
    let dropped = format!("7WRKR1 in 5e551011 {BEHIND_DROPPED}");
    for (how, status) in not_its_harness() {
        asks_as(dir, &status);
        let before = crate::lines::said().len();
        let kept = line_of(socket, &asks(worker, said.clone()).await);
        let logged = crate::lines::said().split_off(before);
        assert_eq!(kept["asked"].get("behind"), None, "one {how}: {kept}");
        assert_eq!(
            kept["asked"]["joined"], 1,
            "of one {how}, its hold's count stands: {kept}"
        );
        assert_eq!(
            times(&logged, &dropped),
            1,
            "said once of one {how}: {logged:?}"
        );
    }

    // Said beside what was typed, both go, in one line that names
    // both.
    let typed = json!({"line": "7e".repeat(32), "at": 1, "changes": ["harbour#12"]});
    let both = json!({"Sprout": {"words": ["Publish it"], "typed": typed, "behind": true}});
    asks_as(dir, &fenced());
    let before = crate::lines::said().len();
    let kept = line_of(socket, &asks(worker, both.clone()).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(
        (kept["asked"].get("behind"), kept["asked"].get("typed")),
        (None, None),
        "a fenced one keeps neither: {kept}"
    );
    let neither = format!("7WRKR1 in 5e551011 {BOTH_DROPPED}");
    assert_eq!(
        times(&logged, &neither),
        1,
        "said once, of both: {logged:?}"
    );
    for one_alone in [&dropped, &format!("7WRKR1 in 5e551011 {DROPPED}")] {
        assert_eq!(
            times(&logged, one_alone),
            0,
            "and no line of either alone: {logged:?}"
        );
    }

    asks_as(dir, &its_harness());
    let before = crate::lines::said().len();
    let kept = line_of(socket, &asks(worker, both).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(
        kept["asked"].get("behind"),
        Some(&json!(true)),
        "its pi's own: {kept}"
    );
    assert_eq!(
        kept["asked"].get("typed"),
        Some(&typed),
        "beside what it said was typed: {kept}"
    );
    assert_eq!(
        times(&logged, &dropped) + times(&logged, &neither),
        0,
        "and nothing is said dropped: {logged:?}"
    );
    alone.ends().await;
}

// The word is kept only beside the node's count of the asking
// hold's terminals. Of a hold whose holder is from before the count
// nothing is kept, and the line that says so names the word that
// went with it.
#[tokio::test]
async fn a_sprout_from_a_hold_that_counts_no_terminals_keeps_nothing_of_that_word_and_says_so() {
    let alone = Alone::with(None).await;
    let (dir, socket, worker) = (alone.dir.path(), &alone.socket, &alone.worker);
    asks_as(dir, &its_harness());

    let before = crate::lines::said().len();
    let said = json!({"Sprout": {"words": ["Publish the review"], "behind": true}});
    let line = line_of(socket, &asks(worker, said).await);
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let uncounted = format!("7WRKR1 in 5e551011 {UNCOUNTED}{NOR_BEHIND}");
    assert_eq!(
        times(&logged, &uncounted),
        1,
        "said once, naming the word that went: {logged:?}"
    );

    // Said beside what was typed, the line names both as gone.
    let typed = json!({"line": "7e".repeat(32), "at": 1, "changes": ["harbour#12"]});
    let both = json!({"Sprout": {"words": ["Publish it"], "typed": typed, "behind": true}});
    let before = crate::lines::said().len();
    let line = line_of(socket, &asks(worker, both).await);
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "no count, neither word: {line}");
    let neither = format!("7WRKR1 in 5e551011 {UNCOUNTED}{NOR_BOTH}");
    assert_eq!(
        (times(&logged, &neither), times(&logged, &uncounted)),
        (1, 0),
        "said once, naming both words that went: {logged:?}"
    );
    alone.ends().await;
}

// Every session on the person's own machine asks its node's own
// socket, so the word is kept there on the same terms: beside the
// node's count where the asker is its session's harness, and
// dropped, the log told, of a hold nothing counts and of a fenced
// command. Held to Linux: off it a node reads no asker's view of the
// disk, so an agent's sprout at this socket is refused always and no
// start is kept to read.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_that_word_on_the_same_terms() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    let harbour = dir.path().join("harbour");
    let sprout = |change: &str| {
        json!({"Sprout": {"words": ["publish", change], "folder": harbour, "on": "skiff",
                          "behind": true}})
    };
    let who = "the asker in 5e551011, at the node's own socket,";

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout("harbour#12")).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let uncounted = format!("{who} {UNCOUNTED}{NOR_BEHIND}");
    assert_eq!(
        times(&logged, &uncounted),
        1,
        "said once of a hold nothing counts: {logged:?}"
    );

    stands(dir.path(), 1, None);
    asks_as(dir.path(), &fenced());
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout("harbour#13")).await;
    let logged = crate::lines::said().split_off(before);
    assert_eq!(line["asked"].get("behind"), None, "a fenced one: {line}");
    assert_eq!(
        line["asked"]["joined"], 1,
        "its hold's count stands: {line}"
    );
    let dropped = format!("{who} {BEHIND_DROPPED}");
    assert_eq!(
        times(&logged, &dropped),
        1,
        "said once of a fenced one: {logged:?}"
    );

    asks_as(dir.path(), &its_harness());
    let line = kept_of(&socket, sprout("harbour#14")).await;
    let asked = &line["asked"];
    assert_eq!(
        asked["by"],
        json!({"cell": "7WRKR1"}),
        "counted to its cell: {line}"
    );
    assert_eq!(
        asked.get("behind"),
        Some(&json!(true)),
        "its harness's word is kept: {line}"
    );
    assert_eq!(asked["joined"], 1, "beside the node's own count: {line}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
