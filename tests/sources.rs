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

/// The letters a key `"at"` is read, taken out or told apart by.
const KEYED_AT: &[&str] = &[
    "[\"at\"]",
    "get(\"at\")",
    "remove(\"at\")",
    "pointer(\"/at\")",
    "== \"at\"",
];

/// Whether `line` reads or sets a field `at` or a key `"at"`: the
/// letters `.at` where no longer name and no call goes on from them
/// and no range ends in them, or the key by one of [`KEYED_AT`], or
/// the field bound or laid in a `Session {` on that line. Told by its
/// letters, so one set, and one in a string, is taken as one read.
fn reads_an_at(line: &str) -> bool {
    let goes_on = |next: char| next.is_ascii_alphanumeric() || next == '_' || next == '(';
    let field = line.match_indices(".at").any(|(found, letters)| {
        !line[..found].ends_with('.') && !line[found + letters.len()..].starts_with(goes_on)
    });
    let keyed = KEYED_AT.iter().any(|letters| line.contains(letters));
    let bound = line.split_once("Session {").is_some_and(|(_, fields)| {
        fields.split([',', '{', '}']).any(|field| {
            let field = field.trim();
            field == "at" || field.starts_with("at:")
        })
    });
    field || keyed || bound
}

/// Whether `code` names `name`, and no longer name that holds its
/// letters.
fn names(code: &str, name: &str) -> bool {
    let named = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    code.match_indices(name).any(|(found, letters)| {
        !code[..found].ends_with(named) && !code[found + letters.len()..].starts_with(named)
    })
}

// Held as they read, so a change to either is seen: a call, a longer
// name and the end of a range read no `at`, and a name that only
// holds a session's letters names none. Our council (000138): each
// rule is held past its first find on a line, a write and a string
// are taken on purpose, and what the letters miss is held as missed.
#[test]
fn a_read_of_an_at_and_the_name_of_a_session_are_told_by_their_letters() {
    let reads = [
        "one.at.parse()",
        "    .at",
        "went_on(&one.at, now)",
        "body[\"at\"]",
        "said.get(\"at\")",
        "shared.at(one.at)",
        "one.at = one.at.max(gone);",
        "steer[\"at\"] = at.into();",
        "fields.remove(\"at\");",
        "presence.pointer(\"/at\")",
        "said.iter().all(|(word, says)| word == \"at\" || kept.get(word) == Some(says))",
        "let Session { at, machine, .. } = session;",
        "Some(Session { id, at: now.to_string() })",
        "file.with_file_name(\".at.new\")",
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
        "Session { id, machine, state }",
    ];
    for line in reads_none {
        assert!(!reads_an_at(line), "no `at` is read: {line}");
    }
    let missed = [
        "            at,",
        "self.sessions.get(&session.id) != Some(&session)",
        "seat.spoke.unwrap_or(seat.since)",
    ];
    for line in missed {
        assert!(
            !reads_an_at(line),
            "missed, and said so above the lists: a field bound on a line of its own, a \
             whole session held against another, the time handed on under another name: \
             {line}"
        );
    }
    assert!(
        names("fn of(session: &Session) {}", "Session"),
        "a session is named"
    );
    assert!(
        names(
            "use crate::record::{Session, State as SessionState};",
            "Session"
        ),
        "and named though a longer name comes first or last on its line"
    );
    assert!(
        !names(
            "SessionEnded, a_Session, Sessions, FarSession, parentSession",
            "Session"
        ),
        "a longer name names none"
    );
}

/// `text`, a source, but for each tests module at its own level,
/// whatever its visibility: from the line that opens it to the first
/// line after that closes at the margin. Unlike [`before_its_tests`]
/// it reads the code after a file's tests too.
fn outside_its_tests(text: &str) -> String {
    let opens = |line: &str| {
        line.strip_suffix("mod tests {").is_some_and(|before| {
            before.is_empty() || (before.starts_with("pub") && before.ends_with(' '))
        })
    };
    let mut within = false;
    let mut kept = Vec::new();
    for line in text.lines() {
        if within {
            within = line != "}";
        } else if opens(line) {
            within = true;
        } else {
            kept.push(line);
        }
    }
    kept.join("\n")
}

