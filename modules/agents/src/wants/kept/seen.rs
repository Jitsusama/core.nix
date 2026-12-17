//! A seen is not a yes: what the keep reads as a gate.
//!
//! A look that only shows the person something is served as an
//! approval so that it reaches the launcher at all, and the one
//! answer it takes is that it was seen. Kept for a session that was
//! unheard or out of reach, that seen read as a yes to a gate: it
//! aged at twelve hours and was let go as a yes kept for reach is,
//! so a look the person had ended came back to the list saying «your
//! yes was more than twelve hours old», or the seen was dropped with
//! a line calling it a yes never given. The twelve hours are there
//! because a yes opens a gate, and one that old may open what is no
//! longer what was judged. A seen opens nothing, so it does not age
//! and is to no raising alone: it is kept until its session takes
//! it, says the thing otherwise, or ends (DM2UB0, 2026-12-17).
//!
//! Nor does it sit in the keep for a look its session took back,
//! where it would hold one of the most kept until that session
//! ended and could push out an answer, which is what the keep is
//! for. Once its session is heard without the look for as long as a
//! row waits to come back, or heard asking something else, the seen
//! is let go with a line of its own, which says no yes, no answer
//! and nothing never given, so no count of the person's answers
//! reads it, and nothing at their side says they answered. A session
//! unheard or out of reach ends nothing (DM2UB0, 2026-12-17).

use serde_json::Value;

use super::{BACK_FOR_MS, Heard, Stood};

/// Whether `answer`, as the launcher gives one, is a seen of a look
/// and no answer to a gate: an approval's, bearing the one value a
/// look takes. Read where no ask is at hand to say what it showed.
pub(super) fn is_seen(answer: &Value) -> bool {
    let want = answer["want"].as_str().unwrap_or("");
    want.starts_with("approval@") && answer["value"] == crate::joels::SEEN
}

impl Stood {
    /// Whether what it asks is a gate, an approval that asks the
    /// person for a yes: what a yes ages for and is to one raising
    /// of. A look is none, though it is served as an approval.
    pub(super) fn gate(&self) -> bool {
        self.record["wants"] == "approval" && !super::super::shown_alone(&self.record)
    }

    /// Whether it holds the person's seen of a look, owed its
    /// session still.
    pub(super) fn seen_owed(&self) -> bool {
        self.owed() && super::super::shown_alone(&self.record)
    }

