//! An answer as it is pressed: the one road it takes from the daemon's
//! socket, whichever wants it is held to.
//!
//! His answer to an ask whose session is unheard is kept for when it
//! says the ask again and never steered at a session nothing hears
//! (kept.rs). One to a session that is heard is steered through the
//! node, and kept all the same where the node won't hand it on
//! (the crate's `unreached.rs`). It stood in main.rs, as part of what
//! answers the daemon's own asks, until a hand's answer to what a
//! rehearsal asks had to take the same road (rehearsed.rs): two
//! copies of it would have let the rehearsal show a road his answer
//! doesn't take.

use std::path::Path;
use std::sync::mpsc;

use serde_json::{Value, json};

use super::Wants;
use crate::sources::Heard;
use crate::unreached;

/// Whether the node may have taken the ask `answer` is to: it answered
/// with no error, or was sent it and fell silent, so what came of it may
/// yet come back through its watches.
#[must_use]
pub fn node_took(answer: &Value) -> bool {
    answer
        .get("error")
        .is_none_or(|error| error["code"] == "unanswered")
}

/// What the daemon answers the answer `said`, held to `wants`, at `now`
/// on the surface it was `pressed` on: kept where its session is
/// unheard, steered through the node at `node` where it is heard, and
/// kept, never refused him, where the node wouldn't hand it on. The
/// loop is `told` he asked, and again once the node has taken it, so
/// what the answer changes shows at once (floor.rs), and what it is to
/// keep. None for any ask but an answer.
pub fn answer(
    wants: &Wants,
    said: &Value,
    node: Option<&Path>,
    (now, pressed): (u128, Option<&'static str>),
    told: &mpsc::Sender<Heard>,
) -> Option<Value> {
    if said["ask"] == "answer" {
        let _ = told.send(Heard::Asked);
    }
    // His answer to what a session asks while it is unheard is kept
    // for when it says the ask again, never steered at it now.
    if let Some(kept) = wants.kept_answer_by(said, node, now, pressed) {
        return Some(match kept {
            Ok((address, answer)) => {
                let at = i64::try_from(now).unwrap_or(0);
                let kept = Heard::KeptAnswer(address.clone(), answer, at);
                let _ = told.send(kept.as_weighed());
                json!({"kept": address})
            }
            Err(refused) => unreached::said(said, refused),
        });
    }
    let answered = wants.answer_by(said, node, now, pressed)?;
    if node_took(&answered) {
        let _ = told.send(Heard::Asked);
    }
    // One the node wouldn't hand on is kept, never refused him.
    Some(unreached::kept(wants, said, answered, (now, pressed), told))
}