/// The modules `text` names in a file of their own under a
/// `#[cfg(test)]` line.
fn mods_for_tests_alone(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines
        .windows(2)
        .filter(|pair| pair[0] == "#[cfg(test)]")
        .filter_map(|pair| {
            let (before, name) = pair[1].strip_suffix(';')?.rsplit_once("mod ")?;
            (before.is_empty() || before.starts_with("pub")).then_some(name)
        })
        .collect()
}

/// The paths among `sources` a `#[cfg(test)]` line alone lets into
/// the build: for each module so named, its file, and its folder,
/// beside the file that names it or under that file's own folder.
fn built_for_tests_alone(sources: &[PathBuf]) -> Vec<PathBuf> {
    let mut alone = Vec::new();
    for path in sources {
        let text = std::fs::read_to_string(path).expect("a source");
        let roots = ["mod.rs", "lib.rs", "main.rs"];
        let folder = if roots.iter().any(|root| path.ends_with(root)) {
            path.parent().expect("a source's folder").to_owned()
        } else {
            path.with_extension("")
        };
        for name in mods_for_tests_alone(&text) {
            alone.push(folder.join(format!("{name}.rs")));
            alone.push(folder.join(name));
        }
    }
    alone
}

/// The Rust files under `src` that the build takes outside its
/// tests: none under a folder `tests`, no `tests.rs`, and none a
/// `#[cfg(test)]` line alone lets in ([`built_for_tests_alone`]).
fn sources_that_run(src: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(src, &["tests", "tests.rs"], &mut found);
    let alone = built_for_tests_alone(&found);
    found.retain(|path| !alone.iter().any(|tests| path.starts_with(tests)));
    found
}

// A fault of my own hand: with no file left out for being built for
// tests alone every case here passed, since none of those files
// reads an `at` today. Held against the tree as it stands: one named
// beside the file that says it and one under that file's own folder.
#[test]
fn a_file_a_cfg_test_line_alone_lets_in_is_no_source_that_runs() {
    let src = src();
    let runs = sources_that_run(&src);
    for file in ["mesh.rs", "store/mod.rs", "link/hyphae.rs"] {
        assert!(runs.contains(&src.join(file)), "{file} runs");
    }
    for file in [
        "stand_in.rs",
        "store/memory.rs",
        "hold/record_tests.rs",
        "link/hyphae/counted.rs",
    ] {
        let path = src.join(file);
        assert!(path.is_file(), "{file} stands, or this holds nothing");
        assert!(!runs.contains(&path), "{file} is built for tests alone");
    }
}

/// Whether `text`, a source, names a `Session` or a `Presence` and
/// reads an `at` ([`reads_an_at`]), in what runs outside its tests.
fn reads_a_sessions_at(text: &str) -> bool {
    let code = uncommented(&outside_its_tests(text));
    (names(&code, "Session") || names(&code, "Presence")) && code.lines().any(reads_an_at)
}

