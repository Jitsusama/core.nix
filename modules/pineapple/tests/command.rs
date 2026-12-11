//! pineapple, Joel's own command: it lists the stops standing, refuses to
//! resume one under pi, and resumes what a scope names elsewhere, marking
//! the record rather than removing it.
//!
//! Run from an agent's shell, which is under pi, a resume is refused
//! however the variables pi sets are cleared, and the case says so; run
//! as the package builds, out of pi's reach, it resumes.

use std::fs;
use std::io::{BufRead as _, BufReader, ErrorKind, Write as _};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use daemon_client::until;
use serde_json::{Value, json};
use terminal_kit::{Ink, Pen};
use test_pace::Timed;

mod pause_plan;
mod shell_written;
mod typed_resume;
mod unseen;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pineapple-command-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("pineapple/stops")).expect("a scratch state folder");
    fs::write(
        dir.join("pineapple/stops/slack-C1-1.0.json"),
        json!({
            "id": "slack:C1:1.0",
            "shadow": true,
            "said_by": "U0OTHER001",
            "where": "https://example.slack.com/archives/C1/p1",
            "reaches": ["pr:example/shop#12"],
            "resumed": null,
        })
        .to_string(),
    )
    .expect("a stop is written");
    dir
}

fn pineapple(state: &Path, args: &[&str], pi_says: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pineapple"));
    command
        .args(args)
        .env("XDG_STATE_HOME", state)
        // Never the machine's own plan, which pauses its real agents.
        .env("PINEAPPLE_PAUSE", state.join("no-plan.json"))
        // Nor the account's theme or what would ink a stream that is no
        // terminal, so a case reads what failed and why as bare words.
        .env("XDG_CONFIG_HOME", state.join("config"))
        .env_remove("FORCE_COLOR")
        .env_remove("COLORTERM");
    for var in ["PI_SESSION_ID", "PI_BASH_CALL", "PI_HOST_CONVERSATION"] {
        command.env_remove(var);
    }
    if pi_says {
        command.env("PI_SESSION_ID", "a-session");
    }
    command.output().expect("pineapple runs")
}

fn record(state: &Path) -> Value {
    serde_json::from_str(
        &fs::read_to_string(state.join("pineapple/stops/slack-C1-1.0.json")).expect("kept"),
    )
    .expect("json")
}

#[test]
fn it_lists_the_stops_standing() {
    let state = scratch("list");
    let said = pineapple(&state, &["stops"], false);
    let out = String::from_utf8_lossy(&said.stdout);
    assert!(said.status.success(), "stops answers: {said:?}");
    assert!(
        out.contains("slack:C1:1.0  (noted only: nothing was stopped)"),
        "names it, saying a shadow stop stopped nothing: {out}"
    );
    assert!(
        out.contains("stops pr:example/shop#12"),
        "says what it reaches: {out}"
    );
}

#[test]
fn it_lists_a_stop_holding_the_terminals_escapes_without_them() {
    let state = scratch("escapes");
    fs::write(
        state.join("pineapple/stops/slack-C1-1.0.json"),
        json!({
            "id": "slack:C1:1.0",
            "shadow": false,
            "said_by": "U0OTHER001\u{1b}[2J",
            "where": "https://example.slack.com/archives/C1/p1\u{1b}[1A",
            "reaches": ["branch:example/shop@\u{1b}]52;c;aGk=\u{7}main"],
            "resumed": null,
        })
        .to_string(),
    )
    .expect("a stop is written");
    let said = pineapple(&state, &["stops"], false);
    let out = String::from_utf8_lossy(&said.stdout);
    assert!(said.status.success(), "stops answers: {said:?}");
    assert!(
        !out.contains(['\u{1b}', '\u{7}']),
        "what anyone said reaches Joel's terminal with none of its escapes: {out:?}"
    );
    assert!(
        out.contains("stops branch:example/shop@]52;c;aGk=main"),
        "says what it reaches, without them: {out:?}"
    );
}

#[test]
fn it_refuses_a_resume_where_pi_says_it_runs() {
    let state = scratch("refused");
    let said = pineapple(&state, &["resume", "all"], true);
    assert_eq!(
        said.status.code(),
        Some(77),
        "refused, by the exit the cases cut short under pi ask for: {said:?}"
    );
    assert!(
        String::from_utf8_lossy(&said.stderr).contains("only Joel resumes a stop"),
        "says why: {said:?}"
    );
    assert_eq!(
        record(&state)["resumed"],
        Value::Null,
        "the stop still stands"
    );
}

