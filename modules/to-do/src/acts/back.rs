//! His not-now taken back: one act of his, on one to-do by its name,
//! that drops the put-off he gave it, so a to-do he saved for later
//! comes back when he says so and not only when its session says
//! something new.
//!
//! The folder's leaves `mission/settled.json` (settle.rs). One a
//! session on another machine says leaves the daemon's own keeping,
//! named as his other acts on it are, by who says it and what its row
//! shows, and the loop is woken to tell it. Nothing else of his moves:
//! the to-do is then told by what else he said of it, so a done that
//! stood under the put-off is his word again. A put-off is his view
//! alone, and so is its taking back: no session is told.
//!
//! The record of a to-do his put-off stands on gives the ask that takes
//! it back, whole, as `back.ask`, and no other record does. So a
//! surface sends what it was given and builds nothing, and reads from
//! the record that the to-do is his to bring back.
//!
//! His put-off on a far to-do outlives a telling without that to-do,
//! as while its machine is out of reach and nothing kept it here. An
//! act on it then is refused as on a to-do not told, never as on none,
//! and the put-off stays to be taken back once the to-do is told again.
//!
//! The journal is told one line of each taking and one of each
//! refusal with why, so they can be counted.

use std::sync::PoisonError;

use daemon_serve::asks::error;
use serde_json::{Value, json};

use super::{Acts, Afar, Told};
use crate::interface::Act;
use crate::settle::{Refused, no_not_now, refused, taken_back};

/// The act that takes his not-now back.
pub(super) const ACT: &str = "notNowBack";

/// The refusal of a taking back under `code`, which ends on `mends`.
fn kept_back(code: &'static str, what: &str, mends: &str) -> Refused {
    refused(
        code,
        format!("{what}, so no not-now was taken back: {mends}"),
    )
}

/// What the journal is told of his not-now on `item`: taken back, or
/// `refused`, with why in a few words of its own.
fn line(item: &str, refused: Option<&Refused>) -> String {
    let Some(refused) = refused else {
        return format!("<6>todo: he took back his not-now on {item:?}");
    };
    let why = match refused.code {
        "unknown-item" => "no such to-do is told now",
        "not-told" => "its to-do is not told now, and it is still kept",
        "bad-ask" => "its ask named who says the to-do, or what its row said, in no words",
        "changed" => "it is no longer the to-do that was shown",
        "no-not-now" => "none of his stands on it",
        _ => "his word could not be read or written",
    };
    format!("<5>todo: his not-now on {item:?} was not taken back: {why}")
}

/// Lays on the record of each to-do his put-off stands on the ask that
/// takes it back: the folder's naming nobody, and one of `afar` naming
/// who says it and what its row shows, as its other acts' asks do.
pub(super) fn offered(records: &mut [Value], afar: &Afar) {
    for record in records {
        let key = record["key"].as_str();
        let Some(item) = key.and_then(|key| key.strip_prefix("to-do:")) else {
            continue;
        };
        let joel = &record["joel"];
        if joel["said"] != "not now" || joel["current"] != true {
            continue;
        }
        let mut ask = json!({"ask": "act", "act": ACT, "item": item});
        if record["far"] == true {
            let Some(says) = afar.get(item) else {
                continue;
            };
            ask["of"] = json!(says.of);
            ask["said"] = json!(says.shown());
        }
        record["back"] = json!({"ask": ask});
    }
}

impl Acts {
    /// What his taking back of a not-now is answered with, among the
    /// to-dos as last `told`: done once it is dropped, or why not. The
    /// journal is told of each.
    pub(super) fn back(&self, act: &Act, told: &Told) -> Value {
        let taken = self.taken(act, told);
        eprintln!("{}", line(&act.item, taken.as_ref().err()));
        match taken {
            Ok(()) => json!({"done": true}),
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// Drops his not-now on the to-do `act` names, or says why none
    /// was dropped, by the first of these that holds: no such to-do is
    /// told; its sayer or its row is named in no words; it is no longer
    /// the to-do shown; there is nowhere his word is kept; none of his
    /// stands on it.
    fn taken(&self, act: &Act, told: &Told) -> Result<(), Refused> {
        let item = &act.item;
        let is_told = told.to_dos.contains_key(&format!("to-do:{item}"));
        let untold = || {
            kept_back(
                "unknown-item",
                &format!("no to-do {item} is told here now"),
                "where its row still stands once the list is read again, press it there",
            )
        };
        let unread = || {
            kept_back(
                "bad-ask",
                &format!(
                    "the act on {item} named who says the to-do, or what its row said, in no \
                     words, or named one of the two and not the other"
                ),
                "no press mends it, and what sent it must send both as the to-do's record \
                 gives them, and neither where it gives none",
            )
        };
        let Some(of) = &act.of else {
            if !is_told {
                return Err(untold());
            }
            if act.said.is_some() {
                return Err(unread());
            }
            let Some(path) = &self.settled else {
                return Err(refused("refused", "nowhere to keep Joel's word"));
            };
            return taken_back(path, item);
        };
        let at = (item.clone(), of.clone());
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let put_off = far.get(&at).is_some_and(|word| word.field == "notNow");
        if !is_told && put_off {
            let kept = format!(
                "{item} is not told here now, as while its machine is out of reach, so his \
                 not-now on it was not taken back and is still kept: press it again once \
                 its row stands again"
            );
            return Err(refused("not-told", kept));
        }
        if !is_told {
            return Err(untold());
        }
        let shown = act.said.as_deref().unwrap_or_default();
        if of.is_empty() || shown.is_empty() {
            return Err(unread());
        }
        let says = told.afar.get(item).filter(|says| &says.of == of);
        if says.is_none_or(|says| says.shown() != shown) {
            return Err(kept_back(
                "changed",
                &format!("{item} is no longer the to-do that was shown"),
                "its row as it reads now shows what can be done with it",
            ));
        }
        if !put_off {
            return Err(no_not_now(item));
        }
        far.remove(&at);
        drop(far);
        (self.wake)();
        Ok(())
    }
}
