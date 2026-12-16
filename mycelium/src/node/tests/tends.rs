//! A tender's word that it tends a session a pi host here holds, as
//! the node takes it at its own socket: the hold the tender runs in
//! holds that session while the tender's connection stands, and a
//! word the node can find no such hold for is refused, the machine
//! named first.

use super::*;

// Kept apart as cases of their own: the same word said at the worker
// socket, which a worker machine's sessions reach their node by.
mod worker_socket;

/// A presence of `session` on this machine that says a pi host holds
/// it, as its host writes one.
fn hosted(session: &str) -> Value {
    json!({"session": session, "addresses": ["HOSTD1"], "groups": [],
           "busy": false, "state": "listening", "owner": {"pid": 1},
           "hosted": {"host": "work-background", "conversation": "c-01a1"},
           "at": jiff::Timestamp::now().to_string()})
}

/// Lays the record of the hold `id` beside `socket`, its holder
/// running and its program the process `pid`, and tells the stand-in
/// for /proc there that this test's process runs below that program
/// and when it started, as a tender does in the hold it tends from.
fn tends_from(socket: &Path, id: &str, pid: i32) {
    let held = held_of(socket);
    fs::create_dir_all(&held).expect("the held folder");
    let record = json!({"id": id, "command": ["pi"], "folder": socket.with_file_name("harbour"),
                        "holder": std::process::id(), "pid": pid,
                        "since": jiff::Timestamp::now().to_string()});
    fs::write(held.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(held.join(format!("{id}.sock")), "").expect("its socket");
    asks_below(socket, pid);
    let asker = std::process::id();
    let stat = format!(
        "{asker} (mycelium) S {pid} {}{} 0 0\n",
        "0 ".repeat(17),
        started_at(pid) + 1
    );
    fs::write(procs_of(socket).join(asker.to_string()).join("stat"), stat)
        .expect("its stat is written");
}

/// A tender's connection to its node, kept open while it tends.
type Tender = std::os::unix::net::UnixStream;

/// A connection to the node at `socket` that said it tends `session`,
/// in the bytes a tender writes, with what the node answered: the
/// word it took it with, or why it refused.
async fn said_tending(socket: &Path, session: &str) -> (Tender, Result<String, String>) {
    use std::io::{BufRead as _, Write as _};
    let (socket, said) = (socket.to_owned(), json!({"Tends": {"session": session}}));
    let asked = tokio::task::spawn_blocking(move || {
        let mut tender = Tender::connect(&socket).expect("the tender connects");
        tender
            .write_all(format!("{said}\n").as_bytes())
            .expect("its word is written");
        let mut line = String::new();
        io::BufReader::new(&tender)
            .read_line(&mut line)
            .expect("the node answers");
        let answer: Value = serde_json::from_str(&line).expect("its answer reads");
        let word = |under: &str| answer[under].as_str().map(str::to_owned);
        let answered = match (word("Ok"), word("Err")) {
            (Some(taken), None) => Ok(taken),
            (None, Some(refused)) => Err(refused),
            _ => panic!("neither a word nor a refusal: {line}"),
        };
        (tender, answered)
    });
    tokio::time::timeout(PATIENCE, asked)
        .await
        .expect("the node answers in time")
        .expect("the tender asks")
}

// A session a pi host runs is in no hold by its own process. The hold
// its tender runs in holds it from the tender's word until the tender
// hangs up, and a word said before any presence names the session
// hosted holds it from when one does.
#[tokio::test]
async fn a_hold_holds_the_hosted_session_its_tender_says_it_tends_until_it_hangs_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let (stop, node) = alone(&store, "skiff", &socket);
    tends_from(&socket, "d1", P7101);
    let unheld = listed(socket.clone(), "s-one").await;
    assert_eq!(
        unheld.held, None,
        "nothing holds it before a tender says so"
    );

    let (tender, answered) = said_tending(&socket, "s-one").await;
    assert_eq!(answered.as_deref(), Ok("Tends"), "the word is taken");
    let held = listed_as(socket.clone(), "s-one", |one| one.held.is_some()).await;
    assert_eq!(
        held.held.as_deref(),
        Some("d1"),
        "the tender's hold holds it"
    );
    drop(tender);
    let let_go = listed_as(socket.clone(), "s-one", |one| one.held.is_none()).await;
    assert_eq!(let_go.held, None, "and no longer once its tender hung up");

    let (tender, answered) = said_tending(&socket, "s-late").await;
    assert_eq!(
        answered.as_deref(),
        Ok("Tends"),
        "a word of a session yet to be"
    );
    store.start_here("s-late", hosted("s-late"), true);
    let late = listed_as(socket.clone(), "s-late", |one| one.held.is_some()).await;
    assert_eq!(
        late.held.as_deref(),
        Some("d1"),
        "held once a presence names it"
    );
    let other = listed(socket.clone(), "s-one").await;
    assert_eq!(other.held, None, "and no other session a host holds is");
    drop(tender);
    drop(stop);
    node.await
        .expect("the node runs to its end")
        .expect("it stops cleanly");
}

// The hold is the kernel's word, never the tender's, and a hold that
// runs a session of its own tends no other: each is refused with the
// machine first and what to do last.
#[tokio::test]
async fn a_tenders_word_no_hold_is_found_for_is_refused_naming_the_machine_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    store.start_here("s-one", hosted("s-one"), true);
    let (stop, node) = alone(&store, "skiff", &socket);
    asks_below(&socket, P7101);

    let (_, unnamed) = said_tending(&socket, "s one").await;
    assert_eq!(
        unnamed,
        Err(
            "skiff tends no session named so: a session is named in 1 to 256 bytes of \
             letters, digits, `.`, `_` and `-`. Say the id its presence names it by."
                .to_owned()
        ),
        "a name that is no plain word"
    );
    let (_, unheld) = said_tending(&socket, "s-one").await;
    let unheld = unheld.expect_err("a refusal, since this process runs in no hold");
    assert!(
        unheld.starts_with("skiff names no hold for s-one: ")
            && unheld.ends_with(". Say it from a process a hold here runs."),
        "{unheld}"
    );

    tends_from(&socket, "d1", P7101);
    let own = json!({"session": "s-own", "addresses": ["OWNED1"], "groups": [],
                     "busy": false, "state": "listening",
                     "owner": {"pid": P7101, "startTicks": started_at(P7101)},
                     "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-own", own, true);
    let (_, owning) = said_tending(&socket, "s-one").await;
    assert_eq!(
        owning,
        Err(
            "skiff names d1 for no session but s-own, which runs in it: a hold that runs a \
             session tends no other. Say it from a hold that runs none."
                .to_owned()
        ),
        "a hold whose program is a session's own"
    );
    let listed = listed(socket.clone(), "s-one").await;
    assert_eq!(listed.held, None, "and a word refused holds nothing");
    drop(stop);
    node.await
        .expect("the node runs to its end")
        .expect("it stops cleanly");
}