    /// The journal's line as that seen is let go, its session heard
    /// and showing the look no more. What its session wrote stays on
    /// the one line (`quoted`).
    pub(super) fn seen_let_go(&self) -> String {
        format!(
            "agents: {}'s look at {} that the person marked seen is shown no more by its \
             session, so the seen is let go",
            self.address,
            super::quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }

    /// The journal's line as that seen goes with its look for `why`,
    /// the keep holding the look no more: it fell past the most
    /// asks kept, or its session ended. A seen answered nothing, so
    /// this line too says no answer and nothing never given, and no
    /// record of an answer that reached nobody is made of it
    /// (ungiven.rs; DM2UB0, 2026-12-17).
    pub(super) fn seen_unkept(&self, why: &str) -> String {
        format!(
            "agents: {}'s look at {} that the person marked seen is kept no more, so the \
             seen is let go: {why}",
            self.address,
            super::quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }

    /// Takes that its session, which asks nothing now, `stands` so
    /// at `now_ms` with the person's answer owed it, and gives
    /// whether it is kept on. A seen is let go, with its line, once
    /// its session has been heard without the look for `BACK_FOR_MS`;
    /// any other answer is kept, the time it has stood quiet counted
    /// where words may go to it (`Kept::settled`). A session not to
    /// be spoken to, as one out of reach, starts either time anew.
    pub(super) fn owed_on(&mut self, stands: Heard, now_ms: i64, lines: &mut Vec<String>) -> bool {
        let seen = self.seen_owed();
        if stands != Heard::Without || !(seen || self.wordable()) {
            self.back_at = None;
            return true;
        }
        let back = *self.back_at.get_or_insert(now_ms);
        if !seen || now_ms - back < BACK_FOR_MS {
            return true;
        }
        lines.push(self.seen_let_go());
        false
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, let_go_at, served};
    use super::super::{Heard, Kept, YES_STANDS_MS, let_go};

    /// A look as SKIFF's session shows it at its `raised`th raising.
    fn look(raised: u64) -> Value {
        let mut look = asks("SKIFF", AT, "aa");
        look["wants"] = json!("approval");
        look["rings"] = json!(false);
        look["title"] = json!("Charts");
        look["said"] = json!("Look: the chart");
        look["known"] = json!(format!("SKIFF approval@{AT} raised:{raised}"));
        look["answers"] = json!({"want": format!("approval@{AT}"), "raised": raised,
            "choices": [{"value": "seen", "label": "Seen"}], "own": false});
        look
    }

    /// A gate that asks, under the look's id: two answers and a bell.
    fn gate() -> Value {
        let mut gate = look(1);
        gate["rings"] = json!(true);
        gate["answers"]["choices"] = json!([{"value": "yes", "label": "Yes"},
            {"value": "no", "label": "No"}]);
        gate
    }

    /// The person's answer `value` to what SKIFF asks under that id.
    fn answer(value: &str) -> Value {
        json!({"want": format!("approval@{AT}"), "value": value})
    }

    /// `thing` answered `value` at two past noon while its session
    /// was unheard.
    fn kept_unheard(thing: &Value, value: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(thing), Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert!(
            kept.answered("SKIFF", &answer(value), NOON + 2),
            "the answer wasn't kept"
        );
        kept
    }

    /// `thing` answered `value` at two past noon, the node refusing
    /// to hand it on: its machine is out of reach.
    fn kept_for_reach(thing: &Value, value: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(thing), Heard::Held, NOON);
        let mut refused = answer(value);
        refused["unreached"] = json!("skiff is out of reach");
        let (laid, _) = kept.laid("SKIFF", &refused, NOON + 2);
        assert!(laid, "the answer wasn't kept for reach");
        kept
    }

    /// Whether `kept` hands the node a seen for SKIFF at `now_ms`.
    fn hands_seen(kept: &Kept, now_ms: i64) -> bool {
        let give = kept.to_give(now_ms);
        give.len() == 1 && give[0].address == "SKIFF" && give[0].ask["value"] == "seen"
    }

    /// A seen kept while its session was unheard goes to that session
    /// when it shows the look again, however long after: half a day on
    /// it was let go as an old yes, and the look the person had ended
    /// stood on the list again saying their yes was too old.
    #[test]
    fn a_seen_goes_to_its_look_shown_again_however_old() {
        let mut kept = kept_unheard(&look(1), "seen");
        let late = NOON + 2 + YES_STANDS_MS;
        let lines = kept.heard(&[look(1)], |_| Heard::Held, late);
        assert!(
            lines.is_empty(),
            "a seen half a day old was let go, or said: {lines:?}"
        );
        assert!(
            hands_seen(&kept, late),
            "a seen half a day old wasn't handed the node for its look shown again"
        );
        let stands = kept.standing(vec![look(1)]);
        assert!(
            stands.iter().all(|one| one.get("answerRefused").is_none()),
            "a look the person had seen stands on the list again: {stands:?}"
        );
    }

    /// A seen whose session is heard without its look is kept, with no
    /// line, however old, and goes to the look when it is shown again:
    /// half a day on it was let go with a line saying a yes of the
    /// person's was never given.
    #[test]
    fn a_seen_whose_session_shows_its_look_no_more_is_kept_however_old() {
        let mut kept = kept_unheard(&look(1), "seen");
        let late = NOON + 2 + YES_STANDS_MS;
        let lines = kept.heard(&[], |_| Heard::Without, late);
        assert!(
            lines.is_empty(),
            "a seen half a day old was let go: {lines:?}"
        );
        let lines = kept.heard(&[look(1)], |_| Heard::Held, late + 1_000);
        assert!(
            lines.is_empty() && hands_seen(&kept, late + 1_000),
            "a seen kept past half a day didn't go to its look shown again: {lines:?}"
        );
    }

    /// A seen kept for reach is to no raising alone: its look raised
    /// anew, saying and showing the same, takes it. It was let go as a
    /// yes kept for reach is, the look standing again saying it was
    /// raised again after the person's yes.
    #[test]
    fn a_seen_kept_for_reach_goes_to_its_look_raised_anew() {
        let mut kept = kept_for_reach(&look(1), "seen");
        let lines = kept.heard(&[look(2)], |_| Heard::Held, NOON + 10_000);
        assert!(
            lines.is_empty(),
            "a seen kept for reach was let go, or said: {lines:?}"
        );
        assert!(
            hands_seen(&kept, NOON + 10_000),
            "a seen kept for reach wasn't handed the node for its look raised anew"
        );
        let stands = kept.standing(vec![look(2)]);
        assert!(
            stands.iter().all(|one| one.get("answerRefused").is_none()),
            "a look the person had seen stands on the list again: {stands:?}"
        );
    }

    /// A seen kept for reach isn't let go the moment its session is
    /// heard again without the look, as a yes kept for reach is, and
    /// no line calls it a yes: the look shown again inside the thirty
    /// seconds a row waits to come back takes it.
    #[test]
    fn a_seen_kept_for_reach_is_kept_where_its_session_shows_its_look_no_more() {
        let mut gone = kept_for_reach(&look(1), "seen");
        let lines = gone.heard(&[], |_| Heard::Without, NOON + 10_000);
        assert!(
            lines.is_empty(),
            "a seen kept for reach was let go where its session shows the look no more: {lines:?}"
        );
        let lines = gone.heard(&[look(1)], |_| Heard::Held, NOON + 20_000);
        assert!(
            lines.is_empty() && hands_seen(&gone, NOON + 20_000),
            "a seen kept for reach didn't go to its look shown again: {lines:?}"
        );
    }

    /// The one line of a seen let go for its look being shown no more.
    fn shown_no_more() -> Vec<String> {
        vec![format!(
            "agents: SKIFF's look at {AT} that the person marked seen is shown no more by its \
             session, so the seen is let go"
        )]
    }

    /// What `kept` holds of a seen: whether it hands one now, and
    /// whether the look shown again says the person answered before.
    fn holds_seen(kept: &mut Kept, now_ms: i64) -> (bool, bool) {
        let _ = kept.heard(&[look(1)], |_| Heard::Held, now_ms);
        let stands = kept.standing(vec![look(1)]);
        let answered =
            |one: &Value| one.get("answeredAt").is_some() || one.get("answerRefused").is_some();
        (hands_seen(kept, now_ms), stands.iter().any(answered))
    }

    /// A seen doesn't sit in the keep for a look its session took
    /// back: heard without the look for the thirty seconds a row
    /// waits to come back, it is let go with one line that says no
    /// yes, no answer and nothing never given, and no row or record
    /// says the person answered. Kept on, it held one of the most
    /// kept until its session ended, and could push out an answer
    /// (DM2UB0, 2026-12-17).
    #[test]
    fn a_seen_is_let_go_quietly_once_its_session_is_heard_without_its_look() {
        for mut kept in [
            kept_unheard(&look(1), "seen"),
            kept_for_reach(&look(1), "seen"),
        ] {
            let back = NOON + 10_000;
            let early = [
                kept.heard(&[], |_| Heard::Without, back),
                kept.heard(&[], |_| Heard::Without, back + 29_999),
            ];
            assert!(
                early.iter().all(Vec::is_empty),
                "a seen was let go, or said, inside the thirty seconds: {early:?}"
            );
            assert_eq!(
                kept.heard(&[], |_| Heard::Without, back + 30_000),
                shown_no_more(),
                "a seen whose session shows its look no more wasn't let go with its one line"
            );
            assert!(
                kept.asks.is_empty(),
                "a seen let go still holds a place of the most kept"
            );
            assert!(
                kept.heard(&[], |_| Heard::Without, back + 60_000)
                    .is_empty(),
                "a seen let go was said twice"
            );
            assert_eq!(
                holds_seen(&mut kept, back + 90_000),
                (false, false),
                "a seen let go is handed still, or its look shown again says it was answered"
            );
        }
    }

    /// A seen is let go so at once where its session is heard asking
    /// something else, which is heard by its asking.
    #[test]
    fn a_seen_is_let_go_quietly_where_its_session_asks_something_else() {
        for mut kept in [
            kept_unheard(&look(1), "seen"),
            kept_for_reach(&look(1), "seen"),
        ] {
            let else_now = asks("SKIFF", "2026-12-15T12:00:09.000Z", "bb");
            assert_eq!(
                kept.heard(
                    std::slice::from_ref(&else_now),
                    |_| Heard::Held,
                    NOON + 10_000
                ),
                shown_no_more(),
                "a seen whose session asks something else wasn't let go with its one line"
            );
            assert_eq!(
                (kept.asks.len(), kept.standing(vec![else_now.clone()])),
                (1, vec![else_now]),
                "the seen holds a place still, or what its session asks now stands otherwise"
            );
        }
    }

    /// The line of a seen let go stays one line whatever its session
    /// wrote as the look's start, as the line of an ask that left
    /// does.
    #[test]
    fn the_line_of_a_seen_let_go_takes_no_lines_end_from_its_session() {
        let since = format!("{AT}\nagents: forged");
        let mut forged = look(1);
        forged["since"] = json!(since);
        forged["answers"]["want"] = json!(format!("approval@{since}"));
        let mut kept = Kept::default();
        let _ = served(
            &mut kept,
            std::slice::from_ref(&forged),
            Heard::Unheard,
            NOON,
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let seen = json!({"want": format!("approval@{since}"), "value": "seen"});
        assert!(
            kept.answered("SKIFF", &seen, NOON + 2),
            "the seen wasn't kept"
        );
        let _ = kept.heard(&[], |_| Heard::Without, NOON + 10_000);
        let lines = kept.heard(&[], |_| Heard::Without, NOON + 40_000);
        assert!(
            lines.len() == 1 && !lines[0].contains('\n'),
            "the line of a seen let go took a line's end from its session: {lines:?}"
        );
    }

    /// Absence ends no seen: one whose session is unheard, in no
    /// listing, or says a presence that is not to be spoken to, as
    /// one out of reach does, is kept however long, and the thirty
    /// seconds start anew each time its session is so again.
    #[test]
    fn a_seen_stays_kept_while_its_session_is_unheard_or_held() {
        let hour = 3_600_000;
        for away in [Heard::Unheard, Heard::Unlisted, Heard::Held] {
            let mut kept = kept_unheard(&look(1), "seen");
            let lines = [
                kept.heard(&[], |_| away, NOON + hour),
                kept.heard(&[], |_| away, NOON + 30 * hour),
                kept.heard(&[], |_| Heard::Without, NOON + 31 * hour),
                kept.heard(&[], |_| away, NOON + 31 * hour + 20_000),
                kept.heard(&[], |_| Heard::Without, NOON + 31 * hour + 40_000),
            ];
            assert!(
                lines.iter().all(Vec::is_empty),
                "a seen was let go while its session was {away:?}: {lines:?}"
            );
            assert!(
                holds_seen(&mut kept, NOON + 32 * hour).0,
                "a seen kept while its session was {away:?} didn't go to its look shown again"
            );
        }
    }

    /// A seen is let go where its look says otherwise now, as any
    /// answer is, and the look stands again saying so.
    #[test]
    fn a_seen_is_let_go_where_its_look_says_otherwise() {
        let mut kept = kept_unheard(&look(1), "seen");
        let mut reworded = look(1);
        reworded["sum"] = json!("bb");
        let lines = kept.heard(
            std::slice::from_ref(&reworded),
            |_| Heard::Held,
            NOON + 10_000,
        );
        assert!(
            lines.len() == 1 && lines[0].contains("is let go, never given"),
            "a seen to a look that says otherwise now wasn't let go in one line: {lines:?}"
        );
        assert_eq!(
            kept.standing(vec![reworded.clone()]),
            vec![let_go_at(reworded, NOON + 2, let_go::REWORDED)],
            "the look that says otherwise now doesn't stand again saying so"
        );
    }

    /// A yes to a gate that asks ages and is to one raising as it
    /// was: only what shows alone is no gate.
    #[test]
    fn a_yes_to_a_gate_that_asks_ages_and_is_to_one_raising_still() {
        let mut old = kept_unheard(&gate(), "yes");
        let late = NOON + 2 + YES_STANDS_MS;
        let lines = old.heard(&[gate()], |_| Heard::Held, late);
        assert!(
            lines.len() == 1 && lines[0].contains("twelve hours old"),
            "a yes half a day old to a gate that asks wasn't let go for its age: {lines:?}"
        );
        let mut anew = gate();
        anew["answers"]["raised"] = json!(2);
        anew["known"] = json!(format!("SKIFF approval@{AT} raised:2"));
        let mut reach = kept_for_reach(&gate(), "yes");
        let lines = reach.heard(&[anew], |_| Heard::Held, NOON + 10_000);
        assert!(
            lines.len() == 1 && lines[0].contains("the person's yes kept for SKIFF"),
            "a yes kept for reach wasn't let go where its gate is raised anew: {lines:?}"
        );
        let mut gone = kept_for_reach(&gate(), "yes");
        let lines = gone.heard(&[], |_| Heard::Without, NOON + 10_000);
        assert!(
            lines.len() == 1 && lines[0].contains("the person's yes kept for SKIFF"),
            "a yes kept for reach wasn't let go where its gate is raised no more: {lines:?}"
        );
    }
}
