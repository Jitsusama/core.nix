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
//! join a cell, the node's command where he says `:Sprout`
//! (sprout.rs), and `getconf` where no variable names a runtime
//! folder, it is the one program the portal runs: by its own words,
//! through no `sh`, what a session's record says of itself going as
//! one word of JSON, which the shell holds to an id that is a plain
//! word and a folder that is a whole path. A session that ran under
//! a fence is handed over with that fence's word as the one thing
//! it is started with again, as the shell's own wake of one nothing
//! holds does (`reopensUnwoken`), so it never comes back looser
//! than it ran; one whose record names no fence isn't handed over.
//!
//! The same door is told when the join of the cell the window shows
//! ends badly by itself: `qs ipc call sessions joinEnded ADDRESS CODE
//! APPID`, as the script around each join the shell opens itself
//! tells it (modules/quickshell/join-ends.sh). Joel's laptop fell
//! from wire to wifi on 9 December 2026, the windows he had on two
//! rooms' sessions shut, and nothing said which they were; the shell
//! now offers such a session in Sessions to Reopen, and a portal's
//! window moves among cells, so only the portal knows which cell its
//! join was of (0AC8C136 [f43b877b]). The shell weighs how it ended
//! (Sessions.qml, `joinUncut`); the portal says every end that wasn't
//! a good one, of a cell the node doesn't say this machine runs.

use std::io::{self, Read};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus, Output, Stdio};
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

/// How long after the shell wasn't there to hear of a join's end, or
/// knew no session where it ended, it is told once more: it starts
/// again at each switch, and knows no session until the node has
/// said them, and a join cut then is the same loss (join-ends.sh).
const AGAIN: Duration = Duration::from_secs(2);

/// The variable a window of the sessions' kitty is given its app id
/// by (opens-in-sessions.sh), which tells the shell this window from
/// another on the same session.
pub const NAMED: &str = "MYCELIUM_APP_ID";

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
    if elsewhere(session) {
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

/// Whether a session's record says another machine runs it: one that
/// doesn't say where is read as one here, as a join reads it.
pub(crate) fn elsewhere(session: &Value) -> bool {
    session.get("here").and_then(Value::as_bool) == Some(false)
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
    shell.args(words(backs));
    let said = answered(shell, within).map_err(|unanswered| match unanswered {
        Unanswered::Unrun(why) => {
            Failure::new(Exit::Unavailable, "the shell wasn't asked to reopen it")
                .because(format!("{SHELL} didn't run: {why}"))
        }
        Unanswered::Late => Failure::new(Exit::Unavailable, "the shell may not have reopened it")
            .because(format!("{SHELL} hadn't answered in {} s", within.as_secs())),
    })?;
    let (answered, erred) = (
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr),
    );
    took(said.status.success(), &answered, &erred)
}

/// Why a command gave no answer: it didn't run, or hadn't ended in
/// the time it had.
pub(crate) enum Unanswered {
    Unrun(io::Error),
    Late,
}

/// Runs a command with nothing to read, the shell's or the node's
/// (sprout.rs), and gives what it wrote and how it ended, where it
/// ended `within` its time.
///
/// What it writes is read as it writes it. A pipe holds only so
/// much, and a command that had written more waited on a reader
/// that was waiting on it to end: home's `mycelium places` writes
/// 724 KB, so it was ended as late every time it was asked, five
/// seconds each, the place prompt listed nothing, and a sprout
/// asked on the same thread waited minutes behind them (Joel, 11
/// December 2026: "there was no completion help of any sort", "it
/// also took forever to get feedback").
pub(crate) fn answered(shell: Command, within: Duration) -> Result<Output, Unanswered> {
    bounded(shell, within, usize::MAX)
}

/// Runs a command as [`answered`] does, and reads no more than
/// `most` bytes of what it writes to each of its pipes. A pipe read
/// that far is closed, which ends a command that writes on, so an
/// answer someone else sizes, as a clipboard's is, is kept to this
/// and held to a few times it as read. One `most` long may be cut,
/// and how a command cut off ended is no word on what it wrote.
pub(crate) fn bounded(
    mut shell: Command,
    within: Duration,
    most: usize,
) -> Result<Output, Unanswered> {
    shell.stdin(Stdio::null());
    shell.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut asked = shell.spawn().map_err(Unanswered::Unrun)?;
    let wrote = read_whole(asked.stdout.take(), most);
    let erred = read_whole(asked.stderr.take(), most);
    let since = Instant::now();
    let status = loop {
        if let Ok(Some(status)) = asked.try_wait() {
            break status;
        }
        if since.elapsed() >= within {
            // One that never answers is ended, so none is left behind.
            let _ = asked.kill();
            let _ = asked.wait();
            return Err(Unanswered::Late);
        }
        thread::sleep(LOOKS);
    };
    // A reader that broke read what it read: the rest is lost with
    // it, as it was to a wait that read once the command had ended.
    Ok(Output {
        status,
        stdout: wrote.join().unwrap_or_default(),
        stderr: erred.join().unwrap_or_default(),
    })
}

