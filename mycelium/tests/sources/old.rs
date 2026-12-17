//! The old words, which only fall: «room» where it names a machine and
//! «seat» where it names a session are no words of this crate, and
//! each leaves in steps that lose no line a build or a kept file
//! reads. Until none is left, what stands is counted by the file: no
//! file may hold more than its line, and the lines' sum only falls.
//!
//! A word is a run of letters in a name, in a string that holds no
//! space, or in a part of a file's own path, and it is old where it
//! holds either word, whatever its case. A comment is prose, and so is
//! a string that holds a space, unless it opens with a brace or a
//! bracket, as what is written for a program to read does: there each
//! piece between its quotes that holds no space is read.
//!
//! This file writes neither word outside its prose, so it counts
//! nothing of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::walk;

/// The two words, each written in halves.
const OLD: [&str; 2] = [concat!("ro", "om"), concat!("se", "at")];

/// The list of how many old words each file may hold, under the crate.
const CEILINGS: &str = "tests/old-words.txt";

/// The list of the words that stay, under the crate.
const STAYS: &str = "tests/old-words-kept.txt";

/// Whether `word` holds an old word, whatever its case.
fn old(word: &str) -> bool {
    let lower = word.to_lowercase();
    OLD.iter().any(|held| lower.contains(held))
}

/// The words of `text`: each run of letters.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| !letter.is_alphabetic())
        .filter(|word| !word.is_empty())
}

/// A piece of Rust outside its comments: a name, or what a string
/// says once its escapes are read.
#[derive(Debug, PartialEq)]
pub(super) enum Piece<'a> {
    Name(&'a str),
    Said(String),
}

/// How far a block comment that opens `rest` goes, those inside it
/// closed first; to the end where it is never closed.
fn block(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut depth = 0_usize;
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"/*") {
            depth += 1;
            at += 2;
        } else if bytes[at..].starts_with(b"*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += 1;
        }
    }
    bytes.len()
}

/// How far what a single quote opens in `rest` goes: a character, with
/// its closing quote, or the quote alone where it opens a lifetime or
/// a label, whose name is then read as any name.
fn quoted(rest: &str) -> usize {
    let mut letters = rest[1..].chars();
    match letters.next() {
        Some('\\') => {
            let after = 2 + letters.next().map_or(0, char::len_utf8);
            rest[after..]
                .find('\'')
                .map_or(rest.len(), |close| after + close + 1)
        }
        Some(letter) if letter != '\'' && letters.next() == Some('\'') => letter.len_utf8() + 2,
        _ => 1,
    }
}

/// What the string that opens `rest` says and how far it goes, or
/// nothing where no string opens there: a plain one, its escapes read,
/// or a raw one as it stands, either behind the letter of a string of
/// bytes or of C's.
fn string(rest: &str) -> Option<(String, usize)> {
    let open = rest.strip_prefix(['b', 'c']).unwrap_or(rest);
    let lead = rest.len() - open.len();
    if let Some(raw) = open.strip_prefix('r') {
        let body = raw.trim_start_matches('#');
        let hashes = raw.len() - body.len();
        let body = body.strip_prefix('"')?;
        let close = format!("\"{}", "#".repeat(hashes));
        let end = body.find(&close).unwrap_or(body.len());
        let length = lead + 2 + hashes + end + close.len();
        return Some((body[..end].to_owned(), length.min(rest.len())));
    }
    let body = open.strip_prefix('"')?;
    let mut said = String::new();
    let mut letters = body.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '"' => return Some((said, lead + at + 2)),
            '\\' => match letters.next() {
                Some((_, 'n' | 'r' | 't')) => said.push(' '),
                Some((_, '\n')) => {
                    while letters.next_if(|(_, next)| next.is_whitespace()).is_some() {}
                }
                Some((_, escaped)) => said.push(escaped),
                None => {}
            },
            plain => said.push(plain),
        }
    }
    Some((said, rest.len()))
}

/// The pieces of `source`, Rust: its names and its strings in the
/// order written, nothing of a comment, a character or a number.
pub(super) fn pieces(source: &str) -> Vec<Piece<'_>> {
    let names = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii();
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &source[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("/*") {
            at += block(rest);
        } else if let Some((said, length)) = string(rest) {
            found.push(Piece::Said(said));
            at += length;
        } else if rest.starts_with('\'') {
            at += quoted(rest);
        } else if names(bytes[at]) {
            let length = bytes[at..]
                .iter()
                .position(|byte| !names(*byte))
                .unwrap_or(rest.len());
            if !bytes[at].is_ascii_digit() {
                found.push(Piece::Name(&rest[..length]));
            }
            at += length;
        } else {
            at += 1;
        }
    }
    found
}

