//! The Room Light inside the screen whose place holds the light: the
//! room's light as the screen's sensor hears it, measured, with a bar
//! from dark to daylight, which Return copies. Displays.qml built this row
//! from the machine daemon's sensor record (Backlight.js, Power.js's
//! roomLevel) until 2026-11-14; it's served here now, so the shell only
//! draws it (Y2YBTS's rule, 17a4dc7e).

use serde_json::{Value, json};

use super::{Inside, Light, Reading, Words, reading};
use crate::screens::{PLACE, key};

/// The lux the bar is full at: daylight, which a sensor indoors seldom
/// hears, as Power.js's roomLevel took it.
const DAYLIGHT: f64 = 10_000.0;

/// What the sensor hears as a share of the bar, on a logarithm's scale,
/// so a dim room and a bright one each move it as the eye sees them: none
/// for the dark, all for daylight or more.
fn level(lux: f64) -> f64 {
    if lux <= 0.0 {
        return 0.0;
    }
    ((lux + 1.0).log10() / (DAYLIGHT + 1.0).log10()).min(1.0)
}

/// The Room Light's row inside `inside`'s screen, while the room's sensor
/// is there to hear it: what it hears once a lux is read for this look,
/// which Return copies, and until then an ellipsis with no act, whatever
/// keeps it unread. Two of Joel's rules meet on this row: every row has
/// a Return act (2026-10-26), and a list stays where it is under him
/// (2026-10-25: "it needs to be fucking stable and always make sense").
/// The ellipsis is where the launcher lets them meet: its walk of every
/// row doesn't hold one still being read against it, since it copies
/// once it's read (Catalogue.js's acts). Said in the unread words, with
/// no act, the row was counted by that walk on a slow machine
/// (goes-places, 2026-12-15); dropped instead, it left and came back on
/// every look, since the machine daemon lets a sensor's lux go with its
/// last watch and a look's first answer so says none (its main.rs's
/// unheard), and the answer asked by its word went with it. A sensor
/// that never says a lux keeps the ellipsis for good: the machine daemon
/// says the same of one not yet read. The Brightness beside it says a
/// look the machine daemon didn't answer.
#[must_use]
pub fn row(light: &Light, inside: &Inside, read: Reading, words: &Words) -> Option<Value> {
    let sensor = light.sensor.as_ref()?;
    let name = inside.name;
    let heard = sensor.lux.filter(|_| read == Reading::Read);
    let said = heard.map_or_else(|| "\u{2026}".to_owned(), |lux| reading(lux, inside.numbers));
    let acts = if heard.is_some() {
        json!([{"key": "verb:copy", "copy": said}])
    } else {
        json!([])
    };
    Some(json!({
        "key": key(&format!("room:{name}")),
        "thing": format!("{PLACE}:{name}:room"),
        "place": PLACE,
        "kind": "fact",
        "parent": inside.screen,
        "name": (inside.named)("room"),
        "glyph": "",
        "hue": "machine",
        "depth": 1,
        "side": [{"said": said}],
        "graph": {"shape": "bar", "values": [heard.map_or(0.0, level)], "warn": false},
        "note": words.room,
        "acts": acts,
    }))
}

#[cfg(test)]
mod tests;
