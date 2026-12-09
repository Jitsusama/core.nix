//! The desktop shell's door for sessions, by which a cell Joel closed
//! from the finder's list is brought back: `qs ipc call sessions
//! reopen`, which the harness hands the sessions it restores over by
//! (modules/quickshell/Sessions.qml, `handedOver`). The shell begins
//! each one handed over where it left off, in its folder; and one
//! that says `"window": false`, as each does here, it begins held
//! with no window of its own (`SessionStarts.opensNone`), since the
//! portal's one window is where Joel joins it. Only a session that
//! ran on this machine, in a folder the node said, is handed over,
//! and the portal's line says its row returns. Besides the words that
//! join a cell, and `getconf` where no variable names a runtime
//! folder, it is the one program the portal runs: by its own words,
//! through no `sh`, what a session's record says of itself going as
//! one word of JSON, which the shell holds to an id that is a plain
//! word and a folder that is a whole path. A session that ran under
//! a fence is handed over with that fence's word as the one thing
//! it is started with again, as the shell's own wake of one nothing
//! holds does (`reopensUnwoken`), so it never comes back looser
//! than it ran; one whose record names no fence isn't handed over.

use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::layout::one_line;
use terminal_kit::{Exit, Failure};

use crate::cells::Cell;

/// The shell's own command, as Joel's desktop has it on its path.
const SHELL: &str = "qs";

/// How long the shell has to answer: it answers at once that it has
/// taken what it was handed, before it opens anything.
const ANSWERS: Duration = Duration::from_secs(5);

/// How long between two looks at whether it has answered.
const LOOKS: Duration = Duration::from_millis(20);

/// What the harness reads a session's fence from, as the shell
/// passes it on to one it starts again.
const FENCE: &str = "PI_SANDBOX";

/// What brings a closed session back: its id, which is pi's own, the
/// folder it worked in, and the fence it ran under, none where it
/// ran under none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Back {
    pub id: String,
    pub folder: String,
    pub fence: Option<&'static str>,
}

/// What brings back the session of a cell that was closed, read from
/// its record as the node held it just before: or why nothing here
/// does, in words for the line. The shell reopens a session of this
/// machine alone, so one the node says ran elsewhere has none.
///
/// # Errors
///
/// The node never said the session, said it ran on another machine,
/// said no folder that is a whole path, or said no fence it ran
/// under, not even that it ran under none.
pub fn back(cell: &Cell, session: Option<&Value>) -> Result<Back, String> {
    let Some(session) = session else {
        return Err("the node never said its session".to_owned());
    };
    if session.get("here").and_then(Value::as_bool) == Some(false) {
        let machine = session.get("machine").and_then(Value::as_str);
        let machine = one_line(machine.unwrap_or_default());
        let machine = Some(machine.trim()).filter(|machine| !machine.is_empty());
        let there = machine.unwrap_or("another machine");
        return Err(format!("it ran on {there}, where nothing reopens one yet"));
    }
    let folder = session["presence"]["cwd"].as_str();
    let folder = folder.filter(|folder| folder.starts_with('/'));
    let Some(folder) = folder.filter(|_| !cell.session.is_empty()) else {
        return Err("the node never said its folder".to_owned());
    };
    let fence = match session["presence"]["fence"].as_str() {
        Some("none") => None,
        Some("fence") => Some("fence"),
        Some("strict") => Some("strict"),
        _ => return Err("its record names no fence it can come back under".to_owned()),
    };
    Ok(Back {
        id: cell.session.clone(),
        folder: folder.to_owned(),
        fence,
    })
}

/// The words after the shell's command that hand sessions over to
/// reopen: an object that lists them, since the shell's command
/// doesn't pass a bare list through whole. Each asks for no window
/// of its own. One that ran under a fence is started with that
/// fence again, and with nothing else.
fn words(backs: &[Back]) -> [String; 5] {
    let session = |back: &Back| {
        let mut said = json!({"id": back.id, "cwd": back.folder, "window": false});
        if let Some(fence) = back.fence {
            said["env"] = json!({ FENCE: fence });
        }
        said
    };
    let sessions: Vec<Value> = backs.iter().map(session).collect();
    let handed = json!({ "sessions": sessions }).to_string();
    ["ipc", "call", "sessions", "reopen", &handed].map(str::to_owned)
}

/// Has the shell reopen sessions, each where it left off, held
/// with no window of its own.
///
/// # Errors
///
/// Unavailable, 69, where the shell's command didn't run or didn't
/// answer in time, which isn't that it reopened none: asked and
/// unanswered, it may have. Refused, 77, where it answered anything
/// but that it took them all, in its words.
pub fn reopen(backs: &[Back]) -> Result<(), Failure> {
    handed(Command::new(SHELL), backs, ANSWERS)
}

