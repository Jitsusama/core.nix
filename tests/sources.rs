//! What the crate's sources may not hold, read from the sources alone.
//!
//! A test that reads the source alone lives here: it calls no code of
//! the crate, so beside a build of the command's tests it adds seconds,
//! and the checks a merge waits for run this file beside those tests
//! (nix/checks.nix), where the library's own tests are left for main.
//!
//! Long because a test that lets files by names each of them in full,
//! and one file is what those checks run.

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

/// `code` without the lines that are a comment alone, so what a
/// test counts there is what the program runs. A comment after code
/// on its line, and one between `/*` and `*/`, is read as code
/// still: the source these tests read writes neither.
fn uncommented(code: &str) -> String {
    let runs: Vec<&str> = code
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    runs.join("\n")
}

// Our council on that helper (000094, F3, F7, F13 and F22) and the
// keeper of this file: nothing failed were it to strike nothing, and
// it reads a comment after code, or one in a block, as code. Held as
// it is, so a change to either is seen.
#[test]
fn only_a_line_that_is_a_comment_alone_is_struck_from_what_runs() {
    let code = "a();\n    // b();\nc(); // d();\n/* e(); */\n/// f\ng();";
    assert_eq!(
        uncommented(code),
        "a();\nc(); // d();\n/* e(); */\ng();",
        "a comment on a line of its own is struck, a doc comment too, and no other"
    );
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
        ["hidden.rs", "wire.rs"],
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

/// Each line under src that takes PROTOCOL.md in as text: the file
/// under src, then the line. The spellings [`reads_the_source`] sees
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
                .filter(|line| line.contains("PROTOCOL.md\""))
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

/// Each line of the crate's code, its tests apart, that says who
/// keeps copies on a link otherwise than by naming nobody or by
/// declaring the field: the file under src, then the line.
fn marks_of_copies() -> Vec<String> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    found.sort();
    // The command's own two are the word a start line says, as it
    // is parsed and as the node holds it: neither is a link's.
    let plain = [
        "keeps_copies: None,",
        "pub keeps_copies: Option<Held>,",
        "keeps_copies: bool,",
        "keeps_copies: Option<Keeper>,",
    ];
    found
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let file = path.strip_prefix(&src).expect("a file under src");
            before_its_tests(&text)
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with("keeps_copies:") || line.starts_with("pub keeps_"))
                .filter(|line| !plain.contains(line))
                .map(|line| format!("{}: {line}", file.display()))
                .collect::<Vec<_>>()
        })
        .collect()
}

// The second commit of home's half: a link is the machine's that
// keeps copies by the dial held to its file of keys and by nothing
// else, so the mark is laid in one place, beside the mark of a
// worker, and every other way in says nobody keeps copies there.
#[test]
fn a_link_is_marked_the_machines_that_keeps_copies_by_the_held_dial_alone() {
    assert_eq!(
        marks_of_copies(),
        ["link/dial.rs: keeps_copies: self.held.clone(),"],
        "one line of the crate's code lays the mark, the held dial's"
    );
    let dial = std::fs::read_to_string(src().join("link/dial.rs")).expect("the dial");
    let laid = "worker: self.held.is_some(),\n            keeps_copies: self.held.clone(),";
    assert!(
        before_its_tests(&dial).contains(laid),
        "and it lays the mark of a worker with it, by the same dial"
    );
}

/// The body of the function `opening` begins in `code`, as far as the
/// first line after it that closes a function of a type's own.
fn body_of<'a>(code: &'a str, opening: &str) -> &'a str {
    let from = code.find(opening).expect("the function is there");
    let rest = &code[from..];
    let to = rest.find("\n    }\n").or_else(|| rest.find("\n}\n"));
    &rest[..to.expect("the function ends")]
}

// Round council-20261209T055013142-000041 (F1, F7, F12, F17): the
// test a merge waits for reads the list of words a dial over SSH
// says, so the dial must run that list and no other word, or the
// list is proved and the command isn't.
#[test]
fn a_dial_over_ssh_runs_the_one_list_of_words_and_no_other() {
    let dial = std::fs::read_to_string(src().join("link/dial.rs")).expect("the dial");
    let code = before_its_tests(&dial);
    let body = body_of(
        &code,
        "    fn spawn_through(&self, program: &str, realm: &str)",
    );
    assert!(
        body.contains("ssh.args(self.dialled(realm));"),
        "SSH is given the list: {body}"
    );
    let given = body.matches(".arg(").count() + body.matches(".args(").count();
    assert_eq!(given, 1, "and no word beside it: {body}");
}

