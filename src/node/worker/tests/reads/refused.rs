//! The tests of what a seat that asks how a take went is refused, and
//! of what the node's log says of its ask: a module of `../reads.rs`
//! beside `stood.rs`, whose helpers it shares.

use serde_json::json;

use super::stood::refused_by;
use crate::wire::NO_SUCH_ASK;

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
