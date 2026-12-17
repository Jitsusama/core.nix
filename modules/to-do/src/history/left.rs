//! The journal's word of each look that leaves what waits on the person:
//! `to-do: look "ID" left: WHY`, said once as the daemon, having served
//! a look as waiting, serves it so no more. Only their own reading or
//! answering was said before, by the shell; a look its session took
//! back, one past its time or one whose session ended left their list
//! with nothing said on their machine, and read the same as a row that
//! vanished (Y2YBTS and DM2UB0, 2026-12-17). A line alone: no row, bell
//! or wording of theirs moves by it.
//!
//! A look waits as History reads it (`Stood`): whole, its file saying
//! waiting, not past its `expiresAt` and not three days old. WHY is the
//! daemon's own words for how the look's file stands as it leaves, and
//! says nothing its session wrote; its id is the session's, and is
//! quoted as handed text. A cause the file doesn't say, as of a file
//! gone, one no longer whole or a `how` not known here, is said as not
//! known rather than left unsaid.
//!
//! Left out: a look that left while the daemon wasn't running, since
//! which looks waited is kept in memory alone, and the one that waits
//! as the daemon starts is only then served so.

use std::collections::BTreeSet;

use super::Stood;

/// What is said of a look whose file doesn't say why it left.
const NOT_KNOWN: &str = "cause not known";

/// The ids of the looks last served as waiting.
#[derive(Debug, Default)]
pub struct Waited(BTreeSet<String>);

impl Waited {
    /// Takes how the looks stand now, and answers the journal's line
    /// for each that waited as they last stood and waits no more, in
    /// the order of their ids.
    pub fn heard(&mut self, stood: &Stood) -> Vec<String> {
        let waiting = stood.waiting.iter().map(|id| (*id).to_owned()).collect();
        let waited = std::mem::replace(&mut self.0, waiting);
        let left = waited.difference(&self.0);
        left.map(|id| {
            let done = stood.done.iter().find(|one| one.look["id"] == **id);
            let why = done.map_or(NOT_KNOWN, |one| {
                why(one.state, one.look["how"].as_str().unwrap_or_default())
            });
            format!("<6>to-do: look {id:?} left: {why}")
        })
        .collect()
    }
}

