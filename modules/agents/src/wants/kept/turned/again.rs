//! A kept answer its session turned back is never handed a further
//! time.
//!
//! The node taking an answer says nothing of whether its session
//! did, so an answer is owed again, and handed again, whenever its
//! session goes and returns, starts anew or says its ask again past
//! a wake. A receipt that says a handing was turned back is read a
//! making or more after that handing, and by then the answer may
//! wait owed for its session's return, or be with the node a second
//! time. Handed again, its session is told what it already turned
//! back, while the person's row stays hidden behind an answer he
//! believes was given.
//!
//! So the keep of such an answer ends, its ask standing again
//! (`Stood::let_go_turned`), at the first of three moments: at the
//! reading, where nothing of it is with the node, taken or owed
//! alike (`Kept::turned_back`); at the ending of a handing that was
//! with the node at the reading, unless the node took it
//! (`Kept::given`), a handing the node took being its session's to
//! say of; and the moment it would be handed once more
//! (`Kept::turned_kept`), which a handing the node went silent of
//! comes to as well. A receipt that says a later handing was taken
//! ends the mark, and the keep stands (DM2UB0, 2026-12-17).
//!
//! Only the answer the handings were of ends so (`Tie::turned_of`):
//! one he gave after a turning back was never turned back itself.

use super::super::{Kept, Stood};
use super::Tie;

impl Tie {
    /// Whether a handing of the answer he gave at `gave_at` was read
    /// as turned back: the handings kept are of that answer, and the
    /// one counted last on the mark is among them.
    fn turned_of(&self, gave_at: Option<i64>) -> bool {
        let among = |mark: &super::Mark| self.handed.contains(&mark.last);
        gave_at.is_some() && self.of == gave_at && self.mark.as_ref().is_some_and(among)
    }
}

impl Stood {
    /// Whether his answer kept is one its session turned back, a
    /// handing of that very answer read so.
    pub(in super::super) fn turned_once(&self) -> bool {
        let gave = self
            .answer
            .as_ref()
            .and_then(|answer| answer["at"].as_i64());
        self.turned.turned_of(gave)
    }

    /// Whether his answer, read as turned back at `now_ms`, ends its
    /// keep there: the node took it, or it is the answer turned back
    /// and nothing of it is with the node, whose ending `Kept::given`
    /// takes.
    pub(super) fn turned_ends(&self, now_ms: i64) -> bool {
        self.answer.is_some() && (self.taken || self.turned_once() && !self.flying(now_ms))
    }
}

impl Kept {
    /// Ends the keep of each answer once turned back that is owed
    /// its session again at `now_ms` and would be handed it: one
    /// marked to go at this making, one waiting to, and one the node
    /// went silent of. One with the node still is left to how that
    /// handing ends (`given`). Gives the journal's line of each.
    ///
    /// Called once the asks were heard at a making (`heard`), which
    /// is where an answer comes to be owed again, and before what is
    /// marked is handed (`to_give`).
    #[must_use = "its lines are the journal's"]
    pub fn turned_kept(&mut self, now_ms: i64) -> Vec<String> {
        let mut lines = Vec::new();
        for one in &mut self.asks {
            let with_node = one.flying(now_ms) && one.tried_at != Some(now_ms);
            if one.owed() && !with_node && one.turned_once() {
                lines.push(one.let_go_turned(now_ms));
            }
        }
        self.unwritten |= !lines.is_empty();
        lines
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
