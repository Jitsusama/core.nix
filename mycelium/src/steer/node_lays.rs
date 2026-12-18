//! What only its node lays on an ordered carry's steer, over
//! whatever whoever asked the carry said of it: the node judges the
//! machine the session goes to and knows its own ways there, so the
//! session's harness reads the node's word of both and never an
//! asker's.

use serde_json::{Map, Value};

use crate::carry::ordered;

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

/// Takes out of `body`, a steer's fields as they were said, each
/// word the node lays that has a shape the node never gives it: on
/// an ordered carry, as its act says it is one, a [`TAKES`] that
/// is no string, and on any steer a [`BULK`] that isn't `true`, or
/// that no ordered carry says. Such a word is passed over, as one
/// of no field is, and refuses nothing, since the node lays its own
/// over it.
pub(super) fn passed_over(body: &mut Map<String, Value>) {
    let an_order = body.get("act").and_then(Value::as_str) == Some(ordered::ACT);
    if an_order && body.get(TAKES).is_some_and(|takes| !takes.is_string()) {
        body.remove(TAKES);
    }
    if !an_order || body.get(BULK) != Some(&Value::Bool(true)) {
        body.remove(BULK);
    }
}
