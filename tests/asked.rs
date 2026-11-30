//! How the command line itself ends, before any node is asked: a wrong
//! ask exits 64 and help or a bare `mycelium` exits 0, as core.nix's
//! terminal kit has every command end (its docs/commands.md), rather
//! than clap's own 2.

use std::process::{Command, Output};

fn mycelium(words: &[&str]) -> Output {
    let home = tempfile::tempdir().expect("a home");
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(words)
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env_remove("MYCELIUM_REALM")
        // No theme, so a failure's mark is the kit's plain one.
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .expect("mycelium runs")
}

fn said(output: &[u8]) -> String {
    String::from_utf8(output.to_vec()).expect("text")
}

#[test]
fn a_word_it_doesnt_know_is_asked_wrongly() {
    let ran = mycelium(&["netwerks"]);
    assert_eq!(ran.status.code(), Some(64), "{}", said(&ran.stderr));
    let stderr = said(&ran.stderr);
    // With no theme, the kit draws a failure's mark as its two cells of
    // space, rather than clap's `error:`.
    assert!(
        stderr.starts_with("  ") && !stderr.contains("error:"),
        "said as the kit says a failure: {stderr}"
    );
    assert!(stderr.contains("netwerks"), "it names the word: {stderr}");
    assert!(
        stderr.contains("try  mycelium --help"),
        "it says what to try: {stderr}"
    );
}

#[test]
fn a_subcommands_wrong_flag_points_at_its_own_help() {
    let ran = mycelium(&["networks", "--nope"]);
    assert_eq!(ran.status.code(), Some(64), "{}", said(&ran.stderr));
    let stderr = said(&ran.stderr);
    assert!(
        stderr.contains("try  mycelium networks --help"),
        "the help of the command it was asking: {stderr}"
    );
}

#[test]
fn help_answers_on_stdout_and_ends_done() {
    for words in [&["--help"][..], &["networks", "--help"], &["help"]] {
        let ran = mycelium(words);
        assert_eq!(ran.status.code(), Some(0), "{words:?}");
        assert!(said(&ran.stdout).contains("Usage:"), "{words:?}");
        assert!(ran.stderr.is_empty(), "{words:?}: {}", said(&ran.stderr));
    }
}

#[test]
fn bare_says_what_it_is_and_where_its_help_is() {
    let ran = mycelium(&[]);
    assert_eq!(ran.status.code(), Some(0));
    let stdout = said(&ran.stdout);
    assert!(stdout.starts_with("mycelium: "), "{stdout}");
    assert!(stdout.contains("mycelium networks"), "an example: {stdout}");
    assert!(stdout.contains("mycelium --help"), "its help: {stdout}");
    assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
}

#[test]
fn a_failure_of_the_work_still_ends_one() {
    let ran = mycelium(&["sessions"]);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "no realm is the work's failure, not a wrong ask"
    );
    assert!(
        said(&ran.stderr).starts_with("mycelium: say which realm"),
        "said as before: {}",
        said(&ran.stderr)
    );
}
