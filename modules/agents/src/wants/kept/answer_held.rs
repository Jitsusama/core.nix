//! The asks whose every thing the person has answered, said to the
//! shell for as long as an answer of his is kept for them.
//!
//! What is served of an ask he answered is nothing (`Kept::standing`):
//! no want, so no row and no bell. The shell lists who waits on him
//! from each session's presence all the same, and a presence says its
//! ask on until its session takes his answer, which may be minutes
//! for one that is compacting. Read from the presence alone, an ask
//! he answered while its machine was out of reach stood among those
//! waiting on him again as the node came back, for the seconds its
//! session took to read his answer (the laptop, 2026-12-18: 4.4 s in
//! the count and the marks, of an ask answered two minutes before).
//!
//! So each such ask is said here, as a record of a kind of its own
//! beside the wants: its session's address, the kind it asks by, when
//! it was asked (`since`) and what it sums to. It is no want, bears
//! no row and rings nothing. The shell leaves a session out of those
//! waiting on him exactly while a record names its address and the
//! `since` its presence asks by, so an ask raised anew shows at once,
//! and one the daemon never kept an answer for is never left out.
//!
//! What the daemon draws of a session itself, its row in Agents, its
//! cell on the bar and in the places, and each count of those that
//! need him, reads the presence too, so the same ask is weighed there
//! (`Kept::holds_answer_for`): a session whose ask is said held stands
//! as one whose ask he put off does, as it would wanting nothing, its
//! row keeping what it asked as its note.
//!
//! One is said from his answer being kept until that answer is the
//! ask's no more: its session read it and asks no longer, or it was
//! let go, at which the ask stands again saying so (`let_go.rs`).
//! None is said of an ask of which a thing stands unanswered, which
//! is served moved up in its place and is his to answer, nor of what
//! is kept of a thing beside a first.
//!
//! What it doesn't do, each known:
//! - A session moved or started again says its ask under a since of
//!   its own, and the record names the older one until the making
//!   that hears it, so that ask may show for as long as one making.
//! - An answer of his steered at once to a session that is heard is
//!   kept nowhere here (left.rs's `Steered`), so none is said of it:
//!   the launcher keeps that ask's row, saying he answered, itself.
//! - A shell older than the kind watches none of them.

use serde_json::{Value, json};

use super::{Kept, Stood, capitals, id};
use crate::served::PLACE;
use crate::session::Session;

/// The record kind each such ask is said as: never a want, and with
/// no row of its own.
pub const KIND: &str = "answer-held";

impl Kept {
    /// A record for each ask kept of which he answered every thing,
    /// its first and each beside it, an answer of his kept for each,
    /// owed or taken (`unanswered`): keyed by its session's address
    /// and the ask's id, so two asks of one session are two records.
    fn answers_held(&self) -> Vec<Value> {
        self.asks
            .iter()
            .filter(|one| self.answered_whole(one))
            .map(|one| {
                let said = |part: &str| one.record[part].clone();
                json!({
                    "key": format!("{KIND}:{PLACE}:{}:{}", one.address, id(&one.record)),
                    "kind": KIND,
                    "address": one.address,
                    "wants": said("wants"),
                    "since": said("since"),
                    "sum": said("sum"),
                })
            })
            .collect()
    }

    /// What a making serves of what the sessions ask (`Kept::served`),
    /// and after it each ask said held, which is no ask of his now.
    #[must_use]
    pub fn served_with_held(&self, made: Vec<Value>) -> Vec<Value> {
        let mut served = self.served(made);
        served.extend(self.answers_held());
        served
    }

    /// Whether `one` is an ask he answered every thing of.
    fn answered_whole(&self, one: &Stood) -> bool {
        !one.beside() && self.unanswered(one).is_none()
    }

    /// Whether what `session` asks now is an ask said held: one kept
    /// under its address that its presence names by kind and since,
    /// as the shell reads a record of it. A session asking nothing, or
    /// an ask raised since the one he answered, is none.
    #[must_use]
    pub fn holds_answer_for(&self, session: Session) -> bool {
        let wants = session.presence().map(|presence| &presence["wants"]);
        let Some(asked) = wants.filter(|wants| wants.is_object()) else {
            return false;
        };
        let said = |part: &str| asked[part].as_str().unwrap_or("");
        let named = format!("{}@{}", said("kind"), said("since"));
        let address = capitals(session.address());
        let asks = |one: &&Stood| one.address == address && id(&one.record) == named;
        self.asks
            .iter()
            .filter(asks)
            .any(|one| self.answered_whole(one))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, answered_unheard, asks, served, two_of_three_answered};
    use super::super::{Gave, Heard, Kept};
    use crate::session::Session;

    /// What `kept` serves of `made` by kind: how many wants, and each
    /// ask said held as (its key, its address, the kind it asks by,
    /// since when, its sum).
    fn said(kept: &Kept, made: &[Value]) -> (usize, Vec<Value>) {
        let all = kept.served_with_held(made.to_vec());
        let wants = all.iter().filter(|one| one["kind"] == "want").count();
        let held = all
            .iter()
            .filter(|one| one["kind"] == "answer-held")
            .map(|one| {
                json!([
                    one["key"],
                    one["address"],
                    one["wants"],
                    one["since"],
                    one["sum"]
                ])
            })
            .collect();
        (wants, held)
    }

