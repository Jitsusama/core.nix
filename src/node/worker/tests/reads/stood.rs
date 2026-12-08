//! The tests of how a take went, as a room's session asks it through
//! the worker socket: what that socket never takes of a build, who is
//! answered, and how an ask of a room beside crosses the link.

use std::time::Duration;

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
pub(super) fn asked(room: &Shared<Memory>, ask: Value) -> JoinHandle<Value> {
    let mut seat = client_of(room);
    tokio::task::spawn_blocking(move || seat.ask(&ask))
}

/// Why `room` refuses this process `ask`, a connection's first line.
pub(super) async fn refused(room: &Shared<Memory>, ask: &Value) -> String {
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
        // Council 000199 (F7): the command reads a node from before
        // the ask by these words naming `Stood`, so each names its own.
        let named = ask.as_object().and_then(|ask| ask.keys().next());
        let named = format!(": unknown variant `{}`", named.expect("its name"));
        assert!(
            why.strip_prefix(NO_SUCH_ASK)
                .is_some_and(|rest| rest.starts_with(&named)),
            "{ask} is refused by its own name: {why}"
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

/// What `machine`'s link says as it connects to a node: that it
/// carries how a take went, over a link held to its name. Each test
/// asks of a room named for itself alone: the turns asks of a room
/// take are the process's, which every test here shares.
pub(super) fn beside(machine: &str) -> Value {
    json!({"Carry": {"machine": machine, "reopens": true, "stood": true, "held": true}})
}

/// What `answering` comes to, failing where the link on `lines` is
/// handed anything before it does.
pub(super) async fn handed_nothing<T>(
    lines: &mut tokio::io::Lines<tokio::io::BufReader<OwnedReadHalf>>,
    answering: impl Future<Output = T>,
) -> T {
    tokio::select! {
        biased;
        handed = heard(lines) => panic!("the link was handed {handed}"),
        answer = answering => answer,
    }
}

/// Whether nothing has answered `seat` yet, reading none of what may.
pub(super) fn unanswered(seat: &Client) -> bool {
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
    let (mut lines, mut writing) = carried(&room, &beside("wren")).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "wren"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wren's link is handed the seat's ask"
    );
    // A second seat asks of wren too; and a read of the realm sent
    // after it is answered, so the node has had its line.
    let mut second = client_of(&room);
    second.say(&json!({"Stood": {"machine": "wren"}}));
    let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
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
    let went = went("wren");
    said(&mut writing, &json!({"ask": 0, "reply": went.clone()})).await;
    assert_eq!(
        first.await.expect("the seat's run"),
        went,
        "and the seat hears what wren said of itself, word for word"
    );
    let mut second = next(second);
    assert_eq!(
        handed(&mut lines, &mut second).await,
        json!({"ask": 1, "asked": "Stood"}),
        "then the second has its turn"
    );
    said(&mut writing, &json!({"ask": 1, "reply": went.clone()})).await;
    assert_eq!(second.await.expect("the seat's run"), went);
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
        let (mut lines, _writing) = carried(&room, &beside("pipit")).await;
        for machine in ["skiff", "pipit"] {
            let ask = json!({"Stood": {"machine": machine}});
            let refusal = handed_nothing(&mut lines, refused(&room, &ask)).await;
            assert!(
                refusal.contains(why) && refusal.contains("reads its own machine's cells alone"),
                "a hold that {why} asks {ask} and is told why not: {refusal}"
            );
        }
    }
}

/// How `machine`'s take went, as it says it of itself over its link.
pub(super) fn went(machine: &str) -> Value {
    json!({"Ok": {"Stood": {"machine": machine, "at": "2026-12-07T06:20:00Z",
        "path": "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium",
        "commit": "2".repeat(40), "revision": 1_796_609_999_u64,
        "since": "2026-12-07T06:00:00Z", "took": "2026-12-07T05:59:58Z", "passed_on": true,
        "proved": "2026-12-07T06:00:09Z", "restarts": 0, "went_back": null, "before": 2,
        "now": 2, "lender": "tern", "kept": true}}})
}

/// What a seat that asked hears next, read on a thread of its own.
pub(super) fn next(mut seat: Client) -> JoinHandle<Value> {
    tokio::task::spawn_blocking(move || seat.next())
}

