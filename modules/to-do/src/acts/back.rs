//! A word of his taken back: one act of his, on one to-do by its name,
//! that drops the put-off he gave it, or his clear on it, so a to-do
//! he saved for later or cleared comes back when he says so and not
//! only when its session says something new.
//!
//! The folder's leaves `mission/settled.json` (settle.rs). One a
//! session on another machine says leaves the daemon's own keeping,
//! named as his other acts on it are, by who says it and what its row
//! shows, and the loop is woken to tell it. Nothing else of his moves:
//! the to-do is then told by what else he said of it, so a done that
//! stood under a put-off, or a put-off under a clear, is his word
//! again. A put-off is his view alone, and so is its taking back: no
//! session is told. A clear's owner was told of it, so that owner is
//! owed that it was taken back (owner.rs).
//!
//! The record of a to-do his put-off or his clear stands on gives the
//! ask that takes it back, whole, as `back.ask`, and no other record
//! does; one that is neither done nor cleared gives the ask that
//! clears it, as `clear.ask`. So a surface sends what it was given and
//! builds nothing, and reads from the record what is his to do.
//!
//! His word on a far to-do outlives a telling without that to-do, as
//! while its machine is out of reach and nothing kept it here. An act
//! on it then is refused as on a to-do not told, never as on none, and
//! his word stays to be taken back once the to-do is told again.
//!
//! The journal is told one line of each taking and one of each
//! refusal with why, so they can be counted.

use std::sync::PoisonError;

use daemon_serve::asks::error;
use serde_json::{Value, json};

use super::{Acts, Afar, Told, clear};
use crate::interface::Act;
use crate::settle::{CLEAR, NOT_NOW, Refused, Taken, refused, taken_back};

/// The act that takes his not-now back.
const NOT_NOW_BACK: &str = "notNowBack";

/// The act that takes his clear back.
const CLEAR_BACK: &str = "clearBack";

/// Which word of his the act `act` takes back, if it takes one back.
pub(super) fn taken_by(act: &str) -> Option<Taken> {
    match act {
        NOT_NOW_BACK => Some(NOT_NOW),
        CLEAR_BACK => Some(CLEAR),
        _ => None,
    }
}

/// The refusal under `code` of a taking back of `taken`, which ends on
/// `mends`.
fn kept_back(taken: Taken, code: &'static str, what: &str, mends: &str) -> Refused {
    let name = taken.name;
    refused(
        code,
        format!("{what}, so no {name} was taken back: {mends}"),
    )
}

/// What the journal is told of his word `taken` on `item`: taken back,
/// or `refused`, with why in a few words of its own.
fn line(taken: Taken, item: &str, refused: Option<&Refused>) -> String {
    let name = taken.name;
    let Some(refused) = refused else {
        return format!("<6>todo: he took back his {name} on {item:?}");
    };
    let why = match refused.code {
        "unknown-item" => "no such to-do is told now",
        "not-told" => "its to-do is not told now, and it is still kept",
        "bad-ask" => "its ask named who says the to-do, or what its row said, in no words",
        "changed" => "it is no longer the to-do that was shown",
        "refused" => "his word could not be read or written",
        _ => "none of his stands on it",
    };
    format!("<5>todo: his {name} on {item:?} was not taken back: {why}")
}

/// Lays on each to-do's record the asks that are his to give on it
/// beside its acts: on one his put-off or his clear stands on, the ask
/// that takes that back; on one neither done nor cleared, the ask that
/// clears it. The folder's names nobody, and one of `afar` names who
/// says it and what its row shows, as its other acts' asks do.
pub(super) fn offered(records: &mut [Value], afar: &Afar) {
    for record in records {
        let key = record["key"].as_str();
        let Some(item) = key.and_then(|key| key.strip_prefix("to-do:")) else {
            continue;
        };
        let says = afar.get(item);
        if record["far"] == true && says.is_none() {
            continue;
        }
        let ask = |act: &str| {
            let mut ask = json!({"ask": "act", "act": act, "item": item});
            if let Some(says) = says.filter(|_| record["far"] == true) {
                ask["of"] = json!(says.of);
                ask["said"] = json!(says.shown());
            }
            json!({"ask": ask})
        };
        let joel = &record["joel"];
        let stands = joel["said"].as_str().filter(|_| joel["current"] == true);
        let back = match stands {
            Some("not now") => Some(ask(NOT_NOW_BACK)),
            Some("cleared") => Some(ask(CLEAR_BACK)),
            _ => None,
        };
        let clear =
            (record["state"] != "done" && stands != Some("cleared")).then(|| ask(clear::ACT));
        if let Some(back) = back {
            record["back"] = back;
        }
        if let Some(clear) = clear {
            record["clear"] = clear;
        }
    }
}

impl Acts {
    /// What his taking back of his word `taken` is answered with, among
    /// the to-dos as last `told`: done once it is dropped, or why not.
    /// The journal is told of each.
    pub(super) fn back(&self, taken: Taken, act: &Act, told: &Told) -> Value {
        let dropped = self.dropped(taken, act, told);
        eprintln!("{}", line(taken, &act.item, dropped.as_ref().err()));
        match dropped {
            Ok(()) => json!({"done": true}),
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// Whether his word `taken` is kept here on the far to-do `at`
    /// names, by its key and who says it.
    fn stands(&self, taken: Taken, at: &(String, String)) -> bool {
        if taken == CLEAR {
            let cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
            return cleared.holds(&at.0, &at.1);
        }
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        far.get(at).is_some_and(|word| word.field == taken.field)
    }

    /// Drops his word `taken` on the to-do `act` names, or says why
    /// none was dropped, by the first of these that holds: no such
    /// to-do is told; its sayer or its row is named in no words; it is
    /// no longer the to-do shown; there is nowhere his word is kept;
    /// none of his stands on it.
    fn dropped(&self, taken: Taken, act: &Act, told: &Told) -> Result<(), Refused> {
        let (item, name) = (&act.item, taken.name);
        let is_told = told.to_dos.contains_key(&format!("to-do:{item}"));
        let untold = || {
            kept_back(
                taken,
                "unknown-item",
                &format!("no to-do {item} is told here now"),
                "where its row still stands once the list is read again, press it there",
            )
        };
        let unread = || {
            kept_back(
                taken,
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
            return taken_back(path, taken, item);
        };
        let at = (item.clone(), of.clone());
        let stands = self.stands(taken, &at);
        if !is_told && stands {
            let kept = format!(
                "{item} is not told here now, as while its machine is out of reach, so his \
                 {name} on it was not taken back and is still kept: press it again once \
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
                taken,
                "changed",
                &format!("{item} is no longer the to-do that was shown"),
                "its row as it reads now shows what can be done with it",
            ));
        }
        if !stands {
            return Err(taken.none_on(item));
        }
        if taken == CLEAR {
            let mut cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
            cleared.drop_on(&at.0, &at.1)?;
        } else {
            let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
            far.remove(&at);
        }
        (self.wake)();
        Ok(())
    }
}
