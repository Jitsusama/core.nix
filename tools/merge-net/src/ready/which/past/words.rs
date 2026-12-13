//! The name a line of Rust defines and the quoted strings a line
//! holds, by plain reading of the one line.
//!
//! Nothing here reads Rust as a compiler does. A name is what stands
//! after `fn`, `struct`, `enum`, `trait`, `type`, `mod`, `union`,
//! `const`, `static` or `macro_rules!` at a line's start, whoever may
//! see it. A string opens at a quote mark and closes at the next one
//! no backslash stands before; one left open is read to the line's
//! end, and the lines of a string written over several that hold no
//! quote mark are unseen. A string that holds no letter but one a
//! backslash stands before is no word and is passed over: a comma
//! between two names, a slash, a newline.

/// The name `line` defines, where it opens an item of Rust.
pub fn defined(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace().peekable();
    if words
        .peek()
        .is_some_and(|seen| *seen == "pub" || seen.starts_with("pub("))
    {
        // `pub(in a::b)` is two words.
        let mut seen = words.next()?;
        while seen != "pub" && !seen.ends_with(')') {
            seen = words.next()?;
        }
    }
    loop {
        match words.next()? {
            "async" | "unsafe" | "default" => {}
            "extern" => {
                if words.peek().is_some_and(|abi| abi.starts_with('"')) {
                    words.next();
                }
            }
            "const" => {
                let opens = |next: &&str| matches!(*next, "fn" | "unsafe" | "async" | "extern");
                if !words.peek().is_some_and(opens) {
                    return name(words.next()?);
                }
            }
            "static" => {
                if words.peek() == Some(&"mut") {
                    words.next();
                }
                return name(words.next()?);
            }
            "fn" | "struct" | "enum" | "trait" | "type" | "mod" | "union" | "macro_rules!" => {
                return name(words.next()?);
            }
            _ => return None,
        }
    }
}

/// Whether `letter` may stand in a name.
fn names(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// The name `word` opens with, where it opens with one that names
/// something.
fn name(word: &str) -> Option<&str> {
    let end = word.find(|letter| !names(letter)).unwrap_or(word.len());
    let name = word.get(..end)?;
    (!name.is_empty() && name != "_").then_some(name)
}

/// Whether `line` holds `name` as a whole word: no letter of a name
/// before it or after.
pub fn holds(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(at, found)| {
        let before = line.get(..at).and_then(|before| before.chars().next_back());
        let after = line
            .get(at + found.len()..)
            .and_then(|after| after.chars().next());
        !before.is_some_and(names) && !after.is_some_and(names)
    })
}

/// Each quoted string `line` holds that has a letter in it, as it is
/// written, its quote marks with it.
pub fn strings(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(rest) = bytes.get(at..).filter(|rest| !rest.is_empty()) {
        // A quote mark written as a letter of its own opens nothing.
        if rest.starts_with(b"'\"'") {
            at += 3;
        } else if rest.starts_with(b"'\\\"'") {
            at += 4;
        } else if rest.starts_with(b"\"") {
            let closed = closes(rest).map(|within| at + within);
            let written = match closed {
                Some(closed) => line.get(at..=closed),
                None => line
                    .get(at..)
                    .map(|open| open.trim_end().trim_end_matches('\\').trim_end()),
            };
            found.extend(written.filter(|written| worded(written)));
            at = closed.map_or(bytes.len(), |closed| closed + 1);
        } else {
            at += 1;
        }
    }
    found
}

/// Whether `written` holds a letter no backslash stands before.
fn worded(written: &str) -> bool {
    let mut escaped = false;
    written.chars().any(|letter| {
        let counts = !escaped && letter.is_alphabetic();
        escaped = !escaped && letter == '\\';
        counts
    })
}

/// Where the string that `opened` opens with closes, counted from
/// its opening mark: nowhere where the line ends first.
fn closes(opened: &[u8]) -> Option<usize> {
    let mut at = 1;
    while let Some(letter) = opened.get(at) {
        match letter {
            b'\\' => at += 2,
            b'"' => return Some(at),
            _ => at += 1,
        }
    }
    None
}