    /// SKIFF's ask said held, as `said` gives one.
    fn skiff_held() -> Value {
        json!([
            format!("answer-held:agents:SKIFF:question@{AT}"),
            "SKIFF",
            "question",
            AT,
            "aa"
        ])
    }

    /// The road of 2026-12-18: he answers an ask whose session is
    /// unheard, the node comes back with that session's presence
    /// asking it still, the node takes his answer, and seconds on the
    /// session reads it and asks no more. At every making between his
    /// answer and that reading no want is served and the ask is said
    /// held, by the since its presence asks by; once read, neither.
    #[test]
    fn an_ask_he_answered_is_said_held_until_its_session_takes_his_answer() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let mut stood = vec![said(&kept, &[])];
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3_000);
        stood.push(said(&kept, &asked));
        let _ = kept.given("SKIFF", &Gave::Took);
        for second in 4..8 {
            let _ = served(&mut kept, &asked, Heard::Unheard, NOON + second * 1_000);
            stood.push(said(&kept, &asked));
        }
        let _ = served(&mut kept, &[], Heard::Without, NOON + 8_000);
        stood.push(said(&kept, &[]));
        let held = (0, vec![skiff_held()]);
        let mut wanted = vec![held; 6];
        wanted.push((0, Vec::new()));
        assert_eq!(
            stood, wanted,
            "an ask answered while its session was unheard, as (wants served, asks said \
             held) at: his answer, its session back asking it, each of four seconds \
             after the node took his answer, and once its session read it"
        );
    }

    /// Nothing is said held that he could still answer: an ask with
    /// no answer of his, one of which a thing beside its first stands
    /// unanswered, and one whose answer was let go as its session
    /// said it otherwise, which stands again as a want saying so.
    #[test]
    fn an_ask_with_a_thing_he_has_not_answered_is_never_said_held() {
        let mut unanswered = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut unanswered, &asked, Heard::Unheard, NOON);
        let _ = served(&mut unanswered, &[], Heard::Unheard, NOON + 1);
        let (partly, ..) = two_of_three_answered();
        let mut let_go = answered_unheard("aa");
        let reworded = [asks("SKIFF", AT, "zz")];
        let _ = served(&mut let_go, &reworded, Heard::Unheard, NOON + 3_000);
        let refused = let_go.served(reworded.to_vec())[0]["answerRefusedBy"].clone();
        assert_eq!(
            (
                said(&unanswered, &[]),
                said(&partly, &[]),
                said(&let_go, &reworded),
                refused
            ),
            (
                (1, Vec::new()),
                (1, Vec::new()),
                (1, Vec::new()),
                json!("reworded")
            ),
            "as (wants served, asks said held) of: an unheard ask he has not answered, \
             one whose third thing he has not, and one whose answer was let go for being \
             said otherwise; then that last want's word of why"
        );
    }

    /// A session's own standing reads the same word the shell is
    /// served: its ask is one he answered only where the ask kept
    /// whole-answered under its address is the one its presence asks
    /// now, by kind and since, whatever capitals its address is in.
    #[test]
    fn a_session_asks_what_he_answered_only_by_the_kind_and_since_kept_under_its_address() {
        let asking = |address: &str, wants: Value| json!({"presence": {"addresses": [address], "session": "s-1", "wants": wants}});
        let question = |since: &str| json!({"kind": "question", "since": since});
        let whole = answered_unheard("aa");
        let (partly, ..) = two_of_three_answered();
        let held = |kept: &Kept, record: Value| kept.holds_answer_for(Session(&record));
        assert_eq!(
            [
                held(&whole, asking("skiff", question(AT))),
                held(&partly, asking("SKIFF", question(AT))),
                held(
                    &whole,
                    asking("SKIFF", question("2026-12-15T12:00:09.000Z"))
                ),
                held(
                    &whole,
                    asking("SKIFF", json!({"kind": "approval", "since": AT}))
                ),
                held(&whole, asking("YAWL", question(AT))),
                held(&whole, asking("SKIFF", Value::Null)),
            ],
            [true, false, false, false, false, false],
            "as whether a session asks what he answered: SKIFF asking the ask he \
             answered whole, that ask with a thing beside it unanswered, one raised \
             since, one of another kind, YAWL asking by SKIFF's since, SKIFF asking \
             nothing"
        );
    }

    /// The whole of what he answered is said held, so the proof above
    /// is no accident of an empty list: with the one answered ask said
    /// held, a second session's unanswered ask is served beside it.
    #[test]
    fn an_ask_said_held_stands_beside_another_sessions_want() {
        let mut kept = answered_unheard("aa");
        let other = [asks("YAWL", AT, "bb")];
        let _ = served(&mut kept, &other, Heard::Unheard, NOON + 3_000);
        assert_eq!(
            said(&kept, &other),
            (1, vec![skiff_held()]),
            "as (wants served, asks said held) with SKIFF's ask answered and YAWL's not"
        );
    }
}
