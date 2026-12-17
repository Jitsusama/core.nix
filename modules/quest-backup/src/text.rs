//! Text read the way the harness's own tools read it: whitespace and line
//! breaks as Unicode counts them, paths normalised as POSIX does, and link
//! targets decoded as a browser's decodeURI does. A record means the same
//! here as it does to the tools that wrote it.

/// Whether a character is whitespace: Unicode's, and the four information
/// separators, which split lines and so count as space too.
pub fn is_space(character: char) -> bool {
    character.is_whitespace() || ('\x1c'..='\x1f').contains(&character)
}

/// The text without whitespace at either end.
pub fn strip(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// The text without whitespace at its end.
pub fn strip_end(text: &str) -> &str {
    text.trim_end_matches(is_space)
}

/// Whether a character ends a line: a newline or carriage return, or any of
/// the separators Unicode gives lines and pages.
fn is_line_break(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r'
            | '\x0b'
            | '\x0c'
            | '\x1c'
            | '\x1d'
            | '\x1e'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// The lines of a text, without their breaks. A carriage return and the
/// newline after it are one break, and a break at the very end starts no
/// line of its own.
pub fn lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut characters = text.char_indices().peekable();
    while let Some((at, character)) = characters.next() {
        if !is_line_break(character) {
            continue;
        }
        lines.push(&text[start..at]);
        start = at + character.len_utf8();
        if character == '\r' && characters.next_if(|&(_, next)| next == '\n').is_some() {
            start += 1;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// The text with every carriage return, alone or before a newline, read as
/// a newline, as a document opened as text is read.
pub fn with_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// A POSIX path with `.`, `..` and repeated slashes folded away, leaving
/// `..` that climbs above its start, and `.` for a path that folds to
/// nothing. Two leading slashes are kept, as POSIX leaves their meaning to
/// the system.
pub fn normalised(path: &str) -> String {
    if path.is_empty() {
        return ".".to_owned();
    }
    let leading = if path.starts_with("//") && !path.starts_with("///") {
        "//"
    } else if path.starts_with('/') {
        "/"
    } else {
        ""
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if leading.is_empty() && parts.last().is_none_or(|last| *last == "..") => {
                parts.push(part);
            }
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    let folded = format!("{leading}{}", parts.join("/"));
    if folded.is_empty() {
        ".".to_owned()
    } else {
        folded
    }
}

/// A link target with its percent-encoding undone, or None when what it
/// encodes isn't UTF-8. Each run of ASCII is decoded on its own, and an
/// escape that isn't two hex digits stays as written.
pub fn percent_decoded(target: &str) -> Option<String> {
    if !target.contains('%') {
        return Some(target.to_owned());
    }
    let mut decoded = String::with_capacity(target.len());
    let mut rest = target;
    while !rest.is_empty() {
        let ascii = rest.find(|c: char| !c.is_ascii()).unwrap_or(rest.len());
        let (run, after) = rest.split_at(ascii);
        decoded.push_str(&String::from_utf8(unescaped(run)).ok()?);
        let other = after.find(|c: char| c.is_ascii()).unwrap_or(after.len());
        decoded.push_str(&after[..other]);
        rest = &after[other..];
    }
    Some(decoded)
}

/// The bytes a run of ASCII percent-encodes.
fn unescaped(run: &str) -> Vec<u8> {
    let bytes = run.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let pair = bytes.get(at + 1..at + 3);
        let value = pair.and_then(|pair| {
            let high = char::from(pair[0]).to_digit(16)?;
            let low = char::from(pair[1]).to_digit(16)?;
            u8::try_from(high * 16 + low).ok()
        });
        match (bytes[at], value) {
            (b'%', Some(value)) => {
                out.push(value);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_on_every_break_and_drop_the_last() {
        assert_eq!(
            lines("a\r\nb\rc\x0bd\u{2028}e\n"),
            ["a", "b", "c", "d", "e"]
        );
        assert_eq!(lines("\n\nb"), ["", "", "b"]);
        assert!(lines("").is_empty(), "{:?}", lines(""));
    }

    #[test]
    fn normalised_folds_a_path_as_posix_does() {
        assert_eq!(normalised("a/./b//c/../d/"), "a/b/d");
        assert_eq!(normalised("../a/../../b"), "../../b");
        assert_eq!(normalised("/../a"), "/a");
        assert_eq!(normalised("//a"), "//a");
        assert_eq!(normalised("///a"), "/a");
        assert_eq!(normalised("a/.."), ".");
    }

    #[test]
    fn percent_decoded_refuses_what_is_not_utf8() {
        assert_eq!(
            percent_decoded("my%20notes%zz").as_deref(),
            Some("my notes%zz")
        );
        assert_eq!(percent_decoded("caf%C3%A9").as_deref(), Some("café"));
        assert_eq!(percent_decoded("a%E9.md"), None);
    }
}