// Council 000199 (F3, F12), 7 December 2026: the test of one ask at
// a time had its second seat ask of a room no link reaches, so one
// that let two asks of a room cross its link at once went unseen.
#[tokio::test]
async fn a_second_seats_ask_of_a_room_crosses_its_link_once_the_first_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("avocet")).await;
    let of_avocet = json!({"Stood": {"machine": "avocet"}});
    let mut first = asked(&room, of_avocet.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "avocet's link is handed the first seat's ask"
    );
    let mut second = client_of(&room);
    second.say(&of_avocet);
    // A read of the realm answered after, so the node has had the
    // second seat's line.
    let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    assert!(
        unanswered(&second),
        "the second seat waits while avocet has the first's ask"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("avocet")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("avocet"));
    let mut second = next(second);
    assert_eq!(
        handed(&mut lines, &mut second).await,
        json!({"ask": 1, "asked": "Stood"}),
        "then the second seat's ask crosses, the second its link is handed"
    );
    said(&mut writing, &json!({"ask": 1, "reply": went("avocet")})).await;
    assert_eq!(second.await.expect("the seat's run"), went("avocet"));
}

// Council 000199 (F5, F8), 7 December 2026: nothing showed a seat
// that hung up once its ask had crossed keeping its turn, which is
// what holds a room's link to one frame of a seat's at a time.
#[tokio::test]
async fn a_seat_that_hangs_up_once_its_ask_crossed_keeps_the_turn_until_it_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("knot")).await;
    let of_knot = json!({"Stood": {"machine": "knot"}});
    let mut gone = client_of(&room);
    gone.say(&of_knot);
    assert_eq!(
        heard(&mut lines).await,
        json!({"ask": 0, "asked": "Stood"}),
        "knot's link is handed the first seat's ask"
    );
    drop(gone);
    let mut behind = client_of(&room);
    behind.say(&of_knot);
    let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    assert!(
        unanswered(&behind),
        "the seat behind waits on the ask that crossed, its asker gone or not"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("knot")})).await;
    let mut behind = next(behind);
    assert_eq!(
        handed(&mut lines, &mut behind).await,
        json!({"ask": 1, "asked": "Stood"}),
        "its ask crosses once the first is answered"
    );
    said(&mut writing, &json!({"ask": 1, "reply": went("knot")})).await;
    assert_eq!(behind.await.expect("the seat's run"), went("knot"));
}

// Council 000199 (F5, F8), 7 December 2026: an ask of the node's own
// room was said to take a turn as a read of the sessions does, and
// nothing held it to one.
#[tokio::test]
async fn an_ask_of_its_own_rooms_take_waits_its_turn_among_the_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    // Taken only where all four are free, never waited for: a waiter
    // for all four keeps every read of another test behind it, one
    // that holds three of them as it asks for the fourth among them
    // (council 20261207T213244523-000002, F1, F7, F21).
    let turns = &crate::node::worker::reads::TURNS;
    let every = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if let Ok(every) = turns.try_acquire_many(4) {
                break every;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        let free = turns.available_permits();
        panic!("the four turns come free inside a minute: {free} of them are free")
    });
    let mut seat = client_of(&room);
    seat.say(&json!({"Stood": {"machine": "skiff"}}));
    let read = asked(&room, json!("Builders"))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    assert!(
        unanswered(&seat),
        "it waits while every turn of the reads is taken"
    );
    drop(every);
    let own = next(seat).await.expect("the seat's run");
    assert_eq!(
        own["Ok"]["Stood"]["machine"], "skiff",
        "and is answered once one is free: {own}"
    );
}

// Council 000198 (F18), 7 December 2026: one turn held every ask, so
// a room slow to answer kept each seat from its own room's word,
// which is read here and crosses no link.
#[tokio::test]
async fn an_ask_of_its_own_rooms_take_waits_on_no_room_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("dunlin")).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "dunlin"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "dunlin's link is handed the seat's ask"
    );
    let own = handed_nothing(
        &mut lines,
        asked(&room, json!({"Stood": {"machine": "skiff"}})),
    )
    .await
    .expect("the seat's run");
    assert_eq!(
        own["Ok"]["Stood"]["machine"], "skiff",
        "its own room answers while dunlin has the first's ask: {own}"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("dunlin")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("dunlin"));
}

