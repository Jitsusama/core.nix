//! A sum of everything an ask says, served on its record (`sum`), so
//! the shell can tell an ask raised anew that is the one he put off
//! from one that only reads like it.

use serde_json::Value;

/// A sum of all `wants`, an ask as its presence says it, says: its
/// kind, its line and its whole question as its session wrote them,
/// and everything it offers (the harness's `ask`: each answer with
/// what follows it, the one recommended, whether his own words are
/// taken, and a look's kind, target, title and carried text), sixteen
/// hex digits and none of its letters. "" where it can't be written
/// out, which no reader takes for a sum.
///
/// Not when it was raised: its id, its start and the count of its
/// raising change each time its session says it again, and the sum is
/// what tells such an ask from another. The whole of `ask` but that
/// count is taken as it stands rather than part by part, so a part the
/// harness adds later is summed without a change here, and the worst a
/// part that moves between raisings can do is ring once more.
///
/// It is written out as JSON, whose strings are quoted and escaped, so
/// no ask can be worded to run into the next part, and an object's keys
/// come sorted (`serde_json` keeps them so), so the order a session
/// wrote them in tells nothing apart. The line and the whole question
/// are summed as written, held back or not (`weighed`): a held ask's
/// record says none of its words, and the sum says none either.
///
/// The sum guards against two asks read as one by accident, not
/// against a session that means it: 64 bits can be met by trying, but
/// an ask made to sum as one he put off is only never shown to him,
/// which its session could have had by not asking.
pub(super) fn summed(wants: &Value) -> String {
    let offered = wants["ask"].as_object().map(|ask| {
        ask.iter()
            .filter(|(part, _)| *part != "raised")
            .collect::<Vec<_>>()
    });
    let said = (&wants["kind"], &wants["said"], &wants["asked"], offered);
    serde_json::to_string(&said).map_or_else(
        |_| String::new(),
        |written| format!("{:016x}", super::sum(&written)),
    )
}

#[cfg(test)]
mod tests {
    use super::super::{PutOff, asks};
    use serde_json::{Value, json};

    /// The sum `want` is served with, as a session's record and each
    /// thing beside it are made (`asks`).
    fn sum_of(want: &Value) -> String {
        let record = asks("SKIFF", want, (&PutOff::default(), 0));
        record["sum"].as_str().unwrap_or("none served").to_owned()
    }

    /// A look of a file, raised as a yes asked, as a session on a
    /// machine no launcher reads raises one.
    fn look() -> Value {
        json!({"id": "approval@2026-12-12T09:00:00.000Z", "kind": "approval",
            "said": "Read the report", "asked": "Read the report\n\nIt is short.",
            "since": "2026-12-12T09:00:00.000Z",
            "ask": {"choices": [
                    {"value": "seen", "label": "Seen", "description": "takes it down"},
                    {"value": "later", "label": "Later"}],
                "recommended": "seen", "allowOther": false, "raised": 3,
                "look": {"kind": "file", "target": "/work/report.md",
                    "title": "The report", "text": "One line."}}})
    }

    /// `want` with the value at `path` in it made `with`.
    fn but(want: &Value, path: &str, with: Value) -> Value {
        let mut other = want.clone();
        if let Some(place) = other.pointer_mut(path) {
            *place = with;
        }
        other
    }

    /// The shell held an ask raised anew to be the one he put off by a
    /// mark of its own making: the line, the whole question and each
    /// answer's value and label. So a look whose file was revised and
    /// raised again, and a call whose answers were described to do
    /// another thing, were each "the same in whole", and went quiet on
    /// the bell, in For You and in its Agents row (a council,
    /// 2026-12-12). The daemon holds all an ask says, so it serves a sum
    /// of all of it, and whatever part says another thing sums as
    /// another ask.
    #[test]
    fn an_ask_is_summed_by_all_it_says_and_not_by_when_it_was_raised() {
        let first = look();
        let sum = sum_of(&first);
        assert!(
            sum.len() == 16 && sum.bytes().all(|one| one.is_ascii_hexdigit()),
            "an ask's sum is sixteen hex digits and none of its letters, not {sum}"
        );
        let anew = [
            but(&first, "/ask/raised", json!(4)),
            but(&first, "/since", json!("2026-12-12T09:30:00.000Z")),
            but(&first, "/id", json!("approval@2026-12-12T09:30:00.000Z")),
        ];
        assert_eq!(
            anew.iter().map(sum_of).collect::<Vec<_>>(),
            vec![sum.clone(); anew.len()],
            "the same ask raised anew, under a later count, start and id, sums as it did"
        );
        let others = [
            ("/kind", json!("question")),
            ("/said", json!("Read the report.")),
            ("/asked", json!("Read the report\n\nIt is long.")),
            ("/ask/choices/0/value", json!("read")),
            ("/ask/choices/0/label", json!("Read")),
            ("/ask/choices/0/description", json!("keeps it up")),
            (
                "/ask/choices/1",
                json!({"value": "later", "label": "Later", "description": "x"}),
            ),
            (
                "/ask/choices",
                json!([first["ask"]["choices"][1], first["ask"]["choices"][0]]),
            ),
            ("/ask/recommended", json!("later")),
            ("/ask/allowOther", json!(true)),
            ("/ask/look/kind", json!("diff")),
            ("/ask/look/target", json!("/work/report-2.md")),
            ("/ask/look/title", json!("The report, again")),
            ("/ask/look/text", json!("Another line.")),
            ("/ask/look", Value::Null),
            ("/ask", Value::Null),
        ];
        let alike: Vec<&str> = others
            .iter()
            .filter(|(path, with)| sum_of(&but(&first, path, with.clone())) == sum)
            .map(|(path, _)| *path)
            .collect();
        assert!(
            alike.is_empty(),
            "an ask that says another thing at {alike:?} summed as the one before it"
        );
    }

    /// An ask the daemon holds back, a payload or one past the most it
    /// reads, is served with none of its words, and the shell could
    /// weigh nothing of it, so it held such an ask raised anew to be no
    /// ask it was shown. The sum is of what the session wrote, held
    /// back or not, and says none of it.
    #[test]
    fn an_ask_held_back_is_summed_by_what_its_session_wrote() {
        let held = |asked: &str| {
            json!({"kind": "approval", "said": "Allow it?", "asked": asked,
                "since": "2026-12-12T09:00:00.000Z",
                "ask": {"choices": [{"value": "yes", "label": "Yes"}]}})
        };
        let (one, other) = (held("{\"target\": 1}"), held("{\"target\": 2}"));
        let record = asks("SKIFF", &one, (&PutOff::default(), 0));
        assert_eq!(
            (record["withheld"].as_bool(), record["whole"].as_str()),
            (Some(true), Some("")),
            "a payload is held back, as the cases over it need"
        );
        assert_eq!(
            (
                sum_of(&one) == sum_of(&held("{\"target\": 1}")),
                sum_of(&one) == sum_of(&other)
            ),
            (true, false),
            "whether two asks held back sum alike: the same payload, then another"
        );
        assert!(
            !record.to_string().contains("target"),
            "a held-back ask's record says none of its letters: {record}"
        );
    }
}