// The same round (F4, F13, F23): a node asks whether the file of
// keys it was told of may be kept to before it does anything else,
// so none starts a dial held to a file others may write.
#[test]
fn a_node_asks_of_its_file_of_keys_before_all_else_it_does() {
    let command = std::fs::read_to_string(src().join("main.rs")).expect("the command");
    let code = before_its_tests(&command);
    let body = body_of(&code, "\nfn run_node(");
    let first = body.lines().nth(2).map(str::trim);
    assert_eq!(
        first,
        Some("node.keeper_held()?;"),
        "the first thing a node does as it runs: {body}"
    );
}

// Council 000082 (F1, F7, F11 and F17): a hang-up notice sends a
// room's reader to the record `mycelium holds` prints first, which is
// its own hold only where its node answered. Where it did not, the
// command says so and the notice repeats those words, so a reader
// knows them when it meets them: the two are held to one spelling.
#[test]
fn a_notice_repeats_what_the_command_says_of_a_hold_its_node_did_not_answer() {
    let words = "the hold this runs in wasn't read of its node";
    for file in ["main.rs", "node/worker/unsaid/notice.rs"] {
        let text = std::fs::read_to_string(src().join(file)).expect("a source");
        assert!(
            before_its_tests(&text).contains(words),
            "{file} says {words:?}"
        );
    }
}

// Our council on the command's second place for those words (000088,
// F3 and F8): each place spelt them out, so the test above passed
// where either drifted from the notice. The command writes them
// once.
#[test]
fn the_command_writes_the_words_of_a_hold_its_node_did_not_answer_once() {
    let words = "the hold this runs in wasn't read of its node";
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    assert_eq!(
        before_its_tests(&text).matches(words).count(),
        1,
        "written once in main.rs"
    );
}

// Our council on that test (000090, F2, F5, F12 and F17): it counts
// the words as they are, so one of the two places could say them
// otherwise, off the constant, and both tests above would pass on
// the constant alone. Each place says the line by the constant. Our
// council on this test (000092, F5, F8, F12, F16 and F17): it read
// comments as code, so a place left in a comment kept it passing
// where the place that runs said other words, and its messages said
// nothing of what to look for. It reads the lines that run.
#[test]
fn each_place_that_says_a_hold_was_not_read_says_it_by_the_one_constant() {
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    let said = r#"tell!("{HOLD_UNREAD}: {why}")"#;
    assert_eq!(
        code.matches(said).count(),
        2,
        "main.rs says a hold unread in two places, each as {said}: where its node was \
         not asked, and where a room's node answered none; a third place, or one that \
         says it otherwise, is to be held here too"
    );
    for says in ["fn held_roomed(", "own_hold_unasked(named.is_some(), held)"] {
        let (_, after) = code.split_once(says).unwrap_or_else(|| {
            panic!(
                "main.rs holds {says} no more: name here, in its place, where a hold \
                 unread is now said"
            )
        });
        let near: String = after.lines().take(6).collect();
        assert!(
            near.contains("{HOLD_UNREAD}"),
            "within six lines of {says} the line is said by the constant"
        );
    }
}

// The Mac's keeper (9 December 2026): a device read off a file's
// record as Linux types it, then asked its two numbers by calls that
// take it as the system types it, compiled on Linux and on no Mac,
// where the type is narrower; no check on Linux builds for a Mac, so
// mains went on for hours that no Mac could build. Each such call
// takes the `st_dev` of the system's own stat, whose type is the
// call's on every system. It leans on each call standing on one
// line with what it takes, as the formatter lays them.
#[test]
fn a_devices_numbers_are_read_off_the_systems_own_stat() {
    let mut sources = Vec::new();
    walk(&src(), &[], &mut sources);
    let mut reads = 0;
    for path in sources {
        let text = std::fs::read_to_string(&path).expect("a source");
        for line in uncommented(&text).lines() {
            let calls = ["fs::major(", "fs::minor("];
            if !calls.iter().any(|call| line.contains(call)) {
                continue;
            }
            reads += 1;
            assert!(
                line.contains(".st_dev)"),
                "{} asks a device's number of what is no `st_dev` of the system's own \
                 stat, which a Mac doesn't compile: {}",
                path.display(),
                line.trim()
            );
        }
    }
    assert!(
        reads >= 2,
        "the sources ask a device's numbers where a done file's holder is found; this \
         found {reads} such lines, so it looked at none"
    );
}

/// Whether `body` names the frame `kind`, and no longer kind that
/// opens with its letters.
fn names_the_kind(body: &str, kind: &str) -> bool {
    let named = format!("Frame::{kind}");
    body.match_indices(&named)
        .any(|(at, found)| !body[at + found.len()..].starts_with(char::is_alphanumeric))
}

