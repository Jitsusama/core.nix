//! What a hosted session's sprout keeps of its asking once its node
//! refused a join of its conversation. A view asks its join once
//! and stands as long as it likes whatever it was answered: one
//! refused tells nothing more, so the node counts it never, and a
//! join that came and went before it left `joined` 0 and since when
//! over a view that stands. So the node keeps each conversation a
//! join it refused named as untold, and says nothing of how that
//! one stood, unless what asked was told an agent's, whose view is
//! nobody's. Any process that reaches the socket may name what it
//! likes, so those kept are bounded, and past the bound every
//! conversation hosted here is untold until the machine starts
//! again. Held to Linux, as every case that reads a start kept at
//! the node's own socket.

use super::hosted::{
    HOST, asked, asks_as_its_hosts, asks_join, asks_to_join, hosted_here, once_its_join_left,
    stand_in_place, window,
};
use super::started_again::{keeping, kept_before, kept_now, said_typed, this_boot};
use super::typed::{asks_as, kept_of, sprout_here};
use super::*;

/// A forebear of the process that asks which the stand-in for
/// `/proc` says nothing of.
const UNREAD: i32 = crate::stand_in::pid(7399);

/// What a join is answered that asks while nothing can be read of
/// one of its forebears.
const UNREAD_ASKS: &str = "{\"Err\":\"nothing could be read of the process that asks, so it can't \
                           say which window a join is in: only the person's own login does\"}";

/// Says the kernel's word of this process: one below a process the
/// machine tells nothing of, so neither the person's own login nor
/// told an agent's.
fn asks_as_none_can_tell(dir: &Path) {
    asks_as(dir, &format!("Name:\tmycelium\nPPid:\t{UNREAD}\n"));
}

/// A conversation of the one host here, as the file keeps one a
/// refused join named before any presence said a host holds it.
fn unheld(conversation: &str) -> Value {
    json!({"host": "work-attended", "conversation": conversation, "unheld": true})
}

/// What the log says as the node gives up keeping by name the
/// conversations refused joins named, the one refused then named
/// in `named` bytes beside `kept` kept.
fn kept_no_longer(named: usize, kept: usize) -> String {
    format!(
        "a join of a conversation a pi host here holds was refused, and the node can't keep \
         which, named in {named} bytes beside {kept} kept: it keeps 256 such conversations at \
         the most, each named in 512 bytes at the most. So of every conversation a pi host \
         here holds it says how many joins stand only while one told it does, and never that \
         none does, until this machine starts again"
    )
}

// A node keeps 256 joins at the most and refuses one past them in
// words. The view that asked stands anyway, and tells nothing more.
// Its conversation's last counted join had left before it, so the
// node said `joined` 0 and since when over a view that stood. It
// keeps the conversation as untold from the refusal now, and says
// nothing of how it stood.
#[tokio::test]
async fn a_node_never_says_none_stands_of_a_conversation_whose_join_it_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;
    assert_eq!(line["asked"]["joined"], 0, "counted as any: {line}");
    let elsewhere = stand_in_place(dir.path(), &socket, "tern", |nth| format!("c-{nth}")).await;

    let (viewing, answer) = asks_to_join(dir.path(), &socket, "skiff", "c-01h1").await;

    assert_eq!(
        answer, r#"{"Err":"this node keeps the windows of 256 joins at most, and 256 stand"}"#,
        "a join past the most is refused in words"
    );
    asks_as_its_hosts(dir.path());
    let line = kept_of(
        &socket,
        sprout_here(dir.path(), "harbour#900", &said_typed()),
    )
    .await;
    assert_eq!(
        line["asked"],
        Value::Null,
        "the view refused may stand and tells nothing more, so none standing is not said: {line}"
    );
    assert_eq!(
        kept_now(&socket)["untold"],
        json!([{"host": "work-attended", "conversation": "c-01h1"}]),
        "and the file keeps its conversation as untold, for the nodes after this one"
    );
    drop((viewing, elsewhere));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A conversation a refused join named before any presence said a