/// Why a look done with left what waits, from how it stands by the
/// clock (`standing`) and the `how` its file says: the person's own
/// opening, answer or clear, in the launcher or through the harness;
/// its session's or its hypha's word; its change's end; or the clock.
/// The hows are the harness's (`LookResolution` in its looks.ts), an
/// answer's read by how it begins and a review's without who gave it.
fn why(state: &str, how: &str) -> &'static str {
    match (state, how) {
        ("opened", _) | ("resolved", "seen") => "read by the person",
        ("cleared", _) => "cleared by the person",
        ("expired", _) => "it expired",
        ("quiet", _) => "it went quiet",
        ("resolved", "taken back" | "its session carried on") => "its session took it back",
        ("resolved", "replaced") => "it was replaced",
        ("resolved", "its session ended") => "its session ended",
        ("resolved", "its hypha ended" | "its quest ended") => "its hypha ended",
        ("resolved", "merged") => "its change merged",
        ("resolved", "closed") => "its change closed",
        ("resolved", how) if how.starts_with("answered: ") => "answered by the person",
        ("resolved", how) if how.starts_with("reviewed by ") => "its change was reviewed",
        _ => NOT_KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::History;

    const HOUR: i64 = 60 * 60 * 1000;
    const NOW: i64 = 1_794_600_000_000;

    /// The look `id` as its session left it, waiting since `NOW`.
    fn waiting(id: &str) -> Value {
        json!({"v": 1, "id": id, "kind": "page", "title": "A Page", "state": "waiting",
            "target": "https://example.com/a", "at": NOW})
    }

    /// `look` with each of `fields` as given.
    fn with(mut look: Value, fields: &Value) -> Value {
        for (name, value) in fields.as_object().into_iter().flatten() {
            look[name] = value.clone();
        }
        look
    }

    /// What the journal is told as the looks are heard as `looks` at `at`.
    fn heard(history: &mut History, looks: &[Value], at: i64) -> Vec<String> {
        history.looks_changed();
        history.records(looks, None, at);
        history.left()
    }

    #[test]
    fn a_look_that_leaves_what_waits_is_said_once_with_why() {
        // How its file stands as it leaves, its state and its how, and
        // why the journal is told it left; the last is no look's state,
        // so its file is whole no longer.
        let back = "its session took it back";
        let cases = [
            ("opened", "opened from For You", "read by the person"),
            ("resolved", "seen", "read by the person"),
            ("resolved", "answered: Keep It", "answered by the person"),
            ("cleared", "cleared by you", "cleared by the person"),
            ("resolved", "taken back", back),
            ("resolved", "its session carried on", back),
            ("resolved", "replaced", "it was replaced"),
            ("resolved", "its session ended", "its session ended"),
            ("resolved", "its hypha ended", "its hypha ended"),
            ("resolved", "its quest ended", "its hypha ended"),
            ("resolved", "merged", "its change merged"),
            ("resolved", "closed", "its change closed"),
            ("resolved", "reviewed by someone", "its change was reviewed"),
            ("expired", "", "it expired"),
            ("resolved", "a how nobody knows", "cause not known"),
            ("resolved", "", "cause not known"),
            ("stowed", "", "cause not known"),
        ];
        for (state, how, why) in cases {
            let mut history = History::default();
            let look = waiting("a1");
            let first = heard(&mut history, std::slice::from_ref(&look), NOW);
            assert_eq!(first, [""; 0], "a look that waits has not left");
            let left = with(look, &json!({"state": state, "how": how}));
            assert_eq!(
                heard(&mut history, std::slice::from_ref(&left), NOW + 1),
                [format!("<6>to-do: look \"a1\" left: {why}")],
                "the journal wasn't told why a look left {state}, {how:?}"
            );
            assert_eq!(
                heard(&mut history, &[left], NOW + 2),
                [""; 0],
                "a look that left {state}, {how:?} was said twice"
            );
        }
    }

    #[test]
    fn a_look_whose_file_is_gone_left_for_a_cause_not_known() {
        let mut history = History::default();
        let looks = [waiting("a1"), waiting("b2")];
        assert_eq!(heard(&mut history, &looks, NOW), [""; 0], "both wait");
        assert_eq!(
            heard(&mut history, &[], NOW + 1),
            [
                "<6>to-do: look \"a1\" left: cause not known",
                "<6>to-do: look \"b2\" left: cause not known"
            ],
            "each look gone from the folder is said, in the order of their ids"
        );
    }

    #[test]
    fn a_look_past_its_time_leaves_by_the_clock_with_its_file_unchanged() {
        let mut history = History::default();
        let looks = [
            with(waiting("e1"), &json!({"expiresAt": NOW + HOUR})),
            waiting("q1"),
        ];
        let rows = history.records(&looks, None, NOW);
        assert_eq!(rows, [json!(null); 0], "no rows without words");
        assert_eq!(history.left(), [""; 0], "both wait");
        history.records(&looks, None, NOW + HOUR - 1);
        assert_eq!(history.left(), [""; 0], "neither's time has come");
        history.records(&looks, None, NOW + HOUR);
        assert_eq!(
            history.left(),
            ["<6>to-do: look \"e1\" left: it expired"],
            "expired at its expiry, the looks unchanged"
        );
        assert_eq!(
            history.due(),
            Some((NOW + 72 * HOUR + 1 + 999) / 1000),
            "the daemon is woken as the next one's time comes, with no words given"
        );
        history.records(&looks, None, NOW + 72 * HOUR + 1);
        assert_eq!(
            history.left(),
            ["<6>to-do: look \"q1\" left: it went quiet"],
            "gone quiet three days after it came"
        );
    }

    #[test]
    fn only_a_look_served_as_waiting_is_said_and_one_that_waits_again_is_said_again() {
        let mut history = History::default();
        let back = json!({"state": "resolved", "how": "taken back"});
        let taken = with(waiting("a1"), &back);
        assert_eq!(
            heard(&mut history, std::slice::from_ref(&taken), NOW),
            [""; 0],
            "a look done with before the daemon served it never left by it"
        );
        assert_eq!(
            heard(&mut history, &[waiting("a1")], NOW + 1),
            [""; 0],
            "pointed at again, it waits"
        );
        assert_eq!(
            heard(&mut history, &[taken], NOW + 2),
            ["<6>to-do: look \"a1\" left: its session took it back"],
            "and is said as it leaves again"
        );
    }

    #[test]
    fn a_look_s_id_is_quoted_as_handed_text_and_nothing_else_of_its_session_s_is_said() {
        let mut history = History::default();
        let id = "a\"1\n<6>b";
        let look = waiting(id);
        let first = heard(&mut history, std::slice::from_ref(&look), NOW);
        assert_eq!(first, [""; 0], "it waits");
        let how = "answered: Yes\n<6>to-do: look \"c3\" left: it expired";
        let left = with(look, &json!({"state": "resolved", "how": how}));
        assert_eq!(
            heard(&mut history, &[left], NOW + 1),
            ["<6>to-do: look \"a\\\"1\\n<6>b\" left: answered by the person"],
            "one line, its id quoted and its how in the daemon's own words"
        );
    }
}
