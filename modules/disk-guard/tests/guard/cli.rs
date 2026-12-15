//! The command line's scenarios: what each command reads and says, run
//! against a made-up machine's folders.
//!
//! Long because it holds the scenarios of `src/cli.rs`, one file per
//! source module as this folder's README says, and every command's cases
//! share the one `Machine` they run on.

use crate::freezer::{Told, UNIT, manager, once};
use crate::freezer_thaw::OTHER;
use disk_guard::band::Band;
use disk_guard::cli::{Command, Env, help, parse, run, thaw_over};
use disk_guard::units::{Size, Span};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use terminal_kit::{Context, Environment, Exit, Failure, Format, Room, layout};

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}

#[test]
fn the_daemons_are_told_their_config_and_state() {
    assert_eq!(
        parse(&words("user --config /c.json --state /s")).unwrap(),
        Command::User {
            config: Some(PathBuf::from("/c.json")),
            state: Some(PathBuf::from("/s")),
        }
    );
    assert_eq!(
        parse(&words("system")).unwrap(),
        Command::System {
            config: None,
            state: None
        }
    );
}

#[test]
fn the_commands_that_answer_read_their_options() {
    assert_eq!(
        parse(&words("plan --band nearly-full --pretend-free 20GiB")).unwrap(),
        Command::Plan {
            config: None,
            band: Some(Band::NearlyFull),
            pretend_free: Some(Size::Bytes(20 << 30)),
            fresh: false,
        }
    );
    assert_eq!(
        parse(&words("plan --fresh")).unwrap(),
        Command::Plan {
            config: None,
            band: None,
            pretend_free: None,
            fresh: true,
        }
    );
    assert_eq!(
        parse(&words("journal --since 1d")).unwrap(),
        Command::Journal {
            since: Some(Span(Duration::from_hours(24))),
        }
    );
    assert_eq!(parse(&words("status")).unwrap(), Command::Status);
    assert_eq!(
        parse(&[]).unwrap(),
        Command::Status,
        "nothing at all asks for the common read"
    );
    assert_eq!(
        parse(&words("unkeep -- --odd")).unwrap(),
        Command::Unkeep {
            path: PathBuf::from("--odd")
        },
        "after `--` a word is a path, though it begins with a dash"
    );
    assert_eq!(
        parse(&words("check-config /c.json")).unwrap(),
        Command::CheckConfig {
            file: PathBuf::from("/c.json")
        }
    );
    assert_eq!(parse(&words("thaw")).unwrap(), Command::Thaw);
    assert_eq!(
        parse(&words("explain /home/u/src/app/target")).unwrap(),
        Command::Explain {
            path: PathBuf::from("/home/u/src/app/target"),
            config: None
        }
    );
}

