//! How a session stands, asked by its id through the worker socket:
//! the line the node's own socket takes, answered as that socket
//! answers it, to a process in no hold and on a connection that
//! holds a presence alike.

use serde_json::json;

use super::super::leases::comes;
use super::super::{Client, alone_with, own_uid, presence, worker_beside};
use crate::store::memory::Memory;

// KP0L6A's order of 8 December 2026 (f8e9a695): what purges the
// trees cut for a room's sessions runs as the worker's account, in
// no hold, and has no socket but this one to ask whether the
// session a tree was cut for is over.
#[tokio::test]
async fn a_worker_asks_how_sessions_stand_by_the_line_the_nodes_own_socket_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("01a1", presence("01a1", "4UHC5Q"), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let asked = json!({"Stands": ["01a1", "0e99"]});
        let stands = json!({"Ok": {"Stands": {
            "01a1": {"is": "runs"},
            "0e99": {"is": "unknown"},
        }}});
        // The node reads its sessions as it starts.
        comes("the node never said the session runs", || {
            Client::connect(&worker).ask(&asked)["Ok"]["Stands"]["01a1"]["is"] == "runs"
        });
        assert_eq!(Client::connect(&worker).ask(&asked), stands);

        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        assert_eq!(
            present.ask(&asked),
            stands,
            "a connection that holds a presence is answered the same"
        );

        let many: Vec<String> = (0..257).map(|n| format!("0f{n:04}")).collect();
        let over = Client::connect(&worker).ask(&json!({"Stands": many}));
        assert!(
            over["Err"]
                .as_str()
                .is_some_and(|why| why.contains("256 at most")),
            "more than an ask names is refused in the node's words: {over}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