/// Hands `backs` to the shell that `shell` runs, which has `within`
/// to answer.
fn handed(mut shell: Command, backs: &[Back], within: Duration) -> Result<(), Failure> {
    let unasked = |why: std::io::Error| {
        Failure::new(Exit::Unavailable, "the shell wasn't asked to reopen it")
            .because(format!("{SHELL} didn't run: {why}"))
    };
    shell.args(words(backs)).stdin(Stdio::null());
    shell.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut asked = shell.spawn().map_err(unasked)?;
    let since = Instant::now();
    while !matches!(asked.try_wait(), Ok(Some(_))) {
        if since.elapsed() >= within {
            // One that never answers is ended, so none is left behind.
            let _ = asked.kill();
            let _ = asked.wait();
            return Err(
                Failure::new(Exit::Unavailable, "the shell may not have reopened it")
                    .because(format!("{SHELL} hadn't answered in {} s", within.as_secs())),
            );
        }
        thread::sleep(LOOKS);
    }
    let said = asked.wait_with_output().map_err(unasked)?;
    let (answered, erred) = (
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr),
    );
    took(said.status.success(), &answered, &erred)
}

/// Whether the shell took every session it was handed: it answers
/// `taken` and nothing else where it did. Anything else is its
/// refusal, said in its words: what it answered, or with nothing
/// answered the first line it wrote of what went wrong.
fn took(ended_well: bool, answered: &str, erred: &str) -> Result<(), Failure> {
    let answered = one_line(answered);
    let answered = answered.trim();
    if ended_well && answered == "taken" {
        return Ok(());
    }
    let erred = one_line(erred.lines().next().unwrap_or_default());
    let said = [answered, erred.trim()]
        .into_iter()
        .find(|said| !said.is_empty());
    let why = said.map_or_else(
        || "it said nothing".to_owned(),
        |said| format!("it said: {said}"),
    );
    Err(Failure::new(Exit::Refused, "the shell didn't reopen it").because(why))
}

#[cfg(test)]
mod tests {
    use test_pace::Timed;

    use super::*;
    use crate::cells::Standing;

    fn cell(session: &str) -> Cell {
        Cell {
            address: "GATE01".to_owned(),
            name: "Gate on a Room".to_owned(),
            session: session.to_owned(),
            standing: Standing::Quiet,
            quest: String::new(),
        }
    }

    fn gate() -> Back {
        Back {
            id: "0d6c".to_owned(),
            folder: "/home/joel/world/trees/gate-1".to_owned(),
            fence: None,
        }
    }

    /// A session's record as the node says one here in the gate's
    /// folder, under the fence named.
    fn under(fence: &Value) -> Value {
        json!({"here": true,
            "presence": {"cwd": "/home/joel/world/trees/gate-1", "fence": fence}})
    }

    /// A shell standing in for the shell's command: it reads the
    /// words handed to it as its own, the first as `$0`.
    fn stand_in(script: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.args(["-c", script]);
        shell
    }

    #[test]
    fn a_session_here_in_a_folder_the_node_said_is_brought_back_by_its_id_and_folder() {
        let here = under(&json!("none"));
        assert_eq!(back(&cell("0d6c"), Some(&here)), Ok(gate()));
        // A record that doesn't say where is read as one here, as a
        // join reads it.
        let mut unsaid = here;
        unsaid.as_object_mut().expect("a record").remove("here");
        assert_eq!(back(&cell("0d6c"), Some(&unsaid)), Ok(gate()));
    }

    #[test]
    fn a_session_comes_back_under_the_fence_it_ran_under_or_not_at_all() {
        for fence in ["fence", "strict"] {
            let fenced = back(&cell("0d6c"), Some(&under(&json!(fence))));
            let fenced = fenced.expect("it names its fence");
            assert_eq!(fenced.fence, Some(fence));
            assert_eq!(
                Back {
                    fence: None,
                    ..fenced
                },
                gate()
            );
        }
        // One that doesn't say it ran under none might come back
        // looser than it ran, so nothing brings it back.
        for unsaid in [
            json!(null),
            json!("off"),
            json!(""),
            json!(true),
            json!("Strict"),
        ] {
            assert_eq!(
                back(&cell("0d6c"), Some(&under(&unsaid))),
                Err("its record names no fence it can come back under".to_owned()),
                "a session whose fence is said as {unsaid} is brought back"
            );
        }
    }

