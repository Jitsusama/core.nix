//! Two things pi's screen shows of a talk that a page left out: a
//! command he ran himself at pi's line, and a turn of the model's
//! that ended before it was done.
//!
//! A record is read back for what he did in a session, and a
//! command he ran with `!` is his as much as a line he sent: the
//! page had none of it, so a talk in which he ran the gate himself
//! read as though nobody had. A turn he stopped, or one a provider
//! failed, held no word either, and what the model wrote before it
//! read as all it meant to write.
//!
//! A command is said as he typed it, under when he did, as what he
//! sent is; what it printed is no line, as what a tool printed
//! isn't. One that ended with other than zero says so on a line of
//! the kind a failed call is. A turn that ended early is one such
//! line too, in what pi's screen says there.

use super::{Kind, line, typed_at};

/// A command he ran at `at`, as he typed it at pi's line, and
/// what it ended with where that was no zero.
pub(super) fn ran(command: &str, code: Option<i64>, at: Option<i64>) -> Vec<(Kind, String)> {
    let typed = typed_at(&format!("!{command}"), at).into_iter();
    let ended = code.filter(|code| *code != 0);
    let ended = ended.map(|code| (Kind::Failed, format!("exit {code}")));
    typed.chain(ended).collect()
}

/// A turn of the model's that ended before it was done, in what pi
/// `said` of it: where its log kept nothing said, whether it was
/// stopped or `failed`.
pub(super) fn halted(failed: bool, said: &str) -> Vec<(Kind, String)> {
    let said = match (said.trim().is_empty(), failed) {
        (false, _) => said,
        (true, false) => "stopped",
        (true, true) => "failed",
    };
    line(Kind::Failed, &format!("model {said}"))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::talk::Entry;
    use super::super::{Kind, held};

    /// The lines of the page a log's `entry` holds, each as its
    /// kind and its text.
    fn lines(entry: &Value) -> Vec<(Kind, String)> {
        let entry = Entry::of(&entry.to_string(), None).expect("an entry");
        held(&entry)
    }

    #[test]
    fn a_command_he_ran_himself_is_a_line_of_his_and_says_where_it_failed() {
        let ran = |command: &str, code: Value| {
            json!({"type": "message", "id": "e1", "message": {"role": "bashExecution",
                "command": command, "output": "error: 3 tests failed", "exitCode": code}})
        };
        let his = |typed: &str| (Kind::Person, typed.to_owned());
        let passed = lines(&ran("make gate", json!(0)));
        assert_eq!(passed, [his("!make gate")], "one that passed");
        let failed = [his("!make gate"), (Kind::Failed, "exit 2".to_owned())];
        assert_eq!(
            lines(&ran("make gate", json!(2))),
            failed,
            "what it ended with"
        );
        // One still running when the log was written kept no end.
        let running = lines(&ran("make gate", Value::Null));
        assert_eq!(running, [his("!make gate")], "one that kept no end");
        assert_eq!(lines(&ran(" ", json!(0))), [], "nothing ran");
        let mut dated = ran("make gate", json!(0));
        dated["message"]["timestamp"] = json!(1_733_234_401_000_i64);
        let kinds: Vec<Kind> = lines(&dated).into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, [Kind::When, Kind::Person], "under when he ran it");
    }

    #[test]
    fn a_turn_that_ended_before_it_was_done_says_so_under_what_it_wrote() {
        let turn = |ended: &str, said: Value| {
            json!({"type": "message", "id": "e1", "message": {"role": "assistant",
                "content": [{"type": "text", "text": "I run the"}],
                "stopReason": ended, "errorMessage": said}})
        };
        let wrote = (Kind::Model, "I run the".to_owned());
        let ended = |said: &str| [wrote.clone(), (Kind::Failed, said.to_owned())];
        let stopped = turn("aborted", json!("Operation aborted"));
        assert_eq!(lines(&stopped), ended("model Operation aborted"), "stopped");
        let failed = turn("error", json!("504 Gateway\r\nTime-out"));
        assert_eq!(
            lines(&failed),
            ended("model 504 Gateway Time-out"),
            "failed"
        );
        // A log that kept why and no word of it.
        let wordless = lines(&turn("aborted", Value::Null));
        assert_eq!(wordless, ended("model stopped"), "stopped, no word");
        let blank = lines(&turn("error", json!(" ")));
        assert_eq!(blank, ended("model failed"), "failed, no word");
        for done in ["stop", "toolUse", "length"] {
            let done = turn(done, Value::Null);
            let alone = std::slice::from_ref(&wrote);
            assert_eq!(lines(&done), alone, "one that ended itself");
        }
        // One stopped before it wrote a word is the line alone.
        let mut bare = turn("aborted", Value::Null);
        bare["message"]["content"] = json!([]);
        assert_eq!(
            lines(&bare),
            ended("model stopped")[1..],
            "no word of its own"
        );
    }
}