// My own faults laid in the case below, and our council on it
// (000138): a read after a file's tests passed unseen, a tests module
// that says its visibility was read as code, and nothing held that a
// comment and a test are left out.
#[test]
fn a_sessions_at_is_read_in_what_runs_on_either_side_of_a_files_tests() {
    let read = "    one.at.parse().ok()";
    let tests = |opening: &str| format!("#[cfg(test)]\n{opening}\n{read}\n}}");
    let named = "use crate::record::Session;";
    let whole = |parts: &[&str]| parts.join("\n");
    assert!(
        reads_a_sessions_at(&whole(&[named, read])),
        "read in code that names a session"
    );
    assert!(
        reads_a_sessions_at(&whole(&["use crate::store::Presence;", read])),
        "or a presence"
    );
    assert!(
        !reads_a_sessions_at(&whole(&["use crate::record::Lost;", read])),
        "and not where neither is named"
    );
    assert!(
        !reads_a_sessions_at(&whole(&[named, "    // one.at.parse().ok()"])),
        "a comment reads none"
    );
    assert!(
        !reads_a_sessions_at(&whole(&["// A Session's time.", read])),
        "nor names one"
    );
    for opening in [
        "mod tests {",
        "pub(super) mod tests {",
        "pub(crate) mod tests {",
    ] {
        assert!(
            !reads_a_sessions_at(&whole(&[named, &tests(opening)])),
            "a file's tests read none: {opening}"
        );
        assert!(
            reads_a_sessions_at(&whole(&[named, &tests(opening), read])),
            "the code after them does: {opening}"
        );
    }
    assert!(
        reads_a_sessions_at(&whole(&[
            named,
            "mod mac {",
            "    mod tests {",
            read,
            "    }",
            "}"
        ])),
        "a tests module nested in code is read as code, as its file's own is not"
    );
    assert_eq!(
        mods_for_tests_alone(
            "#[cfg(test)]\nmod stand_in;\n    #[cfg(test)]\n    pub mod memory;\nmod held;\n\
             #[cfg(test)]\nmod tests {\n#[cfg(test)]\nuse std::fs;"
        ),
        ["stand_in", "memory"],
        "a module in a file of its own under the line, whatever its visibility, and no other"
    );
}

/// The files outside the tests that read when a session's presence
/// says it was written, its `at`, each with what it reads it for. Where
/// the session is another machine's that time is the far machine's
/// word, held back as long as the link's note says (src/link/paced.rs),
/// so PROTOCOL.md lists what is read by it, and our councils have
/// found that list short. A build with `Session::at` named anew
/// refused sixteen files of the library, each named here. It is read
/// off a presence's body too, by the worker's seats, the node and the
/// store, and off the loss it was laid on, by the notice of one (our
/// council, 000138). Which list a file is on, and what its words say,
/// is its writer's and a reader's to judge: nothing here holds it.
const READS_A_SESSIONS_AT: &[(&str, &str)] = &[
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
        "node/begun_died.rs",
        "whether a session of this machine's, begun again in a hold that ended, was \
         written since that begin",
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
        "node/ended/finding.rs",
        "the time a cell is told a lane lost elsewhere was last written, off the loss",
    ),
    (
        "node/ended/lost.rs",
        "which of two words was written later, the mark a loss elsewhere is told once \
         by, and the word a going on is kept and found by",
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
        "when a session spoke last, what a going and a leaving are dated by, when it was \
         heard, and how lately a presence a host here woke was written",
    ),
    ("node/network.rs", "when an address was last heard"),
    (
        "node/standing.rs",
        "whether a session elsewhere was written since this machine booted",
    ),
    ("node/team.rs", "when a team's members were last heard"),
    (
        "node/tree_again.rs",
        "whether a session of this machine's, begun again in its tree, was written \
         since that begin",
    ),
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
    (
        "store/folders.rs",
        "whether a far presence said again is written or its file only touched, which \
         of its file's time and the one its machine last said is laid over it, and \
         whether a presence a host woke was woken since the boot",
    ),
];

/// The files that name a `Session` and read an `at`, by
/// [`reads_a_sessions_at`], where by a reader's eye the `at` is
/// another record's, such as a message's, a carry's, an outcome's, a
/// turn's or a steer's, or is only set. The same build refused none
/// of them in the library; the command, which that build never
/// reached, was read by eye.
const READS_ANOTHERS_AT: &[&str] = &[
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
    "node/carried/back.rs",
    "node/carried/failed.rs",
    "node/comes_back.rs",
    "node/document/cells.rs",
    "node/document/open.rs",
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
    "wake.rs",
    "wire.rs",
];