/// The words a string that says `said` writes outside prose: its own
/// where it holds no space, those of each piece between its quotes
/// that holds none where it opens with a brace or a bracket, and none
/// where it is a sentence.
fn written(said: &str) -> Vec<&str> {
    let said = said.trim();
    if !said.contains(char::is_whitespace) {
        return words(said).collect();
    }
    if !said.starts_with(['{', '[']) {
        return Vec::new();
    }
    said.split('"')
        .skip(1)
        .step_by(2)
        .filter(|piece| !piece.contains(char::is_whitespace))
        .flat_map(words)
        .collect()
}

/// The old words the file at `path` holds, `source` its Rust: those of
/// its path, the file's ending aside, then those of its names and
/// strings, each as often as written.
fn held(path: &str, source: &str) -> Vec<String> {
    let named = path.strip_suffix(".rs").unwrap_or(path);
    let mut found: Vec<&str> = words(named).collect();
    let pieces = pieces(source);
    for piece in &pieces {
        match piece {
            Piece::Name(name) => found.extend(words(name)),
            Piece::Said(said) => found.extend(written(said)),
        }
    }
    found
        .into_iter()
        .filter(|word| old(word))
        .map(str::to_owned)
        .collect()
}

/// The lines of `list` but its comments and blanks, or what is wrong
/// with the first that isn't `PATH` and then `fields` more, or that
/// comes at or before the line above it by its first `keyed` fields.
fn lines(list: &str, keyed: usize, fields: usize) -> Result<Vec<Vec<&str>>, String> {
    let mut read: Vec<Vec<&str>> = Vec::new();
    for line in list.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let said: Vec<&str> = line.split(' ').collect();
        if said.len() < fields || said.iter().any(|field| field.is_empty()) {
            return Err(format!(
                "«{line}» is not {fields} fields with one space between"
            ));
        }
        if read
            .last()
            .is_some_and(|above| above[..keyed] >= said[..keyed])
        {
            return Err(format!("«{line}» is not after the line above it"));
        }
        read.push(said);
    }
    Ok(read)
}

/// How many old words each file may hold, by `list`, each line a path
/// and a count above nought, in the paths' order.
fn ceilings(list: &str) -> Result<BTreeMap<&str, usize>, String> {
    let mut lets = BTreeMap::new();
    for line in lines(list, 1, 2)? {
        let count = line[1].parse::<usize>().ok().filter(|count| *count > 0);
        let (Some(count), 2) = (count, line.len()) else {
            return Err(format!(
                "«{}» is not a path and a count above 0",
                line.join(" ")
            ));
        };
        lets.insert(line[0], count);
    }
    Ok(lets)
}

/// The words that stay, by `list`: each line a path, one word that
/// holds an old one, and why it stays there, in the order of path and
/// word.
fn stays(list: &str) -> Result<BTreeSet<(&str, &str)>, String> {
    let mut kept = BTreeSet::new();
    for line in lines(list, 2, 3)? {
        if !old(line[1]) || words(line[1]).ne([line[1]]) {
            return Err(format!(
                "«{}» keeps no one word that is old",
                line.join(" ")
            ));
        }
        kept.insert((line[0], line[1]));
    }
    Ok(kept)
}

/// Each old word in `found` that `kept` doesn't keep for `path`, with
/// how often it is written.
fn counted<'a>(
    path: &str,
    found: &'a [String],
    kept: &BTreeSet<(&str, &str)>,
) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for word in found {
        if !kept.contains(&(path, word.as_str())) {
            *counts.entry(word.as_str()).or_default() += 1;
        }
    }
    counts
}

// A reader of Rust by the line took a string for a comment three times
// over, so this one is held to each way a comment and a string open
// and close.
#[test]
fn a_comment_is_no_piece_and_a_string_is_one_whatever_opens_it() {
    let source = "let a = \"b // c\"; // d \"e\"\n/* f /* g */ \"h\" */ i(r#\"j \"k\" l\"#, \
                  b\"m\", br\"n\", c\"o\");\n/// p\n//! q\nlet r#s = \"t\\\"u\\\\\";";
    let names = ["let", "a", "i", "let", "r", "s"];
    let said = ["b // c", "j \"k\" l", "m", "n", "o", "t\"u\\"];
    let read = pieces(source);
    let outside: Vec<&str> = (read.iter())
        .filter_map(|piece| match piece {
            Piece::Name(name) => Some(*name),
            Piece::Said(_) => None,
        })
        .collect();
    let strings: Vec<&str> = (read.iter())
        .filter_map(|piece| match piece {
            Piece::Said(said) => Some(said.as_str()),
            Piece::Name(_) => None,
        })
        .collect();
    assert_eq!(outside, names, "each name outside a comment, and no other");
    assert_eq!(strings, said, "each string whole, its escapes read");
}

