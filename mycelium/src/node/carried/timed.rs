//! What a made machine's node tells of how long a carry of its own
//! took, beside the carry's line, once it has ended.
//!
//! A carry is timed by the node that carried it on, in a log the
//! machine that made its machine reads none of, and the copy of the
//! line it lays in the quest's outbox comes home only of a quest that
//! machine began or was given. What it tells that machine of its
//! carries comes home whichever machine began the quest. So a carry
//! it tells of says what it took, under [`TIMED`], once its timings
//! keep the carry's line: the carry's own time and steps and where it
//! failed, when it was asked, and of its session how long until its
//! handover began and that handover. A machine nothing made tells
//! none of it, since its own timings are read where it stands.
//!
//! The line of a carry is the one its timings keep of its session
//! going to that machine, asked no later than the carry was ordered
//! and ended no sooner: a carry is asked before its order is kept
//! and ends after. So a carry on its way says nothing, except in
//! one case. The line of a carry that failed is kept only once its
//! session is brought back here, so a carry of that session to the
//! same machine, ordered before then, is ordered within that line's
//! time: it says what the failed carry took and where it failed,
//! until its own line is kept and, asked later, takes its place.
//!
//! What it tells is bounded as what it reads is ([`Timed::said`]),
//! and in bytes ([`MOST`]): a telling is written whole where it is
//! kept at every change of it.

use serde_json::{Map, Value};

use super::super::Shared;
use crate::carry::kept::Kept;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::timings::{Carry, Moved, Timed};

/// The key of a carry as it is told that says what it took.
pub(super) const TIMED: &str = "timed";

/// The most bytes of what one told carry says it took. A carry of
/// six steps whose handover took five says it in under four
/// hundred. Past this its handover is left out first, then how long
/// until that began, then every step of its own but the last, which
/// says whether it ran where it went.
const MOST: usize = 768;

/// How the log's line opens, said once until they read, where this
/// node's timings can't be read.
const UNTIMED: &str =
    "the machine that made this one couldn't be told what this machine's carries took";

/// `timed` as it is told: what the one reader of an act keeps of it.
fn bounded(timed: &Timed) -> Option<Map<String, Value>> {
    let kept = Timed::said(&serde_json::to_value(timed).ok()?)?;
    match serde_json::to_value(kept).ok()? {
        Value::Object(said) => Some(said),
        _ => None,
    }
}

/// What the carry's `line` and what it says of the session `moved`
/// are told as, within [`MOST`].
fn said(line: &Carry, moved: &Moved) -> Option<Value> {
    let record = &line.record;
    let whole = Timed {
        ms: record.ms,
        steps: record.steps.clone(),
        failed: record.failed.clone(),
    };
    let mut said = bounded(&whole)?;
    said.insert("asked".to_owned(), Value::from(moved.asked.clone()?));
    if let Some(told) = moved.told {
        said.insert("told".to_owned(), Value::from(told));
    }
    if let Some(handover) = moved.handover.as_ref().and_then(bounded) {
        said.insert("handover".to_owned(), Value::Object(handover));
    }
    let fits =
        |said: &Map<String, Value>| serde_json::to_vec(said).is_ok_and(|bytes| bytes.len() <= MOST);
    for left_out in ["handover", "told"] {
        if !fits(&said) {
            said.remove(left_out);
        }
    }
    if !fits(&said) {
        let steps = said.get_mut("steps").and_then(Value::as_array_mut)?;
        let last = steps.pop();
        *steps = last.into_iter().collect();
    }
    Some(Value::Object(said))
}

/// What `lines`, this node's timings of its carries, say the carry
/// `kept` took, as it is told under [`TIMED`]: nothing until a line
/// of them is that carry's, which none is before it has ended.
pub(super) fn timed(lines: &[Carry], kept: &Kept) -> Option<Value> {
    let (session, to) = (kept.said("session"), kept.said("to"));
    let time = |at: &str| at.parse::<jiff::Timestamp>().ok();
    let its = |line: &Carry| line.record.to.as_deref() == Some(to) && !session.is_empty();
    let its = lines.iter().filter(|line| its(line)).filter_map(|line| {
        let moved = (line.sessions.iter()).find(|moved| moved.session == session)?;
        let asked = time(moved.asked.as_deref()?)?;
        let ended = time(&line.record.at)?;
        (asked <= kept.at && kept.at <= ended).then_some((asked, line, moved))
    });
    let (_, line, moved) = its.max_by_key(|(asked, ..)| *asked)?;
    said(line, moved)
}

