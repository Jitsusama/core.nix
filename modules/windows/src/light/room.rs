//! The Room Light inside the screen whose place holds the light: the
//! room's light as the screen's sensor hears it, measured, with a bar
//! from dark to daylight, which Return copies. Displays.qml built this row
//! from the machine daemon's sensor record (Backlight.js, Power.js's
//! roomLevel) until 2026-11-14; it's served here now, so the shell only
//! draws it (Y2YBTS's rule, 17a4dc7e).

use serde_json::{Value, json};

use super::{Inside, Reading, Seen, UNSAID, Words, reading};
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
/// which Return copies. Two of Joel's rules meet on this row: every row
/// has a Return act (2026-10-26), and a list stays where it is under him
/// (2026-10-25: "it needs to be fucking stable and always make sense").
/// The machine daemon lets a sensor's lux go with its last watch, so a
/// look's first answer says none (its main.rs's unheard) and the lux
/// follows in a change: dropped until then, the row left and came back
/// on every look, and the answer asked by its word went with it. So
/// with no lux it stays, and says which of two things that is. In the
/// look's first second the lux is on its way: an ellipsis with no act,
/// which the launcher's walk of every row doesn't hold against a row,
/// since it copies once it's read (Catalogue.js's acts). Past that
/// second nothing is on its way, and an ellipsis there read as loading
/// for good, unseen by that walk (a review, 2026-12-15): the row says
/// what the screen's drawer does, that the light isn't read yet, the
/// lux the backlight program last heard, or that no light is heard,
/// and Return copies it.
#[must_use]
pub fn row(seen: &Seen, inside: &Inside, words: &Words) -> Option<Value> {
    let sensor = seen.light.sensor.as_ref()?;
    let name = inside.name;
    let read = seen.reading == Reading::Read;
    let last = seen.light.settled.as_ref().and_then(|settled| settled.lux);
    // The lux the bar is drawn at, and what the row says.
    let (heard, said) = match sensor.lux.filter(|_| read) {
        Some(lux) => (Some(lux), reading(lux, inside.numbers)),
        None if seen.early => (None, UNSAID.to_owned()),
        None if !read => (None, words.said("unread").to_owned()),
        None => (
            last,
            last.map_or_else(
                || words.said("no-light").to_owned(),
                |lux| reading(lux, inside.numbers),
            ),
        ),
    };
    let acts = if said == UNSAID {
        json!([])
    } else {
        json!([{"key": "verb:copy", "copy": said}])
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