#[test]
fn a_character_is_no_piece_and_a_lifetime_is_a_name() {
    let source = "fn a<'b>(c: &'b str) { d('\"'); e('\\''); f('\\u{1F600}'); g(b'h'); \
                  'i: loop {} } // \"j\"\nk(\"l\", 1_000u32, 0x1f);";
    assert_eq!(
        pieces(source),
        [
            Piece::Name("fn"),
            Piece::Name("a"),
            Piece::Name("b"),
            Piece::Name("c"),
            Piece::Name("b"),
            Piece::Name("str"),
            Piece::Name("d"),
            Piece::Name("e"),
            Piece::Name("f"),
            Piece::Name("g"),
            Piece::Name("b"),
            Piece::Name("i"),
            Piece::Name("loop"),
            Piece::Name("k"),
            Piece::Said("l".to_owned()),
        ],
        "a quote inside a character opens no string, and a number names nothing"
    );
}

#[test]
fn a_string_cut_short_or_broken_over_lines_is_read_to_where_it_ends() {
    assert_eq!(
        pieces("a(\"b \\\n      c\\td\\ne\"); f(\"g"),
        [
            Piece::Name("a"),
            Piece::Said("b c d e".to_owned()),
            Piece::Name("f"),
            Piece::Said("g".to_owned()),
        ],
        "a line's end escaped joins its lines, and each escape of a space is one"
    );
    assert_eq!(
        pieces("a(r##\"b\"# c"),
        [Piece::Name("a"), Piece::Said("b\"# c".to_owned())],
        "a raw string closes only at as many hashes as opened it"
    );
    assert!(
        pieces("/* a /* b */ c").is_empty(),
        "a comment never closed is one to the end"
    );
}

#[test]
fn a_sentence_is_prose_and_what_a_program_reads_is_not() {
    assert_eq!(
        written("a_b-C/dE.f"),
        ["a", "b", "C", "dE", "f"],
        "each run of letters is a word, a change of case within it too"
    );
    assert_eq!(written(" a_b\n"), ["a", "b"], "the space about it aside");
    assert_eq!(
        written("a b"),
        [""; 0],
        "a string that holds a space is a sentence"
    );
    assert_eq!(
        written("{\"a_b\": \"c d\", \"e\": [\"f\", 1]}"),
        ["a", "b", "e", "f"],
        "each piece between its quotes that holds no space, and no sentence among them"
    );
    assert_eq!(
        written("[a b] \"c\""),
        ["c"],
        "a bracket opens one as a brace does"
    );
}

#[test]
fn an_old_word_is_counted_in_a_path_a_name_and_a_string_and_in_no_prose() {
    let with = |ending: &str| OLD[0].to_owned() + ending;
    let path = format!("src/{}/a_{}.rs", with("s"), with(""));
    let source = format!(
        "// a {0} of prose\nfn a_{0}_b() {{ c(\"{1}\", \"a {0} said\", \"{{\\\"{2}\\\": 1}}\") }}",
        with(""),
        with("-d"),
        with("y")
    );
    assert_eq!(
        held(&path, &source),
        [with("s"), with(""), with(""), with(""), with("y")],
        "the folder's, the file's, the name's, the string's and the key's"
    );
    let head = "head".to_owned() + OLD[0];
    assert_eq!(
        held("a.rs", &format!("let {head} = {};", OLD[1].to_uppercase())),
        [head, OLD[1].to_uppercase()],
        "a word that holds one is old, whatever its case"
    );
    assert_eq!(
        held("a.rs", "let a = b;"),
        [""; 0],
        "and a file that holds neither holds none"
    );
}

