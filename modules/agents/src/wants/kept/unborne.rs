//! An answer let go where no ask is left to bear it: what the
//! journal's line says of it.
//!
//! Where its ask stands again, the row says when he answered and why
//! that answer could not be given (`let_go.rs`). Where its session
//! asks that no more, nothing at his side says it, so the journal's
//! line is all there is, and someone reading it must be able to tell
//! him by hand: who asked, what and when, when he answered, and what
//! he chose, by its label. What he typed is written nowhere (the
//! crate's `unreached.rs`), so of that the line says only how many
//! characters (VV0WMB, 2026-12-17).

use serde_json::Value;

use super::{Stood, quoted};
use crate::clock;

/// What his `answer` gave, for the journal: the label of what he
/// chose among `choices`, its value where none of them is it, or
/// how many characters he typed, and never a word of those.
fn gave(answer: &Value, choices: Option<&Vec<Value>>) -> String {
    if let Some(typed) = answer["other"].as_str() {
        return format!("typed {} characters", typed.chars().count());
    }
    let Some(value) = answer["value"].as_str() else {
        return "what, it does not say".to_owned();
    };
    let label = choices
        .into_iter()
        .flatten()
        .find_map(|choice| (choice["value"] == value).then(|| choice["label"].as_str())?);
    format!("chose \"{}\"", quoted(label.unwrap_or(value)))
}

/// The same ending for an `answer` given at `at_ms` that found no
/// ask at all to be kept for (`Kept::laid`): no record is at hand,
/// so it says what the answer itself holds, the want's kind and
/// start by its id, and the value he chose.
pub(super) fn unkept(answer: &Value, at_ms: i64) -> String {
    let want = answer["want"].as_str().unwrap_or("");
    let (kind, since) = want.split_once('@').unwrap_or((want, ""));
    format!(
        ". It was asked ({}) at {}. The person answered at {}: {}",
        quoted(kind),
        quoted(since),
        clock::text_of(at_ms),
        gave(answer, None)
    )
}

impl Stood {
    /// What the journal's line of his answer let go ends on where no
    /// ask is left to bear it: who asked, by its session's title,
    /// the ask's kind and start and its words as last served, when he
    /// answered, and the label of what he chose or how many
    /// characters he typed. What a session wrote is quoted as
    /// `quoted` has it.
    pub(super) fn unborne(&self) -> String {
        let line = |field: &str| {
            let said = self.record[field].as_str().map(str::trim);
            said.filter(|said| !said.is_empty())
        };
        let who =
            line("title").map_or_else(String::new, |title| format!(" by \"{}\"", quoted(title)));
        let what = line("said")
            .or_else(|| line("asked"))
            .map_or_else(String::new, |asked| format!(": \"{}\"", quoted(asked)));
        let answer = self.answer.as_ref();
        let at = answer
            .and_then(|answer| answer["at"].as_i64())
            .map_or_else(|| "a time not kept".to_owned(), clock::text_of);
        let choices = self.record["answers"]["choices"].as_array();
        format!(
            ". It was asked{who} ({}) at {}{what}. The person answered at {at}: {}",
            line("wants").unwrap_or(""),
            quoted(line("since").unwrap_or("")),
            gave(answer.unwrap_or(&Value::Null), choices)
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, served};
    use super::super::{AT_MOST, Gave, Heard, Kept, WORDS_AGAIN_MS, YES_STANDS_MS};

    /// SKIFF's ask of `kind`, as wants.rs makes it of a session
    /// named and saying a line.
    fn asked(kind: &str) -> Value {
        let mut asked = asks("SKIFF", AT, "aa");
        asked["wants"] = json!(kind);
        asked["title"] = json!("Mend the \"Keel\"");
        asked["asked"] = json!("Run the deploy?");
        asked
    }

    /// What every such line ends on of SKIFF's ask of `kind`,
    /// answered two milliseconds past noon as `gave` says.
    fn tail(kind: &str, gave: &str) -> String {
        format!(
            ". It was asked by \"Mend the 'Keel'\" ({kind}) at {AT}: \"Run the deploy?\". The \
             person answered at 2026-12-15T12:00:00.002Z: {gave}"
        )
    }

    /// SKIFF's ask of `kind` kept, its session gone unheard and
    /// `answer` to it kept two milliseconds past noon.
    fn answered(kind: &str, mut record: Value, mut answer: Value) -> Kept {
        record["wants"] = json!(kind);
        answer["want"] = json!(format!("{kind}@{AT}"));
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[record], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his answer wasn't kept"
        );
        kept
    }

    /// A yes half a day old, its session raising the gate no more:
    /// no row says it, so the line bears who asked, what, when he
    /// answered and the label he chose.
    #[test]
    fn an_old_yes_let_go_with_no_gate_left_says_what_was_asked_and_chosen() {
        let mut kept = answered("approval", asked("approval"), json!({"value": "yes"}));
        let lines = kept.heard(&[], |_| Heard::Without, NOON + YES_STANDS_MS + 2);
        let ends = tail("approval", "chose \"Yes\"");
        assert!(
            lines.len() == 1 && lines[0].ends_with(&ends),
            "an old yes let go with no gate left doesn't say what was asked and chosen: \
             {lines:?}"
        );
    }

