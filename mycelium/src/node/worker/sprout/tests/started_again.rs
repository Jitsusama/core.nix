//! What a hosted session's sprout keeps of its asking where its
//! node can't count every join of its conversation. A node counts
//! the joins said at its own socket, and one it was never told of,
//! or was told of before it began, it can't count: a view begun
//! under a build from before joins said their own, and one told
//! the node before this one that has not told this one yet. A
//! second join that came and went meanwhile left `joined` 0 and
//! since when over a view that stood. So the node keeps each join
//! told it in a file, by the process that told it, and of a
//! conversation a join it can't count may stand on it says how
//! many stand only while one it knows of does, and never that none
//! does. Held to Linux, as every case that reads a start kept at
//! the node's own socket.

use super::hosted::{
    asks_as_its_hosts, hosted_here, joins, once_a_join_left, once_its_join_left, said_hosted,
};
use super::typed::{Running, at_its_own_socket_given, kept_of, sprout_here};
use super::*;

/// A process that told a node before this one of a join, and is not
/// this one.
const ANOTHER: i32 = crate::stand_in::pid(7300);

/// What the session says was typed.
pub(super) fn said_typed() -> Value {
    json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64, "changes": ["harbour#12"]})
}

/// Where the node at `socket` keeps the joins told it.
fn kept_at(socket: &Path) -> PathBuf {
    socket.with_file_name("joins-work.json")
}

/// A join of `conversation` of the one host here, as the file keeps
/// one `process` told.
fn told_by(conversation: &str, process: impl Into<Value>) -> Value {
    json!({"host": "work-attended", "conversation": conversation, "process": process.into()})
}

/// This machine's boot, as the node reads it.
pub(super) fn this_boot() -> Value {
    json!(crate::store::folders::boot_id().expect("a Linux machine tells its boot"))
}

/// Writes `kept` where a node before the one to run at `socket`
/// kept the joins told it, in a folder this account's alone, as a
/// node holds its socket's to be.
pub(super) fn kept_before(socket: &Path, kept: &str) {
    use std::os::unix::fs::DirBuilderExt as _;
    let folder = socket.parent().expect("its folder");
    let mut made = fs::DirBuilder::new();
    (made.recursive(true).mode(0o700).create(folder)).expect("its folder is made");
    fs::write(kept_at(socket), kept).expect("what was kept is written");
}

/// What the node at `socket` keeps of the joins told it, as its
/// file says now.
pub(super) fn kept_now(socket: &Path) -> Value {
    let kept = fs::read(kept_at(socket)).expect("the node keeps the joins told it in a file");
    serde_json::from_slice(&kept).expect("what it keeps is JSON")
}

/// A node as [`super::typed::at_its_own_socket`] runs one, keeping
/// what it keeps across its starts beside `socket` or, where
/// `keeps` names another place, there.
pub(super) async fn keeping(
    dir: &Path,
    socket: &Path,
    store: &Memory,
    keeps: Option<&Path>,
) -> Running {
    let (mut node_given, _given) = sprouting(dir, socket, None);
    node_given.carries = keeps.unwrap_or(socket).with_file_name("carries.jsonl");
    at_its_own_socket_given(dir, socket, store, node_given).await
}

