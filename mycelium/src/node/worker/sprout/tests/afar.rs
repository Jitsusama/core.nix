//! What a hosted session's sprout keeps of its asking while a view
//! of its conversation from another machine stands. Such a view
//! joins through the conversation's host, by the command the far
//! machine's link key runs here, and that command's join may say
//! where the view is from and whether the far machine said it is
//! the person's. One said the person's is counted as a join here
//! is. One none said whose may be an agent's, whose view is
//! nobody's, so the node can't judge it: while it stands the node
//! says no count of that conversation. A far machine's views are
//! bounded apart from this machine's own, so no key's views take
//! the place of the person's joins here. Held to Linux, as
//! every case that reads a start kept at the node's own socket.

use tokio::net::UnixStream;

use super::hosted::{
    asked, asks_as_its_hosts, hosted_here, joins, once_a_join_left, once_its_join_left, window,
};
use super::started_again::{keeping, kept_now, said_typed};
use super::typed::{asks_as, kept_of, sprout_here};
use super::*;

/// What a join the node keeps is answered.
const JOINED: &str = r#"{"Ok":"Joined"}"#;

/// What a join says of a view from `machine` that it said is the
/// person's.
fn persons_from(machine: &str) -> Value {
    json!({"machine": machine, "person": true})
}

/// A join of `c-01h1`, hosted on skiff, that says of its view what
/// `afar` does, asked of the node at `socket` by this process as
/// the person's own login's: its connection and the line the node
/// answered it.
async fn asks_from_afar(dir: &Path, socket: &Path, afar: &Value) -> (UnixStream, String) {
    asks_as(dir, "Name:\tmycelium\nPPid:\t1\n");
    let ask = json!({"Joined": {"on": "skiff", "host": "work-attended",
                                "conversation": "c-01h1", "window": window(), "afar": afar}});
    asked(socket, &ask).await
}

/// As many views from `machine`, each said the person's, as one
/// machine's key may have counted at once: their connections, each
/// answered that it is kept.
async fn full_from(dir: &Path, socket: &Path, machine: &str) -> Vec<UnixStream> {
    let mut standing = Vec::new();
    for _ in 0..64 {
        let (stream, answer) = asks_from_afar(dir, socket, &persons_from(machine)).await;
        assert_eq!(answer, JOINED, "a view within its key's bound is kept");
        standing.push(stream);
    }
    standing
}

/// What a hosted `01h1`'s sprout is kept as once its node says a
/// count of its conversation's joins again.
async fn once_counted_again(dir: &Path, socket: &Path) -> Value {
    let typed = &said_typed();
    once_a_join_left("the far view never left", |nth| async move {
        let change = format!("harbour#{}", 901 + nth);
        let line = kept_of(socket, sprout_here(dir, &change, typed)).await;
        if line["asked"] == Value::Null {
            return Err(line.to_string());
        }
        Ok(line)
    })
    .await
}