// Council 000198 (F11, F20), 7 December 2026: a seat that sent a line
// more and hung up kept its place, so its ask crossed the link for
// nobody and held the turn every other seat waits on. One gone by
// its turn has no room asked for it.
#[tokio::test]
async fn a_seat_gone_by_its_turn_has_no_room_asked_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("godwit")).await;
    let of_godwit = json!({"Stood": {"machine": "godwit"}});
    let mut first = asked(&room, of_godwit.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "godwit's link is handed the first seat's ask"
    );
    let mut gone = client_of(&room);
    gone.say(&of_godwit);
    gone.say(&json!("Builders"));
    drop(gone);
    // A read of the realm answered after, so the node has had the
    // gone seat's lines; then one more seat, behind it.
    let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    let mut last = asked(&room, of_godwit);
    said(&mut writing, &json!({"ask": 0, "reply": went("godwit")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("godwit"));
    // So the next frame is the second its link is handed, and the
    // last seat's: the one that went had none.
    assert_eq!(
        handed(&mut lines, &mut last).await,
        json!({"ask": 1, "asked": "Stood"}),
        "the seat behind the one gone has its turn"
    );
    said(&mut writing, &json!({"ask": 1, "reply": went("godwit")})).await;
    let last = handed_nothing(&mut lines, last).await;
    assert_eq!(
        last.expect("the seat's run"),
        went("godwit"),
        "godwit's link was handed nothing for the seat that went"
    );
}

// Council 000198 (F13), 7 December 2026: a hold whose session said
// strict while its ask waited its turn was told nothing, yet its ask
// had crossed the link by then. It is looked at again once the turn
// is had, before any room is asked.
#[tokio::test]
async fn a_hold_that_said_strict_as_its_ask_waited_has_no_room_asked_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("plover")).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "plover"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "plover's link is handed the first seat's ask"
    );
    let mut second = client_of(&room);
    second.say(&json!({"Stood": {"machine": "plover"}}));
    let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    says_its_fence(&room, "01d1", Some(json!("strict"))).await;
    said(&mut writing, &json!({"ask": 0, "reply": went("plover")})).await;
    let since = "has said since this connection opened";
    let first = first.await.expect("the seat's run");
    assert!(
        first["Err"].as_str().is_some_and(|why| why.contains(since)),
        "what plover said is sent to no hold that says strict by then: {first}"
    );
    let second = handed_nothing(&mut lines, next(second))
        .await
        .expect("the seat's run");
    assert!(
        second["Err"]
            .as_str()
            .is_some_and(|why| why.contains(since)),
        "nor is the seat that waited told anything, and no room is asked for it: {second}"
    );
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
    let (mut lines, mut writing) = carried(&room, &beside("curlew")).await;
    let mut seat = asked(&room, json!({"Stood": {"machine": "curlew"}}));
    assert_eq!(
        handed(&mut lines, &mut seat).await,
        json!({"ask": 0, "asked": "Stood"}),
        "curlew's link is handed the seat's ask"
    );
    let chosen = format!("{NO_SUCH_ASK}: unknown variant `Stood`");
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": chosen}})).await;
    assert_eq!(
        seat.await.expect("the seat's run"),
        json!({"Err": format!("curlew answered: {chosen}")}),
        "said as curlew's, so it begins as no word of this socket"
    );
}

/// How long what a node does at once is given, long enough for a
/// builder that is busy. It is less than the 30 s a link's ask is
/// waited on, so where it comes straight after an ask is handed to a
/// link, a test of what waits on no such ask fails before that ask
/// ends; where steps stand between, the link's own wait may end
/// first. Either way it only has a failure come sooner: each test
/// that uses it holds its point by the order of what it hears.
const SOON: Duration = Duration::from_secs(20);

/// What `doing` comes to, failing where it isn't done [`SOON`].
pub(super) async fn soon<T>(doing: impl Future<Output = T>) -> T {
    tokio::time::timeout(SOON, doing)
        .await
        .expect("it is done at once, waiting on no ask of another room")
}

