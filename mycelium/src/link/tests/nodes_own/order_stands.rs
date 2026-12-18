//! What a worker machine's end of its maker's link, or of a link
//! with a machine beside it held to its name, hands its own node
//! of a program's carry: beside who asks and why, how long the
//! order stands, or that it is taken back, each as it was said.

use super::*;

/// What skiff's node is asked, once, as kestrel, which made it,
/// asks skiff over a link its key proved to carry a quest's session
/// to wren for a program that says `asked`. The frame is read from
/// its words, as an end reads one.
async fn handed_its_node(asked: &Value) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut heard = refusing_node(&starting.node);
    let (mut lines, mut far_writing) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let carry: Frame = serde_json::from_value(json!({"Carry": {
        "ask": 1, "quest": "QEST-20261115-HARBOR", "to": "wren", "asked": asked,
    }}))
    .expect("a carry's frame");
    says(&mut far_writing, &[carry]).await;
    let answered = started_for(&mut lines, &[1]).await;
    assert!(answered.contains_key(&1), "the ask is answered");
    let asked: Vec<String> = std::iter::from_fn(|| heard.try_recv().ok()).collect();
    let [line] = asked.as_slice() else {
        panic!("its node is asked once: {asked:?}");
    };
    serde_json::from_str(line).expect("its node is asked in JSON")
}

// The end named the unit and its reason to its node and nothing
// else a program said, so a carry asked with how long its order
// stands reached the node as one whose order a refusal spends.
#[tokio::test]
async fn a_programs_carry_reaches_the_machines_node_saying_how_long_its_order_stands() {
    let asked = json!({"unit": "mover.service", "why": "wren has more room", "stands": 1200});
    assert_eq!(
        handed_its_node(&asked).await,
        json!({"CarryAsked": {
            "quest": "QEST-20261115-HARBOR", "to": "wren", "from": "kestrel",
            "unit": "mover.service", "why": "wren has more room", "stands": 1200,
        }}),
        "told for how many seconds the order stands, beside who asks and why"
    );
}

// A taking back says no reason, so that a node from before one
// refuses it as a carry. The end hands it on as said: were the word
// dropped here, a node of this build would refuse it so too.
#[tokio::test]
async fn a_programs_taking_back_reaches_the_machines_node_as_withdrawn() {
    let asked = json!({"unit": "mover.service", "why": "", "withdrawn": true});
    assert_eq!(
        handed_its_node(&asked).await,
        json!({"CarryAsked": {
            "quest": "QEST-20261115-HARBOR", "to": "wren", "from": "kestrel",
            "unit": "mover.service", "why": "", "withdrawn": true,
        }}),
        "told that the order is taken back, with no reason"
    );
}

// The ruling of mycelium's node code's owner: a paid node empties
// a machine it didn't make, and a worker's end
// refused a machine beside it every carry before its node was asked
// anything, so that node's program moved no session. A program's
// carry from a machine beside this one that a key proved goes to
// this machine's node, which judges whose word it takes; said with
// the person's mark it is refused whole, as its maker's is.
#[tokio::test]
async fn a_carry_a_program_on_a_machine_beside_asks_is_handed_to_the_machines_node() {
    let (why, asked) = programs_carry_asked_of_skiff(Carrier::Sibling, false).await;
    assert_eq!(
        asked,
        [
            "{\"CarryAsked\":{\"quest\":\"QEST-20261115-HARBOR\",\"to\":\"wren\",\
          \"from\":\"tern\",\"unit\":\"mover.service\",\"why\":\"wren has more room\"}}"
        ],
        "its node is asked once, told which machine's program asks and why: {why}"
    );
    assert_eq!(
        why, "it answers none",
        "and the far end hears what that node answered"
    );
    let (why, asked) = programs_carry_asked_of_skiff(Carrier::Sibling, true).await;
    assert_eq!(
        (why.as_str(), asked.len()),
        (
            "tern said both that it saw the person ask and that a program of its own \
             asks, so skiff carries none of QEST-20261115-HARBOR's sessions for it",
            0
        ),
        "said both ways it is refused, its node asked nothing: {asked:?}"
    );
}
