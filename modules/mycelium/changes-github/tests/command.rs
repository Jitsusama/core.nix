//! The built command run whole, as sense-reader runs it: how it ends,
//! which is all the reader goes by in taking or leaving what it said,
//! and that each line it says is one the reader takes. No GitHub is
//! asked here: every case ends before a query, or at a broker that gives
//! no token. How a reading GitHub answered some of ends is held over the
//! library's `ending`, which the command ends by (tests/read.rs).

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;

use sense_reader::line::Line;

const TERN: &str = r#"{"unit": "changes/github.com/jsama/tern", "fields": {}}"#;

/// A machine's stand-ins in a folder of the test's own: the program's
/// state folder and a runtime folder, where no broker listens yet.
struct Machine {
    folder: tempfile::TempDir,
}

/// How the program ended and what it said: its lines, and its errors.
struct Ran {
    code: Option<i32>,
    lines: Vec<String>,
    errors: String,
}

impl Machine {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        for made in ["state", "runtime"] {
            fs::create_dir(folder.path().join(made)).expect("a folder of its own");
        }
        Self { folder }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// A broker in the runtime folder that refuses its one caller a
    /// token.
    fn broker_refuses(&self) {
        let listener =
            UnixListener::bind(self.at("runtime/github-broker.sock")).expect("the broker listens");
        thread::spawn(move || {
            let (caller, _) = listener.accept().expect("a caller");
            let mut asked = String::new();
            BufReader::new(&caller)
                .read_line(&mut asked)
                .expect("it asks for a token");
            (&caller)
                .write_all(b"no the App isn't installed\n")
                .expect("it is refused");
        });
    }

    /// A gh in the folder that has no sign-in, and keeps beside it that
    /// it was asked.
    fn gh_signed_out(&self) -> PathBuf {
        let gh = self.at("gh");
        fs::write(&gh, "#!/bin/sh\necho \"$@\" > \"$0.asked\"\nexit 1\n").expect("a gh");
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("it runs");
        gh
    }

    /// The command as the reader starts it.
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_changes-github"));
        command
            .arg("read")
            .env("STATE_DIRECTORY", self.at("state"))
            .env("XDG_RUNTIME_DIR", self.at("runtime"));
        command
    }
}

/// Runs `command` with `wanted` on its input.
fn run(command: &mut Command, wanted: &str) -> Ran {
    let mut running = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command runs");
    running
        .stdin
        .take()
        .expect("its input")
        .write_all(wanted.as_bytes())
        .expect("it is told what is wanted");
    let ran = running.wait_with_output().expect("it ends");
    Ran {
        code: ran.status.code(),
        lines: String::from_utf8_lossy(&ran.stdout)
            .lines()
            .map(str::to_owned)
            .collect(),
        errors: String::from_utf8_lossy(&ran.stderr).into_owned(),
    }
}

/// The unit each of the program's lines refuses and why, in the
/// reader's own reading of them.
fn refusals(ran: &Ran) -> Vec<(String, String)> {
    ran.lines
        .iter()
        .map(|line| match Line::parse(line) {
            Some(Line::Refused { unit, why }) => (unit.as_str().to_owned(), why),
            other => panic!("{line} is no refusal the reader takes: {other:?}"),
        })
        .collect()
}

#[test]
fn nothing_wanted_ends_well_having_asked_nobody() {
    let machine = Machine::new();
    let ran = run(&mut machine.command(), "");
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(ran.lines, Vec::<String>::new());
}

#[test]
fn a_unit_it_refuses_itself_is_said_on_a_line_and_ends_it_failed() {
    let machine = Machine::new();
    let wanted = r#"{"unit": "changes/github.com/jsama", "fields": {}}"#;
    let ran = run(&mut machine.command(), wanted);
    assert_eq!(ran.code, Some(1), "{}", ran.errors);
    let refused = refusals(&ran);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(refused[0].0, "changes/github.com/jsama");
}