// Council 000199 (F1, F21), 7 December 2026: one turn held every ask
// of a room beside, so a room that answers nothing, as one a take
// left hung, kept whoever judges a build from every other room's
// word for as long as a link's ask is waited on. What the turn
// leaves free is each link's own, so the turn is each room's.
#[tokio::test]
async fn an_ask_of_one_room_waits_on_no_ask_of_another() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut silent, mut to_silent) = carried(&room, &beside("stint")).await;
    let (mut lines, mut writing) = carried(&room, &beside("ruff")).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "stint"}}));
    assert_eq!(
        handed(&mut silent, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "stint's link is handed the first seat's ask"
    );
    let mut second = asked(&room, json!({"Stood": {"machine": "ruff"}}));
    assert_eq!(
        soon(handed(&mut lines, &mut second)).await,
        json!({"ask": 0, "asked": "Stood"}),
        "ruff's link is handed the second's while stint answers nothing"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("ruff")})).await;
    assert_eq!(second.await.expect("the seat's run"), went("ruff"));
    said(&mut to_silent, &json!({"ask": 0, "reply": went("stint")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("stint"));
}

// Council 000199 (F1), 7 December 2026: an ask of a machine no link
// reaches crosses none, yet it waited its turn behind every ask that
// does. It is refused the moment it is asked, whatever else is.
#[tokio::test]
async fn a_room_no_link_reaches_is_refused_at_once_whatever_else_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("sanderling")).await;
    let mut first = asked(&room, json!({"Stood": {"machine": "sanderling"}}));
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "sanderling's link is handed the first seat's ask"
    );
    let of_egret = json!({"Stood": {"machine": "egret"}});
    assert_eq!(
        soon(handed_nothing(&mut lines, refused(&room, &of_egret))).await,
        "no link reaches egret now",
        "said while sanderling answers nothing, and no link is asked for it"
    );
    said(
        &mut writing,
        &json!({"ask": 0, "reply": went("sanderling")}),
    )
    .await;
    assert_eq!(first.await.expect("the seat's run"), went("sanderling"));
}

// Council 000199 (F15), 7 December 2026: nothing bounded how many
// asks of a room waited, so one hold that asked and asked again kept
// every seat behind it for a link's wait apiece. A room has four in
// hand at most, one with it and three waiting, and one past them is
// told so at once.
#[tokio::test]
async fn a_fifth_ask_of_a_room_with_four_in_hand_is_refused_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("turnstone")).await;
    let of_turnstone = json!({"Stood": {"machine": "turnstone"}});
    let mut first = asked(&room, of_turnstone.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "turnstone's link is handed the first seat's ask"
    );
    let mut behind = Vec::new();
    for _ in 0..3 {
        let mut seat = client_of(&room);
        seat.say(&of_turnstone);
        // A read of the realm answered after, so the node has had
        // this seat's line before the next asks.
        let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
            .await
            .expect("the seat's run");
        assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
        assert!(unanswered(&seat), "it waits behind the first");
        behind.push(seat);
    }
    assert_eq!(
        soon(handed_nothing(&mut lines, refused(&room, &of_turnstone))).await,
        "4 asks of how turnstone's take went are with this node or wait on it already, \
         through its worker socket: ask again once one is answered",
        "the fifth is told so and takes no place"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("turnstone")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("turnstone"));
    // Each that waited has its turn, in the order it asked; and one
    // asked once they are answered is taken, so no place is kept.
    let mut seats: Vec<JoinHandle<Value>> = Vec::new();
    for (ask, seat) in (1..).zip(behind) {
        let mut seat = next(seat);
        assert_eq!(
            handed(&mut lines, &mut seat).await,
            json!({"ask": ask, "asked": "Stood"}),
            "turnstone's link is handed the next seat's ask"
        );
        said(
            &mut writing,
            &json!({"ask": ask, "reply": went("turnstone")}),
        )
        .await;
        seats.push(seat);
    }
    for seat in seats {
        assert_eq!(seat.await.expect("the seat's run"), went("turnstone"));
    }
    let mut after = asked(&room, of_turnstone);
    assert_eq!(
        handed(&mut lines, &mut after).await,
        json!({"ask": 4, "asked": "Stood"}),
        "one asked after them is taken"
    );
    said(&mut writing, &json!({"ask": 4, "reply": went("turnstone")})).await;
    assert_eq!(after.await.expect("the seat's run"), went("turnstone"));
}

/// What a seat hears of `machine`, a room beside, which refuses its
/// ask in the words `chosen`.
pub(super) async fn refused_by(machine: &str, chosen: &str) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside(machine)).await;
    let mut seat = asked(&room, json!({"Stood": {"machine": machine}}));
    assert_eq!(
        handed(&mut lines, &mut seat).await,
        json!({"ask": 0, "asked": "Stood"}),
        "{machine}'s link is handed the seat's ask"
    );
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": chosen}})).await;
    seat.await.expect("the seat's run")
}

