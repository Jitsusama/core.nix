//! His answer kept for a session that reads heard: one the node
//! refused to hand on (the crate's `unreached.rs`), so nothing can
//! tell its session at that instant though the node lists it still.

use serde_json::Value;

use super::{Kept, Stood, capitals};

impl Kept {
    /// Keeps his `answer` to a thing the session at `address` asks,
    /// at `now_ms`, and gives whether it is kept, with the journal's
    /// line where it says one.
    ///
    /// One that says the node refused to hand it on (`unreached`, the
    /// node's why) is kept though its session reads heard: its ask is
    /// held as one nothing hears, which is what the node said of its
    /// session then, so the answer is kept as [`Kept::answered`] keeps
    /// any and goes to the node again as that session says the ask
    /// anew (`Stood::said_again`), until the node takes it. The why is
    /// kept nowhere but in the line, which names the ask the answer is
    /// kept for. The daemon steers an answer only at a thing served
    /// unanswered, so one that finds nothing unanswered here met a
    /// keep that moved since: another answer of his to that ask was
    /// laid first, or its session asks it no more. It is then kept
    /// nowhere, what is kept standing as it did, and the line says
    /// so. Any other answer is kept as `answered` keeps it, with no
    /// line.
    #[must_use = "its line is the journal's"]
    pub fn laid(&mut self, address: &str, answer: &Value, now_ms: i64) -> (bool, Option<String>) {
        let Some(why) = answer["unreached"].as_str() else {
            return (self.answered(address, answer, now_ms), None);
        };
        let address = capitals(address);
        let mut kept = answer.clone();
        if let Some(fields) = kept.as_object_mut() {
            fields.remove("unreached");
        }
        let first = |one: &Stood| one.address == address && !one.beside();
        let at = self.asks.iter().position(first);
        let heard = at.map(|at| std::mem::replace(&mut self.asks[at].unheard, true));
        if !self.answered(&address, &kept, now_ms) {
            if let Some((at, heard)) = at.zip(heard) {
                self.asks[at].unheard = heard;
            }
            let line = format!(
                "agents: the person's answer to {address}, which the node wouldn't hand on \
                 ({why}), found nothing unanswered to be kept for: an answer of the person's \
                 to that ask is kept already, or its session asks it no more, so no row \
                 waits on it"
            );
            return (false, Some(line));
        }
        let given = |one: &&Stood| {
            let at = one.answer.as_ref().map(|answer| &answer["at"]);
            one.address == address && at.is_some_and(|at| *at == now_ms)
        };
        let thing = self.asks.iter().rev().find(given).map(|one| &one.record);
        let said = |field: &str| thing.and_then(|thing| thing[field].as_str()).unwrap_or("");
        let line = format!(
            "agents: kept for a session out of reach: the person's answer to what {address} \
             asked ({}) at {}, which the node wouldn't hand on ({why}). It is owed, and is \
             handed the node again as the rows are next made",
            said("wants"),
            said("since")
        );
        (true, Some(line))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::{AT, NOON, asks, served};
    use super::super::{Gave, Heard};
    use super::*;

    const OUT: &str = "skiff is out of reach, so SKIFF can't be told now";

    /// His answer to SKIFF's question, as the daemon's answers hand
    /// one the node refused to hand on.
    fn unreached() -> Value {
        json!({"want": format!("question@{AT}"), "value": "yes", "unreached": OUT})
    }

    /// A row read heard, its machine out of reach at the press: the
    /// answer is kept, its ask is served no more though its session
    /// says it still, and the line names the ask. It is handed the
    /// node as that session says the ask again, with nothing of the
    /// node's why in it, stays owed where the node misses it, and is
    /// let go by nothing but the node taking it.
    #[test]
    fn an_answer_the_node_refused_to_hand_on_is_kept_for_a_session_that_reads_heard() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON).len(),
            1,
            "an ask of a session heard wasn't served"
        );
        let (laid, line) = kept.laid("skiff", &unreached(), NOON + 1_000);
        assert_eq!(
            (laid, line.as_deref()),
            (
                true,
                Some(
                    "agents: kept for a session out of reach: the person's answer to what \
                     SKIFF asked (question) at 2026-12-15T12:00:00.000Z, which the node \
                     wouldn't hand on (skiff is out of reach, so SKIFF can't be told now). It \
                     is owed, and is handed the node again as the rows are next made"
                )
            ),
            "an answer the node refused to hand on wasn't kept, or its line says otherwise"
        );
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 2_000),
            Vec::<Value>::new(),
            "the ask he answered is served still"
        );
        let give = kept.to_give(NOON + 2_000);
        assert_eq!(
            give.iter().map(|one| &one.ask).collect::<Vec<_>>(),
            vec![&json!({"ask": "answer", "address": "SKIFF", "value": "yes",
                "want": format!("question@{AT}")})],
            "his answer wasn't handed the node as its session said the ask again, bare"
        );
        let missed = kept.given("SKIFF", &Gave::Missed(OUT.to_owned()));
        assert!(
            missed.is_some_and(|line| line.contains("handed again")),
            "an answer the node missed again said no line of being handed again"
        );
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 3_000),
            Vec::<Value>::new(),
            "the ask was served again once the node missed his answer"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            served(&mut kept, &made, Heard::Held, NOON + 60_000),
            Vec::<Value>::new(),
            "the ask was served again once the node took his answer"
        );
    }

    /// A second answer to the ask, refused the same way, is kept
    /// nowhere and says so, and the ask is left as it stood: heard,
    /// with his first answer owed.
    #[test]
    fn an_answer_to_an_ask_already_answered_is_kept_nowhere_and_leaves_it_as_it_stood() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let _ = kept.laid("SKIFF", &unreached(), NOON + 1_000);
        let _ = served(&mut kept, &made, Heard::Held, NOON + 2_000);
        let before = kept.clone();
        let (laid, line) = kept.laid("SKIFF", &unreached(), NOON + 3_000);
        assert_eq!(
            (laid, line.as_deref()),
            (
                false,
                Some(
                    "agents: the person's answer to SKIFF, which the node wouldn't hand on \
                     (skiff is out of reach, so SKIFF can't be told now), found nothing \
                     unanswered to be kept for: an answer of the person's to that ask is \
                     kept already, or its session asks it no more, so no row waits on it"
                )
            ),
            "a second answer to an ask he answered was kept, or its line says otherwise"
        );
        assert_eq!(kept, before, "an answer kept nowhere moved what is kept");
        let unasked = Kept::default().laid("YAWL", &unreached(), NOON);
        assert!(
            !unasked.0 && unasked.1.is_some(),
            "an answer to a session that asks nothing was kept, or said no line"
        );
    }

    /// An answer that says nothing of the node is kept as any to a
    /// session unheard is: not for one that reads heard, and with no
    /// line.
    #[test]
    fn an_answer_the_node_was_never_asked_is_kept_only_for_a_session_unheard() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Held, NOON);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert_eq!(
            kept.laid("SKIFF", &answer, NOON + 1_000),
            (false, None),
            "an answer to a session heard was kept with no word of the node's"
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 2_000);
        assert_eq!(
            kept.laid("SKIFF", &answer, NOON + 3_000),
            (true, None),
            "an answer to a session unheard wasn't kept as it was"
        );
    }
}