/// A stderr a test's dial reads while the command still writes to it.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Shared {
    fn said(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_thaw_says_its_wait_on_stderr_before_its_dial_but_for_json() {
    // A dial may hold for seconds, so the wait is out before it. The
    // launcher's Thaw It reads the whole of stderr as one JSON error, so
    // under JSON nothing but that error may be said there.
    let (wait, end) = ("asking the service manager to thaw", "the thaw failed");
    for (line, waits) in [
        ("thaw", true),
        ("--json thaw", false),
        ("--format jsonl thaw", false),
    ] {
        let mut err = Shared::default();
        let (heard, seen) = (err.clone(), Arc::new(Mutex::new(None)));
        let saw = Arc::clone(&seen);
        let gone = move || -> zbus::Result<zbus::blocking::Connection> {
            *saw.lock().unwrap() = Some(heard.said());
            Err(zbus::Error::Failure("the bus went".to_owned()))
        };
        let context = Context::new(Environment::of([false; 3], &[]), words(line), &[]).unwrap();
        let ended = thaw_over(gone, &context, &mut Vec::new(), &mut err);
        let failure = ended.expect_err("a thaw over a bus gone ended well");
        let exit = failure.exit;
        assert_eq!(exit, Exit::Unavailable, "{line}: not told from refused");
        let what = "the service manager couldn't be asked";
        assert_eq!(failure.what, what, "{line}: not said as unasked");
        let why = failure.why.unwrap_or_default();
        assert!(why.contains("the bus went"), "{line}: not why: {why}");
        let before = seen.lock().unwrap().take().expect("never dialled");
        let said = err.said();
        if waits {
            let early = before.contains(wait);
            assert!(early, "{line}: no wait before its dial: {before:?}");
            assert!(!before.contains(end), "{line}: its end out before its dial");
            let whole = format!("{wait}\n\u{2715} {end}\n");
            assert_eq!(said, whole, "{line}: not its wait, ended as failed");
        } else {
            assert!(said.is_empty(), "{line}: stderr not left to JSON: {said:?}");
        }
    }
}

/// Thaws `units`, each in its freezer state, over the fake manager, the
/// first `refused` of them refused by reply, as `line` asks: what it
/// ended with, then what it said on stdout and on stderr.
fn thaw_these(
    line: &str,
    units: &[(&'static str, &'static str)],
    refused: u32,
) -> (Result<(), Failure>, String, String) {
    thaw_told(line, units, |told| {
        *told.thaws_refused.lock().unwrap() = refused;
    })
}

/// Thaws as `thaw_these` does, the fake manager first told as `tell`
/// says.
fn thaw_told(
    line: &str,
    units: &[(&'static str, &'static str)],
    tell: impl FnOnce(&Told),
) -> (Result<(), Failure>, String, String) {
    let names: Vec<&'static str> = units.iter().map(|(name, _)| *name).collect();
    let (connection, told) = manager(&names);
    for &(unit, state) in units {
        told.units.lock().unwrap().insert(unit.to_owned(), state);
    }
    tell(&told);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let context = Context::new(Environment::of([false; 3], &[]), words(line), &[]).unwrap();
    let ended = thaw_over(once(connection), &context, &mut out, &mut err);
    let out = String::from_utf8(out).unwrap();
    (ended, out, String::from_utf8(err).unwrap())
}

/// Two scopes, both frozen, `UNIT` sorted first.
const BOTH_FROZEN: [(&str, &str); 2] = [(UNIT, "frozen"), (OTHER, "frozen")];

#[test]
fn a_thaw_the_manager_carries_out_says_every_scope_thawed() {
    let (ended, out, err) = thaw_these("thaw", &BOTH_FROZEN, 0);
    ended.expect("a thaw the manager carried out failed");
    let thawed = format!("Thawed {UNIT}.\nThawed {OTHER}.\n");
    assert_eq!(out, thawed, "not every scope thawed said");
    let said = "asking the service manager to thaw\nasked the service manager\n";
    assert_eq!(err, said, "not its wait, ended as done");
    let (ended, out, err) = thaw_these("--json thaw", &BOTH_FROZEN, 0);
    ended.expect("a thaw the manager carried out failed under JSON");
    assert!(err.is_empty(), "stderr not left to JSON: {err:?}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["schema"], "disk-guard.thaw/1", "not a thaw's: {out}");
    let both = serde_json::json!([UNIT, OTHER]);
    assert_eq!(answer["thawed"], both, "not every scope thawed said: {out}");
    let none = serde_json::json!([]);
    assert_eq!(answer["not_frozen"], none, "a scope refused said: {out}");
}

#[test]
fn a_thaw_refused_for_a_scope_no_longer_frozen_ends_well_and_says_the_refusal() {
    // systemd's word on a scope can be wrong, and the refusal is then the
    // only sign a thaw was tried, so it's said as the daemon says it.
    let units = [(UNIT, "running"), (OTHER, "frozen")];
    let (ended, out, err) = thaw_these("thaw", &units, 1);
    ended.expect("a thaw that left nothing frozen failed");
    let mut lines = out.lines();
    let thawed = format!("Thawed {OTHER}.");
    let first = lines.next();
    assert_eq!(first, Some(thawed.as_str()), "not the thawed: {out}");
    let refused = lines.next().unwrap_or_default();
    let lead = format!("{UNIT} isn't frozen, though its thaw was refused: ");
    let said = refused.starts_with(&lead) && refused.contains("not loaded");
    assert!(said, "the refusal not said: {out}");
    assert_eq!(lines.next(), None, "more than was done: {out}");
    let done = "asking the service manager to thaw\nasked the service manager\n";
    assert_eq!(err, done, "not its wait, ended as done");
    let (ended, out, err) = thaw_these("--json thaw", &units, 1);
    ended.expect("a thaw that left nothing frozen failed under JSON");
    assert!(err.is_empty(), "stderr not left to JSON: {err:?}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    let other = serde_json::json!([OTHER]);
    assert_eq!(answer["thawed"], other, "not the thawed: {out}");
    let refused = &answer["not_frozen"][0];
    let refusal = refused["refusal"].as_str().unwrap_or_default();
    let one = answer["not_frozen"].as_array().map(Vec::len) == Some(1);
    let said = one && refused["unit"] == UNIT && refusal.contains("not loaded");
    assert!(said, "the refusal not said: {out}");
}

#[test]
fn a_thaw_the_manager_falls_silent_on_says_what_it_answered_before() {
    // A retry that meets the same silence would never show a refusal
    // answered before it, so the failure carries it, and the exit is
    // the manager's, not a refusal's.
    let (release, held) = mpsc::channel::<()>();
    let (ended, out, err) = thaw_told("thaw", &BOTH_FROZEN, |told| {
        *told.thaws_refused.lock().unwrap() = 1;
        *told.thaw_held.lock().unwrap() = Some(held);
    });
    let failure = ended.expect_err("a thaw left unanswered ended well");
    assert_eq!(failure.exit, Exit::Unavailable, "not the manager's silence");
    let what = "the service manager stopped answering";
    assert_eq!(failure.what, what, "not said as silent");
    let why = failure.why.unwrap_or_default();
    let parts: Vec<&str> = why.split("; ").collect();
    let silence = format!("thawing {OTHER}: ");
    let first = parts[0].starts_with(&silence) && parts[0].contains("timed out");
    assert!(first, "the silence not named first: {why}");
    let refusal = parts.get(1).copied().unwrap_or_default();
    let kept = refusal.starts_with(&format!("{UNIT}: ")) && refusal.contains("not loaded");
    let kept = kept && parts.len() == 2;
    assert!(kept, "the refusal before it not kept: {why}");
    let then = failure.then.as_deref();
    assert_eq!(then, Some("disk-guard thaw"), "not asked again");
    assert!(out.is_empty(), "said as done: {out}");
    let ended = "asking the service manager to thaw\n\u{2715} the thaw failed\n";
    assert_eq!(err, ended, "not its wait, ended as failed");
    drop(release);
}

#[test]
fn a_thaw_the_manager_falls_silent_on_first_fails_and_names_each_scope_unasked() {
    // With nothing answered before the silence, only the silence keeps
    // the thaw from reading as done; each scope after it may be frozen.
    for line in ["thaw", "--json thaw"] {
        let (release, held) = mpsc::channel::<()>();
        let (ended, out, err) = thaw_told(line, &BOTH_FROZEN, |told| {
            *told.thaw_held.lock().unwrap() = Some(held);
        });
        let failure = ended.expect_err("a thaw left unanswered ended well");
        let exit = failure.exit;
        assert_eq!(exit, Exit::Unavailable, "{line}: not the manager's silence");
        let what = "the service manager stopped answering";
        assert_eq!(failure.what, what, "{line}: not said as silent");
        let why = failure.why.unwrap_or_default();
        let parts: Vec<&str> = why.split("; ").collect();
        let silence = format!("thawing {UNIT}: ");
        let first = parts[0].starts_with(&silence);
        assert!(first, "{line}: the silence not named first: {why}");
        let never = format!("not asked {OTHER}");
        let owed = [parts[0], never.as_str()];
        assert_eq!(parts, owed, "{line}: not the scope never asked: {why}");
        assert!(out.is_empty(), "{line}: said as done: {out}");
        let waited = "asking the service manager to thaw\n\u{2715} the thaw failed\n";
        let owed = if line == "thaw" { waited } else { "" };
        assert_eq!(err, owed, "{line}: not its wait, ended as failed");
        drop(release);
    }
}

#[test]
fn a_thaw_refused_for_a_scope_left_frozen_and_one_not_says_both() {
    // Under JSON a failure's why is the only word of a scope refused but
    // not frozen, so it's named there beside the one left frozen, and the
    // count is of every scope asked.
    let units = [(UNIT, "running"), (OTHER, "frozen")];
    let lead = format!("{UNIT} isn't frozen, though its thaw was refused: ");
    for line in ["thaw", "--json thaw"] {
        let (ended, out, _) = thaw_these(line, &units, 2);
        let failure = ended.expect_err("a thaw that left a scope frozen ended well");
        assert_eq!(failure.exit, Exit::Failed, "{line}: not a failed thaw");
        let what = "1 of 2 scopes not thawed";
        assert_eq!(failure.what, what, "{line}: not counted of each asked");
        let why = failure.why.unwrap_or_default();
        let parts: Vec<&str> = why.split("; ").collect();
        let missed = parts[0].starts_with(&format!("{OTHER}: "));
        assert!(missed, "{line}: the scope left frozen not first: {why}");
        let not_frozen = parts.get(1).is_some_and(|part| part.starts_with(&lead));
        let not_frozen = not_frozen && parts.len() == 2;
        assert!(not_frozen, "{line}: the scope not frozen not said: {why}");
        if line == "thaw" {
            let one = out.lines().count() == 1 && out.starts_with(&lead);
            assert!(one, "{line}: not the scope not frozen alone: {out}");
        } else {
            assert!(out.is_empty(), "{line}: stdout not left empty: {out}");
        }
    }
}

#[test]
fn a_lone_scope_refused_but_not_frozen_is_said_and_never_as_nothing_frozen() {
    // The silent drop this guards against: a lone scope refused but not
    // frozen once read "Nothing is frozen.", which only no scope reads.
    let (ended, out, _) = thaw_these("thaw", &[(UNIT, "running")], 1);
    ended.expect("a thaw that left nothing frozen failed");
    let lead = format!("{UNIT} isn't frozen, though its thaw was refused: ");
    let one = out.lines().count() == 1 && out.starts_with(&lead);
    assert!(one, "not the scope not frozen alone: {out}");
    let (ended, out, _) = thaw_these("thaw", &[], 0);
    ended.expect("a thaw of nothing failed");
    assert_eq!(out, "Nothing is frozen.\n", "not said as nothing frozen");
}

/// A stdout that takes nothing, as a closed pipe.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_thaw_whose_lines_cant_be_written_still_fails_with_its_refusals() {
    // The lines a failed thaw writes are a courtesy, so a write's own
    // error never takes the refusals' place.
    let (connection, told) = manager(&[UNIT, OTHER]);
    for (unit, state) in BOTH_FROZEN {
        told.units.lock().unwrap().insert(unit.to_owned(), state);
    }
    *told.thaws_refused.lock().unwrap() = 1;
    let context = Context::new(Environment::of([false; 3], &[]), words("thaw"), &[]).unwrap();
    let ended = thaw_over(once(connection), &context, &mut Closed, &mut Vec::new());
    let failure = ended.expect_err("a thaw refused for a scope ended well");
    assert_eq!(failure.exit, Exit::Failed, "not a failed thaw");
    let what = "1 of 2 scopes not thawed";
    assert_eq!(failure.what, what, "a write's error in the refusals' place");
    let why = failure.why.unwrap_or_default();
    let said = why.starts_with(&format!("{UNIT}: ")) && why.contains("not loaded");
    assert!(said, "the refusal not said: {why}");
}

// A script tells a scope left frozen from a manager away by the exit,
// so thaw's help names both.
#[test]
fn thaw_help_names_each_way_a_thaw_fails() {
    let whole = help();
    let thaw = whole.subs.iter().find(|sub| sub.name == "thaw");
    let exits = thaw.expect("no help for thaw").exits.clone();
    let away = "the service manager isn't answering".to_owned();
    let owed = [
        (Exit::Failed, "a scope wasn't thawed".to_owned()),
        (Exit::Unavailable, away),
    ];
    assert_eq!(exits, owed, "not each way a thaw fails");
}

#[test]
fn a_thaw_refused_for_a_scope_says_which_stay_frozen_and_why() {
    // The manager answered, so a refusal is a thaw that failed, naming
    // each scope still frozen with its refusal, and those thawed, rather
    // than a manager that couldn't be asked.
    let both = [UNIT, OTHER];
    for (asked, refused, what) in [
        (&both[..], 1, "1 of 2 scopes not thawed"),
        (&both[..], 2, "2 of 2 scopes not thawed"),
        (&both[..1], 1, "the scope wasn't thawed"),
    ] {
        let thawed = &asked[refused..];
        let units: Vec<(&str, &str)> = asked.iter().map(|unit| (*unit, "frozen")).collect();
        for json in [false, true] {
            let line = if json { "--json thaw" } else { "thaw" };
            let (ended, out, err) = thaw_these(line, &units, refused.try_into().unwrap());
            let failure = ended.expect_err("a thaw refused for a scope ended well");
            assert_eq!(failure.exit, Exit::Failed, "{line}: not a failed thaw");
            assert_eq!(failure.what, what, "{line}: not said as refused");
            let then = failure.then.as_deref();
            assert_eq!(then, Some("disk-guard thaw"), "{line}: not asked again");
            let why = failure.why.unwrap_or_default();
            let mut parts = why.split("; ");
            for unit in &asked[..refused] {
                let part = parts.next().unwrap_or_default();
                let said = part.starts_with(&format!("{unit}: ")) && part.contains("not loaded");
                assert!(said, "{line}: {unit}'s refusal not said: {why}");
            }
            let rest: Vec<String> = parts.map(str::to_owned).collect();
            let owed: Vec<String> = thawed.iter().map(|unit| format!("thawed {unit}")).collect();
            assert_eq!(rest, owed, "{line}: not the scopes thawed: {why}");
            let lines: Vec<String> = thawed.iter().map(|u| format!("Thawed {u}.\n")).collect();
            let ended = "\u{2715} not every scope was thawed";
            let waited = format!("asking the service manager to thaw\n{ended}\n");
            let (out_owed, err_owed) = if json {
                (String::new(), String::new())
            } else {
                (lines.concat(), waited)
            };
            assert_eq!(out, out_owed, "{line}: not what was thawed");
            assert_eq!(err, err_owed, "{line}: not its wait, ended as failed");
        }
    }
}

#[test]
fn what_wont_parse_says_why() {
    for (line, said) in [
        ("frobnicate", "frobnicate"),
        ("user --colour", "--colour"),
        ("user --config", "--config"),
        ("plan --band bogus", "bogus"),
        ("plan --pretend-free lots", "lots"),
        ("check-config", "check-config"),
        ("plan --fresh --fresh", "--fresh"),
    ] {
        let refused = parse(&words(line)).unwrap_err();
        assert_eq!(refused.exit, Exit::Usage, "{line:?} said {refused:?}");
        let words = format!("{} {}", refused.what, refused.why.unwrap_or_default());
        assert!(words.contains(said), "{line:?} said {words:?}");
    }
}

pub(crate) struct Machine {
    _dir: tempfile::TempDir,
    pub(crate) root: PathBuf,
    pub(crate) env: Env,
}

impl Machine {
    pub(crate) fn new() -> Machine {
        let dir = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let env = Env {
            boot: None,
            config: root.join("config/disk-guard/config.json"),
            state: root.join("state/disk-guard"),
            status: root.join("run/disk-guard/status.json"),
            system_config: root.join("etc/disk-guard/config.json"),
            system_state: root.join("var/lib/disk-guard"),
            system_status: root.join("system/status.json"),
            system_socket: root.join("system/socket"),
            processes: root.join("proc"),
        };
        fs::create_dir_all(&env.state).unwrap();
        fs::create_dir_all(&env.processes).unwrap();
        Machine {
            _dir: dir,
            root,
            env,
        }
    }

    /// Runs a command line as the kit would, into a pipe: its exit, its
    /// answer, and its notes with the failure's words after them.
    pub(crate) fn run(&self, line: &str) -> (i32, String, String) {
        self.run_in(line, Room::Unbounded)
    }

    /// Runs a command line as `run` does, laid out for `room`.
    pub(crate) fn run_in(&self, line: &str, room: Room) -> (i32, String, String) {
        self.run_words(words(line), room)
    }

    /// Runs a command's words as `run_in` runs a line's, one the reader
    /// refuses ending as it would at the kit.
    pub(crate) fn run_words(&self, words: Vec<String>, room: Room) -> (i32, String, String) {
        let (ended, out, mut err) = self.ended(words, room);
        let code = match ended {
            Ok(()) => 0,
            Err(failure) => {
                let why = failure.why.unwrap_or_default();
                err = format!("{err}{}: {why}\n", failure.what);
                i32::from(failure.exit.code())
            }
        };
        (code, out, err)
    }

    /// How a command's words ended, with its answer and its notes: a
    /// failure whole, so a case reads what it says to try.
    pub(crate) fn ended(&self, words: Vec<String>, room: Room) -> (Ended, String, String) {
        self.ended_at([false; 3], words, room)
    }

    /// How a command's words ended as `ended` says, where these of
    /// its three streams are `terminals`.
    pub(crate) fn ended_at(
        &self,
        terminals: [bool; 3],
        words: Vec<String>,
        room: Room,
    ) -> (Ended, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut context = Context::new(Environment::of(terminals, &[]), words, &[]).unwrap();
        context.room = room;
        let ended = parse(&context.args)
            .and_then(|command| run(command, &self.env, &context, &mut out, &mut err));
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (ended, text(out), text(err))
    }
}

/// How a command ended.
pub(crate) type Ended = Result<(), Failure>;

/// Writes `text` to `path`, making the directory it goes in.
pub(crate) fn write_file(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const GOOD: &str = r#"{ "version": 1, "scope": "user",
  "sources": { "trash": { "kind": "trash", "path": "/home/u/.local/share/Trash" } } }"#;

#[test]
fn a_config_is_checked_and_a_bad_one_refused_with_its_reason() {
    let machine = Machine::new();
    let good = machine.root.join("good.json");
    write_file(&good, GOOD);
    let (code, _, err) = machine.run(&format!("check-config {}", good.display()));
    assert_eq!((code, err.as_str()), (0, ""));
    let (_, out, _) = machine.run(&format!("check-config --json {}", good.display()));
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(checked["schema"], "disk-guard.check-config/1", "{out}");
    assert_eq!(checked["scope"], "user", "{out}");
    let bad = machine.root.join("bad.json");
    write_file(
        &bad,
        r#"{ "version": 1, "scope": "user", "colour": "red", "sources": {} }"#,
    );
    let (code, _, err) = machine.run(&format!("check-config {}", bad.display()));
    assert_eq!(code, 65, "a bad config is bad input: {err}");
    assert!(err.contains("colour"), "{err}");
    let (code, _, err) = machine.run(&format!(
        "check-config {}",
        machine.root.join("none.json").display()
    ));
    assert_eq!(code, 66, "a missing config isn't there: {err}");
    assert!(err.contains("none.json"), "{err}");
}

fn wall() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

fn status(at: f64, band: &str) -> String {
    format!(
        r#"{{ "version": 1, "heartbeat": {at},
             "filesystems": [ {{ "path": "/home", "band": "{band}", "free": 161061273600,
                                 "total": 1073741824000, "forecast": 7200.0 }} ],
             "last": {{ "at": {at}, "path": "/home", "band": "filling", "end": "reached",
                        "freed": 4509715660 }} }}"#
    )
}