// HBZALA 0b4414bf and council 20261207T213244523-000002 (F8), 7
// December 2026, the pin: a refusal of as many characters as are
// passed on is passed on whole, with no word that it was cut.
#[tokio::test]
async fn a_refusal_of_as_many_characters_as_are_passed_on_is_said_whole() {
    let chosen = "y".repeat(600);
    assert_eq!(
        refused_by("redshank", &chosen).await,
        json!({"Err": chosen}),
        "600 characters, and none of them said to be cut"
    );
}

// Council 000199 (F17), 7 December 2026: what a room answers is held
// to a shape, yet why it answered nothing was passed on as that room
// chose it, any length and any character, into a session's reading
// and the terminal of whoever runs `mycelium stood`. HBZALA eadc98b1
// keeps it under its row of a far end's words read as the node's own
// until it is plain and bounded.
#[tokio::test]
async fn a_refusal_a_room_chose_reaches_a_session_plain_and_no_longer_than_its_bound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("whimbrel")).await;
    let mut seat = asked(&room, json!({"Stood": {"machine": "whimbrel"}}));
    assert_eq!(
        handed(&mut lines, &mut seat).await,
        json!({"ask": 0, "asked": "Stood"}),
        "whimbrel's link is handed the seat's ask"
    );
    // A line of its own, a terminal's escape and a mark that turns
    // the way a line reads, then far more than a refusal says.
    let chosen = format!("no\nword\u{1b}[2J of\u{202e}it{}", "x".repeat(2000));
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": chosen}})).await;
    let plain = format!("no word [2J of it{} (cut short)", "x".repeat(583));
    assert_eq!(plain.chars().count(), 600 + " (cut short)".len());
    assert_eq!(
        seat.await.expect("the seat's run"),
        json!({"Err": plain}),
        "each such character is said as a space, and 600 of it are passed on"
    );
}

// Council 000199 (F9, F18), 7 December 2026: the node's log was said
// to name each hold that asked, which nothing held, and the line
// named no room, so a hold that read every room left one line a
// minute that told none apart. It names the room an ask is taken
// for, a name the node's own links hold, and never a name a seat
// chose nor a word of the answer.
#[tokio::test]
async fn the_log_says_which_hold_read_how_which_rooms_take_went_and_nothing_it_heard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("phalarope")).await;
    let mut seat = client_of(&room);
    let mut answers = tokio::task::spawn_blocking(move || {
        // Opened with another read, so its first says nothing of a take.
        let read = seat.ask(&json!("Builders"));
        let unreached = seat.ask(&json!({"Stood": {"machine": "bittern"}}));
        let reached = seat.ask(&json!({"Stood": {"machine": "phalarope"}}));
        (read, unreached, reached)
    });
    assert_eq!(
        handed(&mut lines, &mut answers).await,
        json!({"ask": 0, "asked": "Stood"}),
        "phalarope's link is handed the seat's ask"
    );
    said(&mut writing, &json!({"ask": 0, "reply": went("phalarope")})).await;
    let (read, unreached, reached) = answers.await.expect("the seat's run");
    assert_eq!(read, json!({"Ok": {"Builders": []}}), "it reads the realm");
    assert_eq!(unreached, json!({"Err": "no link reaches bittern now"}));
    assert_eq!(reached, went("phalarope"), "what phalarope said");
    let said = crate::lines::said();
    // Of a room's take: that this hold asked of a machine no link
    // reaches is a line every test here that asks of one may say,
    // and is held where another hold says it (`refused.rs`).
    let of_takes: Vec<&String> = (said.iter())
        .filter(|line| line.contains("'s take went"))
        .collect();
    assert_eq!(
        of_takes,
        ["the worker's session in 5e551011 reads how phalarope's take went"],
        "one line, naming the hold that asked and the room it is asked for: {said:?}"
    );
    let commit = "2".repeat(40);
    for unsaid in ["bittern", "/nix/store", commit.as_str()] {
        assert!(
            !said.iter().any(|line| line.contains(unsaid)),
            "{unsaid} is in no line: a name no link holds, or what was answered: {said:?}"
        );
    }
}
