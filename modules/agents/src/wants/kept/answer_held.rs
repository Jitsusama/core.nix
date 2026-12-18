//! The asks whose every thing the person has answered, said to the
//! shell for as long as an answer of his is kept for them, or is
//! with a session in reach that has yet to read it.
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
//! His answer to a session in reach is steered at once and kept by
//! nobody (left.rs's `Steered`), and that session's presence asks on
//! until it reads the answer just the same, its want served all the
//! while. So such an ask is said too, from the node's taking of his
//! answer until its session says how the answer went on the talk it
//! named (receipts.rs), and one turned back stands saying so
//! (turned.rs). Only an ask of one thing, whose answer named a talk,
//! is said so: with a thing beside it he has more to answer, and
//! with no talk no receipt would ever end it.
//!
//! A session's word that it took the answer reaches the daemon a
//! moment before the presence that asks no more reaches anybody, so
//! an ask said no more at that word showed for the moment between.
//! The word is weighed against the presence instead, each by the
//! time its session wrote it at (`Kept::answers_read`): a presence
//! written before the taking ends nothing, and the first written
//! after it settles the ask, whichever it says. It names the raising
//! no more, and the ask leaves as any does, with no gap. It names
//! the same raising still, and the ask is his again: said held no
//! more, it stands among what waits on him, ringing nothing, and the
//! journal says so once, by session, so that how often a session
//! reads his answer and asks on is counted and not guessed. Where
//! the taking or the presence bears no time, nothing tells the
//! later, and the taking ends the wait as it did before, said in
//! the journal the same way where the ask stands again.
//!
//! What it doesn't do, each known:
//! - A session moved or started again says its ask under a since of
//!   its own, and the record names the older one until the making
//!   that hears it, so that ask may show for as long as one making.
//! - Which asks he answered in reach is held in memory alone, so
//!   past a start of the daemon none is said of an answer its
//!   session has still to read, and that ask shows until it does.
//! - Between his answer in reach and the making that hears the node
//!   took it, nothing is said yet.
//! - A session that says it took his answer and then writes no
//!   presence again is said held for as long as its ask is kept:
//!   nothing ends the wait by time.
//! - The shell hears a presence from the node and the ask's leaving
//!   from here, so where the second reaches it first, the ask shows
//!   until the first does.
//! - A shell older than the kind watches none of them.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::{Kept, Stood, capitals, id};
use crate::served::PLACE;
use crate::session::Session;

/// The record kind each such ask is said as: never a want, and with
/// no row of its own.
pub const KIND: &str = "answer-held";

/// What the journal says of an ask that stands again once its
/// session took his answer, after the ask's name and before why.
const BACK: &str = "waits on the person again after its session took their answer";

/// Why such an ask stands again: a presence of its session's
/// written after the taking asks it still.
const ASKS_STILL: &str = "its presence written since asks it still";

/// Why it stands again where no time tells the later of the taking
/// and the presence.
const UNTIMED: &str = "no time says whether its presence was written since";

