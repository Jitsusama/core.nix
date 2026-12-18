use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{env, process};

use super::{asked_within, read};
use crate::testing::words;

/// The record `eero devices --help --format json` answers, cut to what
/// a leaf's help draws and the keys beside them a reader passes over.
const DEVICES: &str = r#"{
  "schema": "help/1",
  "name": "eero devices",
  "usage": "eero devices [OPTIONS] NAME [COMMAND]",
  "group": false,
  "about": "every device on now under its node, or one",
  "arguments": [{"name": "<name>", "words": "a device's name or MAC; bare, every device"}],
  "commands": [{"name": "reserve", "words": "keep an address for a device"}],
  "examples": [
    {"name": "eero devices", "words": "every device on now, under its node"},
    {"name": "eero devices Pixel", "words": "one device, every figure eero has"}
  ],
  "options": [
    {"name": "--watch", "words": "draw it again each time it changes"},
    {"name": "--json", "words": "Print JSON instead of text"},
    {"name": "--format FORMAT", "words": "Print as text, json or jsonl (default text)"},
    {"name": "--color WHEN", "words": "Colour the output: auto, always or never (default auto)"},
    {"name": "-v, --verbose", "words": "Say more, as a failure's causes"},
    {"name": "-h, --help", "words": "Show help"},
    {"name": "--version", "words": "Show the version"}
  ]
}"#;

fn entry(name: &str, words: &str) -> (String, String) {
    (name.to_owned(), words.to_owned())
}

/// A folder this test made anew, which only this account writes into,
/// holding a program called `name` that runs `script`.
fn program(name: &str, script: &str) -> (PathBuf, String) {
    let folder = env::temp_dir().join(format!("omni-{}-asks-{name}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .unwrap_or_else(|error| panic!("making {}: {error}", folder.display()));
    let path = folder.join(name);
    fs::write(&path, format!("#!/bin/sh\n{script}\n"))
        .unwrap_or_else(|error| panic!("writing {}: {error}", path.display()));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
        .unwrap_or_else(|error| panic!("marking {} to run: {error}", path.display()));
    let program = path.to_string_lossy().into_owned();
    (folder, program)
}

#[test]
fn a_commands_record_gives_its_own_options_and_none_every_command_takes() {
    let own = read(&words("eero devices"), DEVICES)
        .unwrap_or_else(|| panic!("eero devices' record wasn't read"));
    assert_eq!(
        own.options,
        [entry("--watch", "draw it again each time it changes")],
        "the six every command takes are the root's to list"
    );
    assert_eq!(own.name, "eero devices");
}

#[test]
fn a_route_that_is_the_command_whole_takes_its_words_examples_and_commands() {
    let own = read(&words("eero devices"), DEVICES)
        .unwrap_or_else(|| panic!("eero devices' record wasn't read"));
    assert!(own.whole, "{own:?}");
    assert_eq!(
        own.arguments,
        [entry(
            "<name>",
            "a device's name or MAC; bare, every device"
        )]
    );
    assert_eq!(own.examples.len(), 2, "{own:?}");
    assert_eq!(
        own.commands,
        [entry("reserve", "keep an address for a device")]
    );
}

#[test]
fn a_route_with_words_past_the_command_takes_only_its_options() {
    // `launcher show now for-you` has filled two of `launcher show`'s
    // words in, so which are left to type can't be read off its record:
    // the leaf keeps its own line for them, and draws the flags alone.
    let record = DEVICES.replace("eero devices", "launcher show");
    let own = read(&words("launcher show now for-you"), &record)
        .unwrap_or_else(|| panic!("launcher show's record wasn't read"));
    assert!(!own.whole, "{own:?}");
    assert_eq!(own.options.len(), 1, "{own:?}");
    assert_eq!(own.arguments, []);
    assert_eq!(own.examples, []);
    assert_eq!(own.commands, []);
}

#[test]
fn what_isnt_a_help_record_is_passed_over() {
    let runs = words("eero devices");
    assert_eq!(read(&runs, "Usage: eero devices [OPTIONS]"), None);
    assert_eq!(read(&runs, r#"{"schema": "eero.devices/1"}"#), None);
    assert_eq!(
        read(&runs, r#"{"schema": "help/1"}"#),
        None,
        "a record naming no command was taken for one"
    );
}

#[test]
fn a_command_is_asked_its_help_as_json_with_the_routes_own_words() {
    // The stand-in answers only what omni should ask, so words other
    // than the route's, or a form other than JSON, find no record.
    let script = format!(
        "[ \"$*\" = 'devices --help --format json' ] || exit 64\ncat <<'RECORD'\n{DEVICES}\nRECORD"
    );
    let (folder, eero) = program("eero", &script);
    let runs = [eero.clone(), "devices".to_owned()];
    let own = asked_within(&runs, Duration::from_secs(30));
    let nodes = asked_within(&[eero, "nodes".to_owned()], Duration::from_secs(30));
    let _ = fs::remove_dir_all(&folder);
    let own = own.unwrap_or_else(|| panic!("the stand-in's record wasn't read"));
    assert_eq!(own.runs, runs);
    assert_eq!(own.options.len(), 1, "{own:?}");
    assert_eq!(nodes, None, "a command that refused was taken to answer");
}

#[test]
fn a_command_that_isnt_there_or_says_no_record_is_passed_over() {
    let (folder, quiet) = program("quiet", "echo 'Usage: quiet [OPTIONS]'");
    let said = asked_within(std::slice::from_ref(&quiet), Duration::from_secs(30));
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(said, None, "text was read as a record");
    assert_eq!(asked_within(&[quiet], Duration::from_secs(30)), None);
    assert_eq!(asked_within(&[], Duration::from_secs(30)), None);
}

#[test]
fn a_command_that_hangs_holds_the_help_up_no_longer_than_its_wait() {
    // It would sleep a minute; the wait is a tenth of a second, and the
    // bound checked is generous so a loaded builder doesn't fail it.
    let (folder, slow) = program("slow", "exec sleep 60");
    let began = Instant::now();
    let said = asked_within(&[slow], Duration::from_millis(100));
    let took = began.elapsed();
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(said, None);
    assert!(
        took < Duration::from_secs(20),
        "a hung command held the help for {took:?}"
    );
}