// A lead's ruling of 10 December 2026: the places that read a
// session's `at` are listed, and a new one fails until it is named
// here. Read by the letters alone, so it sees a file, not a line, and
// holds less than its name says (our council, 000138). Unseen go: a
// new read in a file named already, the node's and the link's own
// among them; one in a file that writes neither `Session` nor `Presence`;
// a field bound on a line of its own; a whole session held against
// another; and the time handed on under another name, as a seat's
// `spoke` is. The command is read too.
#[test]
fn a_file_that_reads_a_sessions_at_is_named_here_with_what_it_reads_it_for() {
    let src = src();
    let reads: Vec<String> = sources_that_run(&src)
        .into_iter()
        .filter(|path| reads_a_sessions_at(&std::fs::read_to_string(path).expect("a source")))
        .map(|path| {
            let under = path.strip_prefix(&src).expect("a source under src");
            under.display().to_string()
        })
        .collect();
    let mut named: Vec<&str> = (READS_A_SESSIONS_AT.iter())
        .map(|(file, _)| *file)
        .chain(READS_ANOTHERS_AT.iter().copied())
        .collect();
    let unnamed: Vec<&String> = (reads.iter())
        .filter(|file| !named.contains(&file.as_str()))
        .collect();
    assert!(
        unnamed.is_empty(),
        "these newly name a session or a presence and read an `at`, on neither list: \
         {unnamed:#?}. Name each in READS_A_SESSIONS_AT with what it reads it for where \
         the `at` is a session's or its presence's, which PROTOCOL.md then lists where \
         the session may be another machine's; in READS_ANOTHERS_AT where it is not"
    );
    let gone: Vec<&&str> = (named.iter())
        .filter(|file| !reads.iter().any(|read| read == **file))
        .collect();
    assert!(
        gone.is_empty(),
        "these are named and read none now, or have moved: {gone:#?}. Take each off its \
         list, or name it by its new path"
    );
    let listed = named.len();
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), listed, "a file is named once, on one list");
    for (file, why) in READS_A_SESSIONS_AT {
        assert!(
            !why.trim().is_empty(),
            "{file} says what it reads the time for"
        );
    }
}

// On 11 December 2026 a room's rows ended where its machine was made
// at each start of its node: the node read its store's messages for
// half a minute and took no session's presence until it had. It now
// answers a few words while that read runs, and every other word
// waits for it, so none reads a part of the node's messages. The
// few are named in one file, and each socket reads its list at the
// one place it takes a line: a word added to either list, or a line
// taken past them, changes what is counted here.
#[test]
fn the_words_a_node_answers_before_its_store_is_read_are_named_once() {
    let node = src().join("node");
    let read = |file: &str| std::fs::read_to_string(node.join(file)).expect("a source of the node");
    let named = read("before_read.rs");
    let lists: Vec<&str> = (named.lines())
        .filter(|line| line.starts_with("pub(super) const "))
        .collect();
    assert_eq!(
        lists,
        [
            "pub(super) const NODE: [&str; 3] = [\"Present\", \"StartedBy\", \"Returns\"];",
            "pub(super) const WORKER: [&str; 1] = [\"Presence\"];",
        ],
        "the words answered before the read, on the node's socket and on a worker's"
    );
    let taken = |file: &str, list: &str| {
        let source = code(&read(file));
        (
            source.matches("at_start.next(").count(),
            source.matches(list).count(),
        )
    };
    assert_eq!(
        taken("mod.rs", "before_read::NODE"),
        (1, 1),
        "the node's socket holds each line to its list, once"
    );
    assert_eq!(
        taken("worker/mod.rs", "before_read::WORKER"),
        (2, 2),
        "a worker's socket holds its first line and each after a presence to its list"
    );
}

