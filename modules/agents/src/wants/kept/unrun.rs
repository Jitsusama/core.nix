//! An ask the person answered by a line to its session, where no
//! session runs that answer: the journal's two lines of it.
//!
//! A line typed to an asking session ends no ask. The session marks
//! its want as written to (`writtenTo`, wants.rs) and the run that
//! line starts settles it, so the ask stands out of the person's
//! count meanwhile. A session that parks or goes unheard with the
//! mark on runs nothing, and a record served of one had the mark
//! taken off: an ask the person had answered came back counted and
//! silent, asking a second time for a yes that is asked for once. So
//! the mark is kept as last heard, the row saying the answer and how
//! its session stands (DM2UB0's ruling, 2026-12-18).
//!
//! What taking the mark off guarded against is an answer nobody runs,
//! out of sight for as long as the park. That is said here instead of
//! hidden: one line as the session of an ask so answered is first
//! found parked or unheard, and one as that session is heard running
//! again with the ask standing still. The first is counted each hour,
//! and where the count stays above none the cure is a wake of that
//! session, never the row asking the person again. An ask that leaves
//! instead is said by its leaving's own line (left.rs).
//!
//! That the first line was said is kept in the file, with when the
//! answer came, so a daemon started again says neither line twice.

use serde_json::{Value, json};

use super::{Kept, Stood, left, quoted};

/// The key an entry of the file bears where its ask was answered by a
/// line and found with no session running that answer, and no entry
/// else: how its session stood then, and when the line came.
const UNRUN: &str = "answerUnrun";

/// How a session that runs no answer stood as that was first found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// Its presence says it is parked.
    Parked,
    /// No session running or parked says the ask (`Stood::unheard`).
    Unheard,
}

impl How {
    /// The one word a line and the file say it by.
    const fn said(self) -> &'static str {
        match self {
            Self::Parked => "parked",
            Self::Unheard => "unheard",
        }
    }
}

/// Whether an ask answered by a line was found with no session
/// running that answer, how that session stood and when the line
/// came, as its session said that time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Unrun(Option<(How, String)>);

impl Unrun {
    /// Writes into an ask's `entry` of the file what a daemon started
    /// again reads of it (`read`).
    pub(super) fn written(&self, entry: &mut Value) {
        if let Some((how, came)) = &self.0 {
            entry[UNRUN] = json!({"how": how.said(), "answered": came});
        }
    }

    /// What an ask's entry of the file, `said`, keeps of it: nothing
    /// where it names no way this daemon writes or no time as text.
    pub(super) fn read(said: &Value) -> Self {
        let how = [How::Parked, How::Unheard]
            .into_iter()
            .find(|how| said[UNRUN]["how"] == how.said());
        let came = said[UNRUN]["answered"].as_str().map(str::to_owned);
        Self(how.zip(came))
    }
}

impl Stood {
    /// The first thing it asks that bears the mark of a line of the
    /// person's (`writtenTo`), its first or one beside that, with when
    /// that line came: a session marks each ask the line was written
    /// to at once, so one stands for them all.
    fn answered_by_line(&self) -> Option<(&Value, &str)> {
        let beside = self.record["also"].as_array().into_iter().flatten();
        std::iter::once(&self.record)
            .chain(beside)
            .find_map(|thing| Some((thing, thing["writtenTo"].as_str()?)))
    }

    /// How its session stands where that session runs nothing: said
    /// unheard, or parked by the record last made of it.
    fn runs_nothing(&self) -> Option<How> {
        if self.unheard {
            Some(How::Unheard)
        } else if self.record["parked"] == true {
            Some(How::Parked)
        } else {
            None
        }
    }

    /// Weighs whether an answer by a line is run, once its session is
    /// heard at a making, `asking` where a record was made of it, and
    /// gives the journal's line where that moved: the first as it is
    /// found answered with its session running nothing, and the other
    /// as that session asks it again, running. One still held for a
    /// session heard without it says neither, and leaves or is said
    /// again.
    fn unrun_said(&mut self, asking: bool) -> Option<String> {
        let was = self.unrun.0.take();
        let (how, answered) = (self.runs_nothing(), self.answered_by_line());
        let named = |thing: &Value, came: &str| {
            format!(
                "agents: {}'s {} at {}, answered at {}",
                self.address,
                quoted(left::kind(thing)),
                quoted(thing["since"].as_str().unwrap_or("")),
                quoted(came)
            )
        };
        let (line, now) = match (how, answered, was) {
            (Some(how), Some((thing, came)), None) => {
                let line = format!(
                    "{}, has no session running the answer: {}",
                    named(thing, came),
                    how.said()
                );
                (Some(line), Some((how, came.to_owned())))
            }
            (Some(_), Some(_), was) => (None, was),
            (None, _, Some((_, came))) if asking => {
                let line = format!("{}, is heard running again", named(&self.record, &came));
                (Some(line), None)
            }
            (None, _, was) if !asking => (None, was),
            _ => (None, None),
        };
        self.unrun.0 = now;
        line
    }
}

