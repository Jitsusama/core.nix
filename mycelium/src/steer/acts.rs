//! The acts a steer may name, and the shape of the one that carries
//! nothing but when it was asked and who asks: a park.

use serde_json::{Map, Value};

use crate::carry::ordered;

/// What the person may do besides talk, as the harness's `STEER_ACTS`
/// says: close ends a session for good, where stop only interrupts it,
/// and carry ends it here once its work is carried for the machine `to`
/// names; fill puts its words in the session's prompt for the person to
/// send, and move takes it into a host or back out of one, as `to` says;
/// answer answers an open ask, by the `want` it raised, with a choice's
/// `value` or the person's words as `other`, or a look on the person's
/// list, by its `look` id, with a choice's `value` only; park puts a
/// session to sleep until something wakes it, saying when it was asked
/// as `at` and nothing else. An ordered carry is an orchestrator's, never
/// the person's (`carry::ordered`).
pub(super) const ACTS: [&str; 10] = [
    "pause",
    "resume",
    "fill",
    "stop",
    "close",
    "carry",
    "move",
    "answer",
    PARK,
    ordered::ACT,
];

/// Every act a node takes in a steer: those it delivers, the wake it
/// keeps to itself, and the carry a session asks of itself, so what says
/// them, such as `mycelium steer`'s help, can be held to them.
pub fn acts() -> impl Iterator<Item = &'static str> {
    ACTS.into_iter().chain([WAKE, ordered::ITSELF])
}

/// The act that parks a session, as the harness's parking steer reads it:
/// `{"act": "park", "at": <when>, "from": <who>}`, and nothing more.
pub(super) const PARK: &str = "park";

/// The `from` of a steer a program of the machine's wrote, as the
/// harness reads it: in these letters and no others. Only such a steer
/// says `by` outside an ordered carry, naming that program.
pub(super) const MACHINE: &str = "machine";

/// The fields only an answer carries.
pub(super) const ANSWERING: [&str; 4] = ["want", "look", "value", "other"];

/// Where a move goes, as the harness's `MOVE_TARGETS` says: a host of
/// its realm, by kind, or plain pi.
pub(super) const MOVES: [&str; 3] = ["attended", "background", "pi"];

/// The act that only wakes a parked session, as the launcher's Wake
/// does: nothing goes in its inbox, since the harness has no such act,
/// and its holder's wake file is written on the machine it is parked on.
pub(super) const WAKE: &str = "wake";

/// Whether `act` is one whose steer carries only its act, when it was
/// asked and who asks: a park. It goes with no talk.
pub(super) fn bare(act: Option<&str>) -> bool {
    act == Some(PARK)
}

/// Why `body`, whose act is `act`, isn't the park it says it is, where
/// `act` is one ([`bare`]): it says when it was asked, as `at`, and
/// carries only its act, `at` and `from`.
pub(super) fn bare_as_said(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    if !bare(act) {
        return Ok(());
    }
    let named = "a park";
    let at = body.get("at").and_then(Value::as_str).unwrap_or("");
    if at.trim().is_empty() {
        return Err(format!("{named} says when it was asked, as `at`"));
    }
    if let Some(other) = body
        .keys()
        .find(|field| !["act", "at", "from"].contains(&field.as_str()))
    {
        return Err(format!(
            "{named} carries only act, at and from, not {other}"
        ));
    }
    Ok(())
}
