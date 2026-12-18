//! What a node says of a rehearsal once it runs: its row says the
//! word, as does the record a watch is sent of it and what an end
//! of a link is answered beside its return, each by the book of
//! starts of the machine it runs on and by nothing its own presence
//! says.

use super::super::super::names_here::carried;
use super::*;

/// The row `node` lists of `session`, as one that lists its sessions
/// reads it.
fn row(node: &Shared<Memory>, session: &str) -> Value {
    json!(listed(node, session))
}

/// The record `node` sends a watch of `session`, null where it
/// holds none.
fn watched(node: &Shared<Memory>, session: &str) -> Value {
    let records = crate::daemon::Holds::records(node, "session").expect("its records");
    let record = records.get(&format!("session:{session}"));
    record.map_or(Value::Null, crate::daemon::Record::value)
}

/// Skiff's node, its session `s-p1` standing in the hold [`HELD`],
/// which its book keeps as a rehearsal's where `booked`, while the
/// session's own presence says `says` besides.
fn standing_in_a_hold(dir: &Path, booked: bool, says: &Value) -> Shared<Memory> {
    let skiff = booted(dir);
    comes_back::holds(dir, HELD, &json!({}));
    booked_here(&skiff, &booked_just_now(booked));
    comes_back::stands_in(&skiff.store, dir, ("s-p1", "LANE01"), HELD, says);
    skiff.read_sessions();
    skiff
}

// The word is the node's and never the session's: a session that
// could say it would hide its own asks, and one that could unsay it
// would put a rehearsal's asks to the person. The row of a session
// here says it where the book keeps its hold's start so, whatever
// its presence says under the row's key or the link's.
#[tokio::test]
async fn a_session_here_is_listed_as_a_rehearsal_as_the_book_keeps_its_hold_whatever_it_says() {
    for booked in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut says = json!({});
        (says[WORD], says[WRITTEN_AS]) = (json!(!booked), json!(!booked));
        let skiff = standing_in_a_hold(dir.path(), booked, &says);
        let row = row(&skiff, "s-p1");
        let watched = watched(&skiff, "s-p1");
        let kept = booked.then(|| json!(true));
        assert_eq!(
            (row.get("held"), row.get(WORD), watched.get(WORD)),
            (Some(&json!(HELD)), kept.as_ref(), kept.as_ref()),
            "the row and the watch's record of a session in a hold booked as a rehearsal's \
             where {booked}, whose presence says {says}: {row} and {watched}"
        );
    }
}

// A session on another machine is listed as its link wrote it: the
// word its machine's node said of it, under the link's own key. What
// its presence says under the row's key is its own word, and a
// presence that names the machine reading it is no machine's word.
#[tokio::test]
async fn a_session_elsewhere_is_listed_as_a_rehearsal_only_where_its_link_wrote_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [("s-kelp", "KELP01", json!({}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    for (session, machine, key, said, listed) in [
        ("s-wren", "tern", WRITTEN_AS, json!(true), Some(json!(true))),
        ("s-reed", "tern", WORD, json!(true), None),
        ("s-gull", "tern", WRITTEN_AS, json!("true"), None),
        ("s-loon", "tern", WRITTEN_AS, json!(false), None),
        ("s-crab", "skiff", WRITTEN_AS, json!(true), None),
    ] {
        let address = session.to_uppercase().replace('-', "");
        let mut far = carried(session, &address, (machine, "7e4a0b12", "QUAY"));
        far[key] = said.clone();
        store.start_elsewhere(session, machine, far);
        skiff.read_sessions();
        let row = row(&skiff, session);
        let watched = watched(&skiff, session);
        assert_eq!(
            (row.get(WORD), watched.get(WORD)),
            (listed.as_ref(), listed.as_ref()),
            "the row and the watch's record of a session on {machine} whose presence \
             says {key} as {said}: {row} and {watched}"
        );
    }
}

// An end of a link reads no row, so it asks the node by session, as
// it asks of a return: the answer says the word where the session's
// row does, and leaves a session that is none out as before.
#[tokio::test]
async fn a_node_asked_of_a_rehearsal_by_a_links_end_says_so_as_its_row_does() {
    for booked in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = standing_in_a_hold(dir.path(), booked, &json!({}));
        let asks = json!({"Returns": ["s-p1", "s-unheard-of"]});
        let asks: Request = serde_json::from_value(asks).expect("an ask this node reads");
        let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
        let mut says = json!({});
        if booked {
            says["s-p1"] = rehearsing(json!({}));
        }
        assert_eq!(
            told,
            json!({"Ok": {"Returns": says}}),
            "of a session in a hold booked as a rehearsal's where {booked}"
        );
    }
}
