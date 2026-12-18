//! The parts of a quest: the open quests under it, and those a cell on it
//! asked for, so a row says where the whole of what was asked for stands
//! and not only its own cell (Joel, 6 December 2026: "break work down …
//! into the various functionalities i have been telling you to work on,
//! let me know where they are"). In the fortnight to 18 December every
//! line he typed asking a cell where it stood was typed at a window whose
//! strip said what its cell did and waited on, most of them within ten
//! minutes of its answer: a cell says its own last step, and the work it
//! handed to other cells is in no words of its own.
//!
//! A quest is above another by the two lines a record keeps of where it
//! came from: its `parent`, and else its `asker`, the cell that asked for
//! it, which is that cell's quest by the tag its id ends in. Only one
//! level is read each way, so two records naming each other end nowhere.
//!
//! A part that ended is listed no more, since nothing is left to follow
//! in it, and is counted, so a row says how much of what was asked for
//! is finished beside how much is open and how much of that is held up.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::quest::Quest;
use crate::words::Words;

/// The most parts a row lists; the rest are counted beside them.
pub const MOST: usize = 12;

/// Who asked for a quest, where its record says the person did.
const PERSON: &str = "person";

/// Which quest each is a part of, each one's open parts, and how many
/// of its parts ended.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parts {
    above: BTreeMap<String, String>,
    under: BTreeMap<String, Vec<String>>,
    ended: BTreeMap<String, usize>,
}

/// The tag a quest's id ends in, which its cell is addressed by.
fn tag(id: &str) -> &str {
    id.rsplit('-').next().unwrap_or(id)
}

impl Parts {
    /// The parts among `quests`, each one's in the order they are given.
    #[must_use]
    pub fn of(quests: &[Quest]) -> Self {
        let by_tag: BTreeMap<&str, &str> = quests
            .iter()
            .map(|quest| (tag(quest.id()), quest.id()))
            .collect();
        let known = |id: &str| by_tag.get(tag(id)).copied().filter(|known| *known == id);
        let mut parts = Self::default();
        for quest in quests {
            let asked = || by_tag.get(quest.asker()).copied();
            let above = known(quest.parent()).or_else(asked);
            let Some(above) = above.filter(|above| *above != quest.id()) else {
                continue;
            };
            parts.above.insert(quest.id().to_owned(), above.to_owned());
            if quest.open() {
                let under = parts.under.entry(above.to_owned()).or_default();
                under.push(quest.id().to_owned());
            } else {
                *parts.ended.entry(above.to_owned()).or_default() += 1;
            }
        }
        parts
    }

    /// The quest `id` is a part of, where it is one.
    #[must_use]
    pub fn above(&self, id: &str) -> Option<&str> {
        self.above.get(id).map(String::as_str)
    }

    /// The open parts of the quest `id`, in the order they were given.
    #[must_use]
    pub fn under(&self, id: &str) -> &[String] {
        self.under.get(id).map_or(&[], Vec::as_slice)
    }

    /// How many parts of the quest `id` ended.
    #[must_use]
    pub fn ended(&self, id: &str) -> usize {
        self.ended.get(id).copied().unwrap_or(0)
    }
}

/// One part as its quest's row lists it: which it is, and whether its
/// flow is held, by a wait its cell names, a cell parked or no cell.
pub struct Part<'a> {
    pub id: &'a str,
    pub held_up: bool,
}

/// The parts a row holds: those held up first, each group in the order
/// given, [`MOST`] at the most, how many more there are, and how many
/// `ended`.
#[must_use]
pub fn held(parts: &[Part], ended: usize) -> Value {
    let held_up = parts.iter().filter(|part| part.held_up);
    let flowing = parts.iter().filter(|part| !part.held_up);
    let listed: Vec<&str> = held_up.chain(flowing).map(|part| part.id).collect();
    let more = listed.len().saturating_sub(MOST);
    json!({
        "parts": listed.into_iter().take(MOST).collect::<Vec<_>>(),
        "more": more,
        "ended": ended,
    })
}

/// What a row reads of its parts, after what it reads of itself: how
/// many are open, how many of those are held up, and how many `ended`,
/// each only where there is one. Nothing of a quest that never had one.
#[must_use]
pub fn reads(parts: &[Part], ended: usize, words: &Words) -> String {
    let held = parts.iter().filter(|part| part.held_up).count();
    let counted = [
        ("parts-open", parts.len()),
        ("parts-held", held),
        ("parts-ended", ended),
    ];
    let said: Vec<String> = counted
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, count)| words.fill(key, &[("count", &count.to_string())]))
        .collect();
    if said.is_empty() {
        return String::new();
    }
    words.fill("reads-parts", &[("words", &said.join(", "))])
}

