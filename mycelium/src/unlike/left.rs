//! What the machines that have left counted, as the node that leaves
//! them out of its answer says it for them.
//!
//! A made machine that has left is listed no more, and the count it
//! kept went with it: whatever read the machines after it left found
//! a day with that machine's refusals missing and nothing to say so.
//! Its record stays in the store of the node that heard it, with the
//! count its link last carried. So that node says each such count on
//! its own machine's line as it answers ([`Unlike::says_left`]), read
//! from the records then, written nowhere and carried by no link: a
//! floor, as what a link last carried is.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Before, Counted, Unlike};

/// How many machines that have left a node says the counts of at the
/// most, those that left last: machines are made and let go by the
/// hundred, and an answer is read whole each time.
pub const LEFT_MOST: usize = 64;

/// How long a machine's name is at the most where another machine
/// says one that has left.
const NAME_MOST: usize = 64;

/// What a machine that has left last said it counted, as it reads on
/// the day it is said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Left {
    /// When it left, in seconds since the epoch, or where its record
    /// says no leaving, when it was last measured.
    pub at: i64,
    /// The UTC day its `kinds` are of: the day it is said on.
    pub day: String,
    /// Each kind it refused that day, by its name; left out where none
    /// was.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, Counted>,
    /// What it counted the day before; left out where that was
    /// nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
}

impl Unlike {
    /// Has this count, a node's own, say what each machine of `gone`
    /// counted, where that is anything: each by its name, when it left
    /// and the count its link last carried, read as of `now`, in
    /// seconds since the epoch ([`Unlike::rolled_to`]). So a count of
    /// the day before reads as that, and an older one, which holds
    /// nothing of either day, is said no more. [`LEFT_MOST`] at the
    /// most, those that left last, and of two that left in one second
    /// the one whose name sorts first.
    pub fn says_left(&mut self, gone: impl IntoIterator<Item = (String, i64, Self)>, now: i64) {
        let said = |(name, at, counted): (String, i64, Self)| {
            let counted = counted.rolled_to(now);
            let before = counted.before.filter(|before| !before.kinds.is_empty());
            let (day, kinds) = (counted.day, counted.kinds);
            let any = !kinds.is_empty() || before.is_some();
            let left = Left {
                at,
                day,
                kinds,
                before,
            };
            any.then_some((name, left))
        };
        let mut left: Vec<(String, Left)> = gone.into_iter().filter_map(said).collect();
        left.sort_by(|one, other| (other.1.at, &one.0).cmp(&(one.1.at, &other.0)));
        left.truncate(LEFT_MOST);
        self.left = left.into_iter().collect();
    }
}

