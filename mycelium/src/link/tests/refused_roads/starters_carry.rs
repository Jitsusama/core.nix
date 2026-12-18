//! A carry the starter of a lane asks from the machine it stands on:
//! which links hand it to the node, as what, and what its refusal
//! over any other says works.
//!
//! A carry that said who asks was taken from the machine that made
//! this one alone, as a program's, and a word beside the unit and the
//! reason was read past. So a cell on a machine beside the one its
//! lane runs on was refused the carry before any node was asked, and
//! the same words from the maker were carried on the maker's word.
//! These hold the end to handing a carry that names a lane's starter
//! to its node as a request of its own, naming the machine the link
//! proved, and to refusing it itself where the same frame also says
//! the person asked or orders what a starter orders none of, or comes
//! over a link nothing proved.

use super::*;

/// The hypha whose lane is asked carried.
const QUEST: &str = "QEST-20261115-HARBOR";

/// What skiff, a machine kestrel made, answers `carrier`'s ask that
/// it carry [`QUEST`]'s lane to wren for the cell that started it,
/// the frame saying `more` beside that, and each ask its node was
/// put from that ask on. The frame is read from its words, as an
/// end reads one. The node refuses each ([`refusing_node`]).
async fn starters_carry_asked_of_skiff(carrier: Carrier, more: Value) -> (String, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut heard = refusing_node(&starting.node);
    let (mut lines, mut far_writing) = skiff_opened_by(carrier, &kept, starting).await;
    let mut carry = json!({"Carry": {
        "ask": 1, "quest": QUEST, "to": "wren",
        "asked": {"unit": "ab12cd34", "why": "tern is to be emptied",
                  "starter": {"cell": "OSPREY", "held": "5e551011"}},
    }});
    for (key, value) in more.as_object().into_iter().flatten() {
        if key == "checked" {
            carry["Carry"][key] = value.clone();
        } else {
            carry["Carry"]["asked"][key] = value.clone();
        }
    }
    let carry: Frame = serde_json::from_value(carry).expect("a carry's frame");
    says(&mut far_writing, &[carry]).await;
    let reply = started_for(&mut lines, &[1]).await.remove(&1);
    let why = reply
        .expect("answered")
        .expect_err("no carry here ends well");
    let asked = std::iter::from_fn(|| heard.try_recv().ok())
        .map(|line| serde_json::from_str(&line).expect("an ask is JSON"))
        .collect();
    (why, asked)
}

/// The one request skiff's node is handed for that carry, asked over
/// the link from `from`.
fn handed_from(from: &str) -> Value {
    json!({"CarryStart": {
        "quest": QUEST, "to": "wren", "from": from,
        "unit": "ab12cd34", "why": "tern is to be emptied",
        "starter": {"cell": "OSPREY", "held": "5e551011"},
    }})
}

// A cell stands on the machine beside the one its lane runs on, as
// often as on any other, and that machine's end took a carry that
// said its asker from its maker alone: the cell was refused before
// its lane's node was asked. The end hands the node one request,
// naming the machine its key proved, and answers what the node
// does.
#[tokio::test]
async fn a_carry_a_lanes_starter_asks_from_beside_is_handed_to_the_node_as_a_request_of_its_own() {
    let (why, asked) = starters_carry_asked_of_skiff(Carrier::Sibling, json!({})).await;
    assert_eq!(
        asked,
        [handed_from("tern")],
        "its node is asked once, told the machine the cell asks from, its hold and its lane's"
    );
    assert_eq!(
        why, "it answers none",
        "and the far end hears what that node answered"
    );
}

// The same words from the machine that made this one were read as a
// program's, the starter read past, and carried on that machine's
// word. They reach the node as a starter's carry now, which it
// judges by its own book, and never as a program's.
#[tokio::test]
async fn a_carry_that_names_a_starter_reaches_the_node_as_no_programs_even_from_its_maker() {
    let (why, asked) = starters_carry_asked_of_skiff(Carrier::Maker, json!({})).await;
    assert_eq!(
        asked,
        [handed_from("kestrel")],
        "its node is asked a starter's carry from its maker, and no program's: {asked:?}"
    );
    assert_eq!(
        why, "it answers none",
        "and the far end hears what that node answered"
    );
}

// What the end refuses itself, its node asked nothing, each in words
// that end on what works: a carry said both as the person's and as a
// cell's, one that orders what stands or takes an order back, which
// a starter does neither of, and one over a link nothing proved.
#[tokio::test]
async fn a_starters_carry_is_refused_before_the_node_with_the_persons_mark_an_order_or_no_proof() {
    let marked = json!({"checked": true});
    let (why, asked) = starters_carry_asked_of_skiff(Carrier::Maker, marked).await;
    assert_eq!(
        (why.as_str(), asked.len()),
        (
            "skiff carries none of QEST-20261115-HARBOR's sessions for kestrel, which said \
             both that it saw the person ask and that a session of its own asks: ask as one",
            0
        ),
        "said both ways it is refused, its node asked nothing: {asked:?}"
    );
    let ordered = "skiff carries none of QEST-20261115-HARBOR's sessions for tern, which said \
                   an order that stands or one taken back for a lane's starter, who orders \
                   neither: ask the carry alone";
    for order in [json!({"stands": 600}), json!({"withdrawn": true})] {
        let (why, asked) = starters_carry_asked_of_skiff(Carrier::Sibling, order.clone()).await;
        assert_eq!(
            (why.as_str(), asked.len()),
            (ordered, 0),
            "a starter's carry that says {order} is refused, its node asked nothing: {asked:?}"
        );
    }
    let (why, asked) = starters_carry_asked_of_skiff(Carrier::Unkeyed, json!({})).await;
    assert!(
        why.starts_with(
            "skiff carries a lane for its starter only when asked over a link its key \
             proved, which this one isn't"
        ),
        "a link no key proved carries for no starter: {why}"
    );
    assert!(asked.is_empty(), "and its node is asked nothing: {asked:?}");
}
