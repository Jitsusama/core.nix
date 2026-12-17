//! How this machine's take went, asked by the machine at the far end
//! of a link this machine's own node dialled.
//!
//! A machine made by a provider's program is reached by that program
//! alone, and its dial proves no name. Such a machine asks the one
//! that made it how its take went, and is answered: the answer names
//! no session, holds nothing the asker chose and changes nothing
//! here, and this node chose where its program dialled. A dial that
//! pins no name at all is answered nothing, as before.

use super::*;

/// What skiff says of how its take went to an end its link proved
/// in no way it answers by.
const UNPROVED: &str = "skiff says how its take went only to a machine its link proved, by its \
                        key or by skiff's own dial of it, which this one didn't";

/// What skiff answers tern's ask of how its take went, as JSON,
/// over a link skiff's node dialled over a connection `shaped` so,
/// and each ask of a take its node heard for it.
async fn stood_asked_over(shaped: fn(Connection) -> Connection) -> (Value, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("skiff's folder");
    let mut asks = standing_node(&steering(&kept).node);
    let (mut lines, mut far, _its_nodes) = skiff_a_made_asking_tern(&kept, shaped).await;
    far.write_all(b"{\"Stood\":{\"ask\":1}}\n")
        .await
        .expect("tern asks");
    let mut answers = started_for(&mut lines, &[1]).await;
    let answer = answers.remove(&1).expect("answered");
    let answer = serde_json::to_value(answer).expect("a reply is JSON");
    // The ask is answered only once its node answered or its end
    // refused it, so all the node was asked is heard by now.
    let asked = std::iter::from_fn(|| asks.try_recv().ok())
        .filter(|asked| asked.get("Stood").is_some())
        .collect();
    (answer, asked)
}

/// A provider's program's dial of the place named tern.
pub(super) fn placed_at_tern(connection: Connection) -> Connection {
    Connection {
        way: Some("lender tern".to_owned()),
        ..dialled_by_a_program(connection)
    }
}

// A dial by a provider's program proves no name, and a worker so
// made has nothing else to prove it to its maker: refused, it reads
// its maker's take nowhere. The dial is this node's own, at a place
// this node was told, so the machine it reached is answered, whether
// or not the place is the name it says.
#[tokio::test]
async fn a_machine_this_nodes_program_dialled_is_answered_how_a_take_went() {
    type Shaped = fn(Connection) -> Connection;
    let answered: Value = serde_json::from_str(STOOD).expect("what its node answers");
    let dials: [(&str, Shaped); 2] = [
        ("at a place that isn't its name", dialled_by_a_program),
        ("at the place it names itself as", placed_at_tern),
    ];
    for (place, shaped) in dials {
        let (answer, asked) = stood_asked_over(shaped).await;
        assert_eq!(answer, answered, "{place}: as its node answered");
        assert_eq!(
            asked,
            [json!({"Stood": {"machine": "skiff"}})],
            "{place}: its node is asked of skiff alone, and told nothing of the asker"
        );
    }
}

// This node's own `--ssh` pins no name, so its far end is held to
// nothing but its hello, and is told nothing of this machine's take.
#[tokio::test]
async fn a_machine_this_nodes_own_ssh_dialled_is_refused_how_a_take_went() {
    let (answer, asked) = stood_asked_over(as_it_came).await;
    assert_eq!(answer, json!({"Err": UNPROVED}), "refused, and told why");
    assert_eq!(asked, [Value::Null; 0], "and its node is asked nothing");
}
