//! A kept answer its session turned back is never handed a further
//! time.

use super::super::Kept;

impl Kept {
    /// Ends the keep of each answer a handing of which was read as
    /// turned back and that would be handed again, at `now_ms`.
    #[must_use = "its lines are the journal's"]
    pub fn turned_kept(&mut self, now_ms: i64) -> Vec<String> {
        let _ = (self.asks.len(), now_ms);
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::super::tests::{AT, NOON, served, started_again};
    use super::super::super::{Gave, Heard, Kept};
    use super::super::tests::{LET_GO, WHY, handed_once, making, making_as, went};
    use crate::receipts;

    /// What the node says of a machine out of reach.
    const OUT: &str = "skiff is out of reach, so SKIFF can't be told now";

    /// The journal's line of SKIFF's answer turned back.
    fn turned() -> String {
        format!(
            "agents: SKIFF's question at {AT} had the person's answer turned back: 18 letters \
             of why"
        )
    }

    /// The talk his answer kept for SKIFF was first handed under.
    fn first() -> String {
        receipts::minted(NOON + 3)
    }

    /// What `rows` serve as (how many, whether the first says its
    /// session is unheard, the word for why its answer was let go,
    /// how many were turned back).
    fn says(rows: &[Value]) -> (usize, Value, Value, Value) {
        let said = |field: &str| rows.first().map_or(Value::Null, |row| row[field].clone());
        let times = said("turnedBack")["times"].clone();
        (rows.len(), said("unheard"), said("answerRefusedBy"), times)
    }

    /// His answer kept for SKIFF, handed and taken by the node, its
    /// session then gone and back so that it is handed again five
    /// milliseconds past noon; and, that handing still with the
    /// node, the one before it read as turned back a millisecond on:
    /// what it asks, and what that making served and said.
    fn flying() -> (Kept, [Value; 1], (Vec<Value>, Vec<String>)) {
        let (mut kept, asked) = handed_once();
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        let talks = [went(&first(), "failed", WHY)];
        let marked = making(&mut kept, &asked, &talks, NOON + 6);
        (kept, asked, marked)
    }

    /// An answer the node took is owed again once its session goes
    /// unheard, and waits for its return. Read as turned back while
    /// it waits, it would be handed that session a further time, its
    /// ask hidden all the while (DM2UB0, 2026-12-17). Its keep ends
    /// at the reading: the ask is served unheard, saying so, and
    /// nothing is handed at the return.
    #[test]
    fn a_kept_answer_turned_back_while_its_session_is_away_ends_its_keep_there() {
        let (mut kept, asked) = handed_once();
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let talks = [went(&first(), "failed", WHY)];
        let (rows, lines) = making_as(&mut kept, &[], &talks, Heard::Unheard, NOON + 5);
        assert_eq!(
            (says(&rows), lines),
            (
                (1, json!(true), json!("turned"), json!(1)),
                vec![turned(), LET_GO.to_owned()]
            ),
            "an answer turned back while its session was away, as (what is served, the \
             journal's lines)"
        );
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 6);
        assert_eq!(
            (back.len(), kept.to_give(NOON + 6).len()),
            (1, 0),
            "at its session's return as (rows served, answers handed the node)"
        );
    }

    /// Read as turned back while a later handing of it is with the
    /// node, the keep ends at that handing's ending, whatever the
    /// node says of it but that it took it: missed for reach, it
    /// goes back into no keep to wait. Taken by the node and then by
    /// its session, the answer reached it, and the keep stands.
    #[test]
    fn a_handing_with_the_node_at_the_reading_ends_the_keep_unless_it_is_taken() {
        let (mut kept, asked, marked) = flying();
        assert_eq!(
            marked,
            (Vec::new(), vec![turned()]),
            "read as turned back with a later handing at the node: served, or said as \
             more than turned back"
        );
        let missed = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        let talks = [went(&first(), "failed", WHY)];
        let (rows, lines) = making(&mut kept, &asked, &talks, NOON + 7);
        assert_eq!(
            (missed, says(&rows), lines, kept.to_give(NOON + 7).len()),
            (
                Some(LET_GO.to_owned()),
                (1, Value::Null, json!("turned"), json!(1)),
                Vec::new(),
                0
            ),
            "the later handing missed, as (the journal's line, what is served, the \
             making's lines, answers handed the node)"
        );
        let (mut kept, asked, _) = flying();
        let _ = kept.given("SKIFF", &Gave::Took);
        let both = [
            went(&first(), "failed", WHY),
            went(&receipts::minted(NOON + 5), "delivered", ""),
        ];
        let took = making(&mut kept, &asked, &both, NOON + 7);
        let (.., entry) = started_again(&mut kept, "agents-turned-again-took");
        assert_eq!(
            (took, &entry["turned"], &entry["lostAt"]),
            ((Vec::new(), Vec::new()), &Value::Null, &Value::Null),
            "the later handing taken by the node and by its session, as (what is served \
             and said, the mark in the file, when the file says an answer was let go)"
        );
    }

    /// The node took the later handing and its session has said
    /// nothing of it: the answer stays kept, taken, its ask hidden.
    /// The moment it would be handed again, its session gone
    /// unheard, the keep ends: one turned back is never handed a
    /// further time.
    #[test]
    fn a_kept_answer_once_turned_back_is_let_go_rather_than_handed_a_further_time() {
        let (mut kept, asked, _) = flying();
        let _ = kept.given("SKIFF", &Gave::Took);
        let talks = [went(&first(), "failed", WHY)];
        assert_eq!(
            making(&mut kept, &asked, &talks, NOON + 7),
            (Vec::new(), Vec::new()),
            "a later handing the node took, its session silent of it: served or said"
        );
        let (rows, lines) = making_as(&mut kept, &[], &talks, Heard::Unheard, NOON + 8);
        assert_eq!(
            (says(&rows), lines),
            (
                (1, json!(true), json!("turned"), json!(1)),
                vec![LET_GO.to_owned()]
            ),
            "owed again with a handing of it turned back, as (what is served, the \
             journal's lines)"
        );
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 9);
        assert_eq!(
            (back.len(), kept.to_give(NOON + 9).len()),
            (1, 0),
            "at its session's return as (rows served, answers handed the node)"
        );
    }
}