#[test]
fn status_tells_of_each_guard_that_wrote_one() {
    let machine = Machine::new();
    let (code, _, err) = machine.run("status");
    assert_eq!(code, 69, "no guard is there to ask: {err}");
    assert!(err.contains("no guard"), "{err}");
    let (code, _, _) = machine.run("");
    assert_eq!(code, 69, "a bare run reads the status");

    write_file(&machine.env.status, &status(wall() - 12.0, "filling"));
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0);
    assert!(out.contains("user guard"), "{out}");
    assert!(out.contains("/home"), "{out}");
    assert!(out.contains("filling"), "{out}");
    assert!(out.contains("150.0 GiB free of 1000.0 GiB"), "{out}");
    assert!(out.contains("nearly-full in 2 h"), "{out}");
    assert!(out.contains("freed 4.2 GiB"), "{out}");
    assert!(!out.contains("system guard"), "{out}");

    write_file(
        &machine.env.system_status,
        &status(wall() - 600.0, "healthy"),
    );
    let (_, out, _) = machine.run("status");
    assert!(out.contains("system guard"), "{out}");
    assert!(out.contains("not heard from for 10 m"), "{out}");

    let (code, out, _) = machine.run("status --json");
    assert_eq!(code, 0);
    let both: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(both["schema"], "disk-guard.status/1", "{out}");
    assert_eq!(both["user"]["filesystems"][0]["band"], "filling");
    assert_eq!(both["system"]["filesystems"][0]["band"], "healthy");
}

// On 23 November `status` said its last pass was 15 h ago and freed
// nothing, while the pass after it had been clearing all that time.
#[test]
fn status_says_a_pass_at_work_beside_the_one_before() {
    let machine = Machine::new();
    let now = wall();
    let mut written: serde_json::Value =
        serde_json::from_str(&status(now - 15.0 * 3600.0, "filling")).unwrap();
    written["heartbeat"] = now.into();
    written["passing"] = serde_json::json!({
        "since": now - 14.0 * 3600.0, "path": "/home", "band": "filling", "why": "reach",
    });
    write_file(&machine.env.status, &written.to_string());
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0, "{out}");
    let at_work = out
        .lines()
        .find(|line| line.contains("pass at work  since 14 h"))
        .unwrap_or_else(|| panic!("the pass at work and when it began: {out}"));
    assert!(
        at_work.ends_with(" ago on /home · filling · reach"),
        "where, in what band and why: {out}"
    );
    assert!(
        out.contains("last pass     15 h ago on /home"),
        "the pass before, still: {out}"
    );
}

// A last pass that gave way says what to, as its line in the journal
// does: «stopped» alone reads as the guard's own stop.
#[test]
fn status_says_what_its_last_pass_gave_way_to() {
    let machine = Machine::new();
    let now = wall();
    let mut written: serde_json::Value =
        serde_json::from_str(&status(now - 60.0, "filling")).unwrap();
    written["heartbeat"] = now.into();
    written["last"]["end"] = "stopped".into();
    written["last"]["gave_way"] = "/builds grown short of room".into();
    write_file(&machine.env.status, &written.to_string());
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("filling · stopped, giving way to /builds grown short of room · freed"),
        "what the last pass gave way to: {out}"
    );
}

// A pass stopped or failed before its measure took what it took, and
// its row says so: «freed 0 B» alone read as a pass that cleared nothing.
#[test]
fn status_says_what_its_last_pass_took_and_never_measured() {
    let machine = Machine::new();
    let now = wall();
    let mut written: serde_json::Value =
        serde_json::from_str(&status(now - 60.0, "filling")).unwrap();
    written["heartbeat"] = now.into();
    let says = |written: &serde_json::Value| {
        write_file(&machine.env.status, &written.to_string());
        let (code, out, _) = machine.run("status");
        assert_eq!(code, 0, "{out}");
        out
    };
    let before = says(&written);
    assert!(
        !before.contains("unmeasured"),
        "a status from before a pass said so told of some unmeasured: {before}"
    );
    written["last"]["unmeasured"] = 0.into();
    let none = says(&written);
    assert!(
        !none.contains("unmeasured"),
        "a pass that said nothing unmeasured: {none}"
    );
    written["last"]["freed"] = 0.into();
    written["last"]["unmeasured"] = (512_u64 << 20).into();
    let some = says(&written);
    assert!(
        some.contains("freed 0 B · took 512.0 MiB as listed, unmeasured"),
        "what the last pass took and never measured: {some}"
    );
}

#[test]
fn status_says_what_a_second_version_guard_says_in_words() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    write_file(
        &machine.env.status,
        &format!(
            r#"{{ "version": 2, "heartbeat": {at},
                 "says": "The disk is filling, with 150.0 GiB free.",
                 "filesystems": [],
                 "cleared": [
                   {{ "at": {at}, "says": "Cleared a Rust build, ~/src/a/target (4.0 GiB)." }},
                   {{ "at": {at}, "says": "Cleared a cache, ~/.cache/b (1.0 GiB)." }},
                   {{ "at": {at}, "says": "Cleared a log, ~/c.log (2.0 MiB)." }},
                   {{ "at": {at}, "says": "Cleared a log, ~/d.log (2.0 MiB)." }}
                 ] }}"#
        ),
    );
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0);
    assert!(
        out.contains("  The disk is filling, with 150.0 GiB free.\n"),
        "{out}"
    );
    assert!(
        out.contains("  5 s ago  Cleared a Rust build, ~/src/a/target (4.0 GiB)."),
        "{out}"
    );
    assert!(out.contains("Cleared a log, ~/c.log"), "{out}");
    assert!(!out.contains("~/d.log"), "three at most: {out}");
}

// A laptop's disk wrote 4.16 TB in 16.3 hours of one boot, 41 TB in its
// life at 2% worn, which at that pace is 328 days from its rated wear,
// and nothing said so.
#[test]
fn status_says_how_hard_each_disk_is_written_and_how_worn() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    write_file(
        &machine.env.system_status,
        &format!(
            r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [],
                 "disks": [
                   {{ "name": "nvme0n1", "written_this_boot": 4160000000000,
                      "written_per_hour": 254140000000.0, "used_percent": 2,
                      "written_in_life": 41000000000000,
                      "rated_wear_in": 28338490.0 }},
                   {{ "name": "nvme1n1", "written_this_boot": 1073741824,
                      "written_per_hour": null, "used_percent": 104,
                      "written_in_life": 900000000000000,
                      "rated_wear_in": null }},
                   {{ "name": "sda", "written_this_boot": 1073741824,
                      "written_per_hour": null, "used_percent": null,
                      "written_in_life": null, "rated_wear_in": null }}
                 ] }}"#
        ),
    );
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0);
    let said = |name: &str| {
        out.lines()
            .find(|line| line.trim_start().starts_with(name))
            .unwrap_or_else(|| panic!("no {name}: {out}"))
            .to_owned()
    };
    let nvme = said("nvme0n1");
    for part in [
        "2% worn",
        "wrote 236.7 GiB the last hour",
        "3.8 TiB since boot",
        "rated wear in about 328 d at this boot's pace",
    ] {
        assert!(nvme.contains(part), "{part}: {nvme}");
    }
    let past = said("nvme1n1");
    assert!(past.contains("104% worn"), "{past}");
    assert!(past.contains("past its rated wear"), "{past}");
    let sda = said("sda");
    assert!(sda.contains("1.0 GiB since boot"), "{sda}");
    assert!(!sda.contains("worn"), "what isn't known isn't said: {sda}");
}

// The holders were only in the JSON, so asking the guard in words what
// held the disk answered with what it had cleared, never what it hadn't.
#[test]
fn status_says_what_holds_the_most_in_words() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    let measured = at - 3.0 * 3600.0;
    let holder = |says: &str| format!(r#"{{ "bytes": 1, "says": "{says}" }}"#);
    write_file(
        &machine.env.status,
        &format!(
            r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [],
                 "holders_at": {measured}, "holders": [ {}, {}, {}, {} ] }}"#,
            holder("The worktree a holds 40.0 GiB; a build is using it (process 7)."),
            holder("~/b holds 20.0 GiB, of which 2.0 GiB can be cleared now."),
            holder("~/c holds 10.0 GiB."),
            holder("~/d holds 5.0 GiB."),
        ),
    );
    let (code, out, _) = machine.run("status");
    assert_eq!(code, 0);
    let said = [
        "  HOLDS THE MOST  measured 3 h ago",
        "  The worktree a holds 40.0 GiB; a build is using it (process 7).",
        "  ~/b holds 20.0 GiB, of which 2.0 GiB can be cleared now.",
        "  ~/c holds 10.0 GiB.",
    ]
    .join("\n");
    assert!(out.contains(&said), "{out}");
    assert!(!out.contains("~/d"), "three at most: {out}");
}