// A join told the node before this one tells this one only after
// its own wait, and until it has, this node holds no join of its
// conversation. A second join that comes and goes in that time is
// the last this node knows of, and not the last: a node that kept
// its leaving said `joined` 0 and since when over a view that
// stands. The node before kept the first by its process, so this
// one owes it: it counts the second while it stands, and once it
// has left says nothing of how that conversation stood.
#[tokio::test]
async fn a_node_started_again_never_says_none_stands_over_a_join_not_told_it_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let before = json!({"boot": this_boot(), "untold": [],
                        "told": [told_by("c-01h1", ANOTHER)]});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(
        line["asked"],
        Value::Null,
        "a join told the node before has not told this one, so none standing is not said: {line}"
    );
    let owed = "joins of conversations a pi host here holds, 1 in all, were told the node \
                before this one and not this one yet: of each such conversation it says how \
                many joins stand only while one told it does, and never that none does, \
                until every join owed of it was told again by its process or that \
                conversation ends";
    assert_eq!(
        crate::lines::said_holding("were told the node before this one"),
        [owed],
        "the log says once, as the node begins, what it owes"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Once the process that told the node before tells this one, its
// join is owed no longer, and the conversation is counted as any:
// the last join leaving leaves `joined` 0 and since when. A node
// that never let go of what it owed would say nothing of a
// conversation for as long as it stood.
#[tokio::test]
async fn a_node_started_again_counts_a_conversation_once_each_join_owed_told_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let before = json!({"boot": this_boot(), "untold": [],
                        "told": [told_by("c-01h1", std::process::id())]});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    let asked = &line["asked"];
    assert_eq!(
        asked["joined"], 0,
        "the join owed told it, and left: {line}"
    );
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "since when none stood, a time: {line}"
    );
    assert_eq!(
        kept_now(&socket)["told"],
        json!([]),
        "and the file keeps it as owed no longer"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// No join outlasts the machine's start, so what a node kept in
// another boot says nothing of this one: a node that owed those
// joins would never count their conversations again.
#[tokio::test]
async fn a_node_owes_no_join_kept_in_another_boot() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let before = json!({"boot": "another-boot", "untold": [{"host": "work-attended",
                        "conversation": "c-01h1"}], "told": [told_by("c-01h1", ANOTHER)]});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(line["asked"]["joined"], 0, "counted as any: {line}");
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["boot"], &kept["untold"], &kept["told"]),
        (&this_boot(), &json!([]), &json!([])),
        "and the file is written anew, of this boot"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A node started over joins that never tell again keeps each as
// owed, so nodes started so time after time would owe ever more.
// A node owes as many as one keeps: where those before it kept
// more it owes none, and takes each conversation they name for
// untold until it ends, which holds what it keeps to the
// conversations that stand.
#[tokio::test]
async fn a_node_owes_as_many_joins_as_one_keeps_and_takes_more_for_untold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let told: Vec<Value> = (0..=256)
        .map(|nth| told_by("c-01h1", crate::stand_in::pid(7300 + nth)))
        .collect();
    let before = json!({"boot": this_boot(), "untold": [], "told": told});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(
        line["asked"],
        Value::Null,
        "a join the nodes before kept may stand on it still, so none standing is not said: {line}"
    );
    let untold = json!([{"host": "work-attended", "conversation": "c-01h1"}]);
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["untold"], &kept["told"]),
        (&untold, &json!([])),
        "it owes none of the 257 and keeps their one conversation as untold"
    );
    let past = "the nodes before this one kept 257 joins of conversations a pi host here holds \
                as told them, more than the 256 a node owes: it owes none of them, and of each \
                conversation they name it says how many joins stand only while one told it \
                does, and never that none does, until that conversation ends";
    assert_eq!(
        crate::lines::said_holding("more than the 256 a node owes"),
        [past],
        "the log says once, as the node begins, that it owes none and why"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A view begun under a build from before joins said their own says
// nothing for as long as it runs, and it can only be of a
// conversation that stood as the first node that keeps the joins
// told it began. That node finds no file, so it takes each
// conversation a host here holds then for untold, and keeps them
// so: a join of one that comes and goes leaves nothing said of how
// it stood.
#[tokio::test]
async fn the_first_node_to_keep_joins_never_says_none_stands_of_a_conversation_held_before_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    said_hosted(dir.path(), &store);
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    crate::node::tests::listed_as(socket.clone(), "01h1", |_| true).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(
        line["asked"],
        Value::Null,
        "a view from before joins said their own may stand on it: {line}"
    );
    let untold = json!([{"host": "work-attended", "conversation": "c-01h1"}]);
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["boot"], &kept["untold"], &kept["told"]),
        (&this_boot(), &untold, &json!([])),
        "it keeps the conversation as untold, in this boot, for the nodes after it"
    );
    let found = format!(
        "{} isn't there, so this node takes it that none before it kept the joins told it: \
         of every conversation a pi host here holds now, 1 in all, it says how many joins \
         stand only while one told it does, and never that none does, until that \
         conversation ends",
        kept_at(&socket).display()
    );
    assert_eq!(
        crate::lines::said_holding("none before it kept the joins told it"),
        [found],
        "the log says once what it takes for untold, and why"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A file that can't be read is taken as one not there, and the log
// says which it was: a node that read it as keeping nothing would
// count a conversation a view from before may stand on.
#[tokio::test]
async fn a_node_takes_what_it_cant_read_of_the_joins_kept_as_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    kept_before(&socket, "{\"boot\": ");
    said_hosted(dir.path(), &store);
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    crate::node::tests::listed_as(socket.clone(), "01h1", |_| true).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(
        line["asked"],
        Value::Null,
        "untold, as where none is: {line}"
    );
    let said = crate::lines::said_holding("none before it kept the joins told it");
    let opens = format!("{} can't be read (", kept_at(&socket).display());
    let ends = "), so this node takes it that none before it kept the joins told it: of every \
                conversation a pi host here holds now, 1 in all, it says how many joins stand \
                only while one told it does, and never that none does, until that \
                conversation ends";
    assert!(
        matches!(said.as_slice(), [one] if one.starts_with(&opens) && one.ends_with(ends)),
        "the log says once that it couldn't be read, and what follows: {said:?}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Each join of a conversation hosted here is kept by the process
// that told it before the node answers it, and let go as it
// leaves, so the file says at each moment which joins the node
// after this one owes. A join kept only once it was answered could
// stand, answered, with a node that stopped between the two.
#[tokio::test]
async fn a_join_of_a_hosted_conversation_is_kept_by_its_process_until_it_leaves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let viewing = joins(dir.path(), &socket, "c-01h1").await;
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["boot"], &kept["untold"], &kept["told"]),
        (
            &this_boot(),
            &json!([]),
            &json!([told_by("c-01h1", std::process::id())])
        ),
        "as it is answered, its join is kept by its process"
    );
    drop(viewing);
    let at = socket.as_path();
    once_a_join_left("its join was never let go in the file", |_| async move {
        let kept = kept_now(at);
        if kept["told"] == json!([]) {
            return Ok(());
        }
        tokio::task::yield_now().await;
        Err(kept.to_string())
    })
    .await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A join ends with its conversation, so what the node can't count
