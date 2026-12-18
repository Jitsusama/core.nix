//! A door lock's rows: its own, saying where its bolt is, its battery
//! where it's low and whether it answered; its bolt's control, a step in,
//! with Locked and Unlocked inside. Locking is one Return. Unlocking opens
//! the door, so its row does nothing itself and steps into one more,
//! Unlock it Now, whose Return alone sends it, as the shell's other acts
//! that can't be taken back are asked (calendar's moves, firmware's
//! installs).

use serde_json::{Value, json};

use super::{SET, Words, control_rows, key, own, own_row, phrased, thing};
use crate::home::Place;
use crate::home::act::ASK;
use crate::home::locks;
use crate::model::{Lock, Network};

/// The words a lock's bolt stands at, each a phrase of its thing's.
const BOLT: [&str; 3] = ["locked", "unlocked", "jammed"];

/// What a lock's battery and mode are said as, each a phrase of its thing's.
const LEVELS: [&str; 4] = ["high", "medium", "low", "critical"];
const MODES: [&str; 3] = ["normal", "passage", "lockout"];

/// The things a lock's drawer labels its figures by.
const BATTERY: &str = "home:lock:battery";
const MODE: &str = "home:lock:mode";
const AUTO_LOCK: &str = "home:lock:auto-lock";

/// Every lock's rows, each lock's followed by those inside it.
pub(super) fn rows(network: &Network, words: &Words) -> Vec<Value> {
    locks::places(network)
        .iter()
        .flat_map(|(place, lock)| {
            let mut rows = vec![lock_row(place, lock, words)];
            for control in &place.controls {
                rows.extend(control_rows(place, control, words));
            }
            let unlocked = rows
                .iter_mut()
                .find(|row| row["held"]["fill"]["value"] == "unlocked");
            if let Some(row) = unlocked {
                row["acts"] = json!([{"key": "verb:more", "step": "rows"}]);
                let sure = sure_row(place, words);
                rows.push(sure);
            }
            rows
        })
        .collect()
}

/// The lock's own row: where its bolt is, its battery where it's low, in
/// the warning hue as a jammed bolt is, and its figures in its drawer.
fn lock_row(place: &Place, lock: &Lock, words: &Words) -> Value {
    let thing = thing(place.kind);
    let mut side = Vec::new();
    if !place.answering {
        side.push(json!({"said": words.said(thing, "silent", &[]), "hue": "warning"}));
    }
    if let Some(bolt) = lock.bolt.as_deref() {
        let said = phrased(words, thing, bolt, &BOLT);
        side.push(if bolt == "jammed" {
            json!({"said": said, "hue": "warning"})
        } else {
            json!({"said": said})
        });
    }
    let low = lock
        .battery
        .as_deref()
        .filter(|level| matches!(*level, "low" | "critical"));
    if let Some(level) = low {
        let level = phrased(words, thing, level, &LEVELS);
        let said = words.said(thing, "batteryLow", &[("level", &level)]);
        side.push(json!({"said": said, "hue": "warning"}));
    }
    let fact = |label: &str, said: String| json!({"name": words.name(label, &[]), "said": said});
    let mut facts = Vec::new();
    facts.extend(
        lock.battery
            .as_deref()
            .map(|level| fact(BATTERY, phrased(words, thing, level, &LEVELS))),
    );
    facts.extend(
        lock.mode
            .as_deref()
            .map(|mode| fact(MODE, phrased(words, thing, mode, &MODES))),
    );
    if lock.read_at.is_some() {
        let auto = lock.auto_lock_s.map_or_else(
            || words.said(thing, "autoLockOff", &[]),
            |seconds| words.said(thing, "autoLock", &[("n", &seconds.to_string())]),
        );
        facts.push(fact(AUTO_LOCK, auto));
    }
    own_row(
        place,
        &side,
        ("read", place.read_at),
        &json!({"title": place.name, "facts": facts}),
        words,
    )
}

/// The row a step into Unlocked, whose Return alone unlocks the door.
fn sure_row(place: &Place, words: &Words) -> Value {
    let thing = thing(place.kind);
    json!({
        "key": key(place, &["bolt", "unlocked", "sure"]),
        "thing": own(SET, place, &["bolt", "unlocked", "sure"]),
        "place": super::PLACE,
        "kind": "act",
        "name": words.said(thing, "unlockSure", &[("name", place.name)]),
        "hue": "alert",
        "sure": true,
        "parent": key(place, &["bolt", "unlocked"]),
        "depth": 3,
        "side": [],
        "note": [{"said": place.name}],
        "acts": [{
            "key": SET,
            "ask": {"ask": ASK, "do": "set", "device": place.device, "control": "bolt", "to": "unlocked"},
        }],
    })
}

#[cfg(test)]
#[path = "rows_locks_tests.rs"]
mod tests;