impl Kept {
    /// The journal's lines of each ask answered by a line whose
    /// session runs nothing, or runs again (`Stood::unrun_said`), as
    /// the addresses `asking` had a record made of them at this
    /// making. One kept beside a first is no ask of its own.
    pub(super) fn unrun(&mut self, asking: &[String]) -> Vec<String> {
        let weighed = self.asks.iter_mut().filter(|one| !one.beside());
        weighed
            .filter_map(|one| {
                let asks = asking.contains(&one.address);
                one.unrun_said(asks)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::tests::{AT, NOON, asks, started_again};
    use super::super::{BACK_FOR_MS, Heard, Kept};

    /// When the person's line is said to have come, in the cases below.
    const CAME: &str = "2026-12-15T12:00:30.000Z";

    /// SKIFF's question, marked as one a line of the person's came to.
    fn written() -> Value {
        let mut written = asks("SKIFF", AT, "aa");
        written["writtenTo"] = json!(CAME);
        written
    }

    /// The first line, of SKIFF's `kind` found `how`.
    fn unrun(kind: &str, how: &str) -> String {
        format!(
            "agents: SKIFF's {kind} at {AT}, answered at {CAME}, has no session running the \
             answer: {how}"
        )
    }

    /// The other line, of SKIFF's question.
    fn runs_again() -> String {
        format!("agents: SKIFF's question at {AT}, answered at {CAME}, is heard running again")
    }

    /// An ask answered by a line whose session goes unheard is said
    /// once, however many makings it stays so and past a start of the
    /// daemon, and once more as that session says it again, running.
    #[test]
    fn an_answered_ask_gone_unheard_is_said_once_and_once_as_it_runs_again() {
        let mut kept = Kept::default();
        let running = kept.heard(&[written()], |_| Heard::Unheard, NOON);
        let gone = kept.heard(&[], |_| Heard::Unheard, NOON + 1_000);
        let still = kept.heard(&[], |_| Heard::Unlisted, NOON + 2_000);
        let (mut read, lines, entry) = started_again(&mut kept, "wants-unrun");
        let after = read.heard(&[], |_| Heard::Unheard, NOON + 3_000);
        assert_eq!(
            (running, gone, still, lines, after),
            (
                Vec::new(),
                vec![unrun("question", "unheard")],
                Vec::new(),
                Vec::new(),
                Vec::new()
            ),
            "as (the lines while its session ran, as it went unheard, a making on, as a \
             daemon started again read the file, at that daemon's first making)"
        );
        assert_eq!(
            entry["answerUnrun"],
            json!({"how": "unheard", "answered": CAME}),
            "what the file keeps of an answer nobody runs"
        );
        let back = read.heard(&[written()], |_| Heard::Unheard, NOON + 4_000);
        let on = read.heard(&[written()], |_| Heard::Unheard, NOON + 5_000);
        let (_, _, entry) = started_again(&mut read, "wants-unrun-back");
        assert_eq!(
            (back, on, entry.get("answerUnrun")),
            (vec![runs_again()], Vec::new(), None),
            "as (the lines as its session said it again, a making on, what the file keeps \
             of it then)"
        );
    }

    /// One whose session parks with the mark on is said the same way,
    /// by the record made of it, and its mark may sit on a thing beside
    /// its first. An ask with no mark, and a marked one whose session
    /// runs, say nothing.
    #[test]
    fn an_answered_ask_whose_session_parks_is_said_as_parked() {
        let parked = |mut record: Value| {
            record["parked"] = json!(true);
            record
        };
        let mut kept = Kept::default();
        let lines = [
            kept.heard(&[written()], |_| Heard::Unheard, NOON),
            kept.heard(&[parked(written())], |_| Heard::Unheard, NOON + 1_000),
            kept.heard(&[parked(written())], |_| Heard::Unheard, NOON + 2_000),
            kept.heard(&[written()], |_| Heard::Unheard, NOON + 3_000),
        ];
        assert_eq!(
            lines,
            [
                Vec::new(),
                vec![unrun("question", "parked")],
                Vec::new(),
                vec![runs_again()]
            ],
            "as the lines (while its session ran, as it parked, a making on, as it woke)"
        );
        let mut beside = asks("SKIFF", AT, "aa");
        beside["wants"] = json!("approval");
        beside["also"] = json!([{"wants": "blocked", "since": AT, "writtenTo": CAME}]);
        let mut kept = Kept::default();
        assert_eq!(
            kept.heard(&[parked(beside)], |_| Heard::Unheard, NOON),
            vec![unrun("blocked", "parked")],
            "a block the person wrote to beside its session's first is the ask named"
        );
        let mut kept = Kept::default();
        let unmarked = [
            kept.heard(&[parked(asks("SKIFF", AT, "aa"))], |_| Heard::Unheard, NOON),
            kept.heard(&[], |_| Heard::Unheard, NOON + 1_000),
        ];
        assert_eq!(
            unmarked,
            [Vec::<String>::new(), Vec::new()],
            "an ask no line came to said a line as its session parked or went unheard"
        );
    }

    /// One that leaves, its session back at rest without it, is said
    /// by its leaving alone: nothing runs again that still asks.
    #[test]
    fn an_answered_ask_that_leaves_unrun_says_no_running_again() {
        let mut kept = Kept::default();
        let _ = kept.heard(&[written()], |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1_000);
        let held = kept.heard(&[], |_| Heard::Without, NOON + 2_000);
        let left = kept.heard(&[], |_| Heard::Without, NOON + 2_000 + BACK_FOR_MS);
        assert_eq!(
            (held, left),
            (
                Vec::new(),
                vec![format!(
                    "agents: SKIFF's question at {AT} left: its session came back without it"
                )]
            ),
            "as (the lines while it was held for its session's return, as it left)"
        );
    }
}