    /// His own words, handed five times and never taken: the line
    /// says how many characters he typed and none of them.
    #[test]
    fn words_of_his_never_taken_say_how_many_he_typed_and_none_of_them() {
        let mut line = asked("question");
        line["answers"] = Value::Null;
        let mut kept = answered("question", line, json!({"other": "the blue key"}));
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let missed = Gave::Unhanded("no session goes by SKIFF".to_owned());
        for handing in 0..5 {
            let at = NOON + 31_000 + handing * WORDS_AGAIN_MS;
            let _ = served(&mut kept, &[], Heard::Without, at);
            assert_eq!(kept.to_give(at).len(), 1, "handing {handing} wasn't made");
            let _ = kept.given("SKIFF", &missed);
        }
        let last = NOON + 31_000 + 5 * WORDS_AGAIN_MS;
        let lines = kept.heard(&[], |_| Heard::Without, last);
        let ends = tail("question", "typed 12 characters");
        assert!(
            lines.len() == 1 && lines[0].ends_with(&ends) && !lines[0].contains("blue"),
            "words never taken aren't said by their count alone: {lines:?}"
        );
    }

    /// Words the node refuses as no talk it takes are let go at once,
    /// and that line says the same of them.
    #[test]
    fn an_answer_refused_as_words_says_what_was_asked_and_chosen() {
        let mut kept = answered("question", asked("question"), json!({"value": "yes"}));
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
        let line = kept
            .given("SKIFF", &Gave::Refused("SKIFF takes no talk".to_owned()))
            .unwrap_or_default();
        let ends = tail("question", "chose \"Yes\"");
        assert!(
            line.contains("SKIFF takes no talk") && line.ends_with(&ends),
            "an answer refused as words doesn't say what was asked and chosen: {line}"
        );
    }

    /// A yes kept for reach, let go as its session is heard without
    /// the gate or asking something else, says the same after the
    /// line it had.
    #[test]
    fn a_yes_kept_for_reach_let_go_with_no_gate_left_says_what_was_asked_and_chosen() {
        let gate = asked("approval");
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
        let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
        for said in [vec![], vec![other]] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
            assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
            let lines = kept.heard(&said, |_| Heard::Without, NOON + 61_000);
            let ends = format!("was kept 60 s{}", tail("approval", "chose \"Yes\""));
            assert!(
                lines.len() == 1 && lines[0].ends_with(&ends),
                "a yes kept for reach let go with no gate left doesn't say what was asked \
                 and chosen: {lines:?}"
            );
        }
    }

    /// An answer the node wouldn't hand on that finds nothing
    /// unanswered to be kept for reaches nobody and no ask bears it.
    /// No record is at hand, so its line ends on what the answer
    /// itself holds: the want's kind and start, when he answered, and
    /// the value he chose or how many characters he typed.
    #[test]
    fn an_answer_that_finds_nothing_to_be_kept_for_says_what_it_was() {
        let want = format!("question@{AT}");
        let chose = json!({"want": want, "value": "yes", "unreached": "skiff is out"});
        let typed = json!({"want": want, "other": "the blue key", "unreached": "skiff is out"});
        let says = |answer: &Value| {
            let (kept, line) = Kept::default().laid("SKIFF", answer, NOON + 2);
            assert!(!kept, "an answer to nothing asked was kept");
            line.unwrap_or_default()
        };
        let ends = |gave: &str| {
            format!(
                "so no row waits on it. It was asked (question) at {AT}. The person \
                 answered at 2026-12-15T12:00:00.002Z: {gave}"
            )
        };
        let (chosen, own) = (says(&chose), says(&typed));
        assert!(
            chosen.ends_with(&ends("chose \"yes\""))
                && own.ends_with(&ends("typed 12 characters"))
                && !own.contains("blue"),
            "an answer that found nothing to be kept for doesn't say what it was, or says \
             his words: {chosen} / {own}"
        );
    }

    /// An answered ask let go as the oldest past the most kept says
    /// the same: his answer went with it.
    #[test]
    fn an_answered_ask_let_go_past_the_most_kept_says_what_was_asked_and_chosen() {
        let since = |at: usize| format!("2026-12-15T12:00:01.{at:03}Z");
        let mut most: Vec<Value> = (1..AT_MOST)
            .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
            .collect();
        most.push(asked("question"));
        let mut kept = Kept::default();
        let _ = kept.heard(&most, |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &yes, NOON + 2),
            "his yes wasn't kept"
        );
        let one_more = [asks("BUOY", "2026-12-15T11:00:00.000Z", "aa")];
        let lines = kept.heard(&one_more, |_| Heard::Unheard, NOON + 3);
        let ends = tail("question", "chose \"Yes\"");
        assert!(
            lines.len() == 1 && lines[0].contains("SKIFF asked") && lines[0].ends_with(&ends),
            "an answered ask let go for the count doesn't say what was asked and chosen: \
             {lines:?}"
        );
    }
}
