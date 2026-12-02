//! A secret a room's session asks for, run at home.
//!
//! A session on a room can't reach the person's own login, which holds
//! the secrets, so it says what it wants as a want of kind [`KIND`], its
//! whole ask as the want's `asked`. A node given a command for these
//! (`--secret-asks-with`) sees that want in the presence its link carries
//! and runs the command once for it: the ask byte for byte on its standard
//! input, the room, the session and its quest named after the command's
//! own words. The command shows the person the ask and waits for their
//! yes, so this node judges nothing of what is asked. The first line it
//! prints goes back to the session as the answer to its want, from the
//! machine. A want lowered first ends the command's process group with
//! SIGTERM, which takes the ask back.
//!
//! Only a session on another machine is asked for, since a session here
//! asks the person itself. Each want is run once for the node's life,
//! however often its presence is said again: a want is named by when it
//! began, so a session asking again asks with a new one. That record
//! grows by one key a want and empties when the node starts again.

use std::collections::{HashMap, HashSet};
use std::process::Stdio;
use std::sync::{Mutex, PoisonError};

use rustix::process::{Pid, Signal};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::sync::oneshot;

use crate::record::{Session, State};

/// The kind of want a secret ask is, as the harness says it.
pub(super) const KIND: &str = "secret-ask";

/// The most an ask, or the line answering it, may hold: the command
/// refuses a longer ask, and its answer carries its output cut to less.
const LONGEST: usize = 64 * 1024;

/// One secret a session on another machine asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ask {
    /// The session's address.
    pub address: String,
    /// The machine it runs on, as this node knows it.
    pub machine: String,
    /// Its want's id, as the harness names it: `secret-ask@<since>`.
    pub want: String,
    /// The ask, as its want's `asked` says it.
    pub asked: String,
    /// The quest it works on and that quest's title, where it says both.
    pub quest: Option<(String, String)>,
}

impl Ask {
    /// What names this ask among every other: its session and its want.
    fn key(&self) -> String {
        format!("{} {}", self.address.to_ascii_uppercase(), self.want)
    }
}

/// Every secret ask a session on a machine other than `here` holds open,
/// as `sessions` say: a want of [`KIND`] with its ask, from a session
/// that hasn't ended. A session out of reach still asks, since its want
/// stands until it says otherwise.
pub(super) fn asked(sessions: &[Session], here: &str) -> Vec<Ask> {
    todo!("the asks");
    sessions
        .iter()
        .filter(|session| session.machine != here && session.state != State::Ended)
        .filter_map(|session| {
            let want = session.wants.as_ref().filter(|want| want.kind == KIND)?;
            let asked = want.asked.clone().filter(|asked| !asked.is_empty())?;
            let questing = &session.presence["questInfo"];
            let title = questing["title"].as_str().map(str::to_owned);
            Some(Ask {
                address: session.address.clone(),
                machine: session.machine.clone(),
                want: format!("{KIND}@{}", want.since),
                asked,
                quest: session.quest.clone().zip(title),
            })
        })
        .collect()
}

/// The answer a session is steered with for its want `want`, from the
/// machine, carrying `line` as the person's own words would be.
pub(super) fn answer(want: &str, line: &str) -> Value {
    todo!("the answer");
    json!({"act": "answer", "want": want, "other": line, "from": "machine", "by": "mycelium"})
}

/// The line a session is answered with when the command gave none, as
/// the command's own lines say how it ended.
pub(super) fn unasked(why: &str) -> String {
    todo!("the unasked line");
    json!({"state": "unasked", "why": why}).to_string()
}

/// The command run for each secret ask, and the asks it runs or ran.
pub(super) struct Asking {
    /// Its words, the program first, before what names each ask.
    command: Vec<String>,
    /// Each ask run, by its key, with what stops it while it runs.
    kept: Mutex<HashMap<String, Option<oneshot::Sender<()>>>>,
}

impl Asking {
    /// Runs `command` for each ask; none is run where it names nothing.
    pub(super) fn new(command: Vec<String>) -> Option<Self> {
        (!command.is_empty()).then(|| Self {
            command,
            kept: Mutex::default(),
        })
    }

    /// The asks in `asked` not run before, each with what tells it to
    /// stop, and the asks still running that `asked` no longer holds told
    /// to stop.
    pub(super) fn moved(&self, asked: &[Ask]) -> Vec<(Ask, oneshot::Receiver<()>)> {
        todo!("what moved");
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let standing: HashSet<String> = asked.iter().map(Ask::key).collect();
        for (key, stop) in kept.iter_mut() {
            if !standing.contains(key)
                && let Some(stop) = stop.take()
            {
                // A run already ending has let go of what it heard.
                let _ = stop.send(());
            }
        }
        asked
            .iter()
            .filter(|ask| !kept.contains_key(&ask.key()))
            .map(|ask| {
                let (stop, stopped) = oneshot::channel();
                kept.insert(ask.key(), Some(stop));
                (ask.clone(), stopped)
            })
            .collect()
    }

