//! How the changes a quest proposed stand, as its row says them: how
//! many are merged and how far those came, against the machines Joel
//! works at. A merge is not a delivery, and a row that said only what
//! its cell landed left him to ask the cell whether it was on a machine
//! he uses yet (the fortnight to 18 December 2026: nine of his twelve
//! lines asking a cell where it stood asked for the whole of what he
//! asked for, none for what the cell was doing).
//!
//! The harness counts both and writes them on the quest's entry in the
//! list it keeps (its `desktop/changes.ts`), since it holds the record
//! of what each proposed and asks the node what the machines are built
//! from; here they are only worded. How far they came is said as a
//! session's strip says it, and never guessed: that some are not on his
//! machines only where the list says the build furthest behind lacks
//! them, and nothing of those no build could be held against.

use serde_json::Value;

use crate::words::Words;

/// A quest's changes, as its record lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Changes {
    /// Those proposed and not closed unmerged.
    pub proposed: u64,
    /// Those merged.
    pub merged: u64,
    /// How far the merged ones came, where the list says.
    pub reach: Option<Reach>,
}

/// How far a quest's merged changes came against his machines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    /// Those every machine he works at holds.
    pub reached: u64,
    /// Those the build furthest behind lacks.
    pub behind: u64,
    /// Those no build could be held against.
    pub unknown: u64,
}

impl Changes {
    /// The changes a quest's record lists under `changes`; none where it
    /// lists none, or proposed none still standing.
    #[must_use]
    pub fn of(record: &Value) -> Option<Self> {
        let listed = record.get("changes")?;
        let count = |field: &str| listed.get(field).and_then(Value::as_u64);
        let proposed = count("proposed").filter(|proposed| *proposed > 0)?;
        let reach = count("reached").map(|reached| Reach {
            reached,
            behind: count("notReached").unwrap_or(0),
            unknown: count("notKnown").unwrap_or(0),
        });
        Some(Self {
            proposed,
            merged: count("onMain").unwrap_or(0),
            reach,
        })
    }

    /// How far the merged ones came, in Quests' words, or nothing where
    /// it isn't known or none is on his machines for sure.
    fn reach_said(&self, words: &Words) -> Option<String> {
        let reach = self.reach?;
        let said = |key: &str, count: u64| words.fill(key, &[("count", &count.to_string())]);
        match (reach.behind, reach.reached, reach.unknown) {
            (0, 0, _) => None,
            (0, reached, 0) if reached > 1 => Some(said("changes-reached-all", reached)),
            (0, reached, 0) => Some(said("changes-reached", reached)),
            (0, reached, _) => Some(said("changes-reached-some", reached)),
            (behind, _, _) => Some(said("changes-behind", behind)),
        }
    }

    /// What a row says of them: how many of those proposed are merged,
    /// and how far those came where that is known.
    #[must_use]
    pub fn said(&self, words: &Words) -> String {
        let merged = words.fill(
            "changes-merged",
            &[
                ("merged", &self.merged.to_string()),
                ("proposed", &self.proposed.to_string()),
            ],
        );
        match self.reach_said(words) {
            Some(reach) => format!("{merged}, {reach}"),
            None => merged,
        }
    }

    /// The sentence a row reads of them, after where its cell stands.
    #[must_use]
    pub fn reads(&self, words: &Words) -> String {
        words.fill("reads-changes", &[("words", &self.said(words))])
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn words() -> Words {
        Words::of(&[
            ("changes-merged", "{merged} of {proposed} merged"),
            ("changes-behind", "{count} not on your machines yet"),
            ("changes-reached-some", "{count} on your machines"),
            ("changes-reached", "on your machines"),
            ("changes-reached-all", "all on your machines"),
            ("reads-changes", "Changes: {words}."),
        ])
    }

    fn said(changes: &Value) -> Option<String> {
        let record = json!({"id": "QEST-1-ASKED0", "changes": changes});
        Changes::of(&record).map(|changes| changes.said(&words()))
    }

    #[test]
    fn a_record_listing_no_change_says_nothing_of_them() {
        assert_eq!(Changes::of(&json!({"id": "QEST-1-ASKED0"})), None);
        assert_eq!(
            said(&json!({"proposed": 0, "onMain": 0})),
            None,
            "none still standing is none to say"
        );
    }

    #[test]
    fn it_says_how_many_are_merged_where_how_far_they_came_is_not_listed() {
        assert_eq!(
            said(&json!({"proposed": 4, "onMain": 3})).as_deref(),
            Some("3 of 4 merged"),
            "no build known, so nothing of his machines"
        );
        assert_eq!(
            said(&json!({"proposed": 2, "onMain": 0})).as_deref(),
            Some("0 of 2 merged"),
            "none merged yet"
        );
    }

    #[test]
    fn it_says_those_the_build_furthest_behind_lacks_before_anything_else() {
        let behind = json!({"proposed": 4, "onMain": 3,
            "reached": 1, "notReached": 2, "notKnown": 0});
        assert_eq!(
            said(&behind).as_deref(),
            Some("3 of 4 merged, 2 not on your machines yet")
        );
    }

    #[test]
    fn it_says_they_reached_him_only_as_far_as_is_known() {
        let all = json!({"proposed": 3, "onMain": 3,
            "reached": 3, "notReached": 0, "notKnown": 0});
        assert_eq!(
            said(&all).as_deref(),
            Some("3 of 3 merged, all on your machines")
        );
        let one = json!({"proposed": 2, "onMain": 1,
            "reached": 1, "notReached": 0, "notKnown": 0});
        assert_eq!(
            said(&one).as_deref(),
            Some("1 of 2 merged, on your machines"),
            "one is not all"
        );
        let some = json!({"proposed": 3, "onMain": 3,
            "reached": 2, "notReached": 0, "notKnown": 1});
        assert_eq!(
            said(&some).as_deref(),
            Some("3 of 3 merged, 2 on your machines"),
            "one no build could be held against is not said to be there"
        );
        let unknown = json!({"proposed": 1, "onMain": 1,
            "reached": 0, "notReached": 0, "notKnown": 1});
        assert_eq!(
            said(&unknown).as_deref(),
            Some("1 of 1 merged"),
            "nothing known says nothing of his machines"
        );
    }

    #[test]
    fn a_row_reads_them_as_a_sentence() {
        let record = json!({"changes": {"proposed": 4, "onMain": 3,
            "reached": 1, "notReached": 2, "notKnown": 0}});
        let changes = Changes::of(&record).expect("it lists changes");
        assert_eq!(
            changes.reads(&words()),
            "Changes: 3 of 4 merged, 2 not on your machines yet."
        );
    }
}
