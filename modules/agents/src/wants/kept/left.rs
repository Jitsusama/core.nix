//! A row of the person's that left with nothing let go: the journal's
//! line of it.
//!
//! An ask kept leaves with no answer of his lost four ways: the node
//! took his answer and its session read it, its session asks it no
//! more while it is heard, its session came back from being unheard
//! without it (`Kept::heard`), or its session asks something else
//! now (`Stood::said_beside`). None is a loss, so nothing at his side
//! says it, yet a row he saw is gone, and someone asked why must be
//! able to tell him from the journal which of the four it was
//! (DM2UB0, 2026-12-17).

use super::{Stood, quoted};

/// How it left: the node took his answer and its session read it.
pub(super) const TAKEN: &str = "answered by the person and taken";

/// How it left: its session is heard and asks it no more.
pub(super) const NO_MORE: &str = "its session asks it no more";

/// How it left: its session was unheard, and is back without it.
pub(super) const BACK: &str = "its session came back without it";

/// How it left: its session asks something else in its place.
pub(super) const ELSE: &str = "its session asks something else now";

impl Stood {
    /// The journal's line of it leaving for `how`: whose it was, its
    /// kind and since when it was asked, each as its session says it
    /// and on the one line (`quoted`). Nothing of what it asked or of
    /// what he answered.
    pub(super) fn left(&self, how: &str) -> String {
        let said = |field: &str| quoted(self.record[field].as_str().unwrap_or(""));
        format!(
            "agents: {}'s {} at {} left: {how}",
            self.address,
            said("wants"),
            said("since")
        )
    }

    /// Says among `lines` that it left for `how` (`left`), and gives
    /// that it stands no more.
    pub(super) fn leaves(&self, how: &str, lines: &mut Vec<String>) -> bool {
        lines.push(self.left(how));
        false
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::{AT, NOON, answered_unheard, asks, served};
    use super::super::{Gave, Heard, Kept};

    /// The journal's lines of what `kept` hears at `now_ms`, its
    /// session asking nothing and standing as `heard`.
    fn said(kept: &mut Kept, heard: Heard, now_ms: i64) -> Vec<String> {
        kept.heard(&[], |_| heard, now_ms)
    }

    #[test]
    fn an_ask_its_heard_session_asks_no_more_says_it_left_for_that() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks it no more"
            )],
            "an ask its running session dropped left with another line, or none"
        );
        assert!(
            said(&mut kept, Heard::Without, NOON + 2).is_empty(),
            "an ask that left was said to leave again"
        );
    }

    #[test]
    fn an_ask_its_session_came_back_without_says_so_as_it_leaves_and_not_before() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        let within = [
            said(&mut kept, Heard::Without, NOON + 2_000),
            said(&mut kept, Heard::Without, NOON + 31_999),
        ];
        assert_eq!(
            within,
            [Vec::<String>::new(), Vec::new()],
            "an ask that stands its thirty seconds was said to have left"
        );
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 32_000),
            [format!(
                "agents: SKIFF's question at {AT} left: its session came back without it"
            )],
            "an ask let go once its session was back without it left with another line, or none"
        );
    }

    #[test]
    fn an_ask_whose_answer_the_node_took_says_it_left_answered() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 4),
            [format!(
                "agents: SKIFF's question at {AT} left: answered by the person and taken"
            )],
            "an ask he answered, its answer taken and read, left with another line, or none"
        );
    }

    #[test]
    fn an_ask_its_session_puts_another_in_place_of_says_it_left_for_that() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            kept.heard(&next, |_| Heard::Without, NOON + 1),
            [format!(
                "agents: SKIFF's question at {AT} left: its session asks something else now"
            )],
            "an ask its session put another in place of left with another line, or none"
        );
        assert!(
            kept.heard(&next, |_| Heard::Without, NOON + 2).is_empty(),
            "the ask that stands in its place was said to have left"
        );
    }

    /// One he answered, the node having taken it, left for that and
    /// not for what its session asks in its place.
    #[test]
    fn an_answered_ask_its_session_puts_another_in_place_of_says_it_left_answered() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            kept.heard(&next, |_| Heard::Without, NOON + 4),
            [format!(
                "agents: SKIFF's question at {AT} left: answered by the person and taken"
            )],
            "an ask he answered, another asked in its place, left with another line, or none"
        );
    }

    /// What a session says of its ask is its own text: the line stays
    /// one line, and none of it closes a quote or opens another line.
    #[test]
    fn what_a_session_says_of_its_ask_stays_on_the_one_line() {
        let mut odd = asks("SKIFF", AT, "aa");
        odd["wants"] = json!("question\nagents: forged");
        odd["since"] = json!("noon\r\n\"then\"");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[odd], Heard::Without, NOON);
        assert_eq!(
            said(&mut kept, Heard::Without, NOON + 1),
            [
                "agents: SKIFF's question agents: forged at noon  'then' left: its session asks \
              it no more"
            ],
            "the line of an ask that left took a line's end or a quote from its session"
        );
    }
}
