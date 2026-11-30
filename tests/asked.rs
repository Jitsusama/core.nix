//! How the command line itself ends, before any node is asked: a wrong
//! ask exits 64 and help, the version or a bare `mycelium` exits 0, as
//! core.nix's terminal kit has every command end (its docs/commands.md),
//! rather than clap's own 2. Each is asked with a realm set and without,
//! since a person's shell most often sets one.

use std::process::{Command, Output};

/// The realms each case is asked under: none, and one set as a shell sets
/// it.
const REALMS: [Option<&str>; 2] = [None, Some("work")];

fn mycelium(words: &[&str], realm: Option<&str>) -> Output {
    let home = tempfile::tempdir().expect("a home");
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env_remove("MYCELIUM_REALM")
        // No theme, journal or width of the shell running the tests, so a
        // failure is drawn the same wherever they run.
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("JOURNAL_STREAM")
        .env_remove("COLUMNS");
    if let Some(realm) = realm {
        command.env("MYCELIUM_REALM", realm);
    }
    command.output().expect("mycelium runs")
}

fn said(output: &[u8]) -> String {
    String::from_utf8(output.to_vec()).expect("text")
}

/// What `words` say on a stderr that is the journal's, as a service's
/// is: a file named in `JOURNAL_STREAM` by its device and inode. It ends
/// as asked wrongly.
fn journal_said(words: &[&str]) -> String {
    use std::os::unix::fs::MetadataExt as _;
    let home = tempfile::tempdir().expect("a home");
    let journal = home.path().join("journal");
    let stream = std::fs::File::create(&journal).expect("a journal");
    let facts = stream.metadata().expect("its facts");
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(words)
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env("JOURNAL_STREAM", format!("{}:{}", facts.dev(), facts.ino()))
        .env_remove("MYCELIUM_REALM")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("COLUMNS")
        .stderr(stream)
        .output()
        .expect("mycelium runs");
    assert_eq!(ran.status.code(), Some(64), "{words:?}");
    std::fs::read_to_string(&journal).expect("what it said")
}

