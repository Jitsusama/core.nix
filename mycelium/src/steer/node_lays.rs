//! What only its node lays on an ordered carry's steer, over
//! whatever whoever asked the carry said of it: the node judges the
//! machine the session goes to and knows its own ways there, so the
//! session's harness reads the node's word of both and never an
//! asker's.

use serde_json::{Map, Value};

/// The field of an ordered carry saying what the machine it goes to
/// takes: the line that machine declares
/// ([`crate::declared::Declared::carry_takes`]), or [`TAKES_UNSAID`].
pub const TAKES: &str = "takes";

/// What an ordered carry's [`TAKES`] says where the machine it goes to
/// declares no such line, or isn't known.
pub const TAKES_UNSAID: &str = "unsaid";

/// The field of an ordered carry saying that the node which tells
/// it sends the parts of the session's scratch to the machine it
/// goes to, by the bulk road ([`crate::bulk`]): `true`, and absent
/// where it sends none. A session's harness packs a scratch past
/// one archive in parts only where it reads it.
pub const BULK: &str = "bulk";

/// The field of an ordered carry saying which pass ahead of the
/// session's scratch stands whole on the machine it goes to
/// ([`crate::ahead`]): its number, from one, and absent where none
/// stands. A session's harness packs only what changed since that
/// pass where it reads it, and the scratch whole where it doesn't.
pub const AHEAD: &str = "ahead";

/// Takes out of `body`, a steer's fields as they were said, each
/// word the node lays that has a shape the node never gives it: on
/// an ordered carry, as `an_order` says it is one, a [`TAKES`] that
/// is no string, and on any steer a [`BULK`] that isn't `true`, or
/// that no ordered carry says, and an [`AHEAD`] that is no whole
/// number from one, or that no ordered carry says. Such a word is
/// passed over, as one of no field is, and refuses nothing, since
/// the node lays its own over it.
pub(super) fn passed_over(body: &mut Map<String, Value>, an_order: bool) {
    if an_order && body.get(TAKES).is_some_and(|takes| !takes.is_string()) {
        body.remove(TAKES);
    }
    if !an_order || body.get(BULK) != Some(&Value::Bool(true)) {
        body.remove(BULK);
    }
    let numbered = |pass: &Value| pass.as_u64().is_some_and(|pass| pass >= 1);
    if !an_order || !body.get(AHEAD).is_some_and(numbered) {
        body.remove(AHEAD);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::AHEAD;
    use crate::steer::Steer;

    /// What the steer `said` is written as says of a pass ahead.
    fn written(said: &Value) -> Option<Value> {
        let steer = Steer::new("HARBOR", said).expect("a steer");
        steer.body.get(AHEAD).cloned()
    }

    // The harness reads the pass its order numbers, so the word is
    // among those a steer is written with.
    #[test]
    fn an_ordered_carry_is_written_with_the_pass_ahead_that_stands_where_it_goes() {
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "memory",
                             "by": "QUAY", "from": "QUAY", "ahead": 3});

        assert_eq!(
            written(&ordered),
            Some(json!(3)),
            "the pass an ordered carry numbers isn't written for the harness"
        );
    }

    #[test]
    fn a_pass_ahead_in_no_shape_the_node_lays_or_on_no_ordered_carry_is_passed_over() {
        let order = |ahead: Value| {
            json!({"act": "ordered-carry", "to": "tern", "why": "memory",
                   "by": "QUAY", "from": "QUAY", "ahead": ahead})
        };
        for odd in [
            json!(0),
            json!(-1),
            json!(2.5),
            json!("3"),
            json!(true),
            json!(null),
        ] {
            assert_eq!(
                written(&order(odd.clone())),
                None,
                "{odd} is written as a pass that stands"
            );
        }
        for other in [
            json!({"act": "carry", "to": "tern", "ahead": 3}),
            json!({"act": "pause", "ahead": 3}),
            json!({"text": "a word", "ahead": 3}),
        ] {
            assert_eq!(
                written(&other),
                None,
                "a steer that orders no carry is written with a pass ahead: {other}"
            );
        }
    }
}