// The filter on what crosses a link with the machine that keeps
// copies (10 December 2026), the lead's term on its design: what
// crosses is an allow-list in the code as on the page, a kind of
// frame added later crosses neither way, and one test fails when a
// kind is laid where it would cross. The arms that answer anything
// but no are held here letter for letter and line for line, every
// kind the link has is named, and none is answered for unnamed.
#[test]
fn every_kind_of_frame_is_named_where_a_link_of_copies_asks_what_crosses_it() {
    let link = std::fs::read_to_string(src().join("link/mod.rs")).expect("the link");
    let from = link
        .find("\npub enum Frame {\n")
        .expect("the link's frames");
    let kinds: Vec<&str> = link[from..]
        .lines()
        .skip(2)
        .take_while(|line| *line != "}")
        .filter(|line| line.starts_with("    ") && !line.starts_with("     "))
        .map(str::trim)
        .filter(|line| line.starts_with(char::is_uppercase))
        .map(|line| line.split(['(', ' ', ',', '{']).next().unwrap_or_default())
        .collect();
    assert!(
        kinds.len() > 30 && kinds.contains(&"Hello") && kinds.contains(&"Carries"),
        "the link's kinds are read: {kinds:?}"
    );
    let copies = std::fs::read_to_string(src().join("link/copies.rs")).expect("the rule");
    let code = before_its_tests(&copies);
    let opening = "pub(super) const fn crosses(frame: &Frame, side: Side, way: Way) -> bool {";
    let asked = code.find(opening).map(|from| &code[from..]);
    let body = asked
        .and_then(|rest| rest.find("\n}\n").map(|to| &rest[..to]))
        .unwrap_or_default();
    assert!(
        !body.is_empty(),
        "what crosses is asked by which end this is and which way a frame goes"
    );
    let unnamed: Vec<&&str> = (kinds.iter())
        .filter(|kind| !names_the_kind(body, kind))
        .collect();
    assert!(unnamed.is_empty(), "each kind is named there: {unnamed:?}");
    assert!(
        !body.contains("_ =>"),
        "and no arm answers for a kind it does not name: {body}"
    );
    let crossing = [
        "Frame::Hello(_) | Frame::Machine(_) => true,",
        "Frame::Share(_) => matches!(side, Side::Dialled),",
        "Frame::Hypha { .. } => matches!((side, way), (Side::DialledIn, Way::Said)),",
        "Frame::Started { .. } => matches!((side, way), (Side::DialledIn, Way::Heard)),",
    ];
    // Each whole on its line, first in the one match that is all
    // the function holds: a kind laid at the front of such an arm,
    // or answered ahead of the match, fails here (our council,
    // 000071).
    let laid = crossing.map(|arm| format!("        {arm}\n")).concat();
    assert!(
        body.starts_with(&format!(
            "{opening}\n    match frame {{\n{laid}        Frame::"
        )),
        "what crosses is said by these arms and no other, ahead of the one that answers \
         no: {body}"
    );
    assert_eq!(
        body.matches("=>").count(),
        crossing.len() + 1,
        "and every other kind is in the one arm that answers no: {body}"
    );
    assert!(
        body.trim_end().ends_with("=> false,\n    }"),
        "which is the last: {body}"
    );
}

/// Whether `line` reads a field `at` or a key `"at"`: the letters
/// `.at` where no longer name and no call goes on from them and no
/// range ends in them, or `["at"]`, or `get("at")`.
fn reads_an_at(line: &str) -> bool {
    let goes_on = |next: char| next.is_ascii_alphanumeric() || next == '_' || next == '(';
    let field = line.match_indices(".at").any(|(found, letters)| {
        !line[..found].ends_with('.') && !line[found + letters.len()..].starts_with(goes_on)
    });
    field || line.contains("[\"at\"]") || line.contains("get(\"at\")")
}

/// Whether `code` names a `Session`, and no longer name that holds
/// those letters.
fn names_a_session(code: &str) -> bool {
    let named = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    code.match_indices("Session").any(|(found, name)| {
        !code[..found].ends_with(named) && !code[found + name.len()..].starts_with(named)
    })
}

// Held as they read, so a change to either is seen: a call, a longer
// name and the end of a range read no `at`, and a name that only
// holds a session's letters names none.
#[test]
fn a_read_of_an_at_and_the_name_of_a_session_are_told_by_their_letters() {
    let reads = [
        "one.at.parse()",
        "    .at",
        "went_on(&one.at, now)",
        "body[\"at\"]",
        "said.get(\"at\")",
    ];
    for line in reads {
        assert!(reads_an_at(line), "an `at` is read: {line}");
    }
    let reads_none = [
        "shared.at(path)",
        "one.attach()",
        "line.at_most",
        "words[..at]",
        "let at = now;",
    ];
    for line in reads_none {
        assert!(!reads_an_at(line), "no `at` is read: {line}");
    }
    assert!(
        names_a_session("fn of(session: &Session) {}"),
        "a session is named"
    );
    assert!(
        !names_a_session("SessionEnded, a_Session, Sessions"),
        "a longer name names none"
    );
}