/// Reads what a command writes to one of its pipes, on a thread of
/// its own, until the command closes it or `most` bytes are read,
/// and then lets the pipe go, which closes it: nothing for no pipe.
fn read_whole<Pipe: Read + Send + 'static>(
    pipe: Option<Pipe>,
    most: usize,
) -> thread::JoinHandle<Vec<u8>> {
    // A most past what a pipe's reader counts to is none at all.
    let most = u64::try_from(most).unwrap_or(u64::MAX);
    thread::spawn(move || {
        let mut read = Vec::new();
        if let Some(pipe) = pipe {
            let _ = pipe.take(most).read_to_end(&mut read);
        }
        read
    })
}

/// How a join's end is said to the shell, as a shell says any end:
/// its code, or 128 and the signal that killed it. None for one that
/// ended well, which is no join cut.
pub fn cut(ended: ExitStatus) -> Option<i32> {
    let killed = || ended.signal().map(|signal| 128 + signal);
    ended.code().or_else(killed).filter(|how| *how != 0)
}

/// The words after the shell's command that tell it the join of
/// `cell` ended `how`, in the window `named`; none where there is
/// nothing to tell. The node's record of its session says this
/// machine runs it, and the shell offers no join of one of those; or
/// its address hasn't an address's shape, the node's word being
/// another machine's, and the shell's command would read one that
/// opens with a hyphen as its own option. A session the node didn't
/// say is told all the same, since the shell weighs it by the
/// sessions it knows itself. A name that isn't an app id's is said
/// as none, which the shell reads as a window it never named.
fn ended(cell: &Cell, session: Option<&Value>, how: i32, named: &str) -> Option<[String; 7]> {
    let lettered = |word: &str| word.bytes().all(|byte| byte.is_ascii_alphanumeric());
    let address = Some(cell.address.as_str()).filter(|address| !address.is_empty());
    let address = address.filter(|address| lettered(address))?;
    if session.is_some_and(|session| !elsewhere(session)) {
        return None;
    }
    let an_id = |named: &&str| {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._".contains(&byte);
        named
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(plain))
    };
    let named = Some(named).filter(an_id).unwrap_or_default();
    let how = how.to_string();
    Some(["ipc", "call", "sessions", "joinEnded", address, &how, named].map(str::to_owned))
}

/// What the shell made of being told a join ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// It heard, and weighs the end itself.
    Heard,
    /// It knew no session there, as one just started knows none yet.
    Unknown,
    /// It wasn't there to hear.
    Away,
    /// It hadn't answered in time, and may yet hear.
    Stalled,
    /// Its command didn't run: this machine has no such shell.
    Absent,
}

/// Tells the shell that `shell` runs those words, which has `within`
/// to answer.
fn made(mut shell: Command, words: &[String; 7], within: Duration) -> Made {
    shell.args(words);
    match answered(shell, within) {
        Err(Unanswered::Unrun(_)) => Made::Absent,
        Err(Unanswered::Late) => Made::Stalled,
        Ok(said) if !said.status.success() => Made::Away,
        Ok(said) if String::from_utf8_lossy(&said.stdout).trim() == "unknown" => Made::Unknown,
        Ok(_) => Made::Heard,
    }
}

/// Tells once, and once more after `pause` where the shell wasn't
/// there or knew no session. One that stalled isn't told again: the
/// first telling may yet be heard, and a second would say one cut
/// twice. Nor is one whose command didn't run, which won't then.
fn twice(mut tell: impl FnMut() -> Made, pause: Duration) -> Made {
    let first = tell();
    if !matches!(first, Made::Unknown | Made::Away) {
        return first;
    }
    thread::sleep(pause);
    tell()
}