impl<S: Store> Shared<S> {
    /// This node's timings of its carries from the day before
    /// `since`, for [`timed`] to read: none on a machine nothing
    /// made, or where the record of which made it can't be read,
    /// and none, said once, where the timings can't be.
    pub(super) fn carries_timed(&self, since: jiff::Timestamp) -> Vec<Carry> {
        let maker = self.shares.as_deref().map(Places::maker);
        if !matches!(maker, Some(Ok(Some(_)))) {
            return Vec::new();
        }
        let day = since.to_zoned(jiff::tz::TimeZone::system()).date();
        match self.timings.carries(day.yesterday().unwrap_or(day)) {
            Ok(lines) => {
                self.unreadable.read_again(UNTIMED);
                lines
            }
            Err(error) => {
                let line = format!("{UNTIMED}: {error}; said once until it is told");
                if self.unreadable.first_of(UNTIMED, &line) {
                    said!("{line}");
                }
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{MOST, timed};
    use crate::carry::kept::Kept;
    use crate::timings::Carry;

    /// When the carry every case tells of was asked, ordered and ended.
    const ASKED: &str = "2026-11-28T20:00:00.25Z";
    const ORDERED: &str = "2026-11-28T20:00:00.5Z";
    const ENDED: &str = "2026-11-28T20:00:41Z";

    /// The line skiff's timings keep of a carry of the session 01b2
    /// to tern, asked at `asked` and ended at `ended`, 40,750 ms in
    /// all, its handover told after 1,900 ms and taking 3,180.
    fn line(asked: &str, ended: &str) -> Value {
        json!({
            "at": ended, "act": "carry", "subject": "QEST-20261128-HARBOR", "from": "skiff",
            "to": "tern", "ms": 40_750, "by": "node@skiff",
            "steps": [
                {"step": "find", "ms": 40}, {"step": "push", "ms": 5_200},
                {"step": "share", "ms": 900}, {"step": "start", "ms": 310},
                {"step": "close", "ms": 2_300}, {"step": "answer", "ms": 32_000},
            ],
            "sessions": [{"session": "01b2", "asked": asked, "told": 1_900, "handover": {
                "ms": 3_180,
                "steps": [{"step": "session", "ms": 31}, {"step": "tree", "ms": 1_204},
                          {"step": "scratch", "ms": 1_900}],
            }}],
        })
    }

    /// `lines` as the carries a node's timings keep.
    fn kept(lines: &[Value]) -> Vec<Carry> {
        let carry = |line: &Value| serde_json::from_value(line.clone()).expect("a carry's line");
        lines.iter().map(carry).collect()
    }

    /// The carry of `session` to `to` as skiff's node keeps it,
    /// ordered at `at`.
    fn ordered(session: &str, to: &str, at: &str) -> Kept {
        Kept {
            id: format!("{session}:{at}"),
            at: at.parse().expect("a time"),
            line: json!({"at": at, "session": session, "from": "skiff", "to": to}),
        }
    }

    #[test]
    fn a_carry_that_ended_is_told_with_what_its_line_says_it_took() {
        let lines = kept(&[line(ASKED, ENDED)]);

        let told = timed(&lines, &ordered("01b2", "tern", ORDERED));

        assert_eq!(
            told,
            Some(json!({
                "ms": 40_750,
                "steps": [
                    {"step": "find", "ms": 40}, {"step": "push", "ms": 5_200},
                    {"step": "share", "ms": 900}, {"step": "start", "ms": 310},
                    {"step": "close", "ms": 2_300}, {"step": "answer", "ms": 32_000},
                ],
                "asked": ASKED,
                "told": 1_900,
                "handover": {
                    "ms": 3_180,
                    "steps": [{"step": "session", "ms": 31}, {"step": "tree", "ms": 1_204},
                              {"step": "scratch", "ms": 1_900}],
                },
            })),
            "the carry's own time and steps, when it was asked, and its session's handover"
        );
    }

    // A session carried, come back and carried again has two lines,
    // and the second carry has none until it ends.
    #[test]
    fn a_carry_says_only_what_its_own_line_took() {
        let mut earlier = line("2026-11-28T19:00:00Z", "2026-11-28T19:00:30Z");
        earlier["ms"] = json!(30_000);
        let lines = kept(&[earlier.clone(), line(ASKED, ENDED)]);
        let took = |lines: &[Carry], carry: &Kept| {
            let told = timed(lines, carry)?;
            told.get("ms").and_then(Value::as_u64)
        };

        assert_eq!(
            took(&lines, &ordered("01b2", "tern", "2026-11-28T19:00:00.2Z")),
            Some(30_000),
            "the earlier carry says what the line asked before it and ended after it took"
        );
        assert_eq!(
            took(&lines, &ordered("01b2", "tern", ORDERED)),
            Some(40_750),
            "and the later one what its own did"
        );
        assert_eq!(
            took(&kept(&[earlier]), &ordered("01b2", "tern", ORDERED)),
            None,
            "a carry on its way says nothing, never what the one before it took"
        );
        assert_eq!(
            took(&lines, &ordered("01b3", "tern", ORDERED)),
            None,
            "nor does a carry of another session"
        );
        assert_eq!(
            took(&lines, &ordered("01b2", "heron", ORDERED)),
            None,
            "or one to another machine"
        );
    }

    #[test]
    fn a_failed_carry_is_told_with_the_step_it_failed_at() {
        let mut failed = line(ASKED, ENDED);
        failed["failed"] = json!("answer");

        let told = timed(&kept(&[failed]), &ordered("01b2", "tern", ORDERED));

        let told = told.expect("a carry that failed has ended, and says what it took");
        assert_eq!(told["failed"], "answer", "with where it failed: {told}");
    }

    // What is told is written whole wherever it is kept, so it is
    // bounded as it is told: in the names of its steps, and in bytes.
    #[test]
    fn what_a_carry_took_is_told_in_plain_names_and_few_bytes() {
        let step = |named: &str| json!({"step": named, "ms": 12});
        let mut long = line(ASKED, ENDED);
        long["sessions"][0]["handover"]["steps"] = (0..60).map(|_| step("tree")).collect();
        long["steps"][2]["step"] = json!("share now");
        let mut longer = long.clone();
        let own = longer["steps"].as_array().expect("its steps").clone();
        longer["steps"] = (0..90).map(|_| step("push")).chain(own).collect();

        let told = timed(&kept(&[long]), &ordered("01b2", "tern", ORDERED));
        let least = timed(&kept(&[longer]), &ordered("01b2", "tern", ORDERED));

        assert_eq!(
            told,
            Some(json!({
                "ms": 40_750,
                "steps": [
                    {"step": "find", "ms": 40}, {"step": "push", "ms": 5_200},
                    {"step": "start", "ms": 310}, {"step": "close", "ms": 2_300},
                    {"step": "answer", "ms": 32_000},
                ],
                "asked": ASKED,
                "told": 1_900,
            })),
            "a handover past the bound is left out first, and a step named unplainly always"
        );
        assert_eq!(
            least,
            Some(json!({
                "ms": 40_750, "steps": [{"step": "answer", "ms": 32_000}], "asked": ASKED,
            })),
            "and a carry of more steps than fit says its time and the step it ended on"
        );
        let bytes = |told: &Option<Value>| told.as_ref().map(|told| told.to_string().len());
        assert!(
            bytes(&told) <= Some(MOST) && bytes(&least) <= Some(MOST),
            "each within {MOST} bytes: {told:?} {least:?}"
        );
    }
}