/// Whether `left`, as another machine said it, is in the shape a node
/// of this build says: [`LEFT_MOST`] machines at the most, each under
/// a name of ASCII letters, digits and `-._`, on a day `day` takes as
/// one, with kinds a machine of this build says ([`super::fit`]).
pub(super) fn known(left: &BTreeMap<String, Left>, day: impl Fn(&str) -> bool) -> bool {
    let named = |name: &str| {
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"-._".contains(&byte);
        !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(fits)
    };
    left.len() <= LEFT_MOST
        && left.iter().all(|(name, one)| {
            named(name)
                && day(&one.day)
                && super::fit(&one.kinds)
                && (one.before.as_ref())
                    .is_none_or(|before| day(&before.day) && super::fit(&before.kinds))
        })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The first second of the UTC day each case below counts on,
    /// the one its counts name.
    const MIDNIGHT: i64 = 1_797_465_600;

    /// An hour into that day, when each case below reads.
    const NOW: i64 = MIDNIGHT + 3_600;

    /// One kind's count as a machine says it: `count` times, first
    /// and last a minute into that day.
    fn times(count: u64) -> serde_json::Value {
        json!({"count": count, "first": MIDNIGHT + 60, "last": MIDNIGHT + 60})
    }

    /// A count of `day` holding `kinds`, each by its name with how
    /// often ([`times`]).
    fn counted_on(day: &str, kinds: &[(&str, u64)]) -> Unlike {
        let kinds: serde_json::Map<String, serde_json::Value> = (kinds.iter())
            .map(|(name, count)| ((*name).to_owned(), times(*count)))
            .collect();
        serde_json::from_value(json!({"day": day, "bar": 3, "kinds": kinds})).expect("a count")
    }

    /// A day in the shape a count says one.
    fn a_day(day: &str) -> bool {
        day.len() == 10
    }

    // A made machine that left before anything read the machines took
    // its day's refusals with it: the node listed it no more, and the
    // day's figure read lower with nothing to say a machine was
    // missing from it.
    #[test]
    fn a_machine_that_left_is_said_with_what_it_counted_that_day_and_the_day_before() {
        let mut own = counted_on("2026-12-17", &[]);
        let gone = [
            ("tern", 120, counted_on("2026-12-17", &[("link:end", 1)])),
            ("wren", -7_200, counted_on("2026-12-16", &[("link:run", 2)])),
            // Two days old, it holds nothing of this day or the last.
            ("gull", -9, counted_on("2026-12-15", &[("link:run", 5)])),
            // And one that refused nothing has nothing to say.
            ("kestrel", 300, counted_on("2026-12-17", &[])),
        ];
        let gone = gone.map(|(name, at, counted)| (name.to_owned(), MIDNIGHT + at, counted));
        own.says_left(gone, NOW);
        assert_eq!(
            serde_json::to_value(&own).expect("JSON"),
            json!({
                "day": "2026-12-17",
                "bar": 3,
                "left": {
                    "tern": {
                        "at": MIDNIGHT + 120,
                        "day": "2026-12-17",
                        "kinds": {"link:end": times(1)},
                    },
                    "wren": {
                        "at": MIDNIGHT - 7_200,
                        "day": "2026-12-17",
                        "before": {"day": "2026-12-16", "kinds": {"link:run": times(2)}},
                    },
                },
            }),
            "each by its name, as its count reads on the day it is said"
        );
    }

    // Machines are made and let go by the hundred as the work comes
    // and goes, and an answer that named each would grow with them.
    #[test]
    fn only_the_machines_that_left_last_are_said_and_no_more_than_the_most() {
        let mut own = counted_on("2026-12-17", &[]);
        let gone = (0..70_i64).map(|nth| {
            let counted = counted_on("2026-12-17", &[("link:run", 1)]);
            (format!("made-{nth:02}"), MIDNIGHT + nth, counted)
        });
        own.says_left(gone, NOW);
        let said: Vec<&str> = own.left.keys().map(String::as_str).collect();
        assert_eq!(said.len(), LEFT_MOST, "the most, and no more");
        assert_eq!(
            (said.first().copied(), said.last().copied()),
            (Some("made-06"), Some("made-69")),
            "the six that left first are the ones let go"
        );
    }

    // What one machine says of those that left is heard by another as
    // any count is: kept only in the shape a node of this build says.
    #[test]
    fn what_a_node_says_of_machines_that_left_is_heard_only_in_the_shape_it_says() {
        let mut own = counted_on("2026-12-17", &[]);
        let gone = [(
            "tern".to_owned(),
            MIDNIGHT,
            counted_on("2026-12-17", &[("link:run", 1)]),
        )];
        own.says_left(gone, NOW);
        let said = own.left;
        assert_eq!(said.len(), 1, "the one that left is said");
        assert!(known(&said, a_day), "what this build says is known to it");
        let tern = said["tern"].clone();
        let under = |name: &str| BTreeMap::from([(name.to_owned(), tern.clone())]);
        assert!(!known(&under("a machine"), a_day), "a name of words");
        assert!(!known(&under(""), a_day), "no name");
        let mut chosen = tern.clone();
        chosen.kinds = counted_on("2026-12-17", &[("Whatever It Chose", 1)]).kinds;
        let chosen = BTreeMap::from([("tern".to_owned(), chosen)]);
        assert!(!known(&chosen, a_day), "a kind under no kind's name");
        assert!(!known(&said, |_: &str| false), "a day in no day's shape");
    }
}