impl Kept {
    /// A record for each ask kept of which he answered every thing,
    /// its first and each beside it, an answer of his kept for each,
    /// owed or taken (`unanswered`), and for each he answered in
    /// reach that its session has yet to read (`steered_unread`):
    /// keyed by its session's address and the ask's id, so two asks
    /// of one session are two records.
    fn answers_held(&self) -> Vec<Value> {
        self.asks
            .iter()
            .filter(|one| self.said_held(one))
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

    /// Whether `one` is an ask of one thing that he answered in
    /// reach, the node taking his answer as it was steered, which its
    /// session is not yet known to ask having read the answer.
    fn steered_unread(&self, one: &Stood) -> bool {
        let alone = one.record["also"].as_array().is_none_or(Vec::is_empty);
        !one.beside() && alone && self.steered.holds(one) && one.turned.awaits_reading()
    }

    /// Whether `one` is said held: an answer of his to all of it is
    /// kept, or is with its session unread.
    fn said_held(&self, one: &Stood) -> bool {
        self.answered_whole(one) || self.steered_unread(one)
    }

    /// Ends the wait on each session that said it took his answer,
    /// once the asks were heard, `written` being when each session's
    /// presence was last written, by its address in capitals: where
    /// that presence is the later, or where nothing tells the later
    /// (`Tie::reads_past`). An ask that left at this making is no
    /// longer kept, so what is left of an answer in reach is an ask
    /// its session asks still: it is said held no more, and the
    /// journal's line of it is given. An answer kept and handed is
    /// the keep's own until its ask leaves, and is said nothing of.
    #[must_use = "its lines are the journal's"]
    pub fn answers_read(&mut self, written: &HashMap<String, i64>) -> Vec<String> {
        let mut lines = Vec::new();
        for at in 0..self.asks.len() {
            let held = self.steered_unread(&self.asks[at]);
            let one = &mut self.asks[at];
            let written = written.get(&one.address).copied();
            let Some(timed) = one.turned.reads_past(written) else {
                continue;
            };
            if held {
                let why = if timed { ASKS_STILL } else { UNTIMED };
                lines.push(format!("{} {BACK}: {why}", one.named()));
            }
        }
        lines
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
        self.asks.iter().filter(asks).any(|one| self.said_held(one))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde_json::{Value, json};

    use super::super::tests::{
        AT, NOON, answered_unheard, asks, beside, served, two_of_three_answered,
    };
    use super::super::{Gave, Heard, Kept};
    use crate::clock::text_of;
    use crate::receipts;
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

    /// The talk the launcher names an answer of his by.
    const TALK: &str = "answer-1797336000001-1";

    /// SKIFF heard and asking `asked`, his answer to it steered at
    /// once naming `talk`, which the node took.
    fn steered(asked: &[Value], talk: Option<&str>) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, asked, Heard::Without, NOON);
        kept.took("SKIFF", &format!("question@{AT}"), talk);
        kept
    }

    /// What `kept` says (`said`) after one making at `now_ms`, SKIFF
    /// asking `asked` and the node's talks being `talks`: the
    /// receipts read, then the asks heard, as the loop makes one.
    fn made(kept: &mut Kept, asked: &[Value], talks: &[Value], now_ms: i64) -> (usize, Vec<Value>) {
        made_with(kept, asked, talks, None, now_ms).0
    }

    /// That making with SKIFF's presence last written at `written`,
    /// none where it bears no time: what `kept` says after it, and
    /// the journal's lines of the asks that stand again, the answers
    /// read once the asks were heard, as the loop reads them.
    fn made_with(
        kept: &mut Kept,
        asked: &[Value],
        talks: &[Value],
        written: Option<i64>,
        now_ms: i64,
    ) -> ((usize, Vec<Value>), Vec<String>) {
        kept.turned_back(talks.iter(), now_ms);
        let _ = served(kept, asked, Heard::Without, now_ms);
        let _ = kept.turned_said();
        let written: HashMap<String, i64> = written
            .map(|at| ("SKIFF".to_owned(), at))
            .into_iter()
            .collect();
        let lines = kept.answers_read(&written);
        (said(kept, asked), lines)
    }

    /// What SKIFF's session wrote of the answer under `TALK`: `stage`,
    /// and `why` where it took nothing.
    fn went(stage: &str, why: &str) -> Value {
        json!({"address": "skiff", "id": TALK, "lines": [{"stage": stage, "why": why}]})
    }