// The measure keeps to the night, so by day each holder says a size up
// to a day old, and on a machine asleep through every night one older
// still, or none: only the guard's log said so. It warns by how long a
// measure has been owed, as the log does, never by the measure's age:
// disks healthy for a week owe none.
#[test]
fn status_says_how_old_the_measure_of_what_holds_the_most_is_and_warns_once_one_is_long_owed() {
    const DAY: f64 = 86_400.0;
    let machine = Machine::new();
    let at = wall() - 5.0;
    let says = |holders: &str| {
        let status = format!(
            r#"{{ "version": 2, "heartbeat": {at},
                 "filesystems": [ {{ "band": "healthy", "free": 1, "total": 2 }} ],
                 {holders} }}"#
        );
        write_file(&machine.env.status, &status);
        let (code, out, _) = machine.run("status");
        assert_eq!(code, 0, "status failed: {out}");
        out.lines()
            .find(|line| line.contains("HOLDS THE MOST"))
            .map(str::to_owned)
    };
    let held = r#"[ { "bytes": 1, "says": "~/a holds 1.0 GiB." } ]"#;
    // A measure made `old` seconds ago, and one owed for `owed`.
    let said = |old: f64, owed: Option<f64>| {
        let (measured, since) = (at - old, owed.map(|owed| at - owed));
        let since = since.map_or_else(|| "null".to_owned(), |since| since.to_string());
        says(&format!(
            r#""holders_at": {measured}, "holders_owed_since": {since}, "holders": {held}"#
        ))
    };
    let plain = |said: &str| Some(format!("  HOLDS THE MOST  {said}"));
    assert_eq!(
        said(3.0 * DAY, Some(3.0 * DAY)),
        plain("measured 3 d ago: one owed for 3 d hasn't ended whole"),
        "a measure three days old, and one owed since"
    );
    assert_eq!(
        said(7.0 * DAY, None),
        plain("measured 7 d ago"),
        "disks healthy for a week owe no measure, so an old one is no warning"
    );
    assert_eq!(
        said(1.5 * DAY, Some(DAY)),
        plain("measured 1 d 12 h ago"),
        "a measure owed for a day, as after one night slept through"
    );
    // The command reads the wall itself, so the edge is held to the
    // hour, not the second: a slow run is no failure.
    assert_eq!(
        said(3.0 * DAY, Some(2.0 * DAY - 3600.0)),
        plain("measured 3 d ago"),
        "a measure owed an hour short of two days"
    );
    assert_eq!(
        said(3.0 * DAY, Some(2.0 * DAY)),
        plain("measured 3 d ago: one owed for 2 d hasn't ended whole"),
        "a measure owed two days, from when the guard's log warns too"
    );
    let since = at - 3600.0;
    assert_eq!(
        says(&format!(
            r#""holders_at": null, "holders_owed_since": {since}, "holders": []"#
        )),
        plain("not measured yet"),
        "a guard that owes a measure, as one of a healthy disk past its budget, and has made none"
    );
    // The machine the warning is for: asleep through each night from
    // its first day, it has measured nothing.
    let since = at - 3.0 * DAY;
    assert_eq!(
        says(&format!(
            r#""holders_at": null, "holders_owed_since": {since}, "holders": []"#
        )),
        plain("not measured yet: one owed for 3 d hasn't ended whole"),
        "a guard that has owed a measure three days and has made none"
    );
    assert_eq!(
        says(r#""holders_at": null, "holders_owed_since": null, "holders": []"#),
        None,
        "a guard that owes no measure has made none, and says nothing of it"
    );
    assert_eq!(
        says(r#""holders": []"#),
        None,
        "a guard that tells no holders"
    );
}

// Why a cleanup command isn't run was said once in the guard's log, at
// the minute it was first held, and `status` said nothing of it.
#[test]
fn status_says_which_commands_wont_run_and_why() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    write_file(
        &machine.env.status,
        &format!(
            r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [],
                 "wont_run": {{ "gc": "held by 2 keeps, first the one on /home/u/src",
                               "podman:unused": "its folder gone" }} }}"#
        ),
    );
    let (code, out, _) = machine.run("status");
    let said = [
        "  WON'T RUN",
        "  gc             held by 2 keeps, first the one on /home/u/src",
        "  podman:unused  its folder gone",
    ]
    .join("\n");
    assert!(
        code == 0 && out.contains(&said),
        "status ended {code} without each command that won't run and why: {out}"
    );
}

// Who writes going unread switches the guard's last resort off, and
// only its journal said so, once, hours before anybody asked.
#[test]
fn status_says_who_writes_has_gone_unread_and_that_none_is_frozen() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    let why = "/proc/700/stat: Too many open files (os error 24)";
    // A guard that freezes nobody promised a freeze it never makes;
    // a status from before the word of it is read as one that freezes.
    for (freezes, costs) in [
        (r#", "freezes": true"#, "freezes no writer"),
        (r#", "freezes": false"#, "names the writers it last saw"),
        ("", "freezes no writer"),
    ] {
        write_file(
            &machine.env.status,
            &format!(
                r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [],
                     "writers_unread": {{ "since": {}, "why": "{why}"{freezes} }} }}"#,
                at - 7200.0
            ),
        );
        let (code, out, _) = machine.run("status");
        let begins = "  Who writes hasn't read reliably for 2 h";
        let ends = format!("({why}): a step that can't read them {costs}.");
        assert!(
            code == 0 && out.contains(begins) && out.contains(&ends),
            "status ended {code} without who writes unread, for how long and why, and that \
             a step without them {costs}: {out}"
        );
    }
    write_file(
        &machine.env.status,
        &format!(r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [] }}"#),
    );
    let (code, out, _) = machine.run("status");
    assert!(
        code == 0 && !out.contains("unread"),
        "status ended {code} saying who writes is unread of a guard that says no such thing: {out}"
    );
}

// Its sentences ran to 200 characters and its paths to 120, so in a
// narrow terminal every line folded back to column 0 and the guards'
// blocks no longer read as theirs.
#[test]
fn status_fits_a_narrow_terminal_without_folding() {
    let machine = Machine::new();
    let at = wall() - 5.0;
    let path = "~/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261029-6QB521/tmp/\
                cisternadm-tx-state-4074137-48";
    let says = "The disk is filling, with 150.0 GiB free, and at this rate it's nearly full \
                in 2 h; the guard cleared 4.2 GiB of caches and builds nobody is using, \
                and the rest is held by worktrees.";
    let held = format!(
        "The worktree {path} holds 40.0 GiB; you keep it: a hold on it says the run is \
         still being read."
    );
    let status = serde_json::json!({
        "version": 2, "heartbeat": at, "says": says,
        "filesystems": [{ "path": "/home", "band": "filling", "free": 161_061_273_600_u64,
                          "total": 1_073_741_824_000_u64, "forecast": 7200.0 }],
        "cleared": [{ "at": at, "says": format!("Cleared {path} (16.0 KiB of files).") }],
        "holders_at": at, "holders": [{ "bytes": 1, "says": held }],
        "writers_unread": { "since": at - 7200.0, "freezes": true,
                            "why": "/proc/700/stat: Too many open files (os error 24)" },
    });
    write_file(&machine.env.status, &status.to_string());
    for cells in [60, 100] {
        let (code, out, _) = machine.run_in("status", Room::Cells(cells));
        assert_eq!(code, 0);
        let words = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.contains("(os error 24)): a step that can't read them freezes no writer."),
            "at {cells} columns, who writes unread isn't said whole in\n{out}"
        );
        for line in out.lines() {
            assert!(
                layout::width(line) <= cells,
                "at {cells} columns, {line:?} runs past the width in\n{out}"
            );
            assert!(
                line.is_empty() || line.starts_with("  ") || line.starts_with("user guard"),
                "at {cells} columns, {line:?} lost its inset in\n{out}"
            );
        }
        assert!(out.contains("150.0 GiB free of 1000.0 GiB"), "{out}");
        assert!(
            out.contains("cisternadm-tx-state-4074137-48"),
            "the path's end names it: {out}"
        );
        // The holder hangs: its first line at the label's two cells, filled
        // to the prose's room, and each after it two cells further in.
        let lines: Vec<&str> = out.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("  The worktree"))
            .unwrap_or_else(|| panic!("the holder is said at {cells} columns:\n{out}"));
        let hung: Vec<&str> = lines[first + 1..]
            .iter()
            .take_while(|line| line.starts_with("    "))
            .copied()
            .collect();
        assert!(
            !hung.is_empty(),
            "the holder wraps at {cells} columns:\n{out}"
        );
        for line in &hung {
            assert!(
                !line.starts_with("     "),
                "at {cells} columns, {line:?} hangs other than two cells under the first in\n{out}"
            );
        }
        // The first line keeps the cells only the lines under it hang by.
        // These words set no item apart and leave no widow, so with the
        // first line's whole room the next line's first word wouldn't
        // have fit on it; given the hung measure, as `hung` gave it, it
        // would have.
        let word = hung[0]
            .split_whitespace()
            .next()
            .unwrap_or_else(|| panic!("the hung line has words at {cells} columns:\n{out}"));
        assert!(
            layout::width(lines[first]) + 1 + layout::width(word) > cells.min(layout::MEASURE),
            "at {cells} columns, the holder's first line left room for {word:?}, as it does \
             when wrapped to the hung measure:\n{out}"
        );
    }
}

/// An environment of these variables alone.
fn environment(pairs: &'static [(&str, &str)]) -> impl Fn(&str) -> Option<PathBuf> {
    move |name: &str| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| PathBuf::from(value))
    }
}

// A shell's TMPDIR may be a harness's own, and launchd gives the
// account's guard the folder macOS keeps: read by the variable, the
// command looked where no guard writes and said the account has none.
#[test]
fn a_macs_account_status_is_where_macos_keeps_it_whatever_a_shell_says() {
    let shell = &[
        ("HOME", "/Users/u"),
        ("TMPDIR", "/tmp/harness"),
        ("XDG_RUNTIME_DIR", "/run/u"),
    ];
    let kept = Some(PathBuf::from("/var/folders/xy/T/"));
    assert_eq!(
        Env::for_os("macos", environment(shell), 501, kept).status,
        Path::new("/var/folders/xy/T/disk-guard/status.json"),
        "a Mac's account status is looked for where the shell's variables say, \
         not where macOS keeps the account's temporary files"
    );
}