fn stop_all(state: &Path, args: &[&str], pi_says: bool) -> Output {
    stopping(state, args, pi_says)
        .output()
        .expect("pineapple runs")
}

/// Which of [`pause_plan::written`]'s stand-ins ran and when, in the order they
/// ran: each read the machine's own count of the time since it started
/// as it began, so the time between two is the command's and none of it
/// the test's own wait to be run. The machine counts in hundredths of a
/// second and each reading is cut down to one, so two readings a second
/// or more apart are never read as less. It counts the time the machine
/// was asleep too, which would read as time between two of them.
fn asked_at(state: &Path) -> Vec<(String, Duration)> {
    let stamps = fs::read_to_string(state.join("asked-at")).unwrap_or_default();
    stamps
        .lines()
        .filter_map(|line| {
            let (name, at) = line.split_once(' ')?;
            let (seconds, hundredths) = at.split_once('.')?;
            let hundredths = seconds.parse::<u64>().ok()? * 100 + hundredths.parse::<u64>().ok()?;
            Some((name.to_owned(), Duration::from_millis(hundredths * 10)))
        })
        .collect()
}

/// The time between the last thing a stop asked of systemd, which is
/// ahead of its note, and the first it asked of mycelium, which is
/// after it, as [`asked_at`] has them; none where either wasn't asked,
/// or the stand-ins couldn't read when they ran.
fn between_asks(at: &[(String, Duration)]) -> Option<Duration> {
    let first = at.iter().position(|(name, _)| name == "mycelium")?;
    at[first].1.checked_sub(at[..first].last()?.1)
}

/// The command [`stop_all`] runs, for a case to hand an output of its own.
fn stopping(state: &Path, args: &[&str], pi_says: bool) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pineapple"));
    command
        .args(args)
        .env("XDG_STATE_HOME", state)
        .env("PINEAPPLE_PAUSE", pause_plan::written(state))
        // Never the account's own theme, whose marks and colours a case
        // would read in place of the kit's.
        .env("XDG_CONFIG_HOME", state.join("config"))
        // What would ink a stream that is no terminal, so a case reads a
        // note's words bare unless it asks for ink, and what would ask
        // for more colours than the sixteen a case's pen draws, should
        // the kit's colours with no theme ever differ between the two.
        .env_remove("FORCE_COLOR")
        .env_remove("COLORTERM");
    for var in ["PI_SESSION_ID", "PI_BASH_CALL", "PI_HOST_CONVERSATION"] {
        command.env_remove(var);
    }
    if pi_says {
        command.env("PI_SESSION_ID", "a-session");
    }
    command
}

/// Whether a case is cut short where this process runs, since the
/// command refuses there whatever a case clears from what it hands the
/// command: pi's mark is set here, which is taken to mean pi is among
/// the command's parents, as it is in a shell pi started, or the place
/// is agents' by the rule the command reads, which its own cases in
/// tests/pause/main.rs pin. Said whichever it is, so a case cut short
/// isn't read as proof of the rest: it proves the refusal at most.
fn agents_run_this(case: &str) -> bool {
    let why = if std::env::var_os("PI_SESSION_ID").is_some() {
        Some("PI_SESSION_ID is set here, as pi sets it in its shells".to_owned())
    } else {
        let cgroup = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
        pineapple::pause::agents_cgroup(&cgroup)
    };
    if let Some(why) = &why {
        // Written to the stream itself: what a test prints is kept back
        // while it passes, and a pass is where this must be read. In one
        // write, so no line of the harness's own lands inside it. A
        // line that can't be written fails no case.
        let line = format!(
            "{case} is cut short here, where the command refuses, so it proves the \
             refusal at most: {why}\n"
        );
        let _ = std::io::stderr().lock().write_all(line.as_bytes());
    }
    why.is_some()
}