// of one no presence here says a host holds is let go, as a
// session's sprout is read: a node that kept those would hold a
// conversation's name for as long as its machine ran, and owe a
// join nothing can tell it again.
#[tokio::test]
async fn a_node_lets_go_of_what_it_cant_count_of_a_conversation_that_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let ended = json!({"host": "work-attended", "conversation": "c-ended"});
    let before = json!({"boot": this_boot(), "untold": [ended],
                        "told": [told_by("c-gone", ANOTHER), told_by("c-01h1", ANOTHER)]});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    asks_as_its_hosts(dir.path());
    let line = kept_of(
        &socket,
        sprout_here(dir.path(), "harbour#12", &said_typed()),
    )
    .await;

    assert_eq!(line["asked"], Value::Null, "its own is owed still: {line}");
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["untold"], &kept["told"]),
        (&json!([]), &json!([told_by("c-01h1", ANOTHER)])),
        "only what is owed of the conversation that stands is kept"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Where the file can't be written the node leaves none, so the
// node after this one finds none and takes each conversation
// standing then for untold, and the log says so once, however many
// joins come: a node that left a file it could no longer write
// would have the next read joins in it that had left. Until a join
// is told it the node holds nothing the file would say, and says
// nothing of where it would keep it. The place is below a file, so
// nothing else the node keeps beside it makes a folder there.
#[tokio::test]
async fn a_node_that_cant_keep_the_joins_told_it_says_so_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    fs::write(dir.path().join("no-folder"), "").expect("a file where a folder would be");
    let nowhere = dir.path().join("no-folder").join("work.sock");
    let (stop, node) = keeping(dir.path(), &socket, &store, Some(&nowhere)).await;
    hosted_here(dir.path(), &socket, &store).await;
    let cant_keep = "the joins told this node of the conversations";
    assert_eq!(
        crate::lines::said_holding(cant_keep),
        [""; 0],
        "a node told no join yet said it can't keep them"
    );

    let first = joins(dir.path(), &socket, "c-01h1").await;
    let second = joins(dir.path(), &socket, "c-01h1").await;

    let said = crate::lines::said_holding(cant_keep);
    let opens = format!(
        "the joins told this node of the conversations a pi host here holds can't be kept ({}: ",
        kept_at(&nowhere).display()
    );
    let ends = "); no such record is left, so a node started here after this one counts none \
                of the conversations standing as it begins until each ends";
    assert!(
        matches!(said.as_slice(), [one] if one.starts_with(&opens) && one.ends_with(ends)),
        "the log says once that it can't be kept, and what follows: {said:?}"
    );
    drop((first, second));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