// Only a Mac names such a folder, and an answer of nothing or of a
// path that isn't whole names none: heeded, each puts the status, and
// on Linux what lasts a boot, where no daemon keeps them.
#[test]
fn a_folder_macos_didnt_name_moves_nothing() {
    let shell = &[
        ("HOME", "/Users/u"),
        ("TMPDIR", "/tmp/harness"),
        ("XDG_RUNTIME_DIR", "/run/u"),
    ];
    let places = |os: &str, temp: &str| {
        let env = Env::for_os(os, environment(shell), 501, Some(PathBuf::from(temp)));
        (env.status, env.boot)
    };
    let by_variable = PathBuf::from("/run/u/disk-guard/status.json");
    assert_eq!(
        (
            places("linux", "/var/folders/xy/T/"),
            places("macos", ""),
            places("macos", "T/")
        ),
        (
            (
                by_variable.clone(),
                Some(PathBuf::from("/run/u/disk-guard"))
            ),
            (by_variable.clone(), None),
            (by_variable, None)
        ),
        "a folder handed over on Linux, or an empty or a relative one on a Mac, moved the \
         account's status or what lasts a boot off where the variables say, as (status, boot)"
    );
}

#[test]
fn each_platform_keeps_the_guard_where_it_keeps_such_things() {
    use disk_guard::config::Scope;
    let linux = Env::for_os("linux", environment(&[("HOME", "/home/u")]), 1000, None);
    assert_eq!(
        linux.config,
        Path::new("/home/u/.config/disk-guard/config.json")
    );
    assert_eq!(linux.state, Path::new("/home/u/.local/state/disk-guard"));
    assert_eq!(
        linux.status,
        Path::new("/run/user/1000/disk-guard/status.json")
    );
    assert_eq!(linux.system_state, Path::new("/var/lib/disk-guard"));
    assert_eq!(linux.system_socket, Path::new("/run/disk-guard/socket"));
    assert_eq!(linux.processes, Path::new("/proc"));
    assert_eq!(
        linux.boot.as_deref(),
        Some(Path::new("/run/user/1000/disk-guard")),
        "on Linux an account's guard keeps what lasts a boot in its runtime folder, held in memory"
    );
    let tried = PathBuf::from("/tmp/tried");
    for scope in [Scope::User, Scope::System] {
        assert_eq!(
            linux.kept_by(scope, Some(tried.clone())),
            (tried.clone(), None),
            "a {scope:?} guard whose state is named by hand would keep what lasts a boot \
             where the machine's own guard reads it, or its state elsewhere than named"
        );
    }
    assert_eq!(
        linux.kept_by(Scope::User, None),
        (linux.state.clone(), linux.boot.clone()),
        "an account's guard on its own state keeps what lasts a boot in its own folder"
    );
    assert_eq!(
        linux.kept_by(Scope::System, None),
        (linux.system_state.clone(), None),
        "the machine's guard keeps a survey for the boot though no plan reads one"
    );

    let mac = Env::for_os(
        "macos",
        environment(&[("HOME", "/Users/u"), ("TMPDIR", "/var/folders/xy/T/")]),
        501,
        None,
    );
    assert_eq!(
        mac.config,
        Path::new("/Users/u/.config/disk-guard/config.json")
    );
    assert_eq!(
        mac.status,
        Path::new("/var/folders/xy/T/disk-guard/status.json")
    );
    assert_eq!(mac.system_config, Path::new("/etc/disk-guard/config.json"));
    assert_eq!(mac.system_state, Path::new("/var/db/disk-guard"));
    assert_eq!(
        mac.system_status,
        Path::new("/var/run/disk-guard/status.json")
    );
    assert_eq!(mac.system_socket, Path::new("/var/run/disk-guard/socket"));
    assert_eq!(
        mac.boot.as_deref(),
        None,
        "a Mac's runtime folders are on its disk, so nothing is kept there for the boot"
    );
    let bare = Env::for_os("macos", environment(&[("HOME", "/Users/u")]), 501, None);
    assert_eq!(
        bare.status,
        Path::new("/Users/u/Library/Caches/disk-guard/status.json")
    );
    let set = Env::for_os(
        "macos",
        environment(&[("HOME", "/Users/u"), ("XDG_RUNTIME_DIR", "/run/u")]),
        501,
        None,
    );
    assert_eq!(set.status, Path::new("/run/u/disk-guard/status.json"));
}

#[test]
fn the_journal_is_read_oldest_first_and_since_when_asked() {
    let machine = Machine::new();
    let now = wall();
    let line = |at: f64, path: &str| {
        format!(
            r#"{{"event":"action","at":{at},"band":"filling","path":"{path}","kind":"trash","size":1048576,"outcome":"reclaimed"}}"#
        )
    };
    fs::write(
        machine.env.state.join("journal.jsonl.1"),
        format!("{}\n", line(now - 3.0 * 86400.0, "/old")),
    )
    .unwrap();
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!(
            "{}\n{}\n",
            line(now - 7200.0, "/older"),
            line(now - 60.0, "/new")
        ),
    )
    .unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0);
    let order: Vec<_> = ["/old", "/older", "/new"]
        .iter()
        .map(|path| out.find(path).unwrap())
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{out}");
    assert!(out.contains("reclaimed"), "{out}");
    let (_, out, _) = machine.run("journal --since 1h --json");
    assert_eq!(out.lines().count(), 1, "{out}");
    // A pass says what set it going, how it ended, what it freed and how
    // long it took.
    let pass = format!(
        r#"{{"event":"pass","at":{},"band":"nearly-full","end":"reached","freed":1073741824,"seconds":60.0,"why":"reach"}}"#,
        now - 30.0
    );
    // A line from before passes said what set them going still reads.
    let unexplained = format!(
        r#"{{"event":"pass","at":{},"band":"filling","end":"exhausted","freed":0,"seconds":5.0}}"#,
        now - 40.0
    );
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{unexplained}\n{pass}\n"),
    )
    .unwrap();
    let (_, said, _) = machine.run("journal");
    let old = said
        .lines()
        .find(|row| row.ends_with("exhausted in 5 s"))
        .unwrap_or_else(|| {
            panic!("a pass from before its why was journaled should still be shown: {said}")
        });
    let whys = [
        "reach",
        "upkeep",
        "garbage",
        "producers",
        "clear",
        "collect",
    ];
    assert!(
        !old.split_whitespace().any(|word| whys.contains(&word)),
        "a pass that never said what set it going is given no why: {old}"
    );
    // The newest entry, after what the rotated file still holds.
    let row = said.lines().last().unwrap_or_default();
    assert!(
        row.contains("pass") && row.contains("1.0 GiB") && row.ends_with("reached in 1 m"),
        "a pass should say it was one, what it freed, how it ended and how long it took: {said}"
    );
    assert!(
        row.split_whitespace().any(|word| word == "reach"),
        "a pass should say what set it going: {said}"
    );
    let answer: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(answer["schema"], "disk-guard.journal/1", "{out}");
    let entries = answer["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "only what's newer than an hour: {out}");
    assert_eq!(entries[0]["path"], "/new", "{out}");
}

#[test]
fn the_journal_says_which_walk_read_how_much_and_for_how_long() {
    let machine = Machine::new();
    let walk = format!(
        r#"{{"event":"walk","at":{},"step":"holders","seconds":95.0,"read":9663676416}}"#,
        wall() - 60.0
    );
    fs::write(machine.env.state.join("journal.jsonl"), format!("{walk}\n")).unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let row = out.lines().find(|row| row.contains("walked"));
    assert!(
        row.is_some_and(|row| row.contains("holders")
            && row.contains("9.0 GiB")
            && row.contains(&format!("in {}", disk_guard::words::span(95.0)))
            && !row.contains("spared")
            && !row.contains('?')),
        "a walk should say which, what it read, for how long and no band: {out}"
    );
    let sparing = walk.replace(r#""read""#, r#""spared":1183,"read""#);
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{sparing}\n"),
    )
    .unwrap();
    let (_, out, _) = machine.run("journal");
    let span = disk_guard::words::span(95.0);
    assert!(
        out.contains(&format!("in {span}, 1183 spared")),
        "a walk that spared any should say how many: {out}"
    );
    let short = walk.replace(r#""read""#, r#""spared":1183,"short":2,"read""#);
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{short}\n"),
    )
    .unwrap();
    let (_, out, _) = machine.run("journal");
    assert!(
        out.contains(&format!("in {span}, 1183 spared, 2 not sized whole")),
        "a walk a fault left places short in should say how many: {out}"
    );
    let cut = walk.replace(r#""read""#, r#""cut_short":true,"read""#);
    fs::write(machine.env.state.join("journal.jsonl"), format!("{cut}\n")).unwrap();
    let (_, out, _) = machine.run("journal");
    assert!(
        out.contains(&format!("in {span}, cut short by a hold")),
        "a walk a hold cut short should say so: {out}"
    );
}

/// The row `disk-guard journal` shows for a journal holding `survey`
/// alone.
fn surveyed_row(survey: &serde_json::Value) -> String {
    let machine = Machine::new();
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{survey}\n"),
    )
    .unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let row = out.lines().find(|row| row.contains("surveyed"));
    row.unwrap_or_else(|| panic!("the journal shows no survey: {out}"))
        .to_owned()
}

#[test]
fn the_journal_says_what_a_survey_read_and_which_source_read_most() {
    let row = surveyed_row(&serde_json::json!({
        "event": "survey", "at": wall() - 60.0, "walked": 3, "spared": 290,
        "unread": 2, "unread_first": ["/home/me/src/app/closed"],
        "walk_read": 1_073_741_824_u64,
        "reads": { "quests": 6_442_450_944_u64, "cargo": 2_147_483_648_u64 }
    }));
    assert!(
        row.contains("quests")
            && row.contains("9.0 GiB")
            && row.contains("3 roots, 290 folders spared, 2 unread")
            && !row.contains("sized again")
            && !row.contains('?'),
        "a survey should say which source read most, all it read, what it walked, \
         spared and couldn't read, and no band: {row}"
    );
}

#[test]
fn the_journal_says_what_a_guards_first_survey_sized_again_since_the_sizes_were_kept() {
    let row = surveyed_row(&serde_json::json!({
        "event": "survey", "at": wall() - 60.0, "walked": 0, "spared": 0,
        "walk_read": 0, "reads": {}, "sized_unkept": 41
    }));
    assert!(
        row.contains(
            "0 roots, 0 folders spared, 41 sized again that changed since the sizes were kept"
        ),
        "a guard's first survey should say how much it sized again that changed since \
         the sizes it read were kept: {row}"
    );
}

