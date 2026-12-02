//! system run as Joel types it: bare, it says only what it takes; asked
//! for JSON bare, it refuses, naming the line that answers; and its report
//! is under `status` (docs/commands.md, The Rules). Nothing it asks of an
//! owner can run here, so each part reads as not read.

use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

/// `system` run with `args` in a home of its own named `home`, with no
/// owner's command able to run, so nothing outside the test is read.
fn system(home: &str, args: &[&str]) -> Output {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(home);
    std::fs::create_dir_all(&home).expect("a home");
    Command::new(env!("CARGO_BIN_EXE_system"))
        .args(args)
        .env("HOME", &home)
        .env_remove("XDG_STATE_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("MYCELIUM_REALM")
        .env("PATH", "")
        .env("NO_COLOR", "1")
        .output()
        .expect("system runs")
}

#[test]
fn system_typed_bare_says_its_help_and_nothing_else() {
    let bare = system("bare", &[]);
    let help = system("bare", &["--help"]);
    let stderr = String::from_utf8_lossy(&bare.stderr);
    assert_eq!(bare.status.code(), Some(0), "bare ends well: {stderr}");
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout),
        String::from_utf8_lossy(&help.stdout),
        "bare says exactly what --help does"
    );
    assert!(
        String::from_utf8_lossy(&bare.stdout).contains("system status"),
        "and leads to the report"
    );
}

#[test]
fn system_asked_for_json_bare_refuses_and_names_the_line_that_answers() {
    let ran = system("json", &["--json"]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "it is a usage error: {stderr}");
    assert!(
        ran.stdout.is_empty(),
        "no help is handed a reader to parse as JSON"
    );
    assert!(
        stderr.contains("system status --json"),
        "and names where the record is: {stderr}"
    );
}

#[test]
fn system_status_reports_each_part_and_says_its_record_as_json() {
    let report = system("status", &["status"]);
    let help = system("status", &["--help"]);
    let stderr = String::from_utf8_lossy(&report.stderr);
    assert_eq!(
        report.status.code(),
        Some(0),
        "the report ends well: {stderr}"
    );
    assert_ne!(
        report.stdout, help.stdout,
        "status says the report, not the help"
    );

    let record = system("status", &["status", "--json"]);
    let stderr = String::from_utf8_lossy(&record.stderr);
    assert_eq!(
        record.status.code(),
        Some(0),
        "the record ends well: {stderr}"
    );
    let record: Value = serde_json::from_slice(&record.stdout).expect("the record is JSON");
    assert_eq!(record["schema"], "system.view/1", "it is the view's record");
    assert_eq!(
        record["parts"].as_array().map(Vec::len),
        Some(4),
        "with a part for each owner: {record}"
    );
}
