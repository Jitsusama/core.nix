//! The leases a worker's session holds, said to the node on the
//! connection that holds its presence: the node writes the session's
//! holding, which the session's account may not, as this machine's
//! own, and lets it go with the presence.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Client, alone_with, own_uid, presence, worker_beside};
use crate::store::Store;
use crate::store::folders::Folders;
use crate::store::memory::Memory;

/// A change lease on `subject`, as the mesh writes one.
fn lease(subject: &str) -> Value {
    json!({
        "kind": "change",
        "subject": subject,
        "checkout": "/work/mycelium",
        "since": "2026-12-05T05:00:00Z",
        "until": "2026-12-05T06:00:00Z",
    })
}

/// The holding `store` keeps for `session`, if any.
fn held_for(store: &impl Store, session: &str) -> Option<Value> {
    let mut holdings = store.holdings().into_iter();
    holdings.find(|holding| holding["session"] == session)
}

/// Waits until `came`, failing as `what` where it never does.
fn comes(what: &str, came: impl Fn() -> bool) {
    let began = Instant::now();
    while !came() {
        assert!(began.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn leases(said: &[Value]) -> Value {
    json!({"Leases": {"leases": said}})
}

// A room's session runs as an account that may not write the mesh's
// folders, yet its harness wrote `leases/SESSION.json` there, which
// the node reads and carries: the last file of the session's that
// kept the store open to it (the owner's ruling of 5 December 2026).
// The session now says its leases on the connection that holds its
// presence and the node writes the holding, as this machine's own,
// and lets it go with the presence. A connection that says none
// leaves a holding as it stands, since an older harness writes its
// own.
#[tokio::test]
async fn a_workers_leases_are_kept_as_its_own_and_go_with_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let standing = json!({"session": "01c3", "leases": [lease("mycelium:flake.nix")]});
    store.hold_here("01c3", standing.clone());
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let taken = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(taken, json!({"Ok": "Present"}));
        let said = [lease("mycelium:src/a.rs"), lease("mycelium:src/b.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        assert_eq!(
            held_for(&held, "01b2"),
            Some(json!({"session": "01b2", "leases": said})),
            "the session's own holding, naming no machine, as its harness wrote it"
        );
        let carried = held.carried_leases();
        assert_eq!(
            carried.get("01b2").map(Vec::len),
            Some(2),
            "so a link carries them as this machine's: {carried:?}"
        );

        // Said again, they are the whole of what it holds.
        assert_eq!(present.ask(&leases(&said[1..])), json!({"Ok": "Leased"}));
        let kept = held_for(&held, "01b2").expect("its holding is kept");
        assert_eq!(kept["leases"], json!(said[1..]), "the list said last");
        // A presence said again says nothing of leases, so they stand.
        let again = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(again, json!({"Ok": "Present"}));
        assert!(held_for(&held, "01b2").is_some(), "they stand");
        // None left empties it.
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held_for(&held, "01b2"), None, "an empty list lets it go");

        // And it goes with the presence, as the connection closes.
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        drop(present);
        comes("the holding was never let go", || {
            held_for(&held, "01b2").is_none()
        });
        let gone = held.presences();
        assert!(
            !gone.iter().any(|kept| kept.session == "01b2"),
            "with its presence"
        );

        // One that says no leases leaves what stands for its session.
        let mut older = Client::connect(&worker);
        let taken = older.ask(&json!({"Presence": {"presence": presence("01c3", "8WRKR2")}}));
        assert_eq!(taken, json!({"Ok": "Present"}));
        drop(older);
        comes("its presence was never let go", || {
            !held.presences().iter().any(|kept| kept.session == "01c3")
        });
        assert_eq!(
            held_for(&held, "01c3"),
            Some(standing),
            "a holding the node didn't write stays as it stood"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A session writes what it likes, so what it may say is bounded, and
// one refused leaves what was kept: at most 256 leases, each an
// object of at most 4096 bytes as JSON. Leases open no connection,
// since they are the leases of the session a connection holds.
#[tokio::test]
async fn leases_past_their_bounds_are_refused_whole_and_none_opens_a_connection() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut first = Client::connect(&worker);
        let refused = first.ask(&leases(&[lease("mycelium:src/a.rs")]));
        assert!(
            (refused["Err"].as_str())
                .is_some_and(|why| why.contains("opens with a presence or a watch")),
            "leases as a connection's first ask: {refused}"
        );
        assert!(held.holdings().is_empty(), "and nothing is kept of them");

        let mut present = Client::connect(&worker);
        let taken = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(taken, json!({"Ok": "Present"}));
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        let most: Vec<Value> = (0..256).map(|n| lease(&format!("mycelium:{n}"))).collect();
        let mut many = most.clone();
        many.push(lease("mycelium:one-more"));
        let long = lease(&"s".repeat(4096));
        for (asked, why) in [
            (leases(&many), "at most 256 leases"),
            (leases(&[json!("mycelium:src/a.rs")]), "is an object"),
            (leases(&[said[0].clone(), json!(7)]), "is an object"),
            (leases(&[long]), "at most 4096 bytes"),
            (
                json!({"Leases": {"leases": {"kind": "change"}}}),
                "not an ask",
            ),
            (json!({"Leases": {}}), "not an ask"),
        ] {
            let refused = present.ask(&asked);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|said| said.contains(why)),
                "{why}: {refused}"
            );
            let kept = held_for(&held, "01b2").expect("what was kept stands");
            assert_eq!(kept["leases"], json!(said), "after {why}");
        }
        // The most it may say is kept.
        assert_eq!(present.ask(&leases(&most)), json!({"Ok": "Leased"}));
        let kept = held_for(&held, "01b2").expect("its holding is kept");
        assert_eq!(kept["leases"].as_array().map(Vec::len), Some(256));
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The same over the folders a node opens, where the holding is a
// file other sessions' harnesses read: it is written as a session
// of this machine writes its own, naming no machine, since every
// reader takes one that names a machine as carried from it and
// sends it no further. One carried from another machine under the
// session's id gives way to what the session says here, as its
// presence did, and is never let go for a list said empty.
#[tokio::test]
async fn the_node_writes_a_workers_holding_as_a_file_of_this_machines_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let mesh = dir.path().join("mesh");
    let store = Folders::open(&mesh, &dir.path().join("claims")).expect("the folders open");
    let file = mesh.join("leases").join("01b2.json");
    let read = {
        let file = file.clone();
        move || -> Option<Value> { serde_json::from_slice(&std::fs::read(&file).ok()?).ok() }
    };
    let carried = json!({"session": "01b2", "leases": [lease("core.nix:flake.nix")],
                         "machine": "kestrel"});
    std::fs::write(&file, carried.to_string()).expect("a holding kestrel carried here");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let taken = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(taken, json!({"Ok": "Present"}));
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(
            read(),
            Some(carried),
            "an empty list lets go no holding another machine carried here"
        );
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        assert_eq!(
            read(),
            Some(json!({"session": "01b2", "leases": said})),
            "the file, as a session here writes its own"
        );
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(read(), None, "an empty list takes its own file away");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        drop(present);
        comes("the file was never taken away", || read().is_none());
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