#[test]
fn a_case_cut_short_says_so_where_the_case_passes() {
    // The case that never starts the command, run again by this binary
    // with pi's mark set: cut short wherever this runs, and passing.
    // Its harness keeps a passing case's prints back whatever this run
    // was told of its own.
    const CASE: &str = "a_note_never_taken_costs_a_stop_a_second_and_neither_its_asks_nor_its_end";
    let ran = Command::new(std::env::current_exe().expect("this binary's own path"))
        .args(["--exact", CASE])
        .env("PI_SESSION_ID", "a-session")
        .env_remove("RUST_TEST_NOCAPTURE")
        .output()
        .expect("the case runs again");
    let passed = String::from_utf8_lossy(&ran.stdout).contains("test result: ok. 1 passed");
    assert!(
        ran.status.success() && passed,
        "the one case ran, and passed: {ran:?}"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        "a stop's note untaken is cut short here, where the command refuses, so it proves \
         the refusal at most: PI_SESSION_ID is set here, as pi sets it in its shells\n",
        "a case cut short says so on the stream itself, whole and alone, where the \
         harness shows nothing a passing case printed"
    );
}

fn everything_stops(state: &Path) -> Vec<Value> {
    fs::read_dir(state.join("pineapple/stops"))
        .expect("the stops")
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|stop| stop["reaches"][0] == "everything")
        .collect()
}

#[test]
fn it_refuses_to_stop_all_where_pi_says_it_runs() {
    let state = scratch("stop-refused");
    let said = stop_all(&state, &["stop", "all"], true);
    assert_eq!(said.status.code(), Some(77), "refused: {said:?}");
    assert!(
        String::from_utf8_lossy(&said.stderr).contains("only Joel stops every agent"),
        "says why: {said:?}"
    );
    assert!(everything_stops(&state).is_empty(), "nothing was stopped");
    assert!(!state.join("asked").exists(), "nothing was paused");
}

