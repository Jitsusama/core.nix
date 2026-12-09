//! What the crate's sources may not hold, read from the sources alone.
//!
//! A test that reads the source alone lives here: it calls no code of
//! the crate, so beside a build of the command's tests it adds seconds,
//! and the checks a merge waits for run this file beside those tests
//! (nix/checks.nix), where the library's own tests are left for main.

use std::path::{Path, PathBuf};

/// The crate's folder of sources.
fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every Rust file under `folder`, but for those under a folder `left`
/// names and those `left` names themselves.
fn walk(folder: &Path, left: &[&str], found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("the crate's sources") {
        let path = entry.expect("an entry").path();
        if left
            .iter()
            .any(|name| path.file_name().is_some_and(|file| file == *name))
        {
            continue;
        }
        if path.is_dir() {
            walk(&path, left, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// `text`, a source, as far as its tests, which begin at a line `mod
/// tests {` alone at the file's own level: a `mod tests;` or `mod
/// tests_more` names other code and goes on, and a test module nested in
/// code, as a platform's own is, leaves the code after it.
fn before_its_tests(text: &str) -> String {
    let before: Vec<&str> = text
        .lines()
        .take_while(|line| *line != "mod tests {")
        .collect();
    before.join("\n")
}

// #711's round (B): a test module nested in code ended the read, so
// the code after it went unread.
#[test]
fn a_sources_tests_begin_only_at_its_own_level() {
    let source = "fn a() {}\nmod mac {\n    mod tests {\n    }\n    fn b() {}\n}\nmod tests {\n    fn c() {}\n}";
    assert_eq!(
        before_its_tests(source),
        "fn a() {}\nmod mac {\n    mod tests {\n    }\n    fn b() {}\n}",
        "the code after a nested test module read, the file's own tests not"
    );
}

/// The crate's sources outside the log's writer, src/lines.rs, and the
/// command, each read as far as its tests, as [`before_its_tests`] says.
fn sources_before_their_tests() -> Vec<(PathBuf, String)> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    found
        .into_iter()
        .filter(|path| *path != src.join("lines.rs") && *path != src.join("main.rs"))
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let before = before_its_tests(&text);
            (path, before)
        })
        .collect()
}

/// Many lines quote what another machine, a provider or a worker
/// said, so each goes through the log's writer, src/lines.rs, which
/// escapes it: none written to stderr another way can draw a line of
/// its own. main.rs is a crate of its own, and src/lines.rs is the
/// writer. A child handed our stderr by name, `Stdio::inherit`, writes
/// there raw too, so that fails as well, but for the holder's own line
/// in hold/start.rs, whose child is this crate and says its lines
/// through the writer. A child whose stderr is never set inherits it
/// unnamed, which this doesn't catch.
#[test]
fn no_line_outside_the_tests_reaches_stderr_but_through_the_logs_writer() {
    let ways = ["eprintln!", "eprint!", "dbg!", "stderr()", "Stdio::inherit"];
    let holder = Path::new("src/hold/start.rs");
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
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("the link's folder is read")
        .map(|entry| entry.expect("a file of the link's").path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "rs"))
        .collect();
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

/// The code of `source` but for its tests module, whose lines are
/// indented, so the first line closing at the margin after its start
/// closes it.
fn code(source: &str) -> String {
    let Some((before, tests)) = source.split_once("\n#[cfg(test)]\nmod tests {\n") else {
        return source.to_owned();
    };
    let after = tests.split_once("\n}\n").map_or("", |(_, after)| after);
    format!("{before}\n{after}")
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
    for file in ["exchange.rs", "clones.rs"] {
        let source = std::fs::read_to_string(src().join("share").join(file))
            .expect("a file of the share's is read");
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

#[test]
fn the_guard_reads_the_code_on_both_sides_of_the_tests() {
    let source = "fn a() {}\n#[cfg(test)]\nmod tests_support {}\n\
                  #[cfg(test)]\nmod tests {\n    fn t() { eprintln!(\"ok\") }\n}\n\
                  fn b() { eprint!(\"raw\") }\n";
    let code = code(source);
    assert!(code.contains("mod tests_support"), "{code}");
    assert!(!code.contains("\"ok\""), "{code}");
    assert!(code.contains("eprint!(\"raw\")"), "{code}");
}

/// Whether `line`, a line of a source, reads the crate's sources: it
/// names the folder cargo builds from, or takes a Rust file in as text.
/// Those two spellings alone, each on one line: a read by a path from
/// the folder a test runs in, by `file!()`, or by a taking-in whose
/// path is on the line after, is not seen.
fn reads_the_source(line: &str) -> bool {
    let takes_in = ["include_str!(", "include_bytes!("];
    line.contains("CARGO_MANIFEST_DIR")
        || (takes_in.iter().any(|taking| line.contains(taking)) && line.contains(".rs\""))
}

// The 797th main to the 800th: a test of the library's that read the
// source failed at main four mains running, since the checks a merge
// waits for build no test of the library's. One written there again
// would be as unread, so none is: it is written here, which they run.
#[test]
fn no_test_under_src_reads_the_source() {
    let mut found = Vec::new();
    walk(&src(), &[], &mut found);
    assert!(found.len() > 1, "the crate's sources are found: {found:?}");
    let reading: Vec<String> = found
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            text.lines()
                .enumerate()
                .filter(|(_, line)| !line.trim_start().starts_with("//"))
                .filter(|(_, line)| reads_the_source(line))
                .map(|(at, line)| format!("{}:{}: {}", path.display(), at + 1, line.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        reading.is_empty(),
        "these lines under src name the folder cargo builds from or take a \
         Rust file in as text: a test that reads the source alone lives in \
         tests/sources.rs, which the checks a merge waits for run: \
         {reading:#?}"
    );
}

#[test]
fn a_line_that_reads_the_source_is_told_from_one_that_reads_what_is_written() {
    assert!(reads_the_source(
        "let src = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"src\");"
    ));
    assert!(reads_the_source(
        "(\"clones.rs\", include_str!(\"clones.rs\")),"
    ));
    assert!(!reads_the_source(
        "let written = include_str!(\"../../PROTOCOL.md\");"
    ));
    assert!(!reads_the_source("let source = read(\"clones.rs\");"));
}
