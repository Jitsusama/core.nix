//! An act whose machine says it is told its asker (`asker`): handed
//! the address of the session that asks as its program's one last
//! word, as a node proved it, and refused before anything runs where
//! no session's address was proved or the ask hands a word of its
//! own.
//!
//! The person: "we need things to be able to interact with a desktop
//! I am engaged on". A session asks the machine the person sits at to
//! bring that session's own window to the front. A word the asker
//! sends would name any session's window, so the node says who asks,
//! and no word of the asker's does.

use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::{WORKER, a_machine_that_dialled};
use super::dialled::{ASKER, act_from};
use super::*;

/// The act the cases at a node's own socket ask.
const ACT: &str = "raises-a-window";

/// What refuses an ask no session's address was proved for.
const NO_ADDRESS: &str = "skiff's act raises-a-window is told the address of the session \
                          that asks it, and its node proved no session's address for this \
                          ask, so nothing is run: ask it from a session that goes by an \
                          address, as `mycelium act raises-a-window --on skiff`";

/// Has the node on `socket` declare [`ACT`] as words that say their
/// last, told its asker, and `says-so` beside it, which is told
/// nothing.
fn declares_a_window_raise(socket: &Path) {
    declares_acts(
        socket,
        &json!({
            ACT: {"runs": [stored("printf"), "%s"], "asker": true},
            "says-so": {"runs": [stored("printf"), "%s", "ran"]},
        }),
    );
}

/// Stands this process as a command below a host of the session
/// `s-one`, strictly fenced, which nothing proves it a command of.
fn asks_as_an_agent_unproved(store: &Memory, socket: &Path) {
    store.start_here(
        "s-one",
        json!({"session": "s-one", "addresses": ["K3STR1"], "groups": [],
               "busy": false, "state": "listening", "fence": "strict",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": P7101, "startTicks": started_at(P7101),
                         "host": "work"}}),
        true,
    );
    asks_below(socket, P7101);
    holds_log(socket, P7101, "s-one");
}

/// How many runs the node on `socket` kept a record of.
fn kept_runs(socket: &Path) -> usize {
    fs::read_to_string(socket.with_file_name("runs.jsonl")).map_or(0, |kept| kept.lines().count())
}

/// Has skiff declare the act a link's end hands on
/// ([`dialled::ACT`]) as words that say their last, told its
/// asker.
fn declares_it_told(link: &Shared<Memory>) {
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = json!({
        dialled::ACT: {"runs": [stored("printf"), "%s"], "asker": true},
    });
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
}

/// That act as skiff's link's end hands on one its worker asked,
/// saying `asker` asks it, or nobody.
fn carried_for(asker: Option<&str>) -> Run {
    let mut run = act_from(WORKER, "skiff");
    let act = run.act.as_mut().expect("it says its act");
    act.asker = asker.map(str::to_owned);
    run
}

// The session is the one the kernel and pi's records prove of the
// asking process, and its address the one this node holds of it.
// No word of the ask says either.
#[tokio::test]
async fn an_act_told_its_asker_is_handed_the_address_its_node_proved_as_its_last_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    // The declaration the fixture wrote says no act, so it is said anew.
    declares_a_window_raise(&socket);
    asks_below(&socket, P7001);
    let came = asked_through(socket.clone(), act_of(ACT, "skiff"))
        .await
        .expect("an act told its asker runs for a session its node proved an address of");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("WCJQSG", Some(Ran::Exited(0))),
        "the program is handed the address of the session that asks, as its one last word"
    );
    let kept = first_kept(&socket);
    assert_eq!(
        (&kept["asker"], &kept["command"]),
        (&json!("WCJQSG"), &json!([stored("printf"), "%s", "WCJQSG"])),
        "the record keeps who asked and the words it ran, that address the last: {kept}"
    );
}