/// Tells the shell that the join of `cell` ended `how` by itself, in
/// the window whose app id is `named`, `session` being its session's
/// record as the node holds it now. The shell has 5 s to answer each
/// time it is told, and nothing is made here of what it answers: the
/// window's end is said as it would be untold.
pub fn join_ended(cell: &Cell, session: Option<&Value>, how: i32, named: &str) {
    if let Some(words) = ended(cell, session, how, named) {
        twice(|| made(Command::new(SHELL), &words, ANSWERS), AGAIN);
    }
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
pub(crate) mod tests {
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
            folder: "/home/kestrel/work/trees/gate-1".to_owned(),
            fence: None,
        }
    }

    /// A session's record as the node says one here in the gate's
    /// folder, under the fence named.
    fn under(fence: &Value) -> Value {
        json!({"here": true,
            "presence": {"cwd": "/home/kestrel/work/trees/gate-1", "fence": fence}})
    }

    /// A shell standing in for a command the portal runs: it reads
    /// the words handed to it as its own, the first as `$0`.
    pub(crate) fn stand_in(script: &str) -> Command {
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
                {"id": "0d6c", "cwd": "/home/kestrel/work/trees/gate-1", "window": false},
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

    /// The words that tell the shell a join at `address` ended `how`
    /// in the window `named`.
    fn door(address: &str, how: &str, named: &str) -> [String; 7] {
        ["ipc", "call", "sessions", "joinEnded", address, how, named].map(str::to_owned)
    }

    /// A session's record as the node says one a room runs.
    fn in_a_room() -> Value {
        json!({"here": false, "machine": "kestrel"})
    }

    #[test]
    fn an_end_is_said_by_its_code_or_128_and_its_signal_and_a_good_one_not_at_all() {
        let ended = |script: &str| stand_in(script).status().expect("a shell runs");
        assert_eq!(cut(ended("exit 0")), None, "a good end is no join cut");
        assert_eq!(cut(ended("exit 255")), Some(255));
        assert_eq!(cut(ended("exit 3")), Some(3));
        assert_eq!(cut(ended("kill -TERM $$")), Some(143));
        assert_eq!(cut(ended("kill -KILL $$")), Some(137));
    }

    #[test]
    fn a_join_s_end_is_told_by_its_cell_s_address_how_it_ended_and_its_window_s_name() {
        let room = in_a_room();
        let named = "pi-session.00010300097";
        assert_eq!(
            ended(&cell("0d6c"), Some(&room), 143, named),
            Some(door("GATE01", "143", named))
        );
        // A session the node didn't say is told all the same: the
        // shell weighs it by the sessions it knows.
        assert_eq!(
            ended(&cell("0d6c"), None, 255, named),
            Some(door("GATE01", "255", named))
        );
        // A name that isn't an app id's is said as none, so no word
        // opens with a hyphen the shell's command would take for its
        // own.
        for odd in [
            "",
            "--help",
            "-v",
            "a--b",
            "kitty-",
            "two words",
            "a;b",
            "a/b",
        ] {
            assert_eq!(
                ended(&cell("0d6c"), Some(&room), 143, odd),
                Some(door("GATE01", "143", "")),
                "a window named {odd:?} was said by that name"
            );
        }
    }

    #[test]
    fn nothing_is_told_of_a_cell_this_machine_runs_or_one_whose_address_has_no_such_shape() {
        // One that doesn't say where is read as one here.
        for here in [under(&json!("none")), json!({}), json!({"here": "no"})] {
            assert_eq!(
                ended(&cell("0d6c"), Some(&here), 143, ""),
                None,
                "the end of a join to a session said as {here} was told"
            );
        }
        for odd in ["", "--help", "GATE 01", "GATE01\n", "gate/01", "g\u{e2}te"] {
            let shaped = Cell {
                address: odd.to_owned(),
                ..cell("0d6c")
            };
            assert_eq!(
                ended(&shaped, Some(&in_a_room()), 143, ""),
                None,
                "a cell addressed {odd:?} was told of"
            );
        }
    }

    #[test]
    fn the_shell_is_told_those_words_and_what_it_made_of_them_is_read_from_how_it_answers() {
        let words = door("GATE01", "143", "pi-session.0");
        let brief = Duration::from_secs(20);
        // What it is told reaches it word for word, the first as
        // `$0`: it answers only where they are the door's own.
        let reads = "[ \"$0 $1 $2 $3 $4 $5 $6 $#\" = \
            'ipc call sessions joinEnded GATE01 143 pi-session.0 6' ] && echo heard";
        assert_eq!(made(stand_in(reads), &words, brief), Made::Heard);
        let other = door("MIRROR", "143", "pi-session.0");
        assert_eq!(made(stand_in(reads), &other, brief), Made::Away);
        assert_eq!(made(stand_in("echo unknown"), &words, brief), Made::Unknown);
        // A shell not running is its command failing, whatever it
        // wrote as it did.
        let away = "echo unknown; echo No running instances >&2; exit 1";
        assert_eq!(made(stand_in(away), &words, brief), Made::Away);
        let absent = Command::new("no-such-program-as-this");
        assert_eq!(made(absent, &words, brief), Made::Absent);
        // One that never answers is waited on no longer than it has.
        let never = Duration::from_secs(30);
        let started = Timed::start().short_of(never);
        let moment = Duration::from_millis(60);
        assert_eq!(
            made(stand_in("exec sleep 30"), &words, moment),
            Made::Stalled
        );
        let soon = Duration::from_secs(5);
        assert!(
            started.within(soon),
            "a shell that never answered was waited on: it {}",
            started.said(soon)
        );
        // And it is ended, so none is left behind to do later what
        // it was given up on for.
        let left = format!("portal-shell-left-behind-{}", std::process::id());
        let left = std::env::temp_dir().join(left);
        let late = format!("sleep 0.3; : > '{}'", left.display());
        assert_eq!(made(stand_in(&late), &words, moment), Made::Stalled);
        thread::sleep(Duration::from_millis(900));
        let stayed = left.exists();
        let _ = std::fs::remove_file(&left);
        assert!(!stayed, "a shell given up on was left running");
    }

    #[test]
    fn a_shell_away_or_that_knew_no_session_is_told_once_more_after_a_pause_and_no_other_is() {
        for (first, times) in [
            (Made::Heard, 1),
            (Made::Stalled, 1),
            (Made::Absent, 1),
            (Made::Unknown, 2),
            (Made::Away, 2),
        ] {
            let mut told = 0;
            let tell = || {
                told += 1;
                if told == 1 { first } else { Made::Heard }
            };
            let last = twice(tell, Duration::ZERO);
            let wanted = if times == 2 { Made::Heard } else { first };
            assert_eq!((told, last), (times, wanted), "told first {first:?}");
        }
        // The second telling waits out the pause, in which a shell
        // just started is told the node's sessions.
        let pause = Duration::from_millis(80);
        let since = Instant::now();
        twice(|| Made::Away, pause);
        assert!(
            since.elapsed() >= pause,
            "it was told again {:?} after the first",
            since.elapsed()
        );
        let never = Duration::from_secs(30);
        let started = Timed::start().short_of(never);
        twice(|| Made::Heard, never);
        let soon = Duration::from_secs(5);
        assert!(
            started.within(soon),
            "a shell that heard was waited on: it {}",
            started.said(soon)
        );
    }

    #[test]
    fn a_command_that_writes_more_than_a_pipe_holds_is_read_whole_in_its_time() {
        // Three hundred thousand letters each way, as home's node
        // lists its places in more than seven hundred thousand: a
        // pipe holds some sixty-four thousand, and the command ends
        // only once all it wrote is read.
        let much = "head -c 300000 /dev/zero | tr '\\0'";
        let long = format!("{much} x; {much} y >&2");
        let never = Duration::from_secs(20);
        let Ok(said) = answered(stand_in(&long), never) else {
            panic!("a long answer wasn't read: the command was ended as late");
        };
        assert!(said.status.success(), "it ended {:?}", said.status);
        let (wrote, erred) = (said.stdout, said.stderr);
        assert_eq!((wrote.len(), erred.len()), (300_000, 300_000), "cut short");
        let whole = wrote.iter().all(|x| *x == b'x') && erred.iter().all(|y| *y == b'y');
        assert!(whole, "what it wrote to one pipe was read from the other");
        // One that writes as much and never ends is ended in its
        // time all the same, its readers left to end with it.
        let hung = format!("{long}; sleep 30");
        let started = Timed::start().short_of(never);
        let late = answered(stand_in(&hung), Duration::from_millis(300));
        assert!(matches!(late, Err(Unanswered::Late)), "it answered");
        let soon = Duration::from_secs(10);
        assert!(
            started.within(soon),
            "a command ended as late was waited on: it {}",
            started.said(soon)
        );
    }

    #[test]
    fn a_command_read_to_a_most_is_read_no_further_and_is_ended_by_its_closed_pipe() {
        // One that would write for ever, to each pipe: it is read a
        // thousand bytes of each and no more, and ends in its time
        // since nothing reads it on, not as one given up on as late.
        let endless = "yes y >&2 & exec yes x";
        let never = Duration::from_secs(20);
        let started = Timed::start().short_of(never);
        let Ok(said) = bounded(stand_in(endless), never, 1_000) else {
            panic!("a command read to its most was waited on as one that never ends");
        };
        let soon = Duration::from_secs(10);
        assert!(
            started.within(soon),
            "a command read to its most was waited on: it {}",
            started.said(soon)
        );
        let read = (said.stdout.len(), said.stderr.len());
        assert_eq!(read, (1_000, 1_000), "more or less was read than the most");
        assert!(!said.status.success(), "a command cut off ended well");
        // A short answer is read whole, and ends as it ends.
        let Ok(short) = bounded(stand_in("printf abc"), never, 1_000) else {
            panic!("a short answer wasn't read");
        };
        assert_eq!(short.stdout, b"abc", "a short answer was cut");
        assert!(short.status.success(), "it ended {:?}", short.status);
    }
}
