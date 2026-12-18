//! The case of a cell whose session this machine only hears of
//! (wants/relayed.rs), in the place Cells: what its row offers. In a
//! file of its own since it changes with that rule and with nothing
//! else of `cells_place.rs`, whose own cases are near its length.

use crate::contract;

/// A cell whose session this machine only hears of offers nothing
/// that steers it, listening or asking: no Talk, Pause or Park
/// while it listens, and no Answer where it asks, whose Return
/// opened a field for words the node passes on to nobody. Go To
/// and what only reads it stay.
#[test]
fn a_cell_only_heard_of_offers_nothing_that_steers_or_answers_it() {
    let steers = [
        "answer", "talk", "pause", "resume", "park", "wake", "carry", "stop", "close",
    ];
    let acts_of = |asks: bool| {
        let inputs = contract::inputs_but(|realm| {
            let session = &mut realm["session"]["s-skif01"];
            session["here"] = serde_json::json!(false);
            session["machine"] = serde_json::json!("kestrel");
            session["presence"]["relayedFrom"] = serde_json::json!("kestrel");
            if asks {
                session["picks_cross"] = serde_json::json!(true);
                session["presence"]["wants"] = serde_json::json!({"kind": "question",
                    "said": "Which tide?", "forPerson": true,
                    "since": "2026-12-14T11:50:00.000Z",
                    "ask": {"choices": [{"value": "neap"}], "raised": 1}});
            }
        });
        let standing = if asks {
            crate::standing::Standing::Needs
        } else {
            crate::standing::Standing::Quiet
        };
        let place = super::lens(standing);
        let made = contract::made_of(&inputs, &place, &[]);
        let key = format!("row:{}:cell:SKIF01", place.replace("lens:", "lens/"));
        let row = made
            .iter()
            .find(|(key, _)| key.ends_with(":cell:SKIF01"))
            .map_or_else(
                || panic!("no row of SKIF01, sought as {key}"),
                |(_, record)| record["row"].clone(),
            );
        (row["acts"].as_array().into_iter().flatten())
            .filter_map(|act| act["key"].as_str().map(str::to_owned))
            .collect::<Vec<String>>()
    };
    for asks in [false, true] {
        let acts = acts_of(asks);
        let steering: Vec<&String> = acts
            .iter()
            .filter(|key| steers.iter().any(|id| **key == format!("verb:agent:{id}")))
            .collect();
        assert!(
            steering.is_empty() && acts.contains(&"verb:agent:switch".to_owned()),
            "asking {asks}: a cell only heard of offers {steering:?} among {acts:?}"
        );
    }
}