#[test]
fn a_line_naming_no_unit_ends_it_failed() {
    let machine = Machine::new();
    let ran = run(&mut machine.command(), "tern\n");
    assert_eq!(ran.code, Some(1), "{}", ran.errors);
    assert!(
        ran.errors.contains("1 lines naming no unit"),
        "{}",
        ran.errors
    );
}

#[test]
fn a_broker_that_gives_no_token_ends_it_as_unavailable_with_each_unit_refused() {
    let machine = Machine::new();
    machine.broker_refuses();
    let ran = run(&mut machine.command(), TERN);
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert_eq!(
        refusals(&ran),
        [(
            "changes/github.com/jsama/tern".to_owned(),
            "GitHub couldn't be asked".to_owned()
        )]
    );
    assert!(
        ran.errors.contains("the GitHub broker gave no token"),
        "that the broker gave none wasn't said: {}",
        ran.errors
    );
    // The broker's reason is GitHub's sentence where GitHub refused it,
    // and the journal that keeps this is no place for one.
    assert!(
        !ran.errors.contains("the App isn't installed"),
        "the broker's own reason was said on: {}",
        ran.errors
    );
}

#[test]
fn an_owner_read_through_gh_is_asked_with_gh_s_sign_in_and_never_the_broker() {
    let machine = Machine::new();
    let gh = machine.gh_signed_out();
    // Owners match whatever their case, as GitHub matches them.
    let ran = run(
        machine
            .command()
            .env("CHANGES_GITHUB_THROUGH_GH", "someone JSama")
            .env("CHANGES_GITHUB_GH", &gh),
        TERN,
    );
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert_eq!(
        refusals(&ran),
        [(
            "changes/github.com/jsama/tern".to_owned(),
            "GitHub couldn't be asked".to_owned()
        )]
    );
    let asked = fs::read_to_string(machine.at("gh.asked")).expect("gh was asked");
    assert_eq!(asked.trim(), "auth token --hostname github.com");
    assert!(
        ran.errors.contains("gh has no sign-in for github.com"),
        "that gh had none wasn't said: {}",
        ran.errors
    );
    assert!(
        !ran.errors.contains("broker"),
        "the broker was asked or blamed: {}",
        ran.errors
    );
}

#[test]
fn owners_named_with_commas_go_to_gh_and_every_other_to_the_broker_each_failure_said() {
    let machine = Machine::new();
    machine.broker_refuses();
    let gh = machine.gh_signed_out();
    let wanted = format!(
        "{TERN}\n{}",
        r#"{"unit": "changes/github.com/other/fern", "fields": {}}"#
    );
    let ran = run(
        machine
            .command()
            .env("CHANGES_GITHUB_THROUGH_GH", "someone,JSama")
            .env("CHANGES_GITHUB_GH", &gh),
        &wanted,
    );
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    let refused: Vec<String> = refusals(&ran).into_iter().map(|(unit, _)| unit).collect();
    assert_eq!(
        refused,
        [
            "changes/github.com/other/fern",
            "changes/github.com/jsama/tern"
        ]
    );
    assert!(machine.at("gh.asked").exists(), "gh wasn't asked");
    // Each asker's failure is said, so one mended never hides the other.
    for said in [
        "the GitHub broker gave no token",
        "gh has no sign-in for github.com",
    ] {
        assert!(
            ran.errors.contains(said),
            "{said:?} wasn't said: {}",
            ran.errors
        );
    }
}

#[test]
fn no_state_folder_or_runtime_folder_ends_it_as_misconfigured() {
    let machine = Machine::new();
    for unset in ["STATE_DIRECTORY", "XDG_RUNTIME_DIR"] {
        let ran = run(machine.command().env_remove(unset), TERN);
        assert_eq!(ran.code, Some(78), "with no {unset}: {}", ran.errors);
        assert_eq!(ran.lines, Vec::<String>::new(), "with no {unset}");
    }
}

#[test]
fn a_command_line_it_can_t_read_ends_it_as_misused() {
    let machine = Machine::new();
    for more in ["again", "--often"] {
        let ran = run(machine.command().arg(more), "");
        assert_eq!(ran.code, Some(64), "given {more}: {}", ran.errors);
    }
}