#[test]
fn the_journal_says_a_pass_started_and_on_which_disk() {
    // A step's second disk, whose pass began two hours into a step three
    // hours ago: its start as the guard writes it, and its pass's row as
    // a guard from before rows said when they began wrote one, both
    // stamped with the step.
    let machine = Machine::new();
    let (step, began) = (wall() - 10_800.0, wall() - 7200.0);
    let start = serde_json::json!({
        "event": "start", "at": step, "began": began, "band": "filling", "path": "/home",
        "why": "reach"
    });
    let pass = serde_json::json!({
        "event": "pass", "at": step, "band": "filling", "end": "reached", "freed": 0,
        "seconds": 60.0, "why": "reach"
    });
    // As a guard before `began` wrote one, which journals on disk hold,
    // stamped half an hour inside its unit's hour either way.
    let older = serde_json::json!({
        "event": "start", "at": wall() - 5400.0, "band": "filling", "path": "/srv",
        "why": "reach"
    });
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{start}\n{pass}\n{older}\n"),
    )
    .unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let rows: Vec<&str> = out.lines().collect();
    let started = rows.iter().position(|row| row.contains("started"));
    let passed = rows
        .iter()
        .position(|row| row.split_whitespace().any(|word| word == "pass"));
    assert!(
        started.is_some_and(|at| {
            let row = rows[at];
            row.contains("filling")
                && row.split_whitespace().any(|word| word == "reach")
                && row.ends_with("/home")
                && !row.contains('?')
        }),
        "a pass's start should say its band, what set it going and its disk: {out}"
    );
    // Read to its largest unit, so a busy builder's slow start can't tip
    // a row into the next one's words; step time would say 3 h.
    let when = |row: &str| row.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
    assert_eq!(
        (
            started.map(|at| when(rows[at])),
            passed.map(|at| when(rows[at]))
        ),
        (Some("2 h".to_owned()), Some("3 h".to_owned())),
        "a start should say when it began, and a pass's row from before rows said so \
         its step's time: {out}"
    );
    assert!(
        started < passed,
        "a start should come before its pass: {out}"
    );
    let older = rows.iter().find(|row| row.ends_with("/srv"));
    assert!(
        older.is_some_and(|row| when(row) == "1 h"),
        "a start with no began should say its own time: {out}"
    );
}

// A pass's row is stamped with its step too, and says when it began:
// told from then, as its start is, where a row from before says its
// step's time.
#[test]
fn the_journal_says_when_a_pass_began_where_its_row_says() {
    let machine = Machine::new();
    let pass = serde_json::json!({
        "event": "pass", "at": wall() - 10_800.0, "began": wall() - 7200.0, "disk": "/home",
        "band": "filling", "end": "reached", "freed": 0, "seconds": 60.0, "why": "reach"
    });
    fs::write(machine.env.state.join("journal.jsonl"), format!("{pass}\n")).unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let row = (out.lines()).find(|row| row.split_whitespace().any(|word| word == "pass"));
    assert!(
        row.is_some_and(|row| row.starts_with("2 h") && row.contains("/home: reached")),
        "a pass that says its disk and when it began should be told from then, on that \
         disk: {out}"
    );
    // Asked since a time between its step and its start, the row is
    // kept: a cut is by what a row is told from.
    let (_, since, _) = machine.run("journal --since 150m");
    assert!(
        since.lines().any(|row| row.contains("/home: reached")),
        "a pass begun since the time asked should be kept, though its step wasn't: {since}"
    );
}

#[test]
fn the_journal_says_how_long_an_emptied_disk_rests_and_for_what() {
    // As the guard writes them: one waiting for what ripens, one resting
    // the longest for want of it.
    let machine = Machine::new();
    let rest = |ago: f64, seconds: f64, ripens: bool| {
        format!(
            r#"{{"event":"rest","at":{},"band":"filling","path":"/","seconds":{seconds},"ripens":{ripens}}}"#,
            wall() - ago
        )
    };
    let lines = format!(
        "{}\n{}\n",
        rest(120.0, 7200.0, true),
        rest(60.0, 21_600.0, false)
    );
    fs::write(machine.env.state.join("journal.jsonl"), lines).unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let rows: Vec<&str> = out.lines().filter(|row| row.contains("rested")).collect();
    let says = |row: Option<&&str>, kind: &str, seconds: f64| {
        row.is_some_and(|row| {
            row.contains("filling")
                && row.contains(kind)
                && row.ends_with(&format!("/ for {}", disk_guard::words::span(seconds)))
                && !row.contains('?')
        })
    };
    assert!(
        says(rows.first(), "ripening", 7200.0) && says(rows.get(1), "nothing ripe", 21_600.0),
        "each rest should say its band, what it waits for, its disk and how long: {out}"
    );
}

#[test]
fn the_journal_says_how_many_replaced_builds_a_pass_swept_from_a_target() {
    let machine = Machine::new();
    let replaced = format!(
        r#"{{"event":"replaced","at":{},"band":"filling","target":"/builds/app","count":3,"bytes":3221225472}}"#,
        wall() - 120.0
    );
    let one = format!(
        r#"{{"event":"replaced","at":{},"band":"filling","target":"/builds/lib","count":1,"bytes":1024}}"#,
        wall() - 60.0
    );
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{replaced}\n{one}\n"),
    )
    .unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0, "{out}");
    let rows: Vec<&str> = out.lines().filter(|row| row.contains("swept")).collect();
    assert!(
        rows.first().is_some_and(|row| row.contains("filling")
            && row.contains("3.0 GiB")
            && row.ends_with("3 builds from /builds/app")),
        "a sweep should say its band, what it took, its bytes, how many and from where: {out}"
    );
    assert!(
        rows.get(1)
            .is_some_and(|row| row.ends_with("1 build from /builds/lib")),
        "a sweep of one build should say so in the singular: {out}"
    );
}

#[test]
fn the_journal_leaves_out_what_a_reclaim_began_with_but_keeps_it_as_json() {
    let machine = Machine::new();
    let now = wall();
    let begin = format!(
        r#"{{"event":"begin","at":{},"path":"/src/app/target","root":"/src"}}"#,
        now - 60.0
    );
    let action = format!(
        r#"{{"event":"action","at":{},"band":"filling","path":"/src/app/target","kind":"target","size":1048576,"outcome":"reclaimed"}}"#,
        now - 60.0
    );
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{begin}\n{action}\n"),
    )
    .unwrap();
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 2, "its labels and one entry: {out}");
    assert!(out.contains("reclaimed") && !out.contains("begin"), "{out}");
    let (_, json, _) = machine.run("journal --json");
    let answer: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(answer["entries"].as_array().unwrap().len(), 2, "{json}");
    // As a stream, one typed line an entry.
    let (_, lines, _) = machine.run("journal --format jsonl");
    let kinds: Vec<serde_json::Value> = lines
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap()["type"].clone())
        .collect();
    assert_eq!(kinds, ["entry", "entry"], "{lines}");
}

#[test]
fn the_journal_shows_the_machines_guard_beside_the_accounts_by_time() {
    let machine = Machine::new();
    let now = wall();
    let line = |at: f64, path: &str| {
        format!(
            r#"{{"event":"action","at":{at},"band":"filling","path":"{path}","kind":"garbage","size":1048576,"outcome":"reclaimed"}}"#
        )
    };
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!("{}\n", line(now - 120.0, "/home/u/app/target")),
    )
    .unwrap();
    write_file(
        &machine.env.system_state.join("journal.jsonl"),
        &format!(
            "{}\n{}\n",
            line(now - 180.0, "/tmp/left"),
            line(now - 60.0, "/nix/store/abc-thing")
        ),
    );
    let (code, out, _) = machine.run("journal");
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().skip(1).collect();
    assert_eq!(lines.len(), 3, "three entries under the labels: {out}");
    for (said, (path, whose)) in lines.iter().zip([
        ("/tmp/left", "machine"),
        ("/home/u/app/target", "account"),
        ("/nix/store/abc-thing", "machine"),
    ]) {
        assert!(
            said.contains(path) && said.contains(whose),
            "expected {path} from the {whose}'s guard in its place, the journal said:\n{out}"
        );
    }
    let (_, json, _) = machine.run("journal --json --since 90s");
    let answer: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
    let entry = &answer["entries"][0];
    assert_eq!(entry["guard"], "machine", "{json}");
    assert_eq!(entry["path"], "/nix/store/abc-thing", "{json}");
}

#[test]
fn a_machines_journal_it_cant_read_is_said_and_the_accounts_still_shown() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new();
    let now = wall();
    fs::write(
        machine.env.state.join("journal.jsonl"),
        format!(
            r#"{{"event":"pass","at":{},"band":"filling","end":"reached","freed":0,"seconds":1.0}}"#,
            now - 60.0
        ) + "\n",
    )
    .unwrap();
    write_file(&machine.env.system_state.join("journal.jsonl"), "");
    fs::set_permissions(&machine.env.system_state, fs::Permissions::from_mode(0o000)).unwrap();
    let (code, out, err) = machine.run("journal");
    fs::set_permissions(&machine.env.system_state, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("reached in"),
        "the account's pass should still be shown: {out}"
    );
    assert!(
        err.contains("machine's guard") && err.contains("var/lib/disk-guard"),
        "an unreadable machine's journal should be said, not passed over: {err}"
    );
}

#[test]
fn a_daemon_refuses_another_scopes_config_and_a_second_of_itself() {
    let machine = Machine::new();
    let system = machine.root.join("system.json");
    write_file(
        &system,
        r#"{ "version": 1, "scope": "system", "sources": {} }"#,
    );
    let (code, _, err) = machine.run(&format!("user --config {}", system.display()));
    assert_eq!(
        code, 78,
        "another scope's config is the config at fault: {err}"
    );
    assert!(err.contains("system"), "{err}");

    write_file(&machine.env.config, GOOD);
    let held = disk_guard::serve::hold(&machine.env.state).unwrap();
    assert!(held.is_some(), "something else holds the state's lock");
    let (code, _, err) = machine.run("user");
    assert_eq!(code, 75, "a second daemon may try again later: {err}");
    assert!(err.contains("already"), "{err}");
}

#[test]
fn explain_says_why_the_system_daemon_could_not_vouch_for_a_process() {
    let machine = Machine::new();
    let scratch = machine.root.join("scratch");
    fs::create_dir_all(scratch.join("run-1")).unwrap();
    write_file(
        &machine.env.config,
        &format!(
            r#"{{ "version": 1, "scope": "user",
                 "sources": {{ "scratch": {{ "kind": "scratch", "path": "{}" }} }} }}"#,
            scratch.display()
        ),
    );
    // Root's, so the account can't read it, with no system daemon to ask.
    let proc = &machine.env.processes;
    crate::procs::text(proc, "300/stat", &crate::procs::stat(300, "rustc", 0, 77));
    crate::procs::text(proc, "300/status", "Name:\trustc\nUid:\t0\t0\t0\t0\n");
    crate::procs::text(proc, "300/cmdline", "");
    let run = scratch.join("run-1");
    let (code, out, err) = machine.run(&format!("explain {}", run.display()));
    assert_eq!(code, 0, "{err}");
    let said = out
        .lines()
        .find(|line| line.starts_with("  in use: "))
        .unwrap_or_default();
    assert!(
        said.starts_with(
            "  in use: maybe: process 300 can't be read, and the system daemon couldn't be asked ("
        ),
        "{out}"
    );
}

