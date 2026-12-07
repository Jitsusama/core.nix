//! The tests of what a seat that asks how a take went is refused, and
//! of what the node's log says of its ask: a module of `../reads.rs`
//! beside `stood.rs`, whose helpers it shares.

use std::os::unix::fs::PermissionsExt as _;

use serde_json::json;

use super::stood::{asked, beside, handed_nothing, refused, refused_by, soon, went};
use super::{client_of, room, room_below};
use crate::node::Shared;
use crate::node::tests::P4343;
use crate::node::tests::carried::{self, carried, handed, said};
use crate::store::memory::Memory;
use crate::wire::{Answer, NO_SUCH_ASK};

/// Skiff as [`room`] makes it, with this process in the other
/// lane's hold, b0b0d1ce, which its node started in the fence
/// `fence`. The node remembers each line its reads say for a minute
/// across the whole binary, and every test beside asks as 5e551011:
/// a test of a line that names no room asks as this hold, so the
/// line is its own to say.
fn the_other_lanes(dir: &std::path::Path) -> Shared<Memory> {
    let room = room_below(dir, None, Some(P4343));
    let fenced = dir.join("held").join("b0b0d1ce.fenced");
    std::fs::write(&fenced, "\"fence\"").expect("its fence is said");
    std::fs::set_permissions(&fenced, std::fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    room
}

// Council 20261207T213244523-000002 (F8), 7 December 2026, the pin:
// the one case of a refusal cut was 2017 characters, so a bound one
// off either way went unseen. One character past it is cut and says
// so.
#[tokio::test]
async fn a_refusal_one_character_past_what_is_passed_on_is_cut_and_says_so() {
    let chosen = "y".repeat(601);
    assert_eq!(
        refused_by("snipe", &chosen).await,
        json!({"Err": format!("{} (cut short)", "y".repeat(600))}),
        "600 of its 601 characters, and that it was cut"
    );
}

// Council 20261207T220222626-000003 (F16), 7 December 2026, the pin:
// each case of the bound was ASCII, where a character is a byte, so
// a bound counted in bytes went unseen. 600 characters of two bytes
// each are passed on whole.
#[tokio::test]
async fn a_refusal_is_bounded_by_its_characters_and_not_its_bytes() {
    let chosen = "\u{e9}".repeat(600);
    assert_eq!(chosen.len(), 1200, "two bytes a character");
    assert_eq!(
        refused_by("dotterel", &chosen).await,
        json!({"Err": chosen}),
        "600 characters of 1200 bytes, and none of them said to be cut"
    );
}

// Council 20261207T213244523-000002 (F8, F19), 7 December 2026, the
// pin: a refusal is made plain before it is judged to begin as this
// socket's words for an ask it doesn't know, and that order is what
// keeps a room from forging them with a character said as a space.
// Nothing held it: judged the other way, such a refusal went on with
// no room's name before it, and `mycelium stood` told its reader a
// hand restarts the node here.
#[tokio::test]
async fn a_refusal_that_begins_as_this_sockets_own_once_plain_is_said_under_its_rooms_name() {
    let rest = ": unknown variant `Stood`";
    for broken in ["\n", "\u{1b}", "\u{202e}", "\u{200b}"] {
        let chosen = format!("{}{rest}", NO_SUCH_ASK.replacen(' ', broken, 1));
        assert!(!chosen.starts_with(NO_SUCH_ASK), "it begins otherwise");
        assert_eq!(
            refused_by("lapwing", &chosen).await,
            json!({"Err": format!("lapwing answered: {NO_SUCH_ASK}{rest}")}),
            "{broken:?} is said as a space, and then it begins as this socket's words"
        );
    }
}

// Council 20261207T213244523-000002 (F4, F9, F14, F18), 7 December
// 2026: the refusal of a machine no link reaches was made here, from
// the name the seat sent, and went back as sent: any character and
// any length, where the node's own socket says the same refusal
// plain and cut. A session may pass on a name it read somewhere, so
// the two sockets say it alike.
#[tokio::test]
async fn a_machine_no_link_reaches_is_refused_plain_and_cut_as_at_the_nodes_own_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let odd = format!("he\u{1b}r\u{202e}on\n{}", "x".repeat(2000));
    let begins = "no link reaches he r on ";
    let plain = format!("{begins}{} (cut short)", "x".repeat(600 - begins.len()));
    let own = serde_json::to_value(Answer::from(room.stood(&odd).await)).expect("an answer");
    assert_eq!(own, json!({"Err": plain}), "the node's own socket's words");
    assert_eq!(
        refused(&room, &json!({"Stood": {"machine": odd}})).await,
        plain,
        "each such character a space, and 600 of it, as the node's own socket says it"
    );
}