    /// Lets go of what stops `ask`, once it has ended, so it is never run
    /// again nor stopped.
    pub(super) fn ended(&self, ask: &Ask) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.insert(ask.key(), None);
    }

    /// The words run for `ask`: the command's own, then the room, the
    /// session and the quest it works on, where it says one.
    pub(super) fn words(&self, ask: &Ask) -> Vec<String> {
        todo!("the words");
        let mut words = self.command.clone();
        words.extend(["--from".to_owned(), ask.machine.clone()]);
        words.extend(["--session".to_owned(), ask.address.clone()]);
        if let Some((quest, title)) = &ask.quest {
            words.extend(["--quest".to_owned(), quest.clone()]);
            words.extend(["--quest-title".to_owned(), title.clone()]);
        }
        words
    }
}

/// Runs `words` for an ask, `asked` on its standard input, answering the
/// first line it prints, or none once `stop` is told first, when its
/// process group is asked to end.
///
/// # Errors
///
/// When it can't be started, or ends having printed no line, or a line
/// past [`LONGEST`], saying why.
pub(super) async fn run(
    words: &[String],
    asked: &str,
    stop: oneshot::Receiver<()>,
) -> Result<Option<String>, String> {
    todo!("the run");
    let (program, rest) = words
        .split_first()
        .ok_or_else(|| "no command is given for a secret ask".to_owned())?;
    let mut child = tokio::process::Command::new(program)
        .args(rest)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("{program} didn't start: {error}"))?;
    let group = child
        .id()
        .and_then(|pid| i32::try_from(pid).ok())
        .and_then(Pid::from_raw);
    let mut input = child.stdin.take().ok_or("its input wasn't open")?;
    let output = child.stdout.take().ok_or("its output wasn't open")?;
    let written = input.write_all(asked.as_bytes()).await;
    drop(input);
    written.map_err(|error| format!("the ask wasn't written to it: {error}"))?;
    tokio::select! {
        line = first_line(output) => {
            let _ = child.wait().await;
            line.map(Some)
        }
        Ok(()) = stop => {
            if let Some(group) = group {
                let _ = rustix::process::kill_process_group(group, Signal::TERM);
            }
            let _ = child.wait().await;
            Ok(None)
        }
    }
}