// A view from another machine whose key's words said nothing of
// whose it is, as a build from before they could leaves one, may be
// the person's or an agent's there. Counted, an agent's view read
// as somebody at the conversation; uncounted, the person's read as
// nobody. So while one stands the node says neither how many joins
// stand nor since when none did, and says a count again once it
// has left.
#[tokio::test]
async fn a_far_view_none_said_whose_leaves_no_count_said_while_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    let (line, _) = once_its_join_left(dir.path(), &socket, &said_typed()).await;
    assert_eq!(line["asked"]["joined"], 0, "counted as any: {line}");

    let unsaid = json!({"machine": "kestrel"});
    let (viewing, answer) = asks_from_afar(dir.path(), &socket, &unsaid).await;

    assert_eq!(answer, JOINED, "the view is kept");
    asks_as_its_hosts(dir.path());
    let sprout = sprout_here(dir.path(), "harbour#900", &said_typed());
    let line = kept_of(&socket, sprout).await;
    assert_eq!(
        line["asked"],
        Value::Null,
        "a view nobody said whose may be the person's or nobody's, so no count is said: {line}"
    );
    drop(viewing);
    let line = once_counted_again(dir.path(), &socket).await;
    assert_eq!(
        line["asked"]["joined"], 0,
        "and a count is said again once it has left: {line}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Any far machine's key may ask as many views as it likes, and a
// node keeps 256 joins. Counted among them, one machine's views
// took the place of the person's own joins here, and each
// join refused for it left its conversation untold. So a node
// counts 64 views at most that one machine's key asked, apart from
// this machine's own: the next from it is refused in words, and a
// view from another machine and a join here are kept all the same.
#[tokio::test]
async fn a_far_machines_views_are_bounded_apart_from_this_machines_own_joins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    let standing = full_from(dir.path(), &socket, "kestrel").await;

    let (past, answer) = asks_from_afar(dir.path(), &socket, &persons_from("kestrel")).await;

    let refused = format!(
        "this node counts 64 views at most that one machine's link key asked, and 64 asked \
         from kestrel stand. One more is counted once one of those ends; no call of \
         mycelium's ends one sooner: {}",
        crate::acts::TELLS
    );
    assert_eq!(
        answer,
        json!({"Err": refused}).to_string(),
        "a view past its key's bound is refused in words"
    );
    assert_eq!(
        kept_now(&socket)["untold"],
        json!([{"host": "work-attended", "conversation": "c-01h1"}]),
        "the view refused may stand, so its conversation is untold"
    );
    let (other, answer) = asks_from_afar(dir.path(), &socket, &persons_from("osprey")).await;
    assert_eq!(answer, JOINED, "another machine's view is kept");
    let own = joins(dir.path(), &socket, "c-01h1").await;
    drop((standing, past, other, own));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A join says the machine its view is from in its own words, so
// the machines so named are as many as whoever asks likes. A node
// counts 256 views in all that link keys asked, as many as the
// joins here it keeps, and refuses the next in words.
#[tokio::test]
async fn the_views_link_keys_asked_are_bounded_in_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;
    crate::open_files::raise_keeping_nothing()
        .expect("this process may open all the files it may have");
    let mut standing = Vec::new();
    for machine in ["kestrel", "osprey", "heron", "wren"] {
        standing.push(full_from(dir.path(), &socket, machine).await);
    }

    let (past, answer) = asks_from_afar(dir.path(), &socket, &persons_from("gull")).await;

    let refused = format!(
        "this node counts 256 views at most that link keys asked, and 256 stand. One more is \
         counted once one of those ends; no call of mycelium's ends one sooner: {}",
        crate::acts::TELLS
    );
    assert_eq!(
        answer,
        json!({"Err": refused}).to_string(),
        "a view past the bound of all is refused in words"
    );
    let own = joins(dir.path(), &socket, "c-01h1").await;
    drop((standing, past, own));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The machine a view is from is said by whatever asks the join, and
// the node says it back in a refusal. One shaped as no machine's
// name is refused, and is said back by no line.
#[tokio::test]
async fn a_far_view_from_what_is_shaped_as_no_machine_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let unshaped = persons_from("kestrel; id");
    let (_, answer) = asks_from_afar(dir.path(), &socket, &unshaped).await;

    let refused = format!(
        "the machine a join says its view is from is shaped as no machine's name, so the view \
         isn't counted. No call of a session's says one: {}",
        crate::acts::TELLS
    );
    assert_eq!(
        answer,
        json!({"Err": refused}).to_string(),
        "refused in words that say none of it back"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A view from another machine that its key's words said is the
// person's is somebody at the conversation, as a join on this
// machine is: it is counted while it stands.
#[tokio::test]
async fn a_far_view_said_the_persons_is_counted_while_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = keeping(dir.path(), &socket, &store, None).await;
    hosted_here(dir.path(), &socket, &store).await;

    let (viewing, answer) = asks_from_afar(dir.path(), &socket, &persons_from("kestrel")).await;

    assert_eq!(answer, JOINED, "the view is kept");
    asks_as_its_hosts(dir.path());
    let change = sprout_here(dir.path(), "harbour#900", &said_typed());
    let line = kept_of(&socket, change).await;
    assert_eq!(
        line["asked"]["joined"], 1,
        "the person's view from another machine is somebody there: {line}"
    );
    drop(viewing);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