#[test]
fn explain_says_how_each_band_would_treat_a_path() {
    let machine = Machine::new();
    let trash = machine.root.join("Trash");
    fs::create_dir_all(trash.join("files")).unwrap();
    fs::create_dir_all(trash.join("info")).unwrap();
    fs::write(trash.join("files/old.txt"), "x".repeat(4096)).unwrap();
    fs::write(
        trash.join("info/old.txt.trashinfo"),
        "[Trash Info]\nPath=/x/old.txt\nDeletionDate=2001-09-09T01:46:40\n",
    )
    .unwrap();
    write_file(
        &machine.env.config,
        &format!(
            r#"{{ "version": 1, "scope": "user",
                 "sources": {{ "trash": {{ "kind": "trash", "path": "{}" }} }} }}"#,
            trash.display()
        ),
    );
    let old = trash.join("files/old.txt");
    let (code, out, err) = machine.run(&format!("explain {}", old.display()));
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0].starts_with(&format!("{}: trash, 4.0 KiB, idle ", old.display())),
        "{out}"
    );
    assert_eq!(
        &lines[1..],
        [
            "  in use: by nothing",
            "  healthy: after 30 d idle",
            "  filling: after 7 d idle",
            "  nearly-full: after 1 d idle",
            "  critically-full: at once",
        ],
        "{out}"
    );
    // A file inside what's offered is told of by what holds it.
    fs::create_dir_all(trash.join("files/old-dir")).unwrap();
    fs::write(trash.join("files/old-dir/inside.txt"), "x").unwrap();
    fs::write(
        trash.join("info/old-dir.trashinfo"),
        "[Trash Info]\nPath=/x/old-dir\nDeletionDate=2001-09-09T01:46:40\n",
    )
    .unwrap();
    let inside = trash.join("files/old-dir/inside.txt");
    let (_, out, _) = machine.run(&format!("explain {}", inside.display()));
    let held = format!("{}: trash, ", trash.join("files/old-dir").display());
    assert!(out.starts_with(&held), "{out}");
    let (code, out, _) = machine.run("explain /nowhere/at/all");
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "No source offers /nowhere/at/all or anything holding it, so the guard leaves it be.\n"
    );
}

#[test]
fn plan_shows_what_a_pass_would_take() {
    let machine = Machine::new();
    let trash = machine.root.join("Trash");
    fs::create_dir_all(trash.join("files")).unwrap();
    fs::create_dir_all(trash.join("info")).unwrap();
    fs::write(trash.join("files/old.txt"), "x".repeat(4096)).unwrap();
    fs::write(
        trash.join("info/old.txt.trashinfo"),
        "[Trash Info]\nPath=/x/old.txt\nDeletionDate=2001-09-09T01:46:40\n",
    )
    .unwrap();
    write_file(
        &machine.env.config,
        &format!(
            r#"{{ "version": 1, "scope": "user",
                 "sources": {{ "trash": {{ "kind": "trash", "path": "{}" }} }} }}"#,
            trash.display()
        ),
    );
    let (code, out, err) = machine.run("plan --band filling");
    assert_eq!(code, 0, "{err}");
    assert!(
        out.starts_with("Surveying every source"),
        "with no survey kept it says it walks first: {out}"
    );
    assert!(out.contains("filling"), "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let heading = lines
        .iter()
        .position(|line| line.split_whitespace().eq(["PATH", "KIND", "SIZE", "IDLE"]))
        .unwrap_or_else(|| panic!("what it would take isn't headed by its columns: {out}"));
    let row: Vec<&str> = lines[heading + 1].split_whitespace().collect();
    assert!(
        row[0].ends_with("old.txt") && row[1] == "trash" && row[2..4] == ["4.0", "KiB"],
        "the row under the heading isn't the path, its kind and its size: {out}"
    );
    assert!(trash.join("files/old.txt").exists(), "a plan took old.txt");
    assert!(
        !machine.env.state.join("journal.jsonl").exists(),
        "a plan journals nothing"
    );
}

#[test]
fn plan_reads_the_survey_the_daemon_kept() {
    let machine = Machine::new();
    let trash = machine.root.join("Trash");
    fs::create_dir_all(trash.join("files")).unwrap();
    write_file(
        &machine.env.config,
        &format!(
            r#"{{ "version": 1, "scope": "user",
                 "sources": {{ "trash": {{ "kind": "trash", "path": "{}" }} }} }}"#,
            trash.display()
        ),
    );
    // The guard keys a disk by its pool, which on Btrfs isn't a
    // subvolume's own device number, so the survey names it the same way.
    let device = disk_guard::pool::pool(&trash).unwrap();
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
        - 600.0;
    let kept = serde_json::json!({
        "version": 1, "at": at,
        "offered": [{ "device": device, "candidate": {
            "path": trash.join("files/seen.txt"), "class": "Trash", "idle": 1e9,
            "size": 4096, "occupied": false, "spent": false, "checkout": null } }]
    });
    fs::create_dir_all(&machine.env.state).unwrap();
    write_file(&machine.env.state.join("survey.json"), &kept.to_string());
    let (code, out, err) = machine.run("plan --band filling");
    assert_eq!(code, 0, "{err}");
    assert!(
        out.starts_with("From the survey the daemon's last pass made, 10 m"),
        "{out}"
    );
    assert!(out.contains("seen.txt"), "what that survey saw: {out}");
    // Kept for the boot alone, as a guard keeps it where a folder lasts
    // that long: read from there, with no word of a walk first.
    let mut machine = machine;
    let boot = machine.root.join("run");
    fs::create_dir_all(&boot).unwrap();
    fs::rename(
        machine.env.state.join("survey.json"),
        boot.join("survey.json"),
    )
    .unwrap();
    machine.env.boot = Some(boot);
    let (code, out, err) = machine.run("plan --band filling");
    assert_eq!(code, 0, "{err}");
    assert!(
        out.starts_with("From the survey the daemon's last pass made, 10 m")
            && out.contains("seen.txt"),
        "a survey kept for the boot wasn't the one a plan read: {out}"
    );
    let (code, out, err) = machine.run("plan --band filling --fresh");
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("Surveying every source"), "{out}");
    assert!(
        !out.contains("seen.txt"),
        "walked afresh, it's not there: {out}"
    );
}

/// A status file with one holder, as the account's guard writes it.
fn holding(machine: &Machine, path: &Path) {
    let status = serde_json::json!({
        "version": 2, "heartbeat": 1.0, "says": "", "filesystems": [], "cleared": [],
        "last": null, "frozen": [], "writer": null, "notice": null, "holders_at": 1.0,
        "holders": [{
            "path": path, "bytes": 4096, "owner": { "kind": "other", "name": "photos" },
            "name": "~/photos", "clearable": true, "clears": 4096, "why": null, "kept": null,
            "says": "~/photos holds 4.0 KiB, of which 4.0 KiB can be cleared now."
        }]
    });
    write_file(&machine.env.status, &status.to_string());
}

fn holder(machine: &Machine) -> serde_json::Value {
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&machine.env.status).unwrap()).unwrap();
    status["holders"][0].clone()
}

#[test]
fn a_keep_holds_its_reason_and_shows_in_the_status_before_the_command_ends() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    holding(&machine, &photos);
    let (code, out, err) = machine.run(&format!(
        "keep {} the old camera's copies",
        photos.display()
    ));
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        format!("Kept {}: the old camera's copies.\n", photos.display())
    );
    let kept = holder(&machine);
    assert_eq!(kept["kept"]["reason"], "the old camera's copies", "{kept}");
    assert!(
        kept["says"]
            .as_str()
            .unwrap()
            .ends_with("; you keep it: the old camera's copies."),
        "{kept}"
    );
    let (code, out, _) = machine.run(&format!("unkeep {}", photos.display()));
    assert_eq!(
        (code, out),
        (0, format!("No longer kept: {}.\n", photos.display()))
    );
    let let_go = holder(&machine);
    assert!(let_go["kept"].is_null(), "{let_go}");
    assert!(
        let_go["says"]
            .as_str()
            .unwrap()
            .ends_with("of which 4.0 KiB can be cleared now."),
        "{let_go}"
    );
}

#[test]
fn a_clear_shows_as_clearing_before_the_command_ends() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    holding(&machine, &photos);
    let (code, out, err) = machine.run(&format!("clear {}", photos.display()));
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        format!(
            "Clearing {}; the guard starts on its next step.\n",
            photos.display()
        )
    );
    assert_eq!(holder(&machine)["clearing"], true);
    assert_eq!(
        crate::cli_marks::asked(&machine.env.state),
        [photos.canonicalize().unwrap()]
    );
}

#[test]
fn a_clear_refuses_what_is_kept_or_not_there() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(photos.join("2019")).unwrap();
    let (code, _, _) = machine.run(&format!("keep {} the only copies", photos.display()));
    assert_eq!(code, 0);
    let (code, _, err) = machine.run(&format!("clear {}", photos.join("2019").display()));
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("you keep it: the only copies"), "{err}");
    let gone = machine.root.join("gone");
    let (code, _, err) = machine.run(&format!("clear {}", gone.display()));
    assert_eq!(code, 66, "{err}");
    assert!(err.contains("isn't there"), "{err}");
    assert_eq!(
        crate::cli_marks::asked(&machine.env.state),
        Vec::<PathBuf>::new(),
        "nothing refused is asked"
    );
}

#[test]
fn a_keep_needs_a_folder_there_and_a_reason() {
    let machine = Machine::new();
    let gone = machine.root.join("gone");
    let (code, _, err) = machine.run(&format!("keep {} a reason", gone.display()));
    assert_eq!(code, 66, "{err}");
    assert!(err.contains("isn't there"), "{err}");
    let refused = parse(&words(&format!("keep {}", machine.root.display()))).unwrap_err();
    assert!(refused.what.contains("needs a reason"), "{refused:?}");
    let (code, out, _) = machine.run(&format!("unkeep {}", machine.root.display()));
    assert_eq!(
        (code, out),
        (0, format!("{} wasn't kept.\n", machine.root.display()))
    );
}