#[test]
fn a_word_it_doesnt_know_is_asked_wrongly_and_says_what_was_meant() {
    for realm in REALMS {
        let ran = mycelium(&["netwerks"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        // The kit's mark for a failure is its glyph or the console's
        // stand-in, as TERM says, so only clap's own `error:` is looked
        // for, and must be gone.
        assert!(
            !stderr.contains("error:"),
            "said as the kit says a failure: {stderr}"
        );
        assert!(stderr.contains("netwerks"), "it names the word: {stderr}");
        assert!(
            stderr.contains("'networks'"),
            "clap's suggestion stays: {stderr}"
        );
        assert!(
            stderr.contains("try  mycelium --help"),
            "it says what to try: {stderr}"
        );
    }
}

#[test]
fn a_subcommands_wrong_flag_points_at_its_own_help() {
    for realm in REALMS {
        let ran = mycelium(&["networks", "--nope"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        assert!(
            stderr.contains("try  mycelium networks --help"),
            "the help of the command it was asking: {stderr}"
        );
    }
}

#[test]
fn a_missing_argument_is_named() {
    let ran = mycelium(&["forge", "serve"], None);
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(stderr.contains("--listen"), "which it wants: {stderr}");
    assert!(
        stderr.contains("try  mycelium forge serve --help"),
        "{stderr}"
    );
}

#[test]
fn a_group_asked_with_none_of_its_commands_shows_its_help_and_is_asked_wrongly() {
    for realm in REALMS {
        let ran = mycelium(&["lend"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        assert!(ran.stdout.is_empty(), "{realm:?}: {}", said(&ran.stdout));
        // The help itself, not a line saying a command is missing, which
        // clap says alone where the realm counts as an argument given.
        assert!(
            stderr.contains("Usage: mycelium lend") && stderr.contains("Commands:"),
            "{realm:?}: {stderr}"
        );
        assert!(stderr.contains("serve"), "{realm:?}: {stderr}");
    }
}

#[test]
fn a_journal_stream_inherited_onto_another_stderr_marks_no_line() {
    // Held programs and services pass JOURNAL_STREAM on to what they
    // start, so a wrong ask with stderr on a pipe of its own is said
    // plainly, the journal's marks only where stderr is the journal's.
    let home = tempfile::tempdir().expect("a home");
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("netwerks")
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env("JOURNAL_STREAM", "0:0")
        .env_remove("MYCELIUM_REALM")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("COLUMNS")
        .output()
        .expect("mycelium runs");
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(!stderr.contains("<3>"), "no journal marks: {stderr}");
    assert!(stderr.contains("netwerks"), "{stderr}");
}

#[test]
fn help_and_the_version_answer_on_stdout_and_end_done() {
    for realm in REALMS {
        for words in [&["--help"][..], &["networks", "--help"], &["help"]] {
            let ran = mycelium(words, realm);
            assert_eq!(ran.status.code(), Some(0), "{words:?} {realm:?}");
            assert!(said(&ran.stdout).contains("Usage:"), "{words:?}");
            assert!(ran.stderr.is_empty(), "{words:?}: {}", said(&ran.stderr));
        }
        let ran = mycelium(&["--version"], realm);
        assert_eq!(ran.status.code(), Some(0), "{realm:?}");
        assert!(
            said(&ran.stdout).starts_with("mycelium "),
            "{}",
            said(&ran.stdout)
        );
        assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
    }
}

#[test]
fn bare_says_what_it_is_and_where_its_help_is() {
    for realm in REALMS {
        let ran = mycelium(&[], realm);
        assert_eq!(ran.status.code(), Some(0), "{realm:?}");
        let stdout = said(&ran.stdout);
        assert!(stdout.starts_with("mycelium: "), "{stdout}");
        assert!(stdout.contains("mycelium networks"), "an example: {stdout}");
        assert!(stdout.contains("mycelium --help"), "its help: {stdout}");
        assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
    }
}

#[test]
fn a_failure_of_the_work_still_ends_one() {
    // A socket nothing serves, so the node can't be reached: the work's
    // failure, not the words'.
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let socket = scratch.path().join("none.sock");
    let socket = socket.to_str().expect("a path in words");
    let ran = mycelium(&["--socket", socket, "sessions"], Some("work"));
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{stderr}");
    assert!(stderr.starts_with("mycelium: "), "said as before: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "one line: {stderr}");
}

#[test]
fn words_mycelium_itself_refuses_end_as_asked_wrongly_with_their_line() {
    for (words, said_first) in [
        (
            &["sessions"][..],
            "mycelium: say which realm, with --realm or MYCELIUM_REALM\n",
        ),
        (
            &["--realm", "no/such", "sessions"],
            "mycelium: \"no/such\" is not a realm",
        ),
        (
            &[
                "--realm", "work", "holds", "h0", "attach", "--tree", "clean",
            ],
            "mycelium: --tree is for holds ID end",
        ),
    ] {
        let ran = mycelium(words, None);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{words:?}: {stderr}");
        assert!(stderr.starts_with(said_first), "{words:?}: {stderr}");
    }
}

#[test]
fn words_mycelium_itself_refuses_are_marked_errors_in_the_journal() {
    let said = journal_said(&["--realm", "no/such", "sessions"]);
    assert_eq!(
        said,
        "<3>mycelium: \"no/such\" is not a realm: use letters, digits, - and _\n"
    );
}

#[test]
fn a_wrong_ask_said_into_the_journal_marks_every_line_an_error() {
    let said = journal_said(&["netwerks"]);
    assert!(!said.is_empty(), "it said something");
    assert!(
        said.lines().all(|line| line.starts_with("<3>")),
        "every line marked: {said}"
    );
}
