//! The tests of how a take went, as a room's session asks it through
//! the worker socket: what that socket never takes of a build, who is
//! answered, and how an ask of a room beside crosses the link.

use serde_json::{Value, json};
use tokio::task::JoinHandle;

use tokio::net::unix::OwnedReadHalf;

use super::super::Client;
use super::{client_of, room, says_its_fence};
use crate::node::Shared;
use crate::node::tests::carried::{carried, handed, heard, said};
use crate::store::memory::Memory;
use crate::wire::{Answer, NO_SUCH_ASK, Request};

/// What `room` answers this process `ask`, a connection's first line,
/// once it does: asked on a thread of its own, as a seat's command
/// waits on its answer.
fn asked(room: &Shared<Memory>, ask: Value) -> JoinHandle<Value> {
    let mut seat = client_of(room);
    tokio::task::spawn_blocking(move || seat.ask(&ask))
}

/// Why `room` refuses this process `ask`, a connection's first line.
async fn refused(room: &Shared<Memory>, ask: &Value) -> String {
    let answer = asked(room, ask.clone()).await.expect("the seat's run");
    answer["Err"]
        .as_str()
        .unwrap_or_else(|| panic!("{ask} is refused: {answer}"))
        .to_owned()
}

// KP0L6A 4b166023, 7 December 2026: a seat on a room may come to ask
// how a room's take went, and nothing else of a build. So what moves
// one stays no ask of the worker socket, for a hold that reads the
// realm as for any: a take, the mark that holds a room to its build,
// and an update.
#[tokio::test]
async fn the_worker_socket_moves_no_build_and_lays_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let build = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium";
    let moves = [
        json!({"Take": {"machine": "skiff", "kind": "mycelium", "path": build}}),
        json!({"Stays": {"machine": "skiff", "lift": false}}),
        json!({"Stays": {"machine": "skiff", "lift": true}}),
        json!({"Update": {"machine": "skiff"}}),
    ];
    for ask in &moves {
        // Each a line the node's own socket reads, so none is
        // refused for want of reading (council 000198, F9).
        assert!(
            serde_json::from_value::<Request>(ask.clone()).is_ok(),
            "{ask} is an ask of a node's own socket"
        );
        let why = refused(&room, ask).await;
        assert!(
            why.starts_with(NO_SUCH_ASK),
            "{ask} opens no connection of the worker socket: {why}"
        );
    }
    // Nor after a read of the realm, on the connection that read.
    for ask in moves {
        let mut seat = client_of(&room);
        let answers = tokio::task::spawn_blocking(move || {
            let read = seat.ask(&json!("Builders"));
            (read, seat.ask(&ask), ask)
        });
        let (read, after, ask) = answers.await.expect("the seat's run");
        assert_eq!(read, json!({"Ok": {"Builders": []}}), "it reads the realm");
        assert!(
            after["Err"]
                .as_str()
                .is_some_and(|why| why.starts_with("not a read of the realm")),
            "{ask} is no read of the realm: {after}"
        );
    }
}

/// What wren's link says as it connects to a node: that it carries
/// how a take went, over a link held to its name.
fn wrens() -> Value {
    json!({"Carry": {"machine": "wren", "reopens": true, "stood": true, "held": true}})
}

/// Whether nothing has answered `seat` yet, reading none of what may.
fn unanswered(seat: &Client) -> bool {
    use std::io::Read as _;
    seat.writing
        .set_nonblocking(true)
        .expect("its socket is asked without waiting");
    let read = (&seat.writing).read(&mut [0_u8; 1]);
    seat.writing
        .set_nonblocking(false)
        .expect("its socket waits again");
    matches!(read, Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
}

// KP0L6A 4b166023, 7 December 2026, on Z3U3FS 96698b99: whoever judges
// that a build is good for every room must run from any room, and a
// seat on one has no node socket: its worker socket answered `Stood`
// "not an ask of the worker socket: unknown variant". So a hold that
// reads the realm asks it there, as it asks the machines, and hears
// what the node's own socket answers.
#[tokio::test]
async fn a_hold_that_reads_the_realm_asks_how_its_own_rooms_take_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let own = serde_json::to_value(Answer::from(room.stood("skiff").await)).expect("an answer");
    assert_eq!(
        own["Ok"]["Stood"]["machine"], "skiff",
        "the node answers for its own machine: {own}"
    );
    let mut seat = client_of(&room);
    let answers = tokio::task::spawn_blocking(move || {
        // One connection, which takes it again beside the other reads.
        let of_skiff = json!({"Stood": {"machine": "skiff"}});
        let first = seat.ask(&of_skiff);
        let read = seat.ask(&json!("Builders"));
        let again = seat.ask(&of_skiff);
        let unreached = seat.ask(&json!({"Stood": {"machine": "heron"}}));
        (first, read, again, unreached)
    });
    let (first, read, again, unreached) = answers.await.expect("the seat's run");
    for mut said in [first, again] {
        let words = said["Ok"]["Stood"].as_object().map(serde_json::Map::len);
        assert_eq!(
            words,
            Some(15),
            "every word a room says, none left out: {said}"
        );
        // Its clock alone may have moved between two answers.
        said["Ok"]["Stood"]["at"] = own["Ok"]["Stood"]["at"].clone();
        assert_eq!(said, own, "as the node's own socket answers it");
    }
    assert_eq!(read, json!({"Ok": {"Builders": []}}), "a read between");
    assert_eq!(
        unreached,
        json!({"Err": "no link reaches heron now"}),
        "a machine no link reaches is said as at the node's own socket"
    );
}

