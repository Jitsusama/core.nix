//! Each saying once among the decision lines kept, however often a
//! round weighed again wrote its line down.

use std::collections::BTreeMap;

use serde_json::Value;

use super::text;

/// Each saying among `lines` once, in the order each was first written
/// down: its line as last written, and when it was heard as what that
/// line makes of it. A round weighed again, its mark never kept or its
/// key since forgotten, writes a message's line a second time, and
/// that is the same saying, no later than it was; what the later
/// weighing made of it is what an alert's row shows and Joel's press
/// takes (src/acts.rs).
///
/// A line that is its saying `anew` after the one written before it
/// for its key is heard as that when it was written, and the lines
/// after it are no later than that. A line that gives no key is a
/// saying of its own.
pub(super) fn sayings<'a>(
    lines: impl Iterator<Item = &'a Value>,
    anew: impl Fn(&Value, &Value) -> bool,
) -> Vec<(&'a Value, u64)> {
    let heard = |line: &Value| line["heard_at"].as_u64().unwrap_or(0);
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said: Vec<(&Value, u64)> = Vec::new();
    for line in lines {
        let place = match text(line, "key") {
            "" => said.len(),
            key => *places.entry(key).or_insert(said.len()),
        };
        match said.get_mut(place) {
            Some((kept, first)) => {
                *first = if anew(kept, line) {
                    heard(line)
                } else {
                    (*first).min(heard(line))
                };
                *kept = line;
            }
            None => said.push((line, heard(line))),
        }
    }
    said
}

/// Whether `line` makes an alert's saying anew after the line `before`
/// it for its key: its verdict isn't that one's, as of a message
/// edited between two weighings, or it is live where that one was in
/// shadow, whose words and presses no row offered. No press made
/// before it was so answers it, and what a week offers it for runs
/// from then. A line in shadow after a live one is no later than that
/// one: heard anew it would be its thread's latest, and take a live
/// row out of what is served.
pub(super) fn alert_anew(before: &Value, line: &Value) -> bool {
    let gone_live = before["shadow"] != false && line["shadow"] == false;
    before["verdict"] != line["verdict"] || gone_live
}
