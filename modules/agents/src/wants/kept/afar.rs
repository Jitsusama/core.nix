//! An ask of a session this machine only hears of, kept: the one way
//! it leaves that an ask of a session this machine links itself
//! doesn't.
//!
//! An ask leaves by his act or by its sender taking it back, and
//! absence alone ends none (`kept.rs`). A session linked from here is
//! listed whether it asks or not, so its ask leaving is read from its
//! presence said without it. One only heard of (wants/relayed.rs) is
//! listed by the node as a row of the stub another node told, and
//! where that row goes, nothing here says whether its session asks no
//! more or is told of no more: such an ask stands, unheard, as an
//! ended session's does.
//!
//! But for one. Where the node answered his pick `steered`, the
//! machine the session lives on has that pick, and the row leaving a
//! whole listing after it is his act ending the ask: it leaves as
//! answered and taken. Read as the rest are, the question he had just
//! answered came back on his list, said unheard, each time he picked
//! on such a row (DM2UB0's ruling, 2026-12-18: «That is his act
//! ending it. Nothing else leaves on absence»).

use super::super::relayed;
use super::Stood;
use super::left::Steered;

impl Stood {
    /// Whether it is an ask of a session this machine only hears of
    /// whose pick, for the raising it stands at, the node took: one
    /// steered at the press (`steered`), or one kept for reach that
    /// the node took as it was handed again.
    pub(super) fn taken_afar(&self, steered: &Steered) -> bool {
        let took = self.taken || (self.answer.is_none() && steered.holds(self));
        relayed::of(&self.record).is_some() && !self.beside() && took
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, served};
    use super::super::{Gave, Heard, Kept};

    /// The record of a question SKIFF asks from kestrel, a machine
    /// this one only hears of.
    fn afar() -> Value {
        let mut record = asks("SKIFF", AT, "aa");
        record["relayedFrom"] = json!("kestrel");
        record
    }

    /// The journal's lines once a whole listing names nothing of
    /// SKIFF at `now_ms`, and whether its ask is served still.
    fn unlisted(kept: &mut Kept, now_ms: i64) -> (Vec<String>, bool) {
        let lines = kept.heard(&[], |_| Heard::Unlisted, now_ms);
        (lines, !kept.standing(Vec::new()).is_empty())
    }

    /// He picks on a row from another machine, the node says the
    /// machine its session lives on has the pick, and the row then
    /// leaves the node's listing, its session having read it: the ask
    /// leaves as answered. Read as any ask whose address a listing
    /// names no more, it stood on his list unheard, asking what he
    /// had just answered.
    #[test]
    fn a_pick_the_node_took_for_a_row_from_another_machine_ends_its_ask_as_the_row_goes() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar()], Heard::Without, NOON);
        kept.took("SKIFF", &format!("question@{AT}"), None);
        assert_eq!(
            unlisted(&mut kept, NOON + 1_000),
            (
                vec![format!(
                    "agents: SKIFF's question at {AT} left: answered by the person and taken"
                )],
                false
            ),
            "an ask from another machine he picked an answer to, the node having taken \
             it, stood on once its row left the listing, or left with another line"
        );
    }

    /// The same of a pick kept for reach that the node took as it
    /// was handed again.
    #[test]
    fn a_pick_kept_for_reach_and_then_taken_ends_its_ask_as_the_row_goes() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar()], Heard::Without, NOON);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes", "raised": 1,
            "unreached": "kestrel is out of reach, so SKIFF can't be told now"});
        let (laid, _) = kept.laid("SKIFF", &answer, NOON + 1);
        assert!(laid, "his pick wasn't kept for reach");
        let _ = served(&mut kept, &[afar()], Heard::Without, NOON + 2);
        assert_eq!(kept.to_give(NOON + 2).len(), 1, "nothing was handed");
        let _ = kept.given("SKIFF", &Gave::Took);
        assert_eq!(
            unlisted(&mut kept, NOON + 1_000),
            (
                vec![format!(
                    "agents: SKIFF's question at {AT} left: answered by the person and taken"
                )],
                false
            ),
            "a pick kept for reach that the node then took left its ask standing once \
             its row went, or it left with another line"
        );
    }

    /// A line of a session linked from here that lists no choice takes
    /// his own words while that session is unheard (`own_words`). One
    /// from another machine takes none, heard or not: the node passes no
    /// words of his on, so the row would offer a field whose every use
    /// is refused.
    #[test]
    fn an_unheard_line_from_another_machine_takes_no_words_of_his() {
        for kind in ["question", "blocked"] {
            let mut line = afar();
            line["wants"] = json!(kind);
            line["answers"] = Value::Null;
            let mut kept = Kept::default();
            let _ = served(&mut kept, std::slice::from_ref(&line), Heard::Unheard, NOON);
            let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1);
            assert_eq!(
                gone[0]["answers"],
                Value::Null,
                "an unheard {kind} from another machine was served taking his words"
            );
        }
    }

    /// Nothing else leaves on absence: an ask from another machine he
    /// has not answered stands once its row goes, as an ended
    /// session's does, since nothing here says whether its session
    /// asks no more or is told of no more; and an ask of a session
    /// this machine links itself stands whatever the node took, its
    /// answer owed again.
    #[test]
    fn no_other_ask_leaves_for_its_row_going() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[afar()], Heard::Without, NOON);
        assert_eq!(
            unlisted(&mut kept, NOON + 1_000),
            (Vec::new(), true),
            "an ask from another machine he never answered left as its row went"
        );
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        kept.took("SKIFF", &format!("question@{AT}"), None);
        assert_eq!(
            unlisted(&mut kept, NOON + 1_000),
            (Vec::new(), true),
            "an ask of a session linked from here left for a listing naming it no more"
        );
    }
}