/// Who asked for a quest, as its row holds it: the person, the quest
/// whose cell did, by `named`, or nothing where its record says neither
/// or names its parent, which the row says already.
#[must_use]
pub fn asked(quest: Quest, named: impl Fn(&str) -> Option<Value>) -> Value {
    if quest.asker() == PERSON {
        return json!({"person": true});
    }
    let by_cell = quest.parent().is_empty() && !quest.asker().is_empty();
    by_cell
        .then(|| named(quest.asker()))
        .flatten()
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quest(id: &str, rest: &Value) -> Value {
        let mut record = json!({"id": id, "status": "active"});
        let fields = rest.as_object().expect("fields");
        record
            .as_object_mut()
            .expect("a record")
            .extend(fields.clone());
        record
    }

    fn words() -> Words {
        Words::of(&[
            ("parts-open", "{count} open"),
            ("parts-held", "{count} held up"),
            ("parts-ended", "{count} ended"),
            ("reads-parts", "Parts: {words}."),
        ])
    }

    #[test]
    fn a_quest_is_above_those_under_it_and_those_its_cell_asked_for() {
        let records = [
            quest("QEST-1-ASKED0", &json!({"asker": "person"})),
            quest(
                "QEST-2-RAMUS0",
                &json!({"parent": "QEST-1-ASKED0", "asker": "person"}),
            ),
            quest("QEST-3-SPROUT", &json!({"asker": "ASKED0"})),
            quest(
                "QEST-4-SEALED",
                &json!({"asker": "ASKED0", "status": "concluded"}),
            ),
            quest("QEST-5-FAROFF", &json!({"asker": "NOBODY"})),
            quest("QEST-6-ITSELF", &json!({"asker": "ITSELF"})),
        ];
        let quests: Vec<Quest> = records.iter().map(Quest).collect();
        let parts = Parts::of(&quests);
        assert_eq!(
            parts.under("QEST-1-ASKED0"),
            ["QEST-2-RAMUS0", "QEST-3-SPROUT"],
            "the open ones, in the order given; one sealed is no part to follow"
        );
        assert_eq!(
            parts.above("QEST-2-RAMUS0"),
            Some("QEST-1-ASKED0"),
            "by its parent"
        );
        assert_eq!(
            parts.above("QEST-3-SPROUT"),
            Some("QEST-1-ASKED0"),
            "by the cell that asked for it"
        );
        assert_eq!(
            parts.above("QEST-4-SEALED"),
            Some("QEST-1-ASKED0"),
            "one sealed still says what it was a part of"
        );
        assert_eq!(
            parts.above("QEST-1-ASKED0"),
            None,
            "the person's is under none"
        );
        assert_eq!(
            parts.above("QEST-5-FAROFF"),
            None,
            "nor one whose asker is not listed"
        );
        assert_eq!(
            parts.above("QEST-6-ITSELF"),
            None,
            "nor one that names itself"
        );
        assert_eq!(
            parts.under("QEST-3-SPROUT"),
            [] as [&str; 0],
            "one nothing is under has no parts"
        );
        assert_eq!(
            parts.ended("QEST-1-ASKED0"),
            1,
            "the one sealed is counted as ended"
        );
        assert_eq!(parts.ended("QEST-3-SPROUT"), 0, "none ended under it");
    }

    #[test]
    fn a_row_lists_those_held_up_first_and_counts_what_it_leaves_out() {
        let ids: Vec<String> = (0..14).map(|at| format!("QEST-1-PART{at:02}")).collect();
        let parts: Vec<Part> = ids
            .iter()
            .enumerate()
            .map(|(at, id)| Part {
                id,
                held_up: at == 13 || at == 5,
            })
            .collect();
        let held = held(&parts, 3);
        let listed = held["parts"].as_array().expect("a list");
        assert_eq!(listed.len(), MOST, "no more than a row lists");
        assert_eq!(listed[0], "QEST-1-PART05", "held up, so before the rest");
        assert_eq!(
            listed[1], "QEST-1-PART13",
            "each held up, in the order given"
        );
        assert_eq!(
            listed[2], "QEST-1-PART00",
            "then the rest as they were given"
        );
        assert_eq!(held["more"], 2, "those it leaves out are counted");
        assert_eq!(held["ended"], 3, "and those ended beside them");
        assert_eq!(
            reads(&parts, 3, &words()),
            "Parts: 14 open, 2 held up, 3 ended.",
            "every part counted, listed or not"
        );
        assert_eq!(
            reads(&parts[..3], 0, &words()),
            "Parts: 3 open.",
            "none held up and none ended says only how many are open"
        );
        assert_eq!(
            reads(&[], 2, &words()),
            "Parts: 2 ended.",
            "one whose parts all ended says so"
        );
        assert_eq!(
            reads(&[], 0, &words()),
            "",
            "one with no part says nothing of parts"
        );
    }

    #[test]
    fn a_row_says_who_asked_for_its_quest() {
        let named = |tag: &str| (tag == "ASKED0").then(|| json!({"id": "QEST-1-ASKED0"}));
        let his = quest("QEST-1-ASKED0", &json!({"asker": "person"}));
        assert_eq!(
            asked(Quest(&his), named),
            json!({"person": true}),
            "the person, as its record says"
        );
        let sprout = quest("QEST-3-SPROUT", &json!({"asker": "ASKED0"}));
        assert_eq!(
            asked(Quest(&sprout), named),
            json!({"id": "QEST-1-ASKED0"}),
            "the quest of the cell that asked"
        );
        let ramus = quest(
            "QEST-2-RAMUS0",
            &json!({"parent": "QEST-1-ASKED0", "asker": "ASKED0"}),
        );
        assert_eq!(
            asked(Quest(&ramus), named),
            Value::Null,
            "its parent is said already"
        );
        let unsaid = quest("QEST-7-UNSAID", &json!({}));
        assert_eq!(
            asked(Quest(&unsaid), named),
            Value::Null,
            "a record naming nobody says nobody"
        );
        let far = quest("QEST-5-FAROFF", &json!({"asker": "NOBODY"}));
        assert_eq!(
            asked(Quest(&far), named),
            Value::Null,
            "an asker not listed is not named"
        );
    }
}