/// Each source under src, the command among them, whose code before
/// its tests, its comment lines struck, writes `word`: its path under
/// src, and how many times. A source that opens its tests with a
/// visibility word, as `pub(super) mod tests {`, is read whole, since
/// [`before_its_tests`] ends at `mod tests {` alone: a test there that
/// writes `word` is counted with its code.
fn sources_that_write(word: &str) -> Vec<(String, usize)> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    let mut write: Vec<(String, usize)> = found
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let times = uncommented(&before_its_tests(&text)).matches(word).count();
            let under = path.strip_prefix(&src).expect("a source under src");
            (times > 0).then(|| (under.display().to_string(), times))
        })
        .collect();
    write.sort();
    write
}

// A lead's ruling of 11 December 2026: which networks are guarded is
// the word of the node of whoever judges a machine. This holds where
// under src the names that make that word, and the ask for it, are
// written, and how often: the maker a node is started with, in the
// command, once; the maker that reads a node's answer, where the
// command, a carry's hands and the watch of a shared quest's reach
// ask; the one for no answer, in the link, once; the ask and its
// answer, where the value puts and reads them and where the node
// answers, so in no source of a link; the handing of it to a
// carry's hands, in their own file twice and in the node once; and
// in the command, its two asks, each where it is made and where it
// is called; that the list a node said is read once by the letters
// `guarded.said()`, where the node answers with it; and that a
// network is judged by the letters `guarded.holds(` in four places,
// three of the ground a carry lands on and one of what a machine
// declares. Those two are read by their letters alone, so they hold
// less than «no judge reads the list»: a read through the hands' own
// `guarded()`, off the field the node is started with, under a
// binding of another name, by the path form or wrapped over two
// lines moves neither count. In the value's own file it holds
// that the value is
// built five times, that one `impl` gives it six named functions,
// that the line over it derives no reading from bytes and the file
// names none, and that its maker named `of` is for tests alone. It
// does not hold what a caller hands a maker: a closure that answers
// for a node and asks none reads here as an ask. Nor does it hold
// what the link's end does with the word its node gave it.
#[test]
fn the_guarded_words_makers_and_its_ask_are_written_where_and_as_often_as_listed() {
    let at = |file: &str, times: usize| (file.to_owned(), times);
    assert_eq!(
        sources_that_write("Guarded::started_with"),
        [at("main.rs", 1)],
        "the maker a node is started with"
    );
    assert_eq!(
        sources_that_write("Guarded::asked"),
        [
            at("carry/through.rs", 1),
            at("main.rs", 2),
            at("share/reached.rs", 1)
        ],
        "the maker that reads a node's answer"
    );
    assert_eq!(
        sources_that_write("Guarded::of_no_node"),
        [at("link/mod.rs", 1)],
        "the maker for no answer"
    );
    let both = [at("guarded.rs", 1), at("node/mod.rs", 1)];
    assert_eq!(sources_that_write("Request::Guarded"), both, "the ask");
    assert_eq!(sources_that_write("Response::Guarded("), both, "its answer");
    assert_eq!(
        sources_that_write(".guarding("),
        [at("carry/through.rs", 2), at("node/carried/on.rs", 1)],
        "a carry's hands are handed it"
    );
    assert_eq!(
        sources_that_write("guarded_by("),
        [at("main.rs", 4)],
        "the command's ask: where it is made, and the three commands that put it"
    );
    assert_eq!(
        sources_that_write("guarded_by_its_node("),
        [at("main.rs", 2)],
        "the dialled end's ask, judged by account: where it is made, and its one call"
    );
    assert_eq!(
        sources_that_write("guarded.said()"),
        [at("node/mod.rs", 1)],
        "the list a node said is read by these letters where the node answers with it alone"
    );
    assert_eq!(
        sources_that_write("guarded.holds("),
        [at("carry/ground.rs", 3), at("declared.rs", 1)],
        "a network is judged by these letters in these places"
    );
    let guarded = std::fs::read_to_string(src().join("guarded.rs")).expect("a source");
    assert_eq!(
        guarded.matches("(Said::").count(),
        5,
        "the value is built this many times in its own file"
    );
    let gives: Vec<&str> = guarded
        .lines()
        .filter_map(|line| line.trim_start().split_once("fn "))
        .filter_map(|(before, after)| {
            let names = !before.trim_start().starts_with("//");
            names.then(|| after.split('(').next().unwrap_or(after))
        })
        .collect();
    assert_eq!(
        (guarded.matches("\nimpl ").count(), gives),
        (
            1,
            vec!["started_with", "asked", "of_no_node", "said", "holds", "of"]
        ),
        "one `impl` there, and the functions it gives the value"
    );
    assert!(
        guarded.contains("#[derive(Debug, Clone, PartialEq, Eq)]\npub struct Guarded(Said);\n")
            && guarded.contains("\nenum Said {\n"),
        "what it holds is its own file's, and the line over it derives no reading from bytes"
    );
    assert!(
        !guarded.contains("Deserialize"),
        "nor does that file name the reading of one from bytes"
    );
    assert_eq!(
        guarded.matches("fn of(").count(),
        guarded
            .matches("    #[cfg(test)]\n    pub(crate) fn of(")
            .count(),
        "each maker named `of` there is for tests alone"
    );
}