#[test]
fn keeps_add_and_remove_are_keep_and_unkeep_on_its_folder() {
    assert_eq!(
        parse(&words("keeps -- --odd add the only copies")).unwrap(),
        parse(&words("keep -- --odd the only copies")).unwrap(),
        "keeps FOLDER add WHY is keep FOLDER WHY"
    );
    assert_eq!(
        parse(&words("keeps -- --odd remove")).unwrap(),
        parse(&words("unkeep -- --odd")).unwrap(),
        "keeps FOLDER remove is unkeep FOLDER"
    );
    assert_eq!(
        parse(&words("keeps")).unwrap(),
        Command::Keeps { path: None },
        "keeps alone lists them"
    );
    assert_eq!(
        parse(&words("keeps /srv")).unwrap(),
        Command::Keeps {
            path: Some(PathBuf::from("/srv"))
        },
        "a folder alone asks for the keep covering it"
    );
    for (line, says) in [
        ("keeps /srv add", "needs a reason"),
        ("keeps /srv remove now", "takes nothing after it"),
        ("keeps /srv ad mine", "add"),
    ] {
        let refused = parse(&words(line)).unwrap_err();
        assert_eq!(refused.exit, Exit::Usage, "{line}: {refused:?}");
        assert!(
            refused.what.contains(says) || refused.why.iter().any(|why| why.contains(says)),
            "{line} is refused saying {says:?}: {refused:?}"
        );
    }
}

// A reason is a person's own words, so one that reads as a flag, the
// kit's `-v` or `--json` among them, is kept as the word it was typed
// as, and turns nothing on: a flag for the command goes before `add`.
#[test]
fn a_keeps_reason_is_kept_as_it_was_typed() {
    let read = |line: &str| {
        let mut read = None;
        let environment = Environment::of([false; 3], &[]);
        let ending = terminal_kit::run(&help(), "0", &environment, words(line), |context| {
            let shared = &context.shared;
            read = Some((parse(&context.args), shared.verbose, shared.format.clone()));
            Ok(())
        });
        assert_eq!(ending.exit, Exit::Done, "{line}: {}", ending.stderr);
        let (command, verbose, format) = read.expect("the line reached the command");
        (command.expect("the line is read"), verbose, format)
    };
    let keep = |reason: &str| Command::Keep {
        path: PathBuf::from("/srv"),
        reason: reason.to_owned(),
    };
    assert_eq!(
        read("keeps /srv add built with -v --json"),
        (keep("built with -v --json"), false, Format::Text),
        "a word of the reason was read as a flag"
    );
    assert_eq!(
        read("keeps --json /srv add -- -v is how it's built"),
        (keep("-v is how it's built"), false, Format::Json),
        "a flag before add is the command's, and a -- opening the reason is no word of it"
    );
    // A reason that names help was answered with help, ending 0 with
    // nothing kept: only its first word asks for help now.
    assert_eq!(
        read("keeps /srv add broke under -h and --help").0,
        keep("broke under -h and --help"),
        "a reason holding -h or --help wasn't kept"
    );
    assert_eq!(
        read("keeps /srv add -- --help is what broke").0,
        keep("--help is what broke"),
        "a reason opening with --help after -- wasn't kept"
    );
}

// `add --help` still answers add's help and keeps nothing.
#[test]
fn help_asked_first_after_add_is_answered() {
    let environment = Environment::of([false; 3], &[]);
    for line in ["keeps /srv add --help", "keeps /srv add -h"] {
        let ending = terminal_kit::run(&help(), "0", &environment, words(line), |_| {
            panic!("{line} reached the command")
        });
        assert_eq!(ending.exit, Exit::Done, "{line}: {}", ending.stderr);
        assert!(
            ending
                .stdout
                .starts_with("Usage:  disk-guard keeps FOLDER add WHY...\n"),
            "{line} didn't answer add's own help, which keeps' isn't: {}",
            ending.stdout
        );
    }
}

// Whatever typed the words before keeps, the machine's daemon before
// this change among them, hears exactly what it heard.
#[test]
fn the_old_words_answer_as_the_new_ones_do() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    let path = photos.display();
    for json in ["", "--json "] {
        let old = machine.run(&format!("keep {json}-- {path} the only copies"));
        let old_gone = machine.run(&format!("unkeep {json}-- {path}"));
        let new = machine.run(&format!("keeps {json}-- {path} add the only copies"));
        let new_gone = machine.run(&format!("keeps {json}-- {path} remove"));
        assert_eq!(old, new, "keeps add answers as keep did ({json:?})");
        assert_eq!(
            old_gone, new_gone,
            "keeps remove answers as unkeep did ({json:?})"
        );
        assert_eq!(old.0, 0, "{old:?}");
    }
}

#[test]
fn keeps_lists_each_keep_and_names_the_one_covering_a_folder() {
    let machine = Machine::new();
    let (code, out, _) = machine.run("keeps");
    assert_eq!((code, out.as_str()), (0, "Nothing is kept.\n"));
    let photos = machine.root.join("photos");
    fs::create_dir_all(photos.join("2019")).unwrap();
    let (code, _, err) = machine.run(&format!("keeps {} add the only copies", photos.display()));
    assert_eq!(code, 0, "{err}");
    let (code, out, _) = machine.run("keeps");
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "a header and one keep: {out}");
    assert!(lines[0].starts_with("FOLDER"), "{out}");
    let photos = photos.canonicalize().unwrap();
    // A person reads the home folder as `~`, as the guard's status says it.
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let said = disk_guard::words::tilde(&photos, home.as_deref());
    assert!(
        lines[1].starts_with(&said)
            && lines[1].contains(" you ")
            && lines[1].ends_with("the only copies"),
        "each line names its folder, who kept it and why: {out}"
    );
    let (code, out, _) = machine.run("keeps --json");
    assert_eq!(code, 0);
    let listed: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(listed["schema"], "disk-guard.keeps/1", "{listed}");
    assert_eq!(
        (&listed["keeps"][0]["path"], &listed["keeps"][0]["declared"]),
        (&serde_json::json!(photos), &false.into()),
        "{listed}"
    );
    let within = photos.join("2019");
    let (code, out, _) = machine.run(&format!("keeps {}", within.display()));
    assert_eq!(code, 0);
    assert!(
        out.contains(&said) && out.contains("the only copies"),
        "a folder within a keep names the folder kept and why: {out}"
    );
    let (code, out, _) = machine.run(&format!("keeps --json {}", within.display()));
    assert_eq!(code, 0);
    let covering: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (&covering["schema"], &covering["kept"]["path"]),
        (&"disk-guard.kept/1".into(), &serde_json::json!(photos)),
        "{covering}"
    );
    let (code, _, err) = machine.run(&format!("keeps {}", machine.root.display()));
    assert_eq!(code, 66, "a folder nothing covers isn't kept: {err}");
    assert!(err.contains("isn't kept"), "{err}");
}

// The machine's daemon runs these for the launcher's disk piece and
// words the sentence itself, so each says its facts, never a sentence.
#[test]
fn the_acts_answer_their_facts_as_json() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    let answer = |line: String| {
        let (code, out, err) = machine.run(&line);
        assert_eq!(code, 0, "{line}: {err}");
        serde_json::from_str::<serde_json::Value>(&out).unwrap()
    };
    let path = photos.display();
    let kept = answer(format!("keep --json -- {path} the only copies"));
    assert_eq!(
        kept,
        serde_json::json!({"schema": "disk-guard.keep/1", "path": photos,
                           "reason": "the only copies"}),
        "a keep answers its folder and reason"
    );
    let unkept = answer(format!("unkeep --json -- {path}"));
    assert_eq!(
        (&unkept["schema"], &unkept["was_kept"]),
        (&"disk-guard.unkeep/1".into(), &true.into()),
        "an unkeep says the folder was kept: {unkept}"
    );
    let again = answer(format!("unkeep --json -- {path}"));
    assert_eq!(
        again["was_kept"], false,
        "a second unkeep finds none: {again}"
    );
    let cleared = answer(format!("clear --json -- {path}"));
    assert_eq!(
        cleared,
        serde_json::json!({"schema": "disk-guard.clear/1", "path": photos}),
        "a clear answers its folder"
    );
}

/// The machine with its guard's socket at a path short enough to bind,
/// which a socket's address allows only 108 bytes of, in a folder the
/// caller holds.
fn with_short_socket() -> (Machine, tempfile::TempDir) {
    let mut machine = Machine::new();
    let short = tempfile::tempdir().unwrap();
    machine.env.system_socket = short.path().join("s");
    (machine, short)
}

#[test]
fn a_footprint_without_the_machines_guard_says_none_is_there() {
    let (machine, _short) = with_short_socket();
    let (code, out, err) = machine.run(&format!("footprint {}", machine.root.display()));
    assert_eq!((code, out.as_str()), (69, ""));
    assert!(
        err.contains("the machine's guard couldn't be asked"),
        "{err}"
    );
}

#[test]
fn a_footprint_says_what_the_disk_holds_beside_what_the_files_do() {
    let (machine, _short) = with_short_socket();
    let files = machine.root.join("files");
    write_file(&files.join("big"), &"x".repeat(8192));
    let mut server =
        disk_guard::socket::Server::bind(&machine.env.system_socket, Duration::ZERO).unwrap();
    std::thread::spawn(move || {
        server
            .serve(&mut |_, _, responder| {
                responder.send(&disk_guard::socket::Reply::Footprints(vec![
                    Some(4096),
                    None,
                ]));
            })
            .unwrap();
    });
    let gone = machine.root.join("gone");
    let (code, out, _) = machine.run(&format!("footprint {} {}", files.display(), gone.display()));
    assert_eq!(code, 1, "a path it couldn't read is a refusal: {out}");
    assert_eq!(
        out,
        format!(
            "{}: 4.0 KiB on the disk, for 8.0 KiB of files.\n\
             {}: 0 B of files; what they take on the disk can't be read \
             (not yours, not on Btrfs, or gone).\n",
            files.display(),
            gone.display()
        )
    );
}

#[test]
fn a_footprint_asked_too_soon_is_asked_again() {
    use disk_guard::socket::{Reply, Server, TOO_SOON};
    let (machine, _short) = with_short_socket();
    let mut server = Server::bind(&machine.env.system_socket, Duration::ZERO).unwrap();
    std::thread::spawn(move || {
        // The account asked a moment ago, as a guard's plan beside its
        // daemon does, so the first ask is refused and the next answered.
        let mut replies = [
            Reply::Error(TOO_SOON.to_owned()),
            Reply::Footprints(vec![Some(4096)]),
        ]
        .into_iter();
        for _ in 0..2 {
            let reply = replies.next().unwrap();
            server
                .serve(&mut |_, _, responder| responder.send(&reply))
                .unwrap();
        }
    });
    let (code, out, err) = machine.run(&format!("footprint {}", machine.root.display()));
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.contains("4.0 KiB on the disk"), "{out}");
}
