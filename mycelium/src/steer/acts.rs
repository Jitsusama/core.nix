//! The acts a steer may name, and the shape of the two that carry
//! nothing but when they were asked and who asks: a park and an again.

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
/// as `at` and nothing else. An again asks a session to begin again on
/// its own conversation ([`AGAIN`]), and a laid tells one that an ask
/// it raised lies at the person's side ([`LAID`]). An ordered carry is
/// an orchestrator's, never the person's (`carry::ordered`).
pub(super) const ACTS: [&str; 12] = [
    "pause",
    "resume",
    "fill",
    "stop",
    "close",
    "carry",
    "move",
    "answer",
    PARK,
    AGAIN,
    LAID,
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

/// The act that asks a session to begin again on its own conversation,
/// by its harness's own checks: `{"act": "again", "at": <when>, "from":
/// <who>}`, and nothing more. The session's harness judges it as it
/// judges a harness laid on its machine, names its hold's next start
/// itself (`AgainOwn`) and quits as parked, or stays and says to
/// whoever asked what keeps it. The node only delivers the word: it
/// names no start and ends no program for it. It is not a regrow, by
/// which a node brings back, under a new hold, a session whose program
/// no longer presents: an again is taken only by a program that runs.
pub(super) const AGAIN: &str = "again";

/// The act that tells a session the ask it raised lies at the person's
/// side, said once by whatever lays it there: `{"act": "laid", "want":
/// <the ask>, "raised": <which showing>}`. It answers nothing, so it
/// names no look, choice or words ([`super::answering::laid`]), and
/// it asks nothing of its session: a node wakes no parked session for
/// one and counts it as no steer that waits, yet writes it where a
/// park that asks what is already so is written nowhere, since the
/// session reads it as it next wakes.
pub(super) const LAID: &str = "laid";

/// The `from` of a steer a program of the machine's wrote, as the
/// harness reads it: in these letters and no others. Only such a steer
/// says `by` outside an ordered carry, naming that program.
pub(super) const MACHINE: &str = "machine";

/// The fields only an answer carries.
pub(super) const ANSWERING: [&str; 5] = ["want", "look", "value", "other", "cleared"];

/// Where a move goes, as the harness's `MOVE_TARGETS` says: a host of
/// its realm, by kind, or plain pi.
pub(super) const MOVES: [&str; 3] = ["attended", "background", "pi"];

/// The act that only wakes a parked session, as the launcher's Wake
/// does: nothing goes in its inbox, since the harness has no such act,
/// and its holder's wake file is written on the machine it is parked on.
pub(super) const WAKE: &str = "wake";

/// Whether `act` is one whose steer carries only its act, when it was
/// asked and who asks: a park or an again. Neither goes with a talk.
pub(super) fn bare(act: Option<&str>) -> bool {
    matches!(act, Some(PARK | AGAIN))
}

/// Why `body`, whose act is `act`, isn't the park or the again it says
/// it is, where `act` is either ([`bare`]): each says when it was asked,
/// as `at`, and carries only its act, `at` and `from`.
pub(super) fn bare_as_said(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    let Some(act) = act.filter(|act| bare(Some(act))) else {
        return Ok(());
    };
    let named = if act == PARK { "a park" } else { "an again" };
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
