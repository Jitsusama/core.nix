//! A hold a refused presence ends: once the store reads the session as
//! another's, the node's holding of it goes with the store's, and the
//! connection's next presence is judged as a first one. And a
//! presence refused for its session's word, which holds nothing.

use serde_json::{Value, json};

use super::super::super::tests::alone_with;
use super::{Client, message, own_uid, presence, worker_beside};
use crate::store::Store;
use crate::store::memory::Memory;

// Refused a presence because the session's file said it was another's,
// a connection went on holding the session, and speaking as it, though
// the store no longer stood in for it: the node's holding and the
// store's had parted. The refusal ends the hold, as the connection's
// close would, and its next presence is judged as a first one.
#[tokio::test]
async fn a_presence_refused_as_anothers_ends_the_hold_until_its_next_is_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let mut said_so_far = 0;
        let mut send = |present: &mut Client| {
            said_so_far += 1;
            let now = jiff::Timestamp::now().as_millisecond() + said_so_far;
            present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}))
        };
        assert!(send(&mut present)["Ok"].is_object(), "it speaks while held");

        // Our round on the change (F23, F25): only the arm that ends the
        // hold was run, and a folder the account may not write refuses
        // as a session another holds does. A refusal that says nothing
        // of whose the session is leaves it held: facts that don't read,
        // a write that fails, and another session it may not be.
        let unkept = |refused: Value| {
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("isn't kept")),
                "{refused}"
            );
        };
        let mut unread = presence("01b2", "7WRKR1");
        unread["state"] = json!(7);
        unkept(present.ask(&json!({"Presence": {"presence": unread}})));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "a presence whose facts don't read ended its hold"
        );
        held.refuse_own_presence(std::io::ErrorKind::PermissionDenied);
        unkept(present.ask(&said));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "a presence the store couldn't write ended its hold"
        );
        let woken = json!({"session": "01c3", "addresses": ["7WRKR3"], "hosted": {}});
        held.start_here("01c3", woken, false);
        unkept(present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR3")}})));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "refused another session, it lost the one it holds"
        );

        // Another process's file stands over the session.
        let mut anothers = presence("01b2", "7WRKR1");
        anothers["owner"] = json!({"pid": 1});
        held.start_here("01b2", anothers.clone(), true);
        let refused = present.ask(&said);
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("isn't kept")),
            "{refused}"
        );
        let unheld = send(&mut present);
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "a session refused as another's still speaks: {unheld}"
        );
        let again = present.ask(&said);
        assert!(
            again["Err"]
                .as_str()
                .is_some_and(|why| why.contains("living or parked")),
            "its next is judged as a first one while the file stands: {again}"
        );

        // The other's file stands for none now, so its next is taken.
        held.start_here("01b2", anothers, false);
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        assert!(send(&mut present)["Ok"].is_object(), "it speaks once held");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A session that lists no name that is an address goes by its id,
// and the door held that id only to what a file's name may be, `@`
// among it (a row of the security seat's, 9 December 2026). So a
// presence whose session read as a source's name, as a receptor's
// cell and a node's own name do, was held.
#[tokio::test]
async fn a_presence_whose_session_reads_as_a_sources_name_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        // A connection whose first presence is refused is ended, so
        // each is said on one of its own.
        for session in ["kelp@kestrel", "@kelp"] {
            let said = json!({"Presence": {"presence": presence(session, "7WRKR1")}});
            let refused = Client::connect(&worker).ask(&said);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("a source's name")),
                "{session}: {refused}"
            );
        }
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(
            Client::connect(&worker).ask(&said),
            json!({"Ok": "Present"}),
            "a session's own id is held as before"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Only an id that holds `@` reached those words (our round 000064
// F2, F7, F11, F16): one that opens `receptor:` or holds a letter
// outside ASCII was refused a line earlier as no file's name, in
// words that told the caller an `@` would do.
#[tokio::test]
async fn an_id_that_opens_as_a_receptor_or_leaves_ascii_is_refused_as_a_sources_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        for session in ["receptor:kelp", "Receptor:kelp", "k\u{e9}lp"] {
            let said = json!({"Presence": {"presence": presence(session, "7WRKR1")}});
            let refused = Client::connect(&worker).ask(&said);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("a source's name")),
                "{session}: {refused}"
            );
        }
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The refusal comes before anything is taken (the same round, F4,
// F6, F13, F19), which no test said of a connection that holds a
// session already: it keeps that session and speaks as it.
#[tokio::test]
async fn a_held_connection_refused_a_sources_name_keeps_the_session_it_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        // Under another address, so the message below, from 7WRKR1,
        // is taken only of the session held before (our round
        // 000065 F1, F5, F8, F11).
        let other = json!({"Presence": {"presence": presence("kelp@kestrel", "8WRKR2")}});
        let refused = present.ask(&other);
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("a source's name")),
            "{refused}"
        );
        let now = jiff::Timestamp::now().as_millisecond();
        let sent = present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}));
        assert!(
            sent["Ok"].is_object(),
            "it speaks as the session it held: {sent}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The file-name check runs second now, and no test through the door
// said it still refuses (the same round, F2, F6, F13): a word that
// is no source's name and no file's name, a path among them.
#[tokio::test]
async fn a_session_that_is_no_files_name_is_still_refused_at_the_door() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        for session in ["../kelp", "kelp reef", ""] {
            let said = json!({"Presence": {"presence": presence(session, "7WRKR1")}});
            let refused = Client::connect(&worker).ask(&said);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("is not a mesh name")),
                "{session:?}: {refused}"
            );
        }
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on the change (F24): under another machine's file the
// presence was refused by the name check, before the store was asked,
// so the hold stood and the connection went on speaking as a session
// the realm read as that machine's.
#[tokio::test]
async fn a_presence_refused_under_another_machines_file_ends_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let mut said_so_far = 0;
        let mut send = |present: &mut Client| {
            said_so_far += 1;
            let now = jiff::Timestamp::now().as_millisecond() + said_so_far;
            present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}))
        };
        assert!(send(&mut present)["Ok"].is_object(), "it speaks while held");

        // Another machine's file stands over the session, as a link
        // running apart from the node writes one.
        held.start_elsewhere("01b2", "tern", presence("01b2", "7WRKR1"));
        let refused = present.ask(&said);
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("living or parked")),
            "{refused}"
        );
        let unheld = send(&mut present);
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "a session that reads as another machine's still speaks: {unheld}"
        );

        // That machine's is let go, so its next is taken.
        held.remove_presence("01b2", "tern").expect("let go");
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        assert!(send(&mut present)["Ok"].is_object(), "it speaks once held");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