/// How many of the calls in tests/calls.md no case runs: a number that
/// only falls, lowered by the head that runs one.
const UNRUN: usize = 11;

/// `code` with each string's continuation joined as Rust reads it: a
/// `\` that ends a line, the break and the next line's leading blanks
/// struck.
fn continued(code: &str) -> String {
    let mut joined = String::new();
    for line in code.lines() {
        if joined.ends_with('\\') {
            joined.pop();
            joined.push_str(line.trim_start());
        } else {
            if !joined.is_empty() {
                joined.push('\n');
            }
            joined.push_str(line);
        }
    }
    joined
}

/// The shape of a call by `words`, those after `mycelium`: each
/// `{…}`, `<…>` and word in capitals struck to `_`, every flag kept.
fn shape(words: &str) -> String {
    let struck: Vec<&str> = words
        .split_whitespace()
        .map(|word| {
            let filled = (word.starts_with('{') && word.ends_with('}'))
                || (word.starts_with('<') && word.ends_with('>'));
            let capitals = !word.starts_with('-')
                && word.chars().any(char::is_alphabetic)
                && !word.chars().any(char::is_lowercase);
            if filled || capitals { "_" } else { word }
        })
        .collect();
    struck.join(" ")
}

/// The calls `code` names, by their shapes: each «`mycelium …`» set
/// between a pair of backticks on a line, its strings joined first.
fn calls_named(code: &str) -> Vec<String> {
    continued(code)
        .lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .filter_map(|span| span.strip_prefix("mycelium "))
        .map(shape)
        .collect()
}

// The helpers the case below stands on, held to what they read.
#[test]
fn a_call_is_read_across_a_strings_lines_by_its_shape() {
    let code = "\"say `mycelium --realm {realm} sensed \\\n        --cell {}`, \
                then `mycelium holds <id> end` or `mycelium act NAME --on \
                MACHINE`; not `cells`\"";
    assert_eq!(
        calls_named(code),
        ["--realm _ sensed --cell _", "holds _ end", "act _ --on _"],
        "each call by its words, every filled word struck and every flag kept"
    );
}

/// The rows of `table`, tests/calls.md: each call's shape and what
/// runs it, a case's name in backticks or `unrun` and its keeper.
fn rows(table: &str) -> Vec<(&str, &str)> {
    table
        .lines()
        .filter_map(|line| {
            let mut cells = line.strip_prefix("| `")?.split('|');
            let shape = cells.next()?.trim().strip_suffix('`')?;
            Some((shape, cells.next()?.trim()))
        })
        .collect()
}