// The person at the node's own socket is no session and goes by no
// address, so there is no word to hand: the act is refused, never
// run with one word fewer, which its program would read as another
// ask.
#[tokio::test]
async fn an_act_told_its_asker_is_refused_where_no_sessions_address_was_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_window_raise(&socket);
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    asks_as_person(&socket);
    assert_eq!(
        (asked_through(socket.clone(), act_of(ACT, "skiff")).await).map(|came| came.ended),
        Err(NO_ADDRESS.to_owned()),
        "the person, who is no session, is refused, machine first, ending on what works"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing ran");
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        came.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "an act told nothing runs for the person as before"
    );
}

// A command below a host of sessions that nothing proves a command
// of one is an agent no session was proved for: the record says so,
// and it is handed no session's address, the host's own among them.
#[tokio::test]
async fn an_act_told_its_asker_is_refused_an_agent_no_session_was_proved_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_window_raise(&socket);
    let store = Memory::default();
    asks_as_an_agent_unproved(&store, &socket);
    let (_stop, _node) = alone(&store, "skiff", &socket);
    assert_eq!(
        (asked_through(socket.clone(), act_of(ACT, "skiff")).await).map(|came| came.ended),
        Err(NO_ADDRESS.to_owned()),
        "an agent no session was proved for is told no address, the one its host holds \
         among them"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing ran");
}

// The word is the node's alone. An ask that hands one of its own is
// refused as for any act that takes none, so a session names no
// other session's address in the place its own is read from.
#[tokio::test]
async fn an_act_told_its_asker_takes_no_word_of_that_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_window_raise(&socket);
    let store = Memory::default();
    asks_as_an_agent_unproved(&store, &socket);
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let with: Request =
        serde_json::from_value(json!({"Act": {"name": ACT, "on": "skiff", "with": "T3RN22"}}))
            .expect("an act with a word reads as a request");
    assert_eq!(
        (asked_through(socket.clone(), with).await).map(|came| came.ended),
        Err(
            "this node judges its asker strictly fenced, and such an asker hands an act no \
             word, since the act may read for it what is the person's, so nothing is \
             asked: ask it from a session fenced looser than strict"
                .to_owned()
        ),
        "a strictly fenced asker's word goes no further than its own node"
    );
    asks_as_person(&socket);
    let with: Request =
        serde_json::from_value(json!({"Act": {"name": ACT, "on": "skiff", "with": "T3RN22"}}))
            .expect("an act with a word reads as a request");
    assert_eq!(
        (asked_through(socket.clone(), with).await).map(|came| came.ended),
        Err(
            "skiff's act raises-a-window takes no word, and this ask hands it one, so \
             nothing is run: ask it by its name alone, as `mycelium act raises-a-window \
             --on skiff`"
                .to_owned()
        ),
        "and anyone else's is refused by the row, which takes none"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing ran");
}

// A session on a worker asks the machine that dialled it, which is
// where the person sits. Its own node proved its session and says
// its address with the act, over the link that proves the worker:
// the node that runs the act goes by that word, as its record does.
#[tokio::test]
async fn an_act_told_its_asker_is_handed_the_address_a_links_end_carried() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_it_told(&link);
    let (on, said) = (link.run(carried_for(Some(ASKER))).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", ASKER, Ran::Exited(0)),
        "the program is handed the address the asking machine's node proved"
    );
}

// What a link carries as who asks is kept in the shape of an address
// or a session's id. Only an address is handed on as one: letters
// and digits, 32 at most. A session's id with its dashes, which a
// node says where it knows no address, and nobody at all, are each
// refused.
#[tokio::test]
async fn an_act_told_its_asker_is_refused_a_carried_asker_that_is_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_it_told(&link);
    let long = "A".repeat(33);
    for asker in [None, Some("01a1-b2c3"), Some("--help"), Some(long.as_str())] {
        let why = refused(&link, carried_for(asker)).await;
        assert_eq!(
            why,
            "skiff's act says-so is told the address of the session that asks it, and its \
             node proved no session's address for this ask, so nothing is run: ask it \
             from a session that goes by an address, as `mycelium act says-so --on skiff`",
            "{asker:?} is no address, so nothing is handed in one's place"
        );
    }
    assert!(
        !link.runs.journal.exists(),
        "and the record of runs keeps nothing of them"
    );
}
