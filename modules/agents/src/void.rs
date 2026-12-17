//! A line said into the void, done by a program at his Return rather
//! than by a session's turn: the shell asks `void` with what the line
//! does (`say`, `started`, `unstarted`, `reply` or `take`), and the
//! daemon runs the harness's own program for it (its
//! `scripts/void-line.ts`), handing it the ask on what it reads and
//! answering the shell with the one line it writes. That program writes
//! the line down, finds the live cell that claims it and sends it
//! there, or says none does, so the shell starts one; the daemon knows
//! nothing of how, and holds none of his words.
//!
//! Joel, 9 December 2026, of every line going to one session and from
//! there to his steward: "why does the void always go to you for this
//! sort of thing? it seems against our plans to have a single cell
//! funnel like this".
//!
//! Only the shell may ask, as only it may start new work (asker.rs):
//! what the program sends goes out as the person's own line. A daemon
//! told no program answers `unbuilt`, and the shell says the line to
//! the void's session as it did before; so does it for a program that
//! couldn't be run, ended badly or wrote no answer (`failed`). One that
//! didn't answer in time is `unanswered`: the line may have gone, so
//! that is no leave to say it again by another road.

use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::asker;

/// The shell's ask for it.
pub const ASK: &str = "void";

/// How long the program may take: it answers in a second or so, and
/// reads the node's cells and the quests' folders, which a busy
/// machine may take several to give.
const PATIENCE: Duration = Duration::from_secs(20);

/// The most of what the program wrote to its errors that an answer
/// quotes, in bytes: a line or two, never a page.
const QUOTED: usize = 400;

/// The codes an ask the program never answered is refused by.
const UNPROVED: &str = "unproved";
const UNBUILT: &str = "unbuilt";
const FAILED: &str = "failed";
const UNANSWERED: &str = "unanswered";

/// The program's words as the daemon was told them, `said` a JSON list
/// of words, the program first: none where it was told none, or what it
/// was told is no such list.
#[must_use]
pub fn words_of(said: Option<&str>) -> Option<Vec<String>> {
    let words: Vec<String> = serde_json::from_str(said?).ok()?;
    (!words.is_empty() && words.iter().all(|word| !word.is_empty())).then_some(words)
}

/// The answer to a `void` ask: what the program `words` wrote of the
/// ask `said`, or why it wasn't asked or gave no answer. `shell` says
/// whether the shell asked (asker.rs's `the_shell`).
#[must_use]
pub fn answer(said: &Value, shell: Result<(), String>, words: Option<&[String]>) -> Value {
    answered(said, shell, words, PATIENCE)
}

fn answered(
    said: &Value,
    shell: Result<(), String>,
    words: Option<&[String]>,
    patience: Duration,
) -> Value {
    if let Err(why) = shell {
        // The shell's proof says a sprout's refusal of what isn't the
        // shell, which is untrue of a line: nothing asked to start.
        let why = if why == asker::REFUSED {
            "only the launcher says a line into the void here"
        } else {
            why.as_str()
        };
        return refused(UNPROVED, why);
    }
    let Some((program, rest)) = words.and_then(<[String]>::split_first) else {
        return refused(
            UNBUILT,
            "this machine's agents daemon was told no program for a line said into the void",
        );
    };
    let mut ask = said.clone();
    if let Some(fields) = ask.as_object_mut() {
        fields.remove("ask");
    }
    let mut command = Command::new(program);
    command.args(rest);
    match said_to(command, ask.to_string().as_bytes(), patience) {
        Ok((wrote, errors)) => read(&wrote).unwrap_or_else(|| {
            refused(
                FAILED,
                &format!("the void's program wrote no answer{}", quoted(&errors)),
            )
        }),
        Err(why) if why.kind() == io::ErrorKind::TimedOut => refused(
            UNANSWERED,
            &format!(
                "the void's program didn't answer within {} s; the line may have gone, so look \
                 under it before saying it again",
                patience.as_secs()
            ),
        ),
        Err(why) => refused(
            FAILED,
            &format!("the void's program couldn't be run: {why}"),
        ),
    }
}

/// The program's answer among what it `wrote`: its last line that is an
/// object saying `void` or `error`; none where it wrote no such line.
fn read(wrote: &[u8]) -> Option<Value> {
    String::from_utf8_lossy(wrote)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .find(|answer| answer["void"].is_object() || answer["error"].is_object())
}

/// What the program wrote to its errors, as an answer quotes it: its
/// end, on one line, and nothing where it wrote none.
fn quoted(errors: &[u8]) -> String {
    let said = String::from_utf8_lossy(errors);
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    if said.is_empty() {
        return String::new();
    }
    let from = said
        .char_indices()
        .map(|(at, _)| at)
        .find(|at| said.len() - at <= QUOTED)
        .unwrap_or(0);
    format!(": {}", &said[from..])
}

fn refused(code: &str, why: &str) -> Value {
    json!({"error": {"code": code, "message": why}})
}