/// Whether `case` is declared a test under tests/ or src/: a function
/// of that name with an attribute naming a test above it.
fn declared(case: &str) -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    walk(&root.join("tests"), &[], &mut found);
    walk(&root.join("src"), &[], &mut found);
    let named = [format!("fn {case}("), format!("async fn {case}(")];
    found.iter().any(|path| {
        let text = std::fs::read_to_string(path).expect("a source");
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        lines.iter().enumerate().any(|(at, line)| {
            named.iter().any(|name| line.starts_with(name.as_str()))
                && lines[..at]
                    .iter()
                    .rev()
                    .take_while(|above| above.starts_with("#["))
                    .any(|above| above.contains("test"))
        })
    })
}

// KP0L6A, on the person's «that sort of idiocy should not be
// possible» (11 December 2026): four refusals named a call that did
// not do what their words said, each caught late by a reader. So no
// reader holds it: each call a source names has a row here, with the
// case that runs it from where it is said, or its keeper owing one.
#[test]
fn each_call_a_source_names_is_run_by_a_case_or_owed_by_its_keeper() {
    let mut named = std::collections::BTreeSet::new();
    for path in sources_that_run(&src()) {
        let text = std::fs::read_to_string(&path).expect("a source");
        named.extend(calls_named(&uncommented(&outside_its_tests(&text))));
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/calls.md");
    let table = std::fs::read_to_string(path).expect("the table of calls");
    let rows = rows(&table);
    let listed: std::collections::BTreeSet<&str> = rows.iter().map(|row| row.0).collect();
    let unlisted: Vec<&String> = named
        .iter()
        .filter(|call| !listed.contains(call.as_str()))
        .collect();
    assert!(
        unlisted.is_empty(),
        "each call a source names has a row in tests/calls.md: {unlisted:?}"
    );
    let gone: Vec<&&str> = listed.iter().filter(|row| !named.contains(**row)).collect();
    assert!(
        gone.is_empty(),
        "each row is of a call named still: {gone:?}"
    );
    assert_eq!(rows.len(), listed.len(), "and each call has one row");
    let unsaid: Vec<&str> = rows
        .iter()
        .filter(|(_, by)| !by.starts_with('`') && !by.starts_with("unrun "))
        .map(|row| row.0)
        .collect();
    assert!(
        unsaid.is_empty(),
        "each row names a case in backticks, or `unrun` and a keeper: {unsaid:?}"
    );
    let undeclared: Vec<&str> = rows
        .iter()
        .filter_map(|(_, by)| by.strip_prefix('`')?.strip_suffix('`'))
        .filter(|case| !declared(case))
        .collect();
    assert!(
        undeclared.is_empty(),
        "each case a row names is a test: {undeclared:?}"
    );
    let unrun = rows
        .iter()
        .filter(|(_, by)| by.starts_with("unrun "))
        .count();
    assert_eq!(
        unrun, UNRUN,
        "the calls no case runs number as pinned: it never rises, and \
         where a head runs one, it lowers the pin with it"
    );
}

// The lead's ruling of 11 December 2026: a sprout names the quest
// its session works at the node's own socket as at a worker's, and
// both tell that session to load it in one sentence, written once.
// Two copies would drift, and a harness reads the words. Counted by
// the letters `with quest load` in what runs: a sentence reworded
// past them in a second place moves nothing here.
#[test]
fn the_sentence_that_has_a_session_load_a_quest_is_written_once_in_the_sprouts_own_source() {
    let src = src();
    let written: Vec<(String, usize)> = sources_that_run(&src)
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let runs = uncommented(&outside_its_tests(&text));
            let times = runs.matches("with quest load").count();
            let named = path.strip_prefix(&src).expect("a source under src");
            (times > 0).then(|| (named.display().to_string(), times))
        })
        .collect();
    assert_eq!(
        written,
        [("sprout/quest.rs".to_owned(), 1)],
        "by these letters, the sentence is in src/sprout/quest.rs alone and once, for both \
         sockets"
    );
}