// An ask of a room beside waits on that room, whose end of the link
// hands its node two at once and refuses one past them. So the seats
// of a room take turns at the rooms beside it, one ask over a link at
// a time, which leaves the other of the two to whoever asks at the
// node's own socket while that room's node answers.
#[tokio::test]
async fn a_seat_asks_how_a_room_besides_take_went_over_its_link_one_at_a_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &wrens()).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the seat's ask"
    );
    // A second seat asks of a machine no link reaches, which the node
    // answers the moment it is asked; and a read of the realm sent
    // after it is answered, so the node has had its line.
    let mut second = client_of(&room);
    second.say(&json!({"Stood": {"machine": "heron"}}));
    let read = asked(&room, json!("Builders"))
        .await
        .expect("the seat's run");
    assert!(
        read["Ok"]["Builders"].is_array(),
        "a read of the realm waits on no ask of a take: {read}"
    );
    assert!(
        unanswered(&second),
        "the second seat waits its turn while wren has the first's ask"
    );
    let went = wrens_went();
    said(&mut writing, &json!({"ask": 0, "reply": went.clone()})).await;
    assert_eq!(
        first.await.expect("the seat's run"),
        went,
        "and the seat hears what wren said of itself, word for word"
    );
    let after = tokio::task::spawn_blocking(move || second.next());
    assert_eq!(
        after.await.expect("the seat's run"),
        json!({"Err": "no link reaches heron now"}),
        "then the second has its turn"
    );
}

// What a strict session reads a stranger may be told (WCJQSG f0b41a8a,
// for Joel), and how a room's take went names its build, its lender
// and the sessions it holds. So a hold that reads its own machine's
// cells alone is told nothing of it, of its own room or another, and
// no link is asked for it.
#[tokio::test]
async fn a_hold_that_reads_its_own_machine_alone_is_told_nothing_of_how_a_take_went() {
    let holds = [
        (Some("\"strict\""), "runs in the strict fence"),
        (None, "said no fence"),
    ];
    for (fence, why) in holds {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), fence);
        let (mut lines, _writing) = carried(&room, &wrens()).await;
        for machine in ["skiff", "wren"] {
            let ask = json!({"Stood": {"machine": machine}});
            let refusal = tokio::select! {
                biased;
                handed = heard(&mut lines) => panic!("wren's link was handed {handed}"),
                refusal = refused(&room, &ask) => refusal,
            };
            assert!(
                refusal.contains(why) && refusal.contains("reads its own machine's cells alone"),
                "a hold that {why} asks {ask} and is told why not: {refusal}"
            );
        }
    }
}

/// How wren's take went, as wren says it of itself over its link.
fn wrens_went() -> Value {
    json!({"Ok": {"Stood": {"machine": "wren", "at": "2026-12-07T06:20:00Z",
        "path": "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium",
        "commit": "2".repeat(40), "revision": 1_796_609_999_u64,
        "since": "2026-12-07T06:00:00Z", "took": "2026-12-07T05:59:58Z", "passed_on": true,
        "proved": "2026-12-07T06:00:09Z", "restarts": 0, "went_back": null, "before": 2,
        "now": 2, "lender": "tern", "kept": true}}})
}