    /// His answer to a session in reach is steered at once and kept
    /// by nobody, and its presence asks on until it reads that answer,
    /// its want served all the while. From the node's taking until its
    /// session says it read the answer the ask is said held, as one
    /// answered out of reach is; read, it is said held no more, though
    /// its presence asks it still and the node's talks drop the
    /// receipt, so one its session took and asks on is never hidden.
    #[test]
    fn an_ask_answered_in_reach_is_said_held_until_its_session_reads_his_answer() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = Kept::default();
        let _ = served(&mut kept, &asked, Heard::Without, NOON);
        let mut stood = vec![said(&kept, &asked)];
        kept.took("SKIFF", &format!("question@{AT}"), Some(TALK));
        stood.push(said(&kept, &asked));
        for second in 1..4 {
            stood.push(made(&mut kept, &asked, &[], NOON + second * 1_000));
        }
        let read = [went("delivered", "")];
        stood.push(made(&mut kept, &asked, &read, NOON + 4_000));
        stood.push(made(&mut kept, &asked, &[], NOON + 5_000));
        stood.push(made(&mut kept, &[], &[], NOON + 6_000));
        let held = (1, vec![skiff_held()]);
        let mut wanted = vec![(1, Vec::new())];
        wanted.extend(vec![held; 4]);
        wanted.extend([(1, Vec::new()), (1, Vec::new()), (0, Vec::new())]);
        assert_eq!(
            stood, wanted,
            "an ask of a heard session, as (wants served, asks said held): before his \
             answer, as the node took it, each of three seconds after, as its session \
             said it read the answer, a second on with that receipt gone, and once it \
             asks no more"
        );
    }

    /// An answer its session turned back is his to give again: the
    /// ask is said held no more from the making that reads so, and its
    /// want says the answer was turned back.
    #[test]
    fn an_ask_whose_answer_in_reach_was_turned_back_is_said_held_no_more() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = steered(&asked, Some(TALK));
        let before = said(&kept, &asked);
        let back = [went("failed", "raised again since")];
        let after = made(&mut kept, &asked, &back, NOON + 2_000);
        let times = kept.served(asked.to_vec())[0]["turnedBack"]["times"].clone();
        assert_eq!(
            (before, after, times),
            ((1, vec![skiff_held()]), (1, Vec::new()), json!(1)),
            "as (wants served, asks said held) of an ask answered in reach: once the \
             node took his answer, and once its session turned it back; then how many \
             answers its want says were turned back"
        );
    }

    /// Nothing answered in reach is said held that nothing can end or
    /// that he could still answer: an answer naming no talk, of which
    /// its session writes no receipt, and one to the first thing of an
    /// ask with another beside it.
    #[test]
    fn an_answer_in_reach_with_no_talk_or_a_thing_beside_is_never_said_held() {
        let alone = [asks("SKIFF", AT, "aa")];
        let mut two = asks("SKIFF", AT, "aa");
        two["also"] = json!([beside("2026-12-15T12:00:05.000Z", "bb")]);
        let two = [two];
        assert_eq!(
            (
                said(&steered(&alone, None), &alone),
                said(&steered(&two, Some(TALK)), &two)
            ),
            ((1, Vec::new()), (1, Vec::new())),
            "as (wants served, asks said held) once the node took his answer in reach: \
             one naming no talk, and one to an ask with a second thing beside it"
        );
    }

    /// A session's own standing reads the same of an answer in reach:
    /// its ask is one he answered from the node's taking until it says
    /// it read the answer.
    #[test]
    fn a_session_in_reach_asks_what_he_answered_until_it_reads_his_answer() {
        let asked = [asks("SKIFF", AT, "aa")];
        let asking = json!({"presence": {"addresses": ["skiff"], "session": "s-1",
            "wants": {"kind": "question", "since": AT}}});
        let mut kept = Kept::default();
        let _ = served(&mut kept, &asked, Heard::Without, NOON);
        let mut stood = vec![kept.holds_answer_for(Session(&asking))];
        kept.took("SKIFF", &format!("question@{AT}"), Some(TALK));
        stood.push(kept.holds_answer_for(Session(&asking)));
        let _ = made(&mut kept, &asked, &[went("replied", "")], NOON + 2_000);
        stood.push(kept.holds_answer_for(Session(&asking)));
        assert_eq!(
            stood,
            [false, true, false],
            "as whether SKIFF, heard, asks what he answered: before his answer, once \
             the node took it, and once its session said it read it"
        );
    }

    /// When SKIFF's session said it took the answer under `TALK`,
    /// by its own clock.
    const TOOK: i64 = NOON + 4_000;

    /// What SKIFF's session wrote of the answer under `talk` at
    /// `TOOK`: that it was delivered, and when.
    fn took(talk: &str) -> Value {
        json!({"address": "skiff", "id": talk,
            "lines": [{"stage": "delivered", "at": text_of(TOOK)}]})
    }

    /// The journal's line of SKIFF's ask standing again after its
    /// session took his answer, for `cause`.
    fn back(cause: &str) -> String {
        format!(
            "agents: SKIFF's question at {AT} waits on the person again after its session \
             took their answer: {cause}"
        )
    }

    /// A session says it took his answer a moment before the presence
    /// that asks no more reaches anybody, and the ask said held no
    /// more at that word showed for the moment between (DM2UB0,
    /// 2026-12-18). The word is weighed against the presence by their
    /// own times: a presence written before the taking, or at its very
    /// millisecond, ends nothing, though the node's talks drop the
    /// receipt meanwhile, and the one written after that names the ask
    /// no more takes it away with nothing said.
    #[test]
    fn an_answer_read_in_reach_holds_its_ask_until_a_presence_written_after() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = steered(&asked, Some(TALK));
        let read = [took(TALK)];
        let stood = [
            made_with(&mut kept, &asked, &read, Some(NOON), TOOK + 100),
            made_with(&mut kept, &asked, &[], Some(TOOK), TOOK + 1_000),
            made_with(&mut kept, &[], &[], Some(TOOK + 1_500), TOOK + 2_000),
        ];
        let held = ((1, vec![skiff_held()]), Vec::new());
        assert_eq!(
            stood,
            [held.clone(), held, ((0, Vec::new()), Vec::new())],
            "an ask answered in reach, as ((wants served, asks said held), the journal's \
             lines) at: its session's word that it took the answer, its presence older; \
             a second on, that word gone and its presence written at the taking's own \
             millisecond; and its presence written after, asking no more"
        );
    }

    /// A session that took his answer and asks the same thing still
    /// is never hidden: the first presence written after the taking
    /// that names the raising ends the wait, the ask stands again
    /// among what waits on him, and the journal says so once, by
    /// session, so that how often it happens is counted.
    #[test]
    fn an_ask_its_session_read_and_asks_still_stands_again_said_once() {
        let asked = [asks("SKIFF", AT, "aa")];
        let asking = json!({"presence": {"addresses": ["skiff"], "session": "s-1",
            "wants": {"kind": "question", "since": AT}}});
        let mut kept = steered(&asked, Some(TALK));
        let read = [took(TALK)];
        let first = made_with(&mut kept, &asked, &read, Some(NOON), TOOK + 100);
        let held = kept.holds_answer_for(Session(&asking));
        let stood = [
            first,
            made_with(&mut kept, &asked, &read, Some(TOOK + 1), TOOK + 1_000),
            made_with(&mut kept, &asked, &read, Some(TOOK + 2_000), TOOK + 3_000),
        ];
        let again = ((1, Vec::new()), Vec::new());
        assert_eq!(
            (stood, held, kept.holds_answer_for(Session(&asking))),
            (
                [
                    ((1, vec![skiff_held()]), Vec::new()),
                    (
                        (1, Vec::new()),
                        vec![back("its presence written since asks it still")]
                    ),
                    again
                ],
                true,
                false
            ),
            "an ask its session took the answer to and asks still, as ((wants served, \
             asks said held), the journal's lines) at: the taking, its presence older; \
             its presence written a millisecond after; and two seconds on; then whether \
             its session's own standing read it as answered at the first and at the last"
        );
    }

    /// Where the taking or the presence bears no time, nothing tells
    /// which is the later, and the taking ends the wait as it did: the
    /// ask its session asks still stands again at once, said so, and
    /// one it asks no more leaves with nothing said.
    #[test]
    fn a_taking_or_a_presence_that_bears_no_time_ends_the_wait_at_the_taking() {
        let asked = [asks("SKIFF", AT, "aa")];
        let untimed = [went("delivered", "")];
        let read = [took(TALK)];
        let after = Some(TOOK + 5_000);
        let stood = [
            made_with(
                &mut steered(&asked, Some(TALK)),
                &asked,
                &untimed,
                after,
                TOOK,
            ),
            made_with(&mut steered(&asked, Some(TALK)), &asked, &read, None, TOOK),
            made_with(&mut steered(&asked, Some(TALK)), &[], &read, None, TOOK),
        ];
        let said = back("no time says whether its presence was written since");
        let again = ((1, Vec::new()), vec![said]);
        assert_eq!(
            stood,
            [again.clone(), again, ((0, Vec::new()), Vec::new())],
            "as ((wants served, asks said held), the journal's lines) once its session \
             said it took the answer: the taking bearing no time, the presence bearing \
             none, and the presence bearing none of an ask it asks no more"
        );
    }

    /// An answer kept and handed later is the daemon's to keep until
    /// its ask leaves, so its ask is said held whatever its session's
    /// presence says after the taking, and nothing is said of it.
    #[test]
    fn a_kept_answer_its_session_read_holds_its_ask_past_a_later_presence() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3_000);
        let _ = kept.given("SKIFF", &Gave::Took);
        let read = [took(&receipts::minted(NOON + 3_000))];
        assert_eq!(
            made_with(&mut kept, &asked, &read, Some(TOOK + 1_000), TOOK + 2_000),
            ((0, vec![skiff_held()]), Vec::new()),
            "as ((wants served, asks said held), the journal's lines) of an ask whose \
             kept answer its session said it took, its presence written a second after \
             asking it still"
        );
    }
}
