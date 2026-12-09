//! Each saying once among the decision lines kept, however often a
//! round weighed again wrote its line down.

use std::collections::BTreeMap;

use serde_json::Value;

use super::text;

/// Sayings, each with when it was heard as what its line makes of it.
pub(super) type Sayings<'a> = Vec<(&'a Value, u64)>;

/// Each saying among `lines` once, in the order each was first written
/// down: its line as last written, and when it was heard as what that
/// line makes of it. A round weighed again, its mark never kept or its
/// key since forgotten, writes a message's line a second time, and
/// that is the same saying, no later than it was; what the later
/// weighing made of it is what an alert's row shows and Joel's press
/// takes (src/acts.rs).
///
/// A line whose verdict isn't that of the one written before it for
/// its key, as of a message edited between two weighings, is heard as
/// what it now is when it was written, and the lines after it are no
/// later than that: no press made before then answers it, and what a
/// week offers it for runs from then. A line that gives no key is a
/// saying of its own.
pub(super) fn sayings<'a>(lines: impl Iterator<Item = &'a Value>) -> Sayings<'a> {
    let heard = |line: &Value| line["heard_at"].as_u64().unwrap_or(0);
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said: Sayings<'a> = Vec::new();
    for line in lines {
        let place = match text(line, "key") {
            "" => said.len(),
            key => *places.entry(key).or_insert(said.len()),
        };
        match said.get_mut(place) {
            Some((kept, first)) => {
                *first = if kept["verdict"] == line["verdict"] {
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

/// The sayings among `lines` as a live reader wrote them, and then as
/// one in shadow did, each by its own lines alone. Nothing in shadow
/// is served, so a line in shadow is none of a live saying's: it
/// neither shows as that saying, nor takes it from Joel, nor makes it
/// later than a press of his. And a saying is heard live when it was
/// first written live as what it is, however long a reader in shadow
/// had written it down before, since no row offered him its words or
/// a press on it till then.
pub(super) fn live_and_shadow(lines: &[Value]) -> [Sayings<'_>; 2] {
    [false, true].map(|shadow| {
        sayings(
            lines
                .iter()
                .filter(|line| (line["shadow"] != false) == shadow),
        )
    })
}
