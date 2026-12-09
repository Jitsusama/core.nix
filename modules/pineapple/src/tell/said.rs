//! Each saying once among the decision lines kept, however often a
//! round weighed again wrote its line down.

use std::collections::BTreeMap;

use serde_json::Value;

use super::text;

/// Each saying among `lines` once, in the order each was first written
/// down: its line as last written, and when it was heard as what that
/// line makes of it, which is since its lines last came to make that
/// of it. A round weighed again, its mark never kept or its key since
/// forgotten, writes a message's line a second time, and that is the
/// same saying, no later than it was; what the later weighing made of
/// it is what an alert's row shows and Joel's press takes
/// (src/acts.rs).
///
/// A line whose verdict isn't the one written before it for its key,
/// as of a message edited between two weighings, or that is live where
/// that one was in shadow, which is never served, or the other way
/// about, is heard as that when it was written: no press made before
/// it was so answers it, and what a week offers it for runs from then.
/// A line that gives no key is a saying of its own.
pub(super) fn sayings<'a>(lines: impl Iterator<Item = &'a Value>) -> Vec<(&'a Value, u64)> {
    let heard = |line: &Value| line["heard_at"].as_u64().unwrap_or(0);
    let shadow = |line: &Value| line["shadow"] != false;
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said: Vec<(&Value, u64)> = Vec::new();
    for line in lines {
        let place = match text(line, "key") {
            "" => said.len(),
            key => *places.entry(key).or_insert(said.len()),
        };
        match said.get_mut(place) {
            Some((kept, first)) => {
                let same = kept["verdict"] == line["verdict"] && shadow(kept) == shadow(line);
                *first = if same {
                    (*first).min(heard(line))
                } else {
                    heard(line)
                };
                *kept = line;
            }
            None => said.push((line, heard(line))),
        }
    }
    said
}
