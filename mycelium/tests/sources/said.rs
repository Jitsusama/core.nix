//! What the crate's sources may say and how: a hidden value's bytes
//! reached by name, stderr reached through the log's writer alone,
//! and the link and the exchange printing only through `said!`.

use std::path::Path;

use super::{code, sources_before_their_tests, src, uncommented, walk};

// A lead's terms of 10 December 2026: a secret's value is held as a
// type that says nothing of itself, and its bytes are reached by
// one name, so each place that reaches them is found by it. Today
// they are reached where the value is written for a link and where
// its bound is judged; what runs a command with one is named here
// as it is written.
#[test]
fn a_hidden_values_bytes_are_reached_by_name_at_the_places_named_here_alone() {
    let mut reached: Vec<String> = sources_before_their_tests()
        .into_iter()
        .filter(|(_, code)| uncommented(code).contains(".reveal()"))
        .map(|(path, _)| {
            let under = path.strip_prefix(src()).expect("a source under src");
            under.display().to_string()
        })
        .collect();
    reached.sort();
    assert_eq!(
        reached,
        ["hidden.rs", "wire/secret.rs"],
        "a new place that reaches a value's bytes is named here, with why"
    );
    let hidden = std::fs::read_to_string(src().join("hidden.rs")).expect("a source");
    assert!(
        !hidden.contains("Display for Hidden"),
        "and it is printed by no `Display`"
    );
    assert!(
        hidden.contains("impl Drop for Bytes") && hidden.contains("black_box"),
        "and its bytes are overwritten as they are let go, by a fill told not to be dropped"
    );
}

/// Many lines quote what another machine, a provider or a worker
/// said, so each goes through the log's writer, src/lines.rs, which
/// escapes it: none written to stderr another way can draw a line of
/// its own. main.rs is a crate of its own, and src/lines.rs is the
/// writer. A child handed our stderr by name, `Stdio::inherit`, writes
/// there raw too, so that fails as well, but for the holder's own line
/// in hold/start/ends.rs, whose child is this crate and says its lines
/// through the writer. A child whose stderr is never set inherits it
/// unnamed, which this doesn't catch.
#[test]
fn no_line_outside_the_tests_reaches_stderr_but_through_the_logs_writer() {
    let ways = ["eprintln!", "eprint!", "dbg!", "stderr()", "Stdio::inherit"];
    let holder = Path::new("src/hold/start/ends.rs");
    let raw: Vec<String> = sources_before_their_tests()
        .iter()
        .flat_map(|(path, text)| {
            let own = path.ends_with(holder);
            text.lines()
                .enumerate()
                .filter(|(_, line)| !line.trim_start().starts_with("//"))
                .filter(move |(_, line)| {
                    ways.iter().any(|way| line.contains(way))
                        && !(own && line.trim() == "Stdio::inherit()")
                })
                .map(|(at, line)| format!("{}:{}: {}", path.display(), at + 1, line.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        raw.is_empty(),
        "lines written past the log's writer: {raw:#?}"
    );
}

/// What says a line on the node's own stderr or stdout other than
/// through `said!`, which escapes it first.
const LINK_RAW: [&str; 8] = [
    "eprintln!(",
    "eprint!(",
    "println!(",
    "print!(",
    "dbg!(",
    "stderr()",
    "stdout()",
    "lines::say(",
];

#[test]
fn the_link_prints_only_through_said() {
    let folder = src().join("link");
    // Those in the folders under it too, so a piece cut from a file
    // there into a folder is held as it was. A folder or a file of
    // tests alone is left, as a file's own `mod tests` is below.
    let mut files = Vec::new();
    walk(&folder, &["tests", "tests.rs"], &mut files);
    files.sort();
    assert!(files.len() > 1, "the link's files are found: {files:?}");
    for path in files {
        let file = path.display();
        let source = std::fs::read_to_string(&path).expect("a file of the link's is read");
        let code = source
            .split_once("\n#[cfg(test)]\nmod tests {\n")
            .map_or(source.as_str(), |(code, _)| code);
        let raw: Vec<&str> = code
            .lines()
            .filter(|line| LINK_RAW.iter().any(|printing| line.contains(printing)))
            .collect();
        assert!(
            raw.is_empty(),
            "{file} prints other than through said!: {raw:?}"
        );
    }
}

/// What says a line, or writes to the log, other than through `said!`:
/// the node's own stderr, or a child's left to write to it.
const SHARE_RAW: [&str; 7] = [
    "print!(",
    "println!(",
    "write!(",
    "writeln!(",
    "stderr()",
    "Stdio::inherit",
    "dbg!(",
];

#[test]
fn the_exchange_and_its_clones_print_only_through_said() {
    let share = src().join("share");
    // The exchange's folder too, so a piece cut from its file into
    // that folder is held as it was; its tests there are left.
    let mut files = vec![share.join("exchange.rs"), share.join("clones.rs")];
    walk(&share.join("exchange"), &["tests", "tests.rs"], &mut files);
    for path in files {
        let file = path.display();
        let source = std::fs::read_to_string(&path).expect("a file of the share's is read");
        let code = code(&source);
        let raw: Vec<&str> = code
            .lines()
            .filter(|line| SHARE_RAW.iter().any(|printing| line.contains(printing)))
            .collect();
        assert!(
            raw.is_empty(),
            "{file} prints other than through said!: {raw:?}"
        );
        // A child whose stderr is never set writes to the log, so each
        // one started sets it to a pipe or to nothing.
        let started = code.matches("Command::new(").count();
        let set = code.matches(".stderr(Stdio::piped())").count()
            + code.matches(".stderr(Stdio::null())").count();
        assert!(
            started <= set,
            "{file} starts {started} children but keeps {set} from the log"
        );
    }
}
