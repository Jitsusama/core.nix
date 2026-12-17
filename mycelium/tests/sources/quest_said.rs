//! The word quest, which only falls in what the crate says. A hypha
//! was a quest until its tool took the name hypha, and a sentence a
//! person or a session reads says the new word. A few sentences stay
//! a while, each because another build matches it by its words and
//! so turns reader first. Until none is left, what stands is counted
//! by the file: no file may say the word in more sentences than its
//! line lets, and a line only falls.
//!
//! A sentence is a string that holds a space. It says the word where
//! the word stands by itself, with an `s` after it or not, once what
//! the sentence puts in between braces, what it quotes and what it
//! writes between backticks are taken out. A key, a flag, a field
//! and a subject stay: each is written with no space about it, in
//! backticks, or joined to what follows, as `quest_as`, `--quest`
//! and `quest.*` are. The word in capitals is an argument's name in
//! a usage line, and stays too.
//!
//! Only the sources that run are read, each outside its tests, so no
//! test, no comment and no page is counted.

use std::collections::BTreeMap;

use super::old::{Piece, pieces};

/// The word, as a sentence opens with it and as it stands inside one.
const OLD: [&str; 2] = ["Quest", "quest"];

/// `said` with a space in the place of each put-in between braces,
/// each span between backticks and each span between quotes; one
/// that is never closed is left as written.
fn unspanned(said: &str) -> String {
    let mut plain = String::with_capacity(said.len());
    let mut rest = said;
    while let Some(letter) = rest.chars().next() {
        let after = &rest[letter.len_utf8()..];
        let closes = match letter {
            '{' => Some('}'),
            '`' | '"' => Some(letter),
            _ => None,
        };
        if let Some(end) = closes.and_then(|close| after.find(close)) {
            plain.push(' ');
            rest = &after[end + 1..];
        } else {
            plain.push(letter);
            rest = after;
        }
    }
    plain
}

/// Whether the word that begins at `at` in `plain` and is `long`
/// bytes stands by itself there: no letter or digit against it, the
/// mark of a group, a path, a flag or a name not before it, and what
/// joins it to a name, a path or a subject not after it.
fn alone(plain: &str, at: usize, long: usize) -> bool {
    let joins = |letter: char| letter.is_ascii_alphanumeric();
    let before = plain[..at].chars().next_back();
    if before.is_some_and(|letter| joins(letter) || "#/._-".contains(letter)) {
        return false;
    }
    let rest = &plain[at + long..];
    let mut after = rest.strip_prefix('s').unwrap_or(rest).chars();
    match (after.next(), after.next()) {
        (Some(next), _) if joins(next) || "/_-".contains(next) => false,
        (Some('.' | ':'), Some(then)) => then.is_whitespace(),
        _ => true,
    }
}

/// Whether `said`, what a string says, is a sentence that says the
/// word.
fn says_it(said: &str) -> bool {
    let said = said.trim();
    if !said.contains(char::is_whitespace) {
        return false;
    }
    let plain = unspanned(said);
    OLD.iter().any(|word| {
        plain
            .match_indices(word)
            .any(|(at, found)| alone(&plain, at, found.len()))
    })
}

/// The sentences of `source`, Rust, that say the word, in the order
/// written.
fn sentences(source: &str) -> Vec<String> {
    pieces(source)
        .into_iter()
        .filter_map(|piece| match piece {
            Piece::Said(said) if says_it(&said) => Some(said),
            Piece::Said(_) | Piece::Name(_) => None,
        })
        .collect()
}

/// How many sentences of each file may say the word, by `list`: each
/// line a path and a count above nought, in the paths' order, a
/// comment and a blank line aside.
fn ceilings(list: &str) -> Result<BTreeMap<&str, usize>, String> {
    let mut lets = BTreeMap::new();
    let mut above = "";
    let lines = list
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    for line in lines {
        let read = line.split_once(' ').and_then(|(path, count)| {
            let count = count.parse::<usize>().ok().filter(|count| *count > 0)?;
            (!path.is_empty()).then_some((path, count))
        });
        let Some((path, count)) = read else {
            return Err(format!("«{line}» is not a path and a count above 0"));
        };
        if path <= above {
            return Err(format!("«{line}» is not after the line above it"));
        }
        above = path;
        lets.insert(path, count);
    }
    Ok(lets)
}

#[test]
fn a_sentence_says_the_word_only_where_it_stands_by_itself() {
    for said in [
        "no quest goes by {address}",
        "Quests changed since then",
        "the quest's record is kept",
        "sharing quests with {}: {}",
        "it ends with the quest.",
        "{teller} told of a quest",
        "a quest: one thread of work",
    ] {
        assert!(says_it(said), "«{said}» says the word");
    }
    for said in [
        "quest",
        "--quest",
        "it takes `quest` or `quest_as`, never both",
        "the key {quest} of a hypha",
        "ask with --quest and an id",
        "a subject under quest.* or quest:ID",
        "the group #quest/tag of a hypha",
        "it reads {\"quest\": ID} whole",
        "it reads the key \"quest\" whole",
        "mycelium share QUEST --to MACHINE",
        "a questing cell",
        "the folder quest-workspace/ID",
        "a hypha's own record",
    ] {
        assert!(!says_it(said), "«{said}» says the word");
    }
}

#[test]
fn what_a_sentence_puts_in_quotes_or_writes_as_code_is_taken_out() {
    assert_eq!(
        unspanned("a {b} c `d e` f \"g\" h"),
        "a   c   f   h",
        "a put-in, a span of code and a quoted span each leave a space"
    );
    assert_eq!(
        unspanned("a {b c `d"),
        "a {b c `d",
        "and one never closed is left as written"
    );
    assert_eq!(
        sentences("a(\"b\", \"the quest c\"); // a quest d\nlet quest = e(\"f g\");"),
        ["the quest c"],
        "a sentence that says it is one, and a name, a comment and a string with no space none"
    );
}

#[test]
fn a_list_of_sentences_is_read_only_in_order_and_whole() {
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
}