    #[test]
    fn a_session_elsewhere_or_with_no_whole_folder_has_nothing_to_bring_it_back() {
        let said = |session: Value| back(&cell("0d6c"), Some(&session)).expect_err("none");
        let folder = json!({"cwd": "/home/joel/notes", "fence": "none"});
        assert_eq!(
            said(json!({"here": false, "machine": "kestrel", "presence": folder})),
            "it ran on kestrel, where nothing reopens one yet"
        );
        // A machine's name is drawn on one line, whatever it holds.
        let drawn = said(json!({"here": false, "machine": "kes\u{1b}[31mtrel\n"}));
        assert!(
            drawn.starts_with("it ran on kes") && !drawn.contains(['\u{1b}', '\n']),
            "a machine's name wasn't drawn on one line: {drawn:?}"
        );
        assert_eq!(
            said(json!({"here": false, "machine": " "})),
            "it ran on another machine, where nothing reopens one yet"
        );
        assert_eq!(
            said(json!({"here": false})),
            "it ran on another machine, where nothing reopens one yet"
        );
        for no_folder in [
            json!({"here": true}),
            json!({"presence": {"cwd": "notes", "fence": "none"}}),
            json!({"presence": {"cwd": 7, "fence": "none"}}),
            json!({"presence": {"cwd": "", "fence": "none"}}),
        ] {
            assert_eq!(said(no_folder), "the node never said its folder");
        }
        // Nor has a cell whose record names no session.
        let here = json!({"presence": folder});
        assert_eq!(
            back(&cell(""), Some(&here)),
            Err("the node never said its folder".to_owned())
        );
        assert_eq!(
            back(&cell("0d6c"), None),
            Err("the node never said its session".to_owned())
        );
    }

    #[test]
    fn sessions_are_handed_over_as_the_shell_s_own_words_and_one_object_that_lists_them() {
        let notes = Back {
            id: "0e7d".to_owned(),
            folder: "/home/joel/my \"notes\"".to_owned(),
            fence: Some("strict"),
        };
        let said = words(&[gate(), notes]);
        assert_eq!(said[..4], ["ipc", "call", "sessions", "reopen"]);
        let handed: Value = serde_json::from_str(&said[4]).expect("it is JSON");
        assert_eq!(
            handed,
            json!({"sessions": [
                {"id": "0d6c", "cwd": "/home/joel/world/trees/gate-1", "window": false},
                {"id": "0e7d", "cwd": "/home/joel/my \"notes\"", "window": false,
                    "env": {"PI_SANDBOX": "strict"}},
            ]})
        );
    }

    #[test]
    fn the_shell_is_run_with_those_words_and_has_taken_them_only_where_it_says_so() {
        // What it is handed reaches it word for word: it answers
        // that it took them only where the last is the sessions.
        let wanted = words(&[gate()]);
        let reads = format!(
            "[ \"$0 $1 $2 $3\" = 'ipc call sessions reopen' ] && [ \"$4\" = '{}' ] && echo taken",
            wanted[4]
        );
        let brief = Duration::from_secs(20);
        assert_eq!(
            handed(stand_in(&reads), &[gate()], brief).map_err(|no| no.what),
            Ok(())
        );
        let other = Back {
            id: "0e7d".to_owned(),
            ..gate()
        };
        let unread = handed(stand_in(&reads), &[other], brief).expect_err("other words");
        assert_eq!(unread.exit, Exit::Refused);
        // A command that isn't there was never asked.
        let absent = Command::new("no-such-program-as-this");
        let unasked = handed(absent, &[gate()], brief).expect_err("nothing ran");
        assert_eq!(unasked.exit, Exit::Unavailable);
        assert_eq!(unasked.what, "the shell wasn't asked to reopen it");
        // One that never answers is waited on no longer than it has,
        // ended so none is left behind, and may have reopened it all
        // the same.
        let never = Duration::from_secs(30);
        let started = Timed::start().short_of(never);
        let silent = handed(
            stand_in("exec sleep 30"),
            &[gate()],
            Duration::from_millis(60),
        )
        .expect_err("it said nothing in time");
        let soon = Duration::from_secs(5);
        assert!(
            started.within(soon),
            "a shell that never answered was waited on: it {}",
            started.said(soon)
        );
        assert_eq!(silent.exit, Exit::Unavailable);
        assert_eq!(silent.what, "the shell may not have reopened it");
        assert_eq!(silent.why.as_deref(), Some("qs hadn't answered in 0 s"));
    }

    #[test]
    fn anything_but_taken_is_the_shell_s_refusal_said_in_its_words() {
        assert_eq!(took(true, "taken\n", "").map_err(|no| no.what), Ok(()));
        let refused = |well, answered, erred| {
            let refusal = took(well, answered, erred).expect_err("it didn't take them");
            assert_eq!(refusal.exit, Exit::Refused);
            assert_eq!(refusal.what, "the shell didn't reopen it");
            refusal.why.unwrap_or_default()
        };
        assert_eq!(
            refused(true, "refused: not a list of sessions\n", ""),
            "it said: refused: not a list of sessions"
        );
        // Some left out is not all taken.
        assert_eq!(refused(true, "taken 1 of 2\n", ""), "it said: taken 1 of 2");
        // Nor is it taken where the command failed, whatever it said.
        assert_eq!(refused(false, "taken\n", ""), "it said: taken");
        assert_eq!(
            refused(false, "", "No running instances\nmore of it\n"),
            "it said: No running instances"
        );
        assert_eq!(refused(true, " \n", ""), "it said nothing");
    }
}