/// The first line of `output`, without its end.
async fn first_line(output: tokio::process::ChildStdout) -> Result<String, String> {
    let mut line = String::new();
    let longest = u64::try_from(LONGEST).unwrap_or(u64::MAX) + 1;
    tokio::io::BufReader::new(output.take(longest))
        .read_line(&mut line)
        .await
        .map_err(|error| format!("its answer wasn't read: {error}"))?;
    if line.len() > LONGEST {
        return Err(format!("its answer ran past {LONGEST} bytes"));
    }
    let line = line.trim_end_matches(['\r', '\n']);
    if line.trim().is_empty() {
        return Err("it ended having answered nothing".to_owned());
    }
    Ok(line.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Want;

    /// The session `address` on `machine`, wanting `kind` with `asked`.
    fn wanting(address: &str, machine: &str, kind: &str, asked: Option<&str>) -> Session {
        let mut session: Session = serde_json::from_value(json!({
            "id": address.to_ascii_lowercase(),
            "address": address,
            "machine": machine,
            "state": "idle",
            "at": "2026-12-02T19:00:00Z",
            "groups": [],
            "quest": "QEST-20261202-AB12CD",
            "presence": {"questInfo": {"title": "A quest"}},
        }))
        .expect("a session");
        session.wants = Some(Want {
            kind: kind.to_owned(),
            since: "2026-12-02T18:59:00Z".to_owned(),
            said: "Secret ask: op://v/i/f for gh".to_owned(),
            asked: asked.map(str::to_owned),
        });
        session
    }

    /// The command a test runs for an ask.
    fn shell(script: &str) -> Vec<String> {
        ["/bin/sh", "-c", script].map(str::to_owned).to_vec()
    }

    #[test]
    fn only_a_secret_ask_from_another_machine_is_asked_for() {
        let body = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let mut ended = wanting("EEEEEE", "tern", KIND, Some(body));
        ended.state = State::Ended;
        let sessions = [
            wanting("AAAAAA", "tern", KIND, Some(body)),
            wanting("BBBBBB", "skiff", KIND, Some(body)),
            wanting("CCCCCC", "tern", "question", Some(body)),
            wanting("DDDDDD", "tern", KIND, None),
            ended,
        ];
        let asked = asked(&sessions, "skiff");
        assert_eq!(
            asked,
            [Ask {
                address: "AAAAAA".to_owned(),
                machine: "tern".to_owned(),
                want: "secret-ask@2026-12-02T18:59:00Z".to_owned(),
                asked: body.to_owned(),
                quest: Some(("QEST-20261202-AB12CD".to_owned(), "A quest".to_owned())),
            }],
            "only tern's open secret ask, its body byte for byte"
        );
    }

    #[test]
    fn an_ask_is_run_once_and_stopped_once_its_want_is_lowered() {
        let body = r#"{"kind":"secret-ask"}"#;
        let asking = Asking::new(shell("true")).expect("a command");
        let asks = asked(&[wanting("AAAAAA", "tern", KIND, Some(body))], "skiff");
        let mut started = asking.moved(&asks);
        assert_eq!(started.len(), 1, "the ask is run");
        assert!(asking.moved(&asks).is_empty(), "and never run again");
        let (_, mut stopped) = started.pop().expect("one");
        assert!(stopped.try_recv().is_err(), "not stopped while it stands");
        assert!(asking.moved(&[]).is_empty(), "nothing new to run");
        assert_eq!(stopped.try_recv(), Ok(()), "lowered, it is stopped");
    }

    #[test]
    fn an_ask_that_ended_is_neither_stopped_nor_run_again() {
        let body = r#"{"kind":"secret-ask"}"#;
        let asking = Asking::new(shell("true")).expect("a command");
        let asks = asked(&[wanting("AAAAAA", "tern", KIND, Some(body))], "skiff");
        let (ask, mut stopped) = asking.moved(&asks).pop().expect("one");
        asking.ended(&ask);
        assert!(asking.moved(&[]).is_empty(), "nothing to run");
        assert!(asking.moved(&asks).is_empty(), "nor run again");
        assert!(
            matches!(
                stopped.try_recv(),
                Err(oneshot::error::TryRecvError::Closed)
            ),
            "what stops it was let go of, never told"
        );
    }

    #[test]
    fn a_command_naming_nothing_runs_nothing() {
        assert!(Asking::new(Vec::new()).is_none(), "no command, no asking");
    }

    #[test]
    fn the_command_is_told_the_room_the_session_and_its_quest() {
        let asking = Asking::new(shell("true")).expect("a command");
        let mut ask = asked(&[wanting("AAAAAA", "tern", KIND, Some("{}"))], "skiff")
            .pop()
            .expect("one");
        let named: Vec<String> = asking.words(&ask).into_iter().skip(3).collect();
        assert_eq!(
            named,
            [
                "--from",
                "tern",
                "--session",
                "AAAAAA",
                "--quest",
                "QEST-20261202-AB12CD",
                "--quest-title",
                "A quest"
            ],
            "after its own words"
        );
        ask.quest = None;
        assert_eq!(asking.words(&ask).len(), 7, "no quest, none named");
    }

    #[test]
    fn the_answer_goes_to_the_want_from_the_machine() {
        let steered = answer("secret-ask@2026-12-02T18:59:00Z", r#"{"state":"ran"}"#);
        assert_eq!(
            steered,
            json!({
                "act": "answer",
                "want": "secret-ask@2026-12-02T18:59:00Z",
                "other": r#"{"state":"ran"}"#,
                "from": "machine",
                "by": "mycelium",
            })
        );
        crate::steer::Steer::new("AAAAAA", &steered).expect("a steer the node takes");
        let unasked: Value = serde_json::from_str(&unasked("no line")).expect("JSON");
        assert_eq!(unasked, json!({"state": "unasked", "why": "no line"}));
    }

    #[tokio::test]
    async fn the_first_line_the_command_prints_answers_the_ask() {
        let (_stop, stopped) = oneshot::channel();
        let words = shell(r#"read -r asked; printf '{"heard":%s}\nmore\n' "$asked""#);
        let ran = run(&words, "{\"item\":\"i\"}\n", stopped).await;
        assert_eq!(ran, Ok(Some(r#"{"heard":{"item":"i"}}"#.to_owned())));
    }

    #[tokio::test]
    async fn a_command_that_answers_nothing_is_said_to() {
        let (_stop, stopped) = oneshot::channel();
        let ran = run(&shell("cat >/dev/null"), "{}", stopped).await;
        assert_eq!(ran, Err("it ended having answered nothing".to_owned()));
        let (_stop, stopped) = oneshot::channel();
        let missing = run(&["/nowhere/ask".to_owned()], "{}", stopped).await;
        assert!(
            missing.is_err_and(|why| why.starts_with("/nowhere/ask didn't start")),
            "a missing program says so"
        );
    }

    #[tokio::test]
    async fn a_want_lowered_ends_its_command() {
        let (stop, stopped) = oneshot::channel();
        stop.send(()).expect("told");
        // It answers only once its input ends, which the ask's write does
        // at once, so only the stop can end a command that waits on more.
        let ran = run(&shell("cat >/dev/null; exec sleep 600"), "{}", stopped).await;
        assert_eq!(ran, Ok(None), "stopped, it answers nothing");
    }
}
