//! What a node's log says of a pi host's word for its spawner that it
//! doesn't take: one line, the session the word named cut short with
//! its control characters escaped, and the reason as the asker read it.

use super::*;

/// A node of skiff where pi 7101 proves s-one, asked by this process
/// from below pi-spawner 7102, which that pi started, to take 7102 as
/// the spawner serving `session`: what it answers, which is a refusal
/// since this process is no host, and the lines its log then holds of
/// a spawner.
async fn refused_saying(session: &str) -> (String, Vec<String>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    store.start_here(
        "s-one",
        json!({"session": "s-one", "addresses": [], "groups": [],
               "busy": false, "state": "listening", "fence": "strict",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": P7101, "startTicks": started_at(P7101),
                         "host": "work"}}),
        true,
    );
    let (stop, node) = alone(&store, "skiff", &socket);
    asks_below(&socket, P7101);
    holds_log(&socket, P7101, "s-one");
    hosts_sessions(&socket, P7101, &["s-one"]);
    asks_below_spawner(&socket, P7102, P7101);
    let refused = ask(
        socket.clone(),
        Request::Spawned {
            pid: P7102,
            started: started_at(P7101) + 1,
            session: session.to_owned(),
        },
    )
    .await
    .expect_err("a refusal, since a command below the host is no host");
    drop(stop);
    node.await
        .expect("the node runs to its end")
        .expect("it stops cleanly");
    (refused, crate::lines::said_holding("a spawner for"))
}

// The log is read by the person, so it holds the session's name as far
// as a session's id runs and no further, whatever length was sent.
#[tokio::test]
async fn a_refused_spawners_line_names_its_session_in_its_first_64_characters() {
    let (_, said) = refused_saying(&"k".repeat(70)).await;
    let named: Vec<Option<&str>> = said
        .iter()
        .map(|line| line.split_once(" isn't taken: ").map(|(named, _)| named))
        .collect();
    let wanted = format!("mycelium: a spawner for {}", "k".repeat(64));
    assert_eq!(
        named,
        [Some(wanted.as_str())],
        "one line, naming the first 64 of the 70 characters the word named"
    );
}