/// The files outside the tests that read when a session's presence
/// says it was written, its `at`, each with what it reads it for. Where
/// the session is another machine's that time is the far machine's
/// word, held back as long as the link's note says (src/link/paced.rs),
/// so PROTOCOL.md lists what is read by it, and our councils have
/// found that list short. When this was written a build with
/// `Session::at` named anew refused sixteen files, each named here; the
/// seventeenth, the worker's seats, reads it off the presence's body.
const READS_A_SESSIONS_AT: [(&str, &str); 17] = [
    (
        "carry/easing.rs",
        "whether a parked lane was written since the boot a look names",
    ),
    (
        "health.rs",
        "whether a presence left saying it runs was written within a day",
    ),
    (
        "mesh.rs",
        "lays it on the session from what its presence says",
    ),
    (
        "node/ended/asked.rs",
        "an end is the one asked of while its time is the same",
    ),
    (
        "node/ended/every.rs",
        "how long a session that left for another machine may say nothing here",
    ),
    (
        "node/ended/goings.rs",
        "dates a going at a node's first look, and knows one going from the next",
    ),
    (
        "node/ended/lost.rs",
        "which of two words was written later, and whether a loss is a day old",
    ),
    (
        "node/ended/mod.rs",
        "whether an end is too old or ahead to tell, and the time its record keeps",
    ),
    (
        "node/feeding.rs",
        "which parked session at a desk was written last",
    ),
    (
        "node/idle.rs",
        "the one mark of a lane's idleness where it says no other",
    ),
    (
        "node/mod.rs",
        "when a session spoke last, what a going and a leaving are dated by, when it was heard",
    ),
    ("node/network.rs", "when an address was last heard"),
    (
        "node/standing.rs",
        "whether a session elsewhere was written since this machine booted",
    ),
    ("node/team.rs", "when a team's members were last heard"),
    (
        "node/turns.rs",
        "whether a session was heard from since its turn began",
    ),
    (
        "node/worker/rouse/seat.rs",
        "which end under a name was written last, and what it left",
    ),
    (
        "state.rs",
        "which of two sessions under one id was written last",
    ),
];

/// The files that name a `Session` and read an `at`, by
/// [`names_a_session`] and [`reads_an_at`], where the `at` is another
/// record's: a message's, a carry's, an outcome's, a turn's, a
/// steer's. The same build refused none of them.
const READS_ANOTHERS_AT: [&str; 27] = [
    "balance/mod.rs",
    "balance/pack.rs",
    "carry/ease.rs",
    "carry/kept.rs",
    "carry/sleep.rs",
    "carry/through.rs",
    "link/mod.rs",
    "main.rs",
    "networks/made.rs",
    "networks/mod.rs",
    "node/arrival.rs",
    "node/asked_carry.rs",
    "node/begins_again.rs",
    "node/comes_back.rs",
    "node/document/cells.rs",
    "node/document/open.rs",
    "node/ended/finding.rs",
    "node/secret_asks.rs",
    "node/sensing.rs",
    "node/starts.rs",
    "node/tie/mod.rs",
    "node/worker/unsaid.rs",
    "node/worker/unsaid/notice.rs",
    "node/woven.rs",
    "rejoin.rs",
    "steer.rs",
    "swarm/steers.rs",
];

// A lead's ruling of 10 December 2026: the places that read a
// session's `at` are listed, and a new one fails until it is named
// here with why. Read by the letters alone, so it sees a file, not a
// line: a new read in a file named already goes unseen, as does one
// in a file that never writes `Session`, and the store, which keeps
// the time, is not among them. The command is read too.
#[test]
fn a_file_that_reads_a_sessions_at_is_named_here_with_what_it_reads_it_for() {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    let mut reads: Vec<String> = found
        .into_iter()
        .filter(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let code = uncommented(&before_its_tests(&text));
            names_a_session(&code) && code.lines().any(reads_an_at)
        })
        .map(|path| {
            let under = path.strip_prefix(&src).expect("a source under src");
            under.display().to_string()
        })
        .collect();
    reads.sort();
    let mut named: Vec<String> = (READS_A_SESSIONS_AT.iter())
        .map(|(file, _)| (*file).to_owned())
        .chain(READS_ANOTHERS_AT.iter().map(|file| (*file).to_owned()))
        .collect();
    named.sort();
    assert_eq!(
        reads, named,
        "a file that newly names a session and reads an `at` is named here: with what it \
         reads it for where the `at` is a session's, which PROTOCOL.md then lists where \
         the session may be another machine's; among the others where it is not"
    );
    for (file, why) in READS_A_SESSIONS_AT {
        assert!(!why.is_empty(), "{file} says what it reads the time for");
    }
}