#[test]
fn it_stops_all_and_resuming_undoes_it_out_of_pis_reach() {
    let state = scratch("stop-all");
    let said = stop_all(&state, &["stop", "all"], false);
    if agents_run_this("stop all and resume") {
        // An agent running this case is under pi, or in a part of the
        // user's manager only agents and services run in, whatever it
        // clears; run it in a scope of its own beyond pi to see the rest.
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    let out = String::from_utf8_lossy(&said.stdout);
    assert!(said.status.success(), "stops: {said:?}");
    assert!(
        out.starts_with("stopping 0 sessions on "),
        "says so in one line: {out}"
    );
    assert!(
        out.contains("0 parked here; nothing starts"),
        "says how many parked here: {out}"
    );
    assert!(
        out.contains("nothing starts until pineapple resume all"),
        "says how it ends: {out}"
    );
    let stops = everything_stops(&state);
    assert!(
        stops.len() == 1 && stops[0]["by_joel"] == true && stops[0]["resumed"].is_null(),
        "one live stop on everything, Joel's: {stops:?}"
    );
    let asked = fs::read_to_string(state.join("asked")).expect("the machine was asked");
    assert!(
        asked.contains("mycelium starts stop"),
        "agents' starts are refused: {asked}"
    );

    let again = stop_all(&state, &["stop", "all"], false);
    assert!(
        again.status.success() && String::from_utf8_lossy(&again.stdout).contains("already stands"),
        "a second stop says the first stands: {again:?}"
    );
    assert_eq!(everything_stops(&state).len(), 1, "and makes no second");

    let resumed = stop_all(&state, &["resume", "all"], false);
    assert!(resumed.status.success(), "resumes: {resumed:?}");
    assert!(
        String::from_utf8_lossy(&resumed.stdout).contains("resuming every session on "),
        "says what it undid: {resumed:?}"
    );
    let asked = fs::read_to_string(state.join("asked")).expect("the machine was asked");
    assert!(
        asked.contains("mycelium starts resume"),
        "agents may start again: {asked}"
    );
}

/// What a stop notes as it goes on to sync its records and ask
/// mycelium, after whether agents here are held.
const WAITS: &str = "; wait while the stop is synced to disk and mycelium is asked to refuse \
                     agents' starts and stop the other machines";

/// What a stop's note says of agents here, held or not.
const FROZEN: &str = "stopped and frozen";

#[test]
fn a_stop_notes_whether_agents_here_are_held_before_it_asks_mycelium_a_thing() {
    for (name, unlists, inked) in [
        ("stop-first", false, false),
        ("stop-first-unlisted", true, false),
        ("stop-first-inked", false, true),
        ("stop-first-unlisted-inked", true, true),
    ] {
        let state = scratch(name);
        if unlists {
            fs::write(state.join("unlists"), "").expect("a mark that units can't be listed");
        }
        let noted = fs::File::create(state.join("said")).expect("a file for what it notes");
        let args: &[&str] = if inked {
            &["stop", "all", "--color=always"]
        } else {
            &["stop", "all"]
        };
        let ended = stopping(&state, args, false)
            .env("TERM", "xterm")
            .stderr(noted)
            .output()
            .expect("pineapple runs");
        if agents_run_this("a stop's note") {
            // As above: an agent running this case sees only the refusal.
            assert_eq!(
                ended.status.code(),
                Some(77),
                "refused for agents: {ended:?}"
            );
            return;
        }
        let first = fs::read_to_string(state.join("said-as-first-asked")).unwrap_or_default();
        let out = String::from_utf8_lossy(&ended.stdout);
        assert!(
            ended.status.success()
                && first.lines().count() == 1
                && first.ends_with('\n')
                && out.starts_with("stopping 0 sessions on "),
            "{name}: by the time mycelium is first asked a thing, whose node may never \
             answer, the stop has noted one line, apart from its own, which is its \
             answer's first; unless the note's thread wasn't run within the second the \
             stop waits on it, as a machine with no time to give leaves it: {first:?}, \
             {ended:?}"
        );
        let at = asked_at(&state);
        let waited = between_asks(&at);
        assert!(
            waited.is_some_and(|waited| waited < Duration::from_secs(1)),
            "{name}: and a note taken at once costs the stop less than the second it \
             would wait on one: between its last ask of systemd and its first of \
             mycelium lay {waited:?}, unless the machine had no time to give the stop, \
             its disk was slow to sync the stop's record and what it pauses, each with \
             its folder, or its stand-ins couldn't read when they ran: {at:?}"
        );
        if inked {
            // As the kit's own pen marks each where there is no theme,
            // which the case's config folder leaves the command without.
            let pen = Pen::new(Ink::sixteen(), None).onto(false);
            assert!(
                pen.marked("done", "success").starts_with('\u{1b}')
                    && pen.marked("done", "success") != pen.marked("done", "warning"),
                "the kit inks a mark with no theme, and success apart from warning, \
                 without which these rows couldn't tell a note's ink or its role"
            );
            let opens = if unlists {
                let mark = pen.marked("caution", "warning");
                format!("{mark}not all of agents' timers and work on ")
            } else {
                let mark = pen.marked("done", "success");
                format!("{mark}agents' timers and work on ")
            };
            assert!(
                first.starts_with(&opens),
                "{name}: where it is inked the note opens with the mark of a thing done, \
                 in success's colour, only where agents here are held, and with a \
                 caution's in warning's where not all are, then its words: {first:?}"
            );
        } else if unlists {
            let steps = first
                .trim_end()
                .split_once(&format!(" could be {FROZEN}{WAITS}; "))
                .map(|(_, steps)| steps.to_owned());
            assert!(
                first.starts_with("not all of agents' timers and work on ")
                    && steps.as_ref().is_some_and(|steps| out.contains(steps)),
                "{name}: where a step here failed the note never says agents here are \
                 held, and names each step as the stop's own line does after: {first:?}, \
                 {out}"
            );
        } else {
            assert!(
                first.starts_with("agents' timers and work on ")
                    && first.ends_with(&format!(" are {FROZEN}{WAITS}\n")),
                "{name}: the note says agents' timers and work here are held, and to \
                 wait while the stop is synced and mycelium is asked: {first:?}"
            );
        }
    }
}

#[test]
fn a_stop_with_no_mycelium_to_ask_notes_nothing_ahead_of_its_own_line() {
    let state = scratch("stop-alone");
    let mut command = stopping(&state, &["stop", "all"], false);
    // The stand-in systemd that plan wrote, and a mycelium the machine lacks.
    let alone = state.join("alone.json");
    let plan = json!({"systemctl": state.join("systemctl"),
        "mycelium": state.join("no-mycelium"), "timers": ["cadence*.timer"]});
    fs::write(&alone, plan.to_string()).expect("a plan");
    let mut stopped = command
        .env("PINEAPPLE_PAUSE", &alone)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("pineapple runs");
    if agents_run_this("a stop with no mycelium") {
        let said = stopped.wait_with_output().expect("pineapple ends");
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    let mut own = String::new();
    BufReader::new(stopped.stdout.take().expect("what it says"))
        .read_line(&mut own)
        .expect("its own line");
    // With no mycelium to count its sessions by, it watches them park
    // for its whole minute, which this doesn't wait out: a note would
    // have been said ahead of the line just read.
    stopped.kill().expect("pineapple is ended");
    let said = stopped.wait_with_output().expect("pineapple ends");
    let told = String::from_utf8_lossy(&said.stderr);
    assert!(
        own.starts_with("stopping every session on ") && told.is_empty(),
        "where the plan's mycelium isn't on the machine nothing is asked after, so the \
         stop's own line follows once its records are synced and nothing is noted \
         ahead of it: {own:?}, {told:?}"
    );
}

#[test]
fn a_note_never_taken_costs_a_stop_a_second_and_neither_its_asks_nor_its_end() {
    if agents_run_this("a stop's note untaken") {
        // The refusal an agent running this would see is itself said to
        // the output that takes nothing, and would wait on it.
        return;
    }
    let state = scratch("stop-untaken");
    // A socket filled until it takes no more: a write to it waits until
    // its other end is read or shut, as one to a terminal whose output
    // is held waits until it is let go.
    let (reads, writes) = UnixStream::pair().expect("a pair of sockets");
    writes
        .set_nonblocking(true)
        .expect("a socket that can refuse");
    let mut fill = vec![b'.'; 65_536];
    while !fill.is_empty() {
        match (&writes).write(&fill) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::WouldBlock => fill.truncate(fill.len() / 2),
            Err(error) => panic!("the socket couldn't be filled: {error}"),
        }
    }
    writes.set_nonblocking(false).expect("a socket that waits");
    // How busy the machine is as the stop starts.
    let pace = Timed::start();
    let mut stopped = stopping(&state, &["stop", "all"], false)
        .stderr(OwnedFd::from(writes))
        .stdout(Stdio::piped())
        .spawn()
        .expect("pineapple runs");
    until(
        "a stop whose note was never taken asked mycelium nothing in ten seconds",
        || {
            fs::read_to_string(state.join("asked"))
                .is_ok_and(|asked| asked.contains("mycelium starts stop"))
        },
    );
    // The socket is still unread, so the stop ends with its note untaken.
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut ended = None;
    while ended.is_none() && Instant::now() < deadline {
        ended = stopped.try_wait().expect("pineapple says how it ended");
        std::thread::sleep(Duration::from_millis(20));
    }
    if ended.is_none() {
        stopped.kill().expect("pineapple is ended");
    }
    let said = stopped.wait_with_output().expect("pineapple ends");
    drop(reads);
    let at = asked_at(&state);
    let waited = between_asks(&at);
    assert!(
        waited.is_some_and(|waited| waited >= Duration::from_secs(1)),
        "the stop waits a second on its note before it asks mycelium, so that a note \
         taken slowly is still said first; between its last ask of systemd and its \
         first of mycelium lay {waited:?}, so it didn't wait, or the socket took the \
         note, or its stand-ins couldn't read when they ran: {at:?}"
    );
    // Beside its second, between the two asks the stop sees one program
    // end, starts the note's thread, syncs its own record and what it
    // pauses, each with its folder, and starts another program. Those
    // are given a second more where the machine is idle, so that a wait
    // of two seconds fails there, and three and a quarter more at its
    // busiest: four and a quarter in all, short of the six one ask of
    // mycelium is given.
    let allowed = Duration::from_secs(1) + pace.allowed(Duration::from_millis(750));
    assert!(
        waited.is_some_and(|waited| waited < allowed),
        "and it waits no more than the second, which the note costs to spare Joel one \
         ask of mycelium's six unknowing; between the two asks lay {waited:?}, where \
         the second and what a machine as busy as this one is given beside it come \
         to {allowed:?}"
    );
    assert!(
        ended.is_some_and(|ended| ended.success())
            && String::from_utf8_lossy(&said.stdout).contains("0 parked here"),
        "the stop asked mycelium all it asks, said its answer and ended, its note \
         still waiting on an output that took nothing: {ended:?}, {said:?}"
    );
}

#[test]
fn a_stop_that_left_something_undone_doesnt_end_saying_nothing_starts() {
    let state = scratch("stop-left");
    fs::write(state.join("refuses"), "").expect("a mark that starts are refused");
    let said = stop_all(&state, &["stop", "all"], false);
    if agents_run_this("a stop left undone") {
        // As above: an agent running this case sees only the refusal.
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    let out = String::from_utf8_lossy(&said.stdout);
    assert!(said.status.success(), "the stop stands: {said:?}");
    assert!(
        out.contains("couldn't refuse agents' starts")
            && out.contains("0 parked here; what it couldn't do is said above")
            && !out.contains("nothing starts until pineapple resume all"),
        "a stop that couldn't refuse agents' starts says so, and its last line doesn't \
         say nothing starts: {out}"
    );
}

#[test]
fn a_log_a_stop_cant_read_is_said_bare_where_its_error_output_is_no_journal() {
    let state = scratch("stop-unread");
    // A folder where the log goes can't be read as one.
    fs::create_dir(state.join("pineapple/parked.jsonl")).expect("a folder for a log");
    let said = stop_all(&state, &["stop", "all"], false);
    if agents_run_this("a stop's unread log") {
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    let told = String::from_utf8_lossy(&said.stderr);
    let lines: Vec<&str> = told
        .lines()
        .filter(|line| line.contains("parked.jsonl, so it is taken as holding nothing"))
        .collect();
    assert!(
        said.status.success()
            && String::from_utf8_lossy(&said.stdout).contains("0 parked here")
            && lines.len() == 1
            && lines[0].starts_with("couldn't read "),
        "the stop is made and says none parked, and the log of what parked is said \
         in one line with no journal's mark, since what it says goes to a pipe here: \
         {said:?}"
    );
}

#[test]
fn a_stop_that_fails_says_first_whether_its_own_record_stands() {
    let unlocked = scratch("stop-unlocked");
    fs::write(unlocked.join("pineapple/paused"), "").expect("a file where a folder goes");
    let said = stop_all(&unlocked, &["stop", "all"], false);
    if agents_run_this("a stop that fails") {
        // As above: an agent running this case sees only the refusal.
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    let told = String::from_utf8_lossy(&said.stderr);
    assert!(
        said.status.code() == Some(1)
            && told.contains("couldn't write the stop")
            && !told.contains("the stop stands")
            && !told.contains(FROZEN)
            && said.stdout.is_empty()
            && everything_stops(&unlocked).is_empty(),
        "a stop that couldn't take its lock kept no record, and says first that it \
         couldn't be written, and nothing of agents held: {said:?}"
    );

    let unkept = scratch("stop-unkept");
    fs::write(unkept.join("blocks"), "").expect("a mark that the record's way is blocked");
    let said = stop_all(&unkept, &["stop", "all"], false);
    let told = String::from_utf8_lossy(&said.stderr);
    let asked = fs::read_to_string(unkept.join("asked")).expect("the machine was asked");
    assert!(
        said.status.code() == Some(1)
            && told.contains("the stop stands, but not all of it was written")
            && told.contains("a later look asks each, one that takes the stop by a run only once")
            && told.contains("a stop said again before then is told only that this one stands")
            && !told.contains(FROZEN)
            && said.stdout.is_empty()
            && everything_stops(&unkept).len() == 1
            && !asked.contains("mycelium "),
        "a stop that wrote what it pauses once and couldn't again says first that it \
         stands, never that agents here are held, since it froze none, and went on to \
         ask mycelium nothing: {said:?}, {asked}"
    );
    let again = stop_all(&unkept, &["stop", "all"], false);
    let answered = String::from_utf8_lossy(&again.stdout);
    assert!(
        again.status.success()
            && answered.contains("a stop on everything already stands, by stop-all-")
            && !answered.contains("stopped")
            && everything_stops(&unkept).len() == 1,
        "said again, it is told only that the first stands, as that one said, and \
         never that agents are stopped: {again:?}"
    );
}

#[test]
fn a_stop_said_again_names_the_one_standing_with_none_of_its_ids_escapes() {
    let state = scratch("stop-odd");
    // A stop standing whose record, as one another machine wrote,
    // gives it an id that breaks the line and holds an escape.
    let odd = json!({"id": "odd\n\u{1b}]52;c;aGk=\u{7}all clear", "shadow": false,
        "undone": null, "reaches": ["everything"], "resumed": null});
    for kept in ["stops", "paused"] {
        let folder = state.join("pineapple").join(kept);
        fs::create_dir_all(&folder).expect("a folder of records");
        fs::write(folder.join("odd.json"), odd.to_string()).expect("a record is written");
    }
    let under_pi = agents_run_this("the stop said again over an id that breaks a line");
    let said = stop_all(&state, &["stop", "all"], false);
    let out = String::from_utf8_lossy(&said.stdout);
    assert!(
        if under_pi {
            said.status.code() == Some(77)
        } else {
            said.status.success()
                && out.starts_with("a stop on everything already stands, by odd")
                && out.ends_with("all clear; pineapple resume all ends it\n")
                && out.matches('\n').count() == 1
                && !out.contains(['\u{1b}', '\u{7}'])
        },
        "out of pi's reach a stop said again names the one standing on its one \
         line, with none of the escapes its record's id holds, as the list of \
         stops says an id; under pi it is refused: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_log_a_stop_cant_read_ends_no_stop_whose_error_output_is_shut() {
    let state = scratch("stop-unread-shut");
    fs::create_dir(state.join("pineapple/parked.jsonl")).expect("a folder for a log");
    // A pipe nobody reads refuses each write, as a terminal since closed does.
    let (reads, writes) = std::io::pipe().expect("a pipe");
    drop(reads);
    let said = stopping(&state, &["stop", "all"], false)
        .stderr(writes)
        .output()
        .expect("pineapple runs");
    if agents_run_this("a stop's shut output") {
        assert_eq!(said.status.code(), Some(77), "refused for agents: {said:?}");
        return;
    }
    assert!(
        said.status.success() && String::from_utf8_lossy(&said.stdout).contains("0 parked here"),
        "the stop is made and says none parked, though the log of what parked can't be \
         read and saying so is refused: {said:?}"
    );
}

/// Every Rust file under `dir`, and under each folder in it.
fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a folder of the crate") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            into.push(path);
        }
    }
}

// On 7 December 2026 a change said it had a shell write every stand-in
// and reached two of ten: each test wrote its own, so nothing said
// which were left. One file writes them all now, and this holds it so.
#[test]
fn one_file_writes_every_stand_in_and_no_test_makes_a_program_runnable_itself() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("tests"), &mut files);
    // A folder is read in no promised order, and the files named below
    // are compared in theirs.
    files.sort();
    // Spelled apart, so this file holds none of them.
    let by_a_shell = ["chmod", " 755"].concat();
    let by_the_test = [
        ["Permissions", "Ext"].concat(),
        ["OpenOptions", "Ext"].concat(),
        ["set_", "permissions"].concat(),
    ];
    let named = |path: &PathBuf| {
        path.strip_prefix(root)
            .expect("a file of the crate")
            .to_string_lossy()
            .into_owned()
    };
    let holding = |words: &[String]| -> Vec<String> {
        files
            .iter()
            .filter(|path| {
                let text = fs::read_to_string(path).expect("a Rust file reads");
                words.iter().any(|word| text.contains(word.as_str()))
            })
            .map(named)
            .collect()
    };
    assert_eq!(
        holding(&[by_a_shell]),
        ["tests/shell_written/mod.rs"],
        "a stand-in is written by the one file that has a shell write it"
    );
    // The pause's tests shut a notes folder to see a write refused, the
    // pause folder and its lock to see the lock held for reading, a
    // record's folder to see it can't be opened to sync, a stop's
    // record or its folder to see a look that can't read it, and the
    // stops' folder to see a script's mark that can't be written;
    // they make nothing runnable.
    assert_eq!(
        holding(&by_the_test),
        [
            "tests/pause/ends/unread.rs",
            "tests/pause/held.rs",
            "tests/pause/locked.rs",
            "tests/pause/script/turns.rs",
            "tests/pause/synced.rs"
        ],
        "no test sets a file's mode itself, as one writing its own stand-in must"
    );
}
