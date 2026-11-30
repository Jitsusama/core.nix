//! Whether a code file says why it's long, read from its opening comment as
//! core's every-long-file-says-why reads it (tests/rules), so a file that
//! rule passes isn't counted long by the long-files measure. Apart from the
//! measures, since it changes only when that rule's reading does.

/// Whether a code file's opening comment has a sentence beginning "Long
/// because". The first 40 lines alone missed 32 of the files core's rule
/// passed on 30 November, a docstring's reason on its 60th line among them.
pub fn says_why_long(text: &str) -> bool {
    let said = opening_comment(text);
    let words = "Long because";
    said.match_indices(words).any(|(at, _)| {
        let before = &said[..at];
        let opens = before.is_empty()
            || before
                .strip_suffix(' ')
                .is_some_and(|before| before.ends_with(['.', ':', ';', '!', '?']));
        let after = said[at + words.len()..].chars().next();
        opens && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// The comment a code file opens with, its marks taken out, as one line of
/// words. A shebang, blank lines and QML's pragmas may come first; the
/// comment is a run of line comments, block comments or docstrings, one
/// after another.
fn opening_comment(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut at = usize::from(lines.first().is_some_and(|line| line.starts_with("#!")));
    let mut said: Vec<&str> = Vec::new();
    while let Some(line) = lines.get(at).map(|line| line.trim()) {
        let closing = ["\"\"\"", "'''"]
            .into_iter()
            .find(|mark| line.starts_with(mark))
            .or_else(|| line.starts_with("/*").then_some("*/"));
        if let Some(closing) = closing {
            // A block runs on to the line that closes it, which may be its
            // first, past its opening mark's three characters, as the rule
            // skips them: a byte count would fall inside a banner's or an
            // accent's character and miss the close.
            let mut end = at;
            while end < lines.len() {
                let rest = if end == at {
                    line.char_indices().nth(3).map_or("", |(i, _)| &line[i..])
                } else {
                    lines[end]
                };
                if rest.contains(closing) {
                    break;
                }
                end += 1;
            }
            said.extend(&lines[at..=end.min(lines.len() - 1)]);
            at = end + 1;
        } else if ["#", "//", "--"].iter().any(|mark| line.starts_with(mark)) {
            said.push(line);
            at += 1;
        } else if said.is_empty() && (line.is_empty() || line.starts_with("pragma ")) {
            at += 1;
        } else {
            break;
        }
    }
    let unmarked: Vec<String> = said.into_iter().map(unmarked).collect();
    unmarked
        .join("\n")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A comment's line with each of its marks a space: `#`, `//`, `//!`,
/// `///`, `--`, a block's opening and closing, a star opening its line,
/// and a docstring's quotes, taken in that order where two could start.
fn unmarked(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut first = true;
    while let Some(c) = rest.chars().next() {
        let mark = mark_at(rest, first);
        first = false;
        if mark > 0 {
            out.push(' ');
            rest = &rest[mark..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// How many bytes of comment mark open `rest`, `first` when it is where its
/// line starts; none is 0.
fn mark_at(rest: &str, first: bool) -> usize {
    let stars = |s: &str| s.len() - s.trim_start_matches('*').len();
    if rest.starts_with('#') {
        return 1;
    }
    if let Some(after) = rest.strip_prefix("//") {
        return 2 + usize::from(after.starts_with(['!', '/']));
    }
    if rest.starts_with("--") {
        return 2;
    }
    if let Some(after) = rest.strip_prefix('/') {
        let opening = stars(after);
        if opening > 0 {
            return 1 + opening;
        }
    }
    let closing = stars(rest);
    if closing > 0 && rest[closing..].starts_with('/') {
        return closing + 1;
    }
    if first {
        let blank = rest.len() - rest.trim_start().len();
        if rest[blank..].starts_with('*') {
            return blank + 1;
        }
    }
    if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        return 3;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_must_open_a_sentence() {
        assert!(
            says_why_long("# Long because it's a table.\n"),
            "a reason opening the comment wasn't found"
        );
        assert!(
            says_why_long("// It grew. Long because it's a table.\n"),
            "a reason after a sentence's end wasn't found"
        );
        assert!(
            !says_why_long("// not Long because of anything\n"),
            "words inside a sentence were taken for its reason"
        );
        assert!(
            !says_why_long("// It grew\n// Long because it's a table.\n"),
            "a reason that doesn't open a sentence, its line's mark taken out, was taken"
        );
        assert!(
            !says_why_long("// Long becausewords.\n"),
            "a word only beginning with its reason was taken"
        );
    }

    /// On 30 November code-health counted 93 long files where core's rule
    /// failed 57: it read 40 lines, and 32 files said why further down
    /// their opening comment, necromass.py on its docstring's 60th line.
    #[test]
    fn a_reason_is_read_anywhere_in_the_opening_comment_as_cores_rule_reads_it() {
        let opening = "A line.\n".repeat(60);
        let said = [
            format!("\"\"\"A program.\n\n{opening}\nLong because one file.\n\"\"\"\n"),
            format!(
                "#!/usr/bin/env bash\n\n# A script.\n{}# Long because one.\n",
                "# Lines.\n".repeat(60)
            ),
            format!(
                "pragma Singleton\n/*\n * A shell.\n{}\n * Long because one.\n */\n",
                " * Lines.\n".repeat(60)
            ),
            format!(
                "//! A crate.\n{}//!\n/// It grew. Long because\n/// one.\n",
                "//! Lines.\n".repeat(60)
            ),
            "/* A table. */ -- Long because one.\n".to_owned(),
            // A block left open reads to the file's end, as core's rule reads it.
            "/* A table.\nLong because".to_owned(),
        ];
        for (n, text) in said.iter().enumerate() {
            assert!(says_why_long(text), "case {n}'s reason wasn't read: {text}");
        }
        let unsaid = [
            // Past its opening comment, a reason is a later one's: after
            // code, after a blank line, or after a block or docstring
            // closed on its own first line, a banner's or an accent's too.
            "//! A crate.\nuse x;\n// It grew. Long because one.\n".to_owned(),
            "//! A crate.\n\n// It grew. Long because one.\n".to_owned(),
            "\"\"\"A program.\"\"\"\nx = 1\n# It grew. Long because one.\n".to_owned(),
            "/* A table. */\nx = 1;\n/* It grew. Long because one. */\n".to_owned(),
            "/*━━━ A table ━━━*/\nx = 1;\n/* It grew. Long because one. */\n".to_owned(),
            "/*é A table. */\nx = 1;\n/* It grew. Long because one. */\n".to_owned(),
        ];
        for (n, text) in unsaid.iter().enumerate() {
            assert!(
                !says_why_long(text),
                "case {n}'s later comment was read: {text}"
            );
        }
    }
}
