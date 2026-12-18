//! eero's acts as they're run: one typed with `--watch` is refused before
//! it's done. Run as the binary, since the refusal is `main`'s to reach:
//! the words go through the kit's walk, then `run` asks whether an act
//! was told to watch before it reads them, and a test of that question
//! alone would pass with `run` never asking it.

use std::fs;
use std::path::Path;
use std::process::Command;

/// How `eero` ends given `line`, in a home that holds no session: its
/// code, and what it wrote to each stream. An act that got past the
/// refusal fails there for want of one, and reaches nothing.
fn ran(test: &str, line: &str) -> (Option<i32>, String, String) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("eero-acts-{test}"));
    if home.exists() {
        fs::remove_dir_all(&home).expect("a stand-in left by an earlier run can be removed");
    }
    fs::create_dir_all(home.join("run")).expect("the stand-in home can be made");
    let ended = Command::new(env!("CARGO_BIN_EXE_eero"))
        .args(line.split_whitespace())
        .env_clear()
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_RUNTIME_DIR", home.join("run"))
        .output()
        .expect("eero runs");
    fs::remove_dir_all(&home).expect("the stand-in can be removed");
    (
        ended.status.code(),
        String::from_utf8_lossy(&ended.stdout).into_owned(),
        String::from_utf8_lossy(&ended.stderr).into_owned(),
    )
}

#[test]
fn an_act_typed_with_watch_is_refused_before_it_is_done() {
    for (line, act) in [
        ("sqm on --watch", "eero sqm on"),
        ("--watch internet sqm off", "eero internet sqm off"),
        ("speeds run --watch", "eero speeds run"),
        (
            "devices 02:00:00:00:00:01 reserve 192.168.4.20 --watch",
            "eero devices 02:00:00:00:00:01 reserve",
        ),
    ] {
        let (code, stdout, stderr) = ran("watched", line);
        assert_eq!(
            (code, stdout.as_str()),
            (Some(64), ""),
            "eero {line} wasn't refused as asked wrongly: {stderr}"
        );
        assert!(
            stderr.contains(&format!("{act} takes no --watch"))
                && stderr.contains(&format!("try  {act} --help")),
            "eero {line} was refused without naming the act and its help: {stderr}"
        );
    }
}

#[test]
fn eero_typed_bare_answers_its_help_and_asks_no_daemon() {
    // Only a leaf acts (docs/commands.md). Until 18 December 2026 bare
    // eero drew the status, so here, with no daemon, it ended 69.
    let (code, stdout, stderr) = ran("bare", "");
    assert_eq!(
        (code, stderr.as_str()),
        (Some(0), ""),
        "bare eero didn't end done and quiet: {stdout}"
    );
    assert!(
        stdout.starts_with("Usage:  eero ") && stdout.contains("\nCommands:\n"),
        "bare eero didn't answer its help: {stdout}"
    );
    // Asked for a record it is refused, since help ending done would
    // pass for one.
    let (code, stdout, stderr) = ran("bare-json", "--json");
    assert_eq!(
        (code, stdout.as_str()),
        (Some(64), ""),
        "eero --json wasn't refused as asked wrongly: {stderr}"
    );
    assert!(
        stderr.contains("eero answers nothing typed bare") && stderr.contains("eero --help"),
        "eero --json was refused without eero's words and its help: {stderr}"
    );
}

#[test]
fn status_by_name_is_the_leaf_that_reads_the_record() {
    // The page bare eero drew is `eero status`, which goes for the
    // daemon's record and ends 69 here, where none is kept.
    let (code, _, stderr) = ran("status", "status");
    assert_eq!(
        code,
        Some(69),
        "eero status didn't go for the record: {stderr}"
    );
}

#[test]
fn the_same_act_without_watch_gets_past_the_refusal() {
    // What the case above proves is the refusal's, and not a line eero
    // would refuse anyway: without `--watch` the act is tried, and ends
    // otherwise for want of a session.
    let (code, _, stderr) = ran("unwatched", "sqm on");
    assert!(
        code != Some(64) && !stderr.contains("--watch"),
        "eero sqm on was refused as if it had been told to watch: {code:?} {stderr}"
    );
}
