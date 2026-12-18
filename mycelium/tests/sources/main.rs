//! What the crate's sources may not hold, read from the sources alone.
//!
//! A test that reads the source alone lives here: it calls no code of
//! the crate, so beside a build of the command's tests it adds seconds,
//! and the checks a merge waits for run these files beside those tests
//! (nix/checks.nix), where the library's own tests are left for main.
//!
//! The cases go by subject, a module each, which says its subject in
//! its opening comment, and the helpers more than one module reads
//! stand here.

use std::path::{Path, PathBuf};

mod asks;
mod ats;
mod calls;
mod ended;
mod heard;
mod holds;
mod lags;
mod leaves;
mod links;
mod modes;
mod notes;
mod old;
mod opens;
mod quest_said;
mod reads;
mod said;
mod syncs;
mod takes;
mod waits;
mod words;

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

/// The kinds of frame a link carries, in the order its code lists
/// them: each name at the first depth of `pub enum Frame`.
fn frame_kinds() -> Vec<String> {
    let link = std::fs::read_to_string(src().join("link/frames/kinds.rs")).expect("the link");
    let from = link
        .find("\npub enum Frame {\n")
        .expect("the link's frames");
    let kinds: Vec<String> = link[from..]
        .lines()
        .skip(2)
        .take_while(|line| *line != "}")
        .filter(|line| line.starts_with("    ") && !line.starts_with("     "))
        .map(str::trim)
        .filter(|line| line.starts_with(char::is_uppercase))
        .map(|line| line.split(['(', ' ', ',', '{']).next().unwrap_or_default())
        .map(str::to_owned)
        .collect();
    assert!(
        kinds.len() > 30
            && ["Hello", "Carries"]
                .iter()
                .all(|kind| kinds.iter().any(|read| read == kind)),
        "the link's kinds are read: {kinds:?}"
    );
    kinds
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

/// The body of the function `opening` begins in `code`, as far as the
/// first line after it that closes a function of a type's own.
fn body_of<'a>(code: &'a str, opening: &str) -> &'a str {
    let from = code.find(opening).expect("the function is there");
    let rest = &code[from..];
    let to = rest.find("\n    }\n").or_else(|| rest.find("\n}\n"));
    &rest[..to.expect("the function ends")]
}

/// Whether `code` names `name`, and no longer name that holds its
/// letters.
fn names(code: &str, name: &str) -> bool {
    let named = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    code.match_indices(name).any(|(found, letters)| {
        !code[..found].ends_with(named) && !code[found + letters.len()..].starts_with(named)
    })
}

/// `text`, a source, but for each tests module at its own level,
/// whatever its visibility: from the line that opens it to the first
/// line after that closes at the margin, no string being open there.
/// Unlike [`before_its_tests`] it reads the code after a file's tests
/// too.
fn outside_its_tests(text: &str) -> String {
    let opens = |line: &str| {
        line.strip_suffix("mod tests {").is_some_and(|before| {
            before.is_empty() || (before.starts_with("pub") && before.ends_with(' '))
        })
    };
    let mut within = false;
    let mut open = Open::Code;
    let mut kept = Vec::new();
    for line in text.lines() {
        if within {
            within = line != "}" || open != Open::Code;
            open = open.after(line);
        } else if opens(line) {
            within = true;
        } else {
            kept.push(line);
        }
    }
    kept.join("\n")
}

/// What a line of a source leaves open at its end: nothing, a string,
/// or a raw string closed by a quote and that many `#`s. A character
/// and a lifetime open nothing, nor does a comment after `//`; one
/// between `/*` and `*/` is read as code, as [`uncommented`] reads it.
#[derive(Clone, Copy, PartialEq)]
enum Open {
    Code,
    Text,
    Raw(usize),
}

impl Open {
    /// What is open after `line`, read from what this leaves open.
    fn after(self, line: &str) -> Self {
        let bytes = line.as_bytes();
        let mut open = self;
        let mut at = 0;
        while at < bytes.len() {
            (open, at) = open.step(bytes, at);
        }
        open
    }

    /// What is open after the byte at `at`, and where to read next.
    fn step(self, bytes: &[u8], at: usize) -> (Self, usize) {
        let named = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
        match (self, bytes[at]) {
            (Open::Text, b'\\') => (Open::Text, at + 2),
            (Open::Text, b'"') => (Open::Code, at + 1),
            (Open::Raw(hashes), b'"') => {
                let closes = bytes[at + 1..].iter().take_while(|b| **b == b'#').count();
                if closes >= hashes {
                    (Open::Code, at + 1 + hashes)
                } else {
                    (self, at + 1)
                }
            }
            (Open::Code, b'/') if bytes.get(at + 1) == Some(&b'/') => (Open::Code, bytes.len()),
            (Open::Code, b'"') => (Open::Text, at + 1),
            (Open::Code, b'\'') => match (bytes.get(at + 1), bytes.get(at + 2)) {
                (Some(b'\\'), _) => {
                    let escaped = bytes.get(at + 3..).unwrap_or_default();
                    let closes = escaped.iter().position(|b| *b == b'\'');
                    (Open::Code, closes.map_or(bytes.len(), |to| at + 4 + to))
                }
                (Some(_), Some(b'\'')) => (Open::Code, at + 3),
                _ => (Open::Code, at + 1),
            },
            (Open::Code, byte) if named(byte) => {
                let word = bytes[at..].iter().take_while(|b| named(**b)).count();
                let after = at + word;
                let hashes = bytes[after..].iter().take_while(|b| **b == b'#').count();
                let raw = matches!(&bytes[at..after], b"r" | b"br")
                    && bytes.get(after + hashes) == Some(&b'"');
                if raw {
                    (Open::Raw(hashes), after + hashes + 1)
                } else {
                    (Open::Code, after)
                }
            }
            _ => (self, at + 1),
        }
    }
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