#[test]
fn a_list_is_read_only_in_order_and_whole() {
    let read = ceilings("# a\n\na.rs 2\nb/c.rs 1\n").expect("a list in order");
    assert_eq!(
        read.into_iter().collect::<Vec<_>>(),
        [("a.rs", 2), ("b/c.rs", 1)],
        "each line a path and its count, a comment and a blank line aside"
    );
    for wrong in [
        "b.rs 1\na.rs 1\n",
        "a.rs 1\na.rs 2\n",
        "a.rs 0\n",
        "a.rs\n",
        "a.rs 1 2\n",
        "a.rs  1\n",
        " a.rs 1\n",
        "a.rs one\n",
    ] {
        assert!(ceilings(wrong).is_err(), "«{wrong}» is read as a list");
    }
    let word = OLD[0];
    let list =
        format!("a.rs {word} how much more a machine takes\nb.rs {word}y a machine with some\n");
    let kept = stays(&list).expect("a list in order");
    assert!(kept.contains(&("a.rs", word)), "{kept:?}");
    for wrong in [
        format!("a.rs {word}\n"),
        format!("a.rs {word}_b why\n"),
        "a.rs b why\n".to_owned(),
        format!("a.rs {word} why\na.rs {word} why\n"),
        format!("b.rs {word} why\na.rs {word} why\n"),
    ] {
        assert!(stays(&wrong).is_err(), "«{wrong}» is read as a list");
    }
}

#[test]
fn a_word_kept_for_a_file_is_counted_in_no_line_of_it_and_in_every_other() {
    let word = OLD[0].to_owned();
    let found = [word.clone(), word.to_uppercase(), word.clone()];
    let kept = BTreeSet::from([("a.rs", word.as_str())]);
    assert_eq!(
        counted("a.rs", &found, &kept),
        BTreeMap::from([(word.to_uppercase().as_str(), 1)]),
        "kept as it is written, and in no other case"
    );
    assert_eq!(
        counted("b.rs", &found, &kept).values().sum::<usize>(),
        3,
        "and kept for no other file"
    );
}

// These are no words of this crate, and thousands stand, each to
// leave by its owner's head. What holds them meanwhile is a ceiling
// for each file: a file with more than its line is refused, and so is
// one with no line. A file with fewer passes, and is said with the
// line to write, since held exactly every head that cut one word
// would clash on the list. A head that moves counted words from one
// file to another, as a split of a long file does with a word it may
// not yet change, lowers the one line and raises or adds the other:
// main's copy of nix/counts.sh holds the lines' sum, which only
// falls, and no line by itself.
#[test]
fn no_file_holds_more_old_words_than_its_line_lets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |list: &str| std::fs::read_to_string(root.join(list)).unwrap_or_default();
    let (lets, kept) = (read(CEILINGS), read(STAYS));
    let lets = ceilings(&lets).unwrap_or_else(|wrong| panic!("{CEILINGS}: {wrong}"));
    let kept = stays(&kept).unwrap_or_else(|wrong| panic!("{STAYS}: {wrong}"));
    let mut files = Vec::new();
    for folder in ["benches", "src", "tests"] {
        walk(&root.join(folder), &[], &mut files);
    }
    files.sort();
    let mut over = Vec::new();
    let mut under = Vec::new();
    let mut seen = BTreeSet::new();
    for file in &files {
        let path = file.strip_prefix(root).expect("a file of the crate");
        let path = path.to_str().expect("a path of plain letters");
        let source = std::fs::read_to_string(file).expect("a source");
        let found = held(path, &source);
        let counts = counted(path, &found, &kept);
        let count: usize = counts.values().sum();
        let most = lets.get(path).copied().unwrap_or(0);
        seen.insert(path.to_owned());
        if count > most {
            let each: Vec<String> = (counts.iter())
                .map(|(word, times)| format!("{word} {times}"))
                .collect();
            over.push(format!(
                "{path} holds {count}, and its line lets {most}: {}",
                each.join(", ")
            ));
        } else if count < most {
            under.push(format!("{path} {count}"));
        }
    }
    for path in lets.keys().filter(|path| !seen.contains(**path)) {
        under.push(format!("{path} 0"));
    }
    if !under.is_empty() {
        println!(
            "These hold fewer old words than {CEILINGS} lets; write each line so, \
             or take it off at 0:\n{}",
            under.join("\n")
        );
    }
    assert!(
        over.is_empty(),
        "these files hold more old words than {CEILINGS} lets, a file with no line being \
         let none:\n{}\nSay the new word instead: a machine where the old word names one, \
         a session where it names one. Where the words only moved here from another file, \
         lower that file's line by as many and raise or add this one's: the lines' sum may \
         not rise above main's. A word that stays, as the one for how much more a machine \
         can take, is listed in {STAYS} with the lead's yes.",
        over.join("\n")
    );
}
