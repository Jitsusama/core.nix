//! What a presence says of a person writing in its session: whether
//! one did, and when they last did. The harness writes `driven` once a
//! line that reads as a person's stands in the session's log, and
//! `spoken_at` at each such line, to the second. A session's presence
//! is its own to write, so each is held to its shape as it is read: a
//! word where a bool belongs says nothing, and neither does a time
//! that doesn't read.

use super::Presence;

impl Presence {
    /// Whether a person wrote in its log, as it says; none where it
    /// doesn't say, as one written by a harness that says nothing of
    /// it, or says anything but a bool.
    #[must_use]
    pub fn driven(&self) -> Option<bool> {
        self.driven.as_bool()
    }

    /// When its person last wrote in it, in seconds; none where it names
    /// no time, or one that doesn't read as a moment with its zone.
    #[must_use]
    pub fn spoke(&self) -> Option<i64> {
        let at: jiff::Timestamp = self.spoken_at.as_str()?.parse().ok()?;
        Some(at.as_second())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A presence saying `driven` and `spoken_at` as given, and nothing
    /// of either where one is none.
    fn said(driven: Option<serde_json::Value>, spoken_at: Option<serde_json::Value>) -> Presence {
        let mut one = json!({"session": "s", "addresses": ["SELF01"]});
        if let Some(driven) = driven {
            one["driven"] = driven;
        }
        if let Some(spoken_at) = spoken_at {
            one["spoken_at"] = spoken_at;
        }
        serde_json::from_value(one).expect("a presence, whatever it says of its person")
    }

    #[test]
    fn only_a_bool_says_whether_a_person_wrote_in_a_session() {
        for (driven, read, why) in [
            (None, None, "a presence that doesn't say"),
            (Some(json!(true)), Some(true), "true"),
            (Some(json!(false)), Some(false), "false"),
            (Some(json!("true")), None, "the word true"),
            (Some(json!("false")), None, "the word false"),
            (Some(json!(1)), None, "a number"),
            (Some(json!(null)), None, "null"),
            (Some(json!({"driven": true})), None, "a table"),
        ] {
            assert_eq!(
                said(driven, None).driven(),
                read,
                "{why} wasn't read as it should be"
            );
        }
    }

    #[test]
    fn only_a_moment_with_its_zone_says_when_a_person_last_wrote() {
        // 1_000_000 s is 1970-01-12T13:46:40Z.
        for (spoken_at, read, why) in [
            (None, None, "a presence that names no time"),
            (
                Some(json!("1970-01-12T13:46:40.000Z")),
                Some(1_000_000),
                "a moment as the harness writes one",
            ),
            (
                Some(json!("1970-01-12T08:46:40-05:00")),
                Some(1_000_000),
                "the same moment said in another zone",
            ),
            (
                Some(json!("1970-01-12T13:46:40")),
                None,
                "a time with no zone",
            ),
            (Some(json!("yesterday")), None, "a word"),
            (Some(json!("")), None, "an empty word"),
            (Some(json!(1_000_000)), None, "a number"),
            (Some(json!(true)), None, "a bool"),
            (Some(json!(null)), None, "null"),
        ] {
            assert_eq!(
                said(Some(json!(true)), spoken_at).spoke(),
                read,
                "{why} wasn't read as it should be"
            );
        }
    }
}
