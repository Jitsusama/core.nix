//! No test under `src` reads the source, or what is written beside
//! it, such as `PROTOCOL.md` and its pages under `protocol/`.

use super::{src, walk};

/// The two names a taking-in of a file as text goes by, each short of
/// its bracket. `scripts/red-first.sh` reads such a name with its
/// bracket as a file named for the compiler, and one with no string
/// on its line or the two under it sets every pin of a head aside:
/// from the 869th main until this was written so, a line of this
/// file that spelled the two with their brackets, no string under
/// it, did, and every head's pins were judged as reds.
const TAKES_IN: [&str; 2] = ["include_str!", "include_bytes!"];

/// Whether `line`, a line of a source, reads the crate's sources: it
/// names the folder cargo builds from, or takes a Rust file in as text.
/// Those two spellings alone, each on one line: a read by a path from
/// the folder a test runs in, by `file!()`, or by a taking-in whose
/// path is on the line after, is not seen.
fn reads_the_source(line: &str) -> bool {
    line.contains("CARGO_MANIFEST_DIR")
        || (TAKES_IN.iter().any(|taking| line.contains(taking)) && line.contains(".rs\""))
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
         tests/sources/, which the checks a merge waits for run: \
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

/// Each line under src that takes PROTOCOL.md, or a page of it under
/// protocol/, in as text: the file under src, then the line. The spellings [`reads_the_source`] sees
/// of a taking-in, each on one line, and no other.
fn takings_in_of_what_is_written() -> Vec<String> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &[], &mut found);
    found.sort();
    found
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let file = path.strip_prefix(&src).expect("a file under src");
            text.lines()
                .map(str::trim)
                .filter(|line| !line.starts_with("//"))
                .filter(|line| TAKES_IN.iter().any(|taking| line.contains(taking)))
                .filter(|line| line.contains("PROTOCOL.md\"") || line.contains("protocol/"))
                .map(|line| format!("{}: {line}", file.display()))
                .collect::<Vec<_>>()
        })
        .collect()
}

// 9 December 2026: five tests of the library's read PROTOCOL.md
// against the crate's own values, and the checks a merge waits for
// build no test of the library's, so the document and a value could
// part at a merge whose checks were green. Four are tests of
// tests/written.rs now, which those checks run. The link's stayed a
// while, the two refusals it read being worded inside the link; they
// are public words now (src/link/too_old.rs), and it is there too.
#[test]
fn no_test_under_src_reads_what_is_written() {
    assert_eq!(
        takings_in_of_what_is_written(),
        Vec::<String>::new(),
        "a test that reads PROTOCOL.md against the crate lives in \
         tests/written.rs, which the checks a merge waits for run"
    );
}