// host holds it is kept until one has and then none does: a view is
// free to come before its conversation's presence. A node that let
// go of each kept conversation no presence names would drop that one
// at its first look, and count the conversation once it was said.
#[tokio::test]
async fn a_conversation_refused_before_any_host_said_it_is_kept_until_one_has() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let before = json!({"boot": this_boot(), "told": [],
                        "untold": [unheld("c-01h1"), unheld("c-later")]});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;

    assert_eq!(
        line["asked"],
        Value::Null,
        "a view refused before its host said it may stand on it: {line}"
    );
    assert_eq!(
        kept_now(&socket)["untold"],
        json!([{"host": "work-attended", "conversation": "c-01h1"}, unheld("c-later")]),
        "the one a host holds now is kept as any untold, and the one none has said yet is kept"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Any process that reaches the node's socket may ask a join of a
// conversation it names and be refused, so what a node keeps by
// name of the conversations so named is bounded: past 256 of them
// it keeps that every conversation hosted here is untold, in the
// file too, and says so in the log once.
#[tokio::test]
async fn a_node_that_cant_keep_which_join_it_refused_takes_every_conversation_for_untold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let untold: Vec<Value> = (0..256).map(|nth| unheld(&format!("c-{nth}"))).collect();
    let before = json!({"boot": this_boot(), "told": [], "untold": untold});
    kept_before(&socket, &before.to_string());
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    asks_as_none_can_tell(dir.path());
    for _ in 0..2 {
        let (_, answer) = asks_join(&socket, "skiff", "c-01h1").await;
        assert_eq!(
            answer, UNREAD_ASKS,
            "refused, as nobody's the node can tell"
        );
    }

    assert_eq!(
        kept_now(&socket)["all"],
        true,
        "the file keeps that every conversation hosted here is untold"
    );
    assert_eq!(
        crate::lines::said_holding("can't keep which"),
        [kept_no_longer(13, 256)],
        "the log says once that it keeps which no longer, and until when"
    );
    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;
    assert_eq!(
        line["asked"],
        Value::Null,
        "the view refused may stand on any conversation here, so none standing is not said: {line}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A conversation is kept by its host's key and its id, which a
// refused join says in what words it likes. One named in 512 bytes
// is kept by name; one named in more is not, and every conversation
// hosted here is untold from then.
#[tokio::test]
async fn a_refused_join_named_in_more_bytes_than_a_node_keeps_leaves_every_conversation_untold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    asks_as_none_can_tell(dir.path());

    let (_, answer) = asks_join(&socket, "skiff", &"c".repeat(512)).await;
    assert_eq!(
        answer, UNREAD_ASKS,
        "refused, as nobody's the node can tell"
    );
    let kept = kept_now(&socket);
    assert_eq!(
        (&kept["untold"], &kept["all"]),
        (&json!([unheld(&"c".repeat(512))]), &Value::Null),
        "one named in 512 bytes is kept by name"
    );

    let (_, answer) = asks_join(&socket, "skiff", &"c".repeat(513)).await;
    assert_eq!(
        answer, UNREAD_ASKS,
        "refused, as nobody's the node can tell"
    );
    assert_eq!(
        kept_now(&socket)["all"],
        true,
        "one named in 513 is not, and the file keeps that every conversation here is untold"
    );
    assert_eq!(
        crate::lines::said_holding("can't keep which"),
        [kept_no_longer(513, 1)],
        "the log says once that it keeps which no longer, and until when"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A harness's own tool that asks a join is refused as an agent's,
// and an agent's view is nobody's: it leaves its conversation
// counted as it was. A node that kept every refusal would let any
// agent here stop a hosted session's node saying nobody views it.
#[tokio::test]
async fn a_join_refused_an_agent_leaves_its_conversation_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;
    assert_eq!(line["asked"]["joined"], 0, "counted as any: {line}");

    asks_as_its_hosts(dir.path());
    let (_, answer) = asks_join(&socket, "skiff", "c-01h1").await;

    assert_eq!(answer, an_agents(), "an agent's join is refused in words");
    let line = kept_of(
        &socket,
        sprout_here(dir.path(), "harbour#900", &said_typed()),
    )
    .await;
    assert_eq!(
        line["asked"]["joined"], 0,
        "and its conversation is counted still: {line}"
    );
    assert_eq!(
        kept_now(&socket)["untold"],
        json!([]),
        "and the file keeps nothing of it"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What a join is answered that the host's own tool asks.
fn an_agents() -> String {
    let refused = format!(
        "this asks from pi's process {HOST}, an agent's, so it can't say which window a join \
         is in: only the person's own login does"
    );
    json!({"Err": refused}).to_string()
}

// Who asks is judged before a join's words are. An agent's join
// whose words name no one conversation is told it is an agent's,
// the one refusal that ends it: told what its words lack first, it
// would mend them and be refused again.
#[tokio::test]
async fn an_agents_join_that_names_no_one_conversation_is_told_it_is_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    asks_as_its_hosts(dir.path());
    let nameless = json!({"Joined": {"on": "skiff", "window": window()}});
    let (_, answer) = asked(&socket, &nameless).await;

    assert_eq!(
        answer,
        an_agents(),
        "who asks is answered before what the words lack"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