/// Fails where the link on `lines` was handed anything more.
async fn handed_no_more(lines: &mut tokio::io::Lines<tokio::io::BufReader<OwnedReadHalf>>) {
    tokio::select! {
        biased;
        handed = heard(lines) => panic!("wren's link was handed {handed}"),
        () = std::future::ready(()) => {}
    }
}

// Council 000198 (F18), 7 December 2026: one turn held every ask, so
// a room slow to answer kept each seat from its own room's word,
// which is read here and crosses no link.
#[tokio::test]
async fn an_ask_of_its_own_rooms_take_waits_on_no_room_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &wrens()).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the seat's ask"
    );
    let own = asked(&room, json!({"Stood": {"machine": "skiff"}}))
        .await
        .expect("the seat's run");
    assert_eq!(
        own["Ok"]["Stood"]["machine"], "skiff",
        "its own room answers while wren has the first's ask: {own}"
    );
    said(&mut writing, &json!({"ask": 0, "reply": wrens_went()})).await;
    assert_eq!(first.await.expect("the seat's run"), wrens_went());
}

// Council 000198 (F11, F20), 7 December 2026: a seat that sent a line
// more and hung up kept its place, so its ask crossed the link for
// nobody and held the turn every other seat waits on. One gone by
// its turn has no room asked for it.
#[tokio::test]
async fn a_seat_gone_by_its_turn_has_no_room_asked_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &wrens()).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the first seat's ask"
    );
    let mut gone = client_of(&room);
    gone.say(&json!({"Stood": {"machine": "wren"}}));
    gone.say(&json!("Builders"));
    drop(gone);
    // A read of the realm answered after, so the node has had the
    // gone seat's lines; then one more seat, behind it.
    let read = asked(&room, json!("Builders"))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    let last = asked(&room, json!({"Stood": {"machine": "heron"}}));
    said(&mut writing, &json!({"ask": 0, "reply": wrens_went()})).await;
    assert_eq!(first.await.expect("the seat's run"), wrens_went());
    assert_eq!(
        last.await.expect("the seat's run"),
        json!({"Err": "no link reaches heron now"}),
        "the seat behind the one gone has its turn"
    );
    handed_no_more(&mut lines).await;
    // So the next ask of wren is the second its link is handed.
    let mut third = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut third).await,
        json!({"ask": 1, "asked": "Stood"}),
        "wren's link was handed nothing for the seat that went"
    );
    said(&mut writing, &json!({"ask": 1, "reply": wrens_went()})).await;
    assert_eq!(third.await.expect("the seat's run"), wrens_went());
}

// Council 000198 (F13), 7 December 2026: a hold whose session said
// strict while its ask waited its turn was told nothing, yet its ask
// had crossed the link by then. It is looked at again once the turn
// is had, before any room is asked.
#[tokio::test]
async fn a_hold_that_said_strict_as_its_ask_waited_has_no_room_asked_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &wrens()).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the first seat's ask"
    );
    let mut second = client_of(&room);
    second.say(&json!({"Stood": {"machine": "wren"}}));
    let read = asked(&room, json!("Builders"))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    says_its_fence(&room, "01d1", Some(json!("strict"))).await;
    said(&mut writing, &json!({"ask": 0, "reply": wrens_went()})).await;
    let since = "has said since this connection opened";
    let first = first.await.expect("the seat's run");
    assert!(
        first["Err"].as_str().is_some_and(|why| why.contains(since)),
        "what wren said is sent to no hold that says strict by then: {first}"
    );
    let second = tokio::task::spawn_blocking(move || second.next())
        .await
        .expect("the seat's run");
    assert!(
        second["Err"]
            .as_str()
            .is_some_and(|why| why.contains(since)),
        "nor is the seat that waited told anything: {second}"
    );
    handed_no_more(&mut lines).await;
}

// Council 000198 (F12), 7 December 2026: a room's refusal is passed
// on as it said it, and `mycelium stood` reads one that begins as
// this socket's own words for an ask it doesn't know as a node here
// from before the ask. A room chooses its words, so one that begins
// so is said under that room's name.
#[tokio::test]
async fn a_refusal_a_room_chose_is_never_read_as_this_sockets_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &wrens()).await;
    let mut seat = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut seat).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the seat's ask"
    );
    let chosen = format!("{NO_SUCH_ASK}: unknown variant `Stood`");
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": chosen}})).await;
    assert_eq!(
        seat.await.expect("the seat's run"),
        json!({"Err": format!("wren answered: {chosen}")}),
        "said as wren's, so it begins as no word of this socket"
    );
}