// Council 20261207T213244523-000002 (F3, F23), 7 December 2026: a
// connection that opened with the ask, as `mycelium stood` does,
// said two lines: the one every connection's first read is said by,
// which named no room, and the one that names it. An ask of a take
// is said by the line that names its room alone.
#[tokio::test]
async fn a_connection_that_opens_with_an_ask_of_a_take_is_said_by_the_line_naming_its_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = the_other_lanes(dir.path());
    let (mut lines, mut writing) = carried(&room, &beside("oystercatcher")).await;
    let mut seat = asked(&room, json!({"Stood": {"machine": "oystercatcher"}}));
    assert_eq!(
        handed(&mut lines, &mut seat).await,
        json!({"ask": 0, "asked": "Stood"}),
        "oystercatcher's link is handed the seat's ask"
    );
    let went = went("oystercatcher");
    said(&mut writing, &json!({"ask": 0, "reply": went.clone()})).await;
    assert_eq!(seat.await.expect("the seat's run"), went);
    let said = crate::lines::said();
    let of_takes: Vec<&String> = (said.iter())
        .filter(|line| line.contains("take went"))
        .collect();
    assert_eq!(
        of_takes,
        ["the worker's session in b0b0d1ce reads how oystercatcher's take went"],
        "one line, and none that names no room: {said:?}"
    );
}

// Council 20261207T213244523-000002 (F22), 7 December 2026: an ask
// refused for the four in hand left no line, so a hold that took a
// room's every place, or one refused for it, showed nowhere.
#[tokio::test]
async fn an_ask_refused_for_the_four_in_hand_is_said_on_the_log_by_its_hold_and_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("greenshank")).await;
    let of_greenshank = json!({"Stood": {"machine": "greenshank"}});
    let mut first = asked(&room, of_greenshank.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "greenshank's link is handed the first seat's ask"
    );
    let mut behind = Vec::new();
    for _ in 0..3 {
        let mut seat = client_of(&room);
        seat.say(&of_greenshank);
        let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
            .await
            .expect("the seat's run");
        assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
        behind.push(seat);
    }
    let why = soon(handed_nothing(&mut lines, refused(&room, &of_greenshank))).await;
    assert!(
        why.starts_with("4 asks of how greenshank's take went"),
        "the fifth is refused: {why}"
    );
    let told = "the worker's session in 5e551011 is refused how greenshank's take went, 4 \
                asks of it being in hand";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|line| *line == told).count(),
        1,
        "the refusal is said once, by its hold and the room: {said:?}"
    );
    let went = went("greenshank");
    carried::said(&mut writing, &json!({"ask": 0, "reply": went.clone()})).await;
    assert_eq!(first.await.expect("the seat's run"), went);
}

// Council 20261207T213244523-000002 (F22), 7 December 2026: an ask
// of a machine no link reaches left no line either. Its name is the
// seat's own choosing, so the line says the hold and never the name.
// Asked after another read, so its connection's first line is that
// read's.
#[tokio::test]
async fn an_ask_of_a_machine_no_link_reaches_is_said_on_the_log_by_its_hold_and_never_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = the_other_lanes(dir.path());
    let mut seat = client_of(&room);
    let answers = tokio::task::spawn_blocking(move || {
        let read = seat.ask(&json!("Builders"));
        (read, seat.ask(&json!({"Stood": {"machine": "spoonbill"}})))
    });
    let (read, unreached) = answers.await.expect("the seat's run");
    assert_eq!(read, json!({"Ok": {"Builders": []}}), "it reads the realm");
    assert_eq!(unreached, json!({"Err": "no link reaches spoonbill now"}));
    let told = "the worker's session in b0b0d1ce asks how a take went of a machine no link \
                reaches";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|line| *line == told).count(),
        1,
        "said once, by its hold: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("spoonbill")),
        "and the name it asked of is in no line: {said:?}"
    );
}