/// What `command` wrote, and what it wrote to its errors, handed
/// `given` on what it reads and waited on for `patience` and no longer:
/// one that hasn't closed what it writes to by then is killed and
/// waited out, so none is left behind.
fn said_to(
    mut command: Command,
    given: &[u8],
    patience: Duration,
) -> io::Result<(Vec<u8>, Vec<u8>)> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let pipes = child
        .stdin
        .take()
        .zip(child.stdout.take())
        .zip(child.stderr.take());
    let given = given.to_vec();
    let (done, waited) = mpsc::channel();
    thread::spawn(move || {
        let read = pipes
            .ok_or_else(|| io::Error::other("it was given nothing to read or write to"))
            .and_then(|((mut into, mut out), mut err)| {
                // One that reads nothing and ends is still read: what it
                // wrote says why.
                let _ = into.write_all(&given);
                drop(into);
                let (mut wrote, mut errors) = (Vec::new(), Vec::new());
                out.read_to_end(&mut wrote)?;
                err.read_to_end(&mut errors)?;
                Ok((wrote, errors))
            });
        let _ = done.send(read);
    });
    if let Ok(read) = waited.recv_timeout(patience) {
        let _ = child.wait();
        return read;
    }
    let _ = given_up(child);
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "it didn't answer in time",
    ))
}

/// Ends `child`, a program given up on, and waits it out.
fn given_up(mut child: Child) -> io::Result<()> {
    child.kill()?;
    child.wait().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Vec<String> {
        vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()]
    }

    fn asked(said: &Value, words: Option<&[String]>) -> Value {
        answered(said, Ok(()), words, Duration::from_secs(10))
    }

    #[test]
    fn the_program_is_handed_the_ask_without_its_name_and_its_answer_is_the_shells() {
        let echoes = sh("printf '{\"void\":'; cat; printf '}\\n'");
        let said = json!({"ask": "void", "does": "say", "text": "tides at dawn", "at": 5});

        let answer = asked(&said, Some(&echoes));

        assert_eq!(
            answer,
            json!({"void": {"does": "say", "text": "tides at dawn", "at": 5}})
        );
    }

    #[test]
    fn the_programs_own_refusal_is_passed_on_whole() {
        let refuses = sh(
            "cat >/dev/null; echo '{\"error\":{\"code\":\"unkept\",\"message\":\"no folder\"}}'",
        );

        let answer = asked(&json!({"ask": "void"}), Some(&refuses));

        assert_eq!(
            answer,
            json!({"error": {"code": "unkept", "message": "no folder"}})
        );
    }

    #[test]
    fn only_the_last_line_that_answers_is_read() {
        let chatty =
            sh("cat >/dev/null; echo warming; echo '{\"void\":{\"went\":\"held\"}}'; echo");

        let answer = asked(&json!({"ask": "void"}), Some(&chatty));

        assert_eq!(answer, json!({"void": {"went": "held"}}));
    }

    #[test]
    fn a_daemon_told_no_program_says_so_by_a_code_the_shell_falls_back_on() {
        let answer = asked(&json!({"ask": "void"}), None);

        assert_eq!(answer["error"]["code"], UNBUILT);
    }

    #[test]
    fn a_program_that_writes_no_answer_failed_and_its_errors_say_why() {
        let broken = sh("cat >/dev/null; echo 'no such\nmodule' >&2; exit 1");

        let answer = asked(&json!({"ask": "void"}), Some(&broken));

        assert_eq!(answer["error"]["code"], FAILED);
        assert_eq!(
            answer["error"]["message"],
            "the void's program wrote no answer: no such module"
        );
    }

    #[test]
    fn a_program_that_cant_be_run_failed() {
        let missing = vec!["/no/such/program".to_owned()];

        let answer = asked(&json!({"ask": "void"}), Some(&missing));

        assert_eq!(answer["error"]["code"], FAILED);
    }

    #[test]
    fn a_program_that_never_answers_is_given_up_on_and_no_leave_to_say_it_again() {
        let never = sh("sleep 30");

        let answer = answered(
            &json!({"ask": "void"}),
            Ok(()),
            Some(&never),
            Duration::from_millis(200),
        );

        assert_eq!(answer["error"]["code"], UNANSWERED);
    }

    #[test]
    fn what_isnt_the_shell_runs_nothing() {
        let touches = sh("echo '{\"void\":{}}'");

        let answer = answered(
            &json!({"ask": "void"}),
            Err(asker::REFUSED.to_owned()),
            Some(&touches),
            PATIENCE,
        );

        assert_eq!(
            answer,
            json!({"error": {"code": UNPROVED,
                "message": "only the launcher says a line into the void here"}})
        );
    }

    #[test]
    fn the_programs_words_are_a_list_with_the_program_first() {
        assert_eq!(
            words_of(Some("[\"node\",\"void-line.ts\"]")),
            Some(vec!["node".to_owned(), "void-line.ts".to_owned()])
        );
        assert_eq!(words_of(None), None);
        assert_eq!(words_of(Some("[]")), None);
        assert_eq!(words_of(Some("[\"\"]")), None);
        assert_eq!(words_of(Some("node void-line.ts")), None);
    }
}
