//! Whether a report's own words need something of Joel: what its
//! «Needed from you:» line says, and whether that is nothing. On 16 and
//! 17 December he said a row that only reports wastes his time, so a
//! report that says it needs nothing lays no look and the hour leaves it
//! off. Wherever a report's shape leaves the reading unsure it is read
//! as needing him, since a misread the other way hides an ask.

/// The label a report's opening section ends on, and what stands after it
/// until its writer fills it. Both are the words of the line the harness
/// lays in a new report (harness/lib/internal/quest/creation/scaffold.ts),
/// which nothing holds to these: reword that line and these follow.
const LABEL: &str = "needed from you";
const UNFILLED: &str = "what the person must do or decide";

/// The words a sentence saying nothing is needed may hold: «nothing» or
/// «none» first, and only these after it, as «Nothing needed from you for
/// now.» does. Any other word is read as naming something, so «Nothing
/// other than a yes», «None of the three is settled» and «Nothing for the
/// posts» each need him: a miss costs an ask unseen, a report wrongly
/// counted one plainer line from its writer.
const BARE: [&str; 26] = [
    "nothing", "none", "needed", "required", "is", "from", "you", "joel", "him", "me", "for",
    "now", "yet", "at", "this", "time", "point", "here", "today", "more", "further", "else",
    "right", "to", "do", "decide",
];

/// The words a later sentence opens with to take a nothing back, as
/// «Nothing. But choose one by Friday.» does.
const BACK: [&str; 6] = ["but", "except", "however", "though", "although", "unless"];

/// `line` past the mark that makes it a list's item, where it is one: a
/// hyphen, star or plus, or a number and its stop, and a space.
fn item(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = if digits > 0 {
        line[digits..].strip_prefix(['.', ')'])?
    } else {
        line.strip_prefix(['-', '*', '+'])?
    };
    rest.strip_prefix(' ')
}

/// `line` past its list mark, where it has one.
fn opening(line: &str) -> &str {
    item(line).unwrap_or(line).trim_start()
}

/// What follows the label on a line that opens with it, bold or not, in
/// a list or not, its colon inside the bold or after it; none for a line
/// that quotes the label or names it in a sentence.
fn labelled(line: &str) -> Option<&str> {
    let rest = opening(line)
        .trim_start_matches(['*', '_'])
        .strip_prefix(LABEL)?;
    rest.trim_start_matches(['*', '_']).strip_prefix(':')
}

/// Whether `line` opens another field of the section: bold words closed
/// by a colon, as «- **Next:**» is. «1. **May it be used** for this?»
/// opens none.
fn fields(line: &str) -> bool {
    let open = opening(line);
    let inner = open.trim_start_matches(['*', '_']);
    inner.len() < open.len()
        && inner
            .split_once("**")
            .or_else(|| inner.split_once("__"))
            .is_some_and(|(head, tail)| head.ends_with(':') || tail.starts_with(':'))
}

/// Whether `line` is a heading: hashes, then a space or the line's end,
/// so «#482 wants your review» is none.
fn heading(line: &str) -> bool {
    let line = line.trim_start();
    let rest = line.trim_start_matches('#');
    rest.len() < line.len() && (rest.is_empty() || rest.starts_with(' '))
}

/// What each of a report's own «Needed from you:» lines says, in lower
/// case: every line outside a code fence that opens with the label
/// (`labelled`), with all that follows it up to the next heading or the
/// next field. So wrapped lines, a list set under the label however it
/// is set in, and a paragraph after a blank line are all what it says:
/// where a report's shape leaves it unsure, more is read, not less.
fn said(lower: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let (mut fenced, mut reading) = (false, false);
    for line in lower.lines() {
        let fence = line.trim_start().starts_with("```");
        fenced ^= fence;
        if !fenced && !fence {
            if let Some(rest) = labelled(line) {
                found.push(rest.trim().to_owned());
                reading = true;
                continue;
            }
            reading &= !(heading(line) || fields(line));
        }
        if let Some(said) = found.last_mut().filter(|_| reading) {
            said.push(' ');
            said.push_str(line.trim());
        }
    }
    found
}

/// The sentences of `said`: a stop ends one only before a space or the
/// end, so «0.5» and «e.g.» in a word stay whole.
fn sentences(said: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut chars = said.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let stops = matches!(c, '.' | ';' | '!' | '?')
            && chars.peek().is_none_or(|&(_, next)| next.is_whitespace());
        if stops {
            found.push(&said[start..at]);
            start = at + c.len_utf8();
        }
    }
    found.push(&said[start..]);
    found
}

/// Whether what a report says is needed of Joel is nothing: no words, the
/// template's own, or a first sentence of «nothing» or «none» and bare
/// words alone (`BARE`) that no later sentence opens by taking back
/// (`BACK`). «Nothing; it is told in the reply» and «None needed.» say
/// nothing; «Nothing urgent, but choose one», «Nothing. But choose one.»
/// and «Nothingness» need him.
fn nothing(said: &str) -> bool {
    let said = said.trim_matches(|c: char| !c.is_alphanumeric());
    let words = |sentence: &str| -> Vec<String> {
        sentence
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let all = sentences(said);
    let first = words(all[0]);
    let bare = matches!(first.first().map(String::as_str), Some("nothing" | "none"))
        && first.iter().all(|word| BARE.contains(&word.as_str()));
    let taken_back = all[1..].iter().any(|sentence| {
        words(sentence)
            .first()
            .is_some_and(|word| BACK.contains(&word.as_str()))
    });
    said.is_empty() || said.starts_with(UNFILLED) || (bare && !taken_back)
}

/// Whether a report's own words need something of Joel: a «Needed from
/// you:» line of its own says something other than nothing (`said`,
/// `nothing`), or it has no such line. One with no such line needs him as
/// every report did before the line was read: the writers' guide holds
/// nobody to the label, and the measure is for an ask that went unseen.
/// One with several needs him where any of them does, since a report may
/// copy another's line below its own. So only a report whose every such
/// line says nothing is left off.
pub(super) fn needs_him(text: &str) -> bool {
    let said = said(&text.to_lowercase());
    said.is_empty() || said.iter().any(|said| !nothing(said))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_needs_joel_unless_its_own_line_says_nothing() {
        let needs = |said: &str| {
            needs_him(&format!(
                "## For the Reader\n\n7. **Next:** x.\n{said}\n\n## Detail\n"
            ))
        };
        for said in [
            "8. **Needed from you:** choose the first or the second.",
            "8. **Needed from you:**\n   say which machine it runs on.",
            "**Needed From You:** a yes before it merges; nothing else.",
            "Needed from you: no later than Friday, a look at the page.",
            "**Needed from you:** None of the three is urgent, but choose one.",
            "**Needed from you:** Two decisions, each with my answer.\n\n1. May it?",
            "**Needed from you:** Nothing urgent, but choose one by Friday.",
            "**Needed from you:** Nothingness or the first; choose.",
            "**Needed from you**: choose one.",
            "* __Needed from you:__ choose one.",
            "Needed from you:\n   say which machine it runs on.",
            // A list set under the label is what it says, as the
            // template's own «Why:» is laid out, however it is set in.
            "- **Needed from you:**\n  1. choose one\n  2. say yes",
            "8. **Needed from you:**\n- choose one",
            "**Needed from you:**\n\n1. May it?\n2. And this?",
            "- **Needed from you:**\n\n  choose one",
            "- **Needed from you:**\n  - choose one",
            "- **Needed from you:**\n- choose one\n- say yes",
            "8. **Needed from you:**\n1. choose one",
            "- **Needed from you:**\n\nThe trial ran for two days; choose one.",
            "8. **Needed from you:**\n   #482 wants your review.",
            // A nothing that names something, or is taken back.
            "**Needed from you:** Nothing for the posts. Three rulings stand open.",
            "**Needed from you:** Nothing other than a yes on the merge.",
            "**Needed from you:** None, unless you want the second.",
            "**Needed from you:** Nothing, except a yes before it merges.",
            "**Needed from you:** None for 0.4, but 0.5 waits on your pick.",
            "**Needed from you:** Nothing. But choose one by Friday.",
            "**Needed from you:** nothing\n\nBut choose one by Friday.",
            // A line it quotes or names isn't its own, and one in a code
            // fence or copied below its own doesn't speak for it.
            "- **Asked:** read the «Needed from you: nothing» line.\n- **Needed from you:** a go.",
            "> **Needed from you:** nothing\n\n**Needed from you:** a go.",
            "**Needed from you:** a go.\n\n> **Needed from you:** quoted\n\n- **Needed from you:** nothing.",
            "8. **Needed from you:** a go.\n\n## Detail\n\n- **Needed from you:** nothing.",
            "8. **Needed from you:** a go.\n\n## Detail\n\n```\n- **Needed from you:** nothing.\n```",
            "```\n**Needed from you:** nothing.\n```",
            // No line says, so it is counted as it was before.
            "7. **Next:** nobody needs you to choose.",
            "**Needs you:** nothing.",
        ] {
            assert!(needs(said), "«{said}» was read as needing nothing");
        }
        for said in [
            "8. **Needed from you:** nothing.",
            "8. **Needed from you:** Nothing; it is told in the reply.",
            "8. **Needed from you:**\n   \"nothing\"",
            "8. **Needed from you:** none.",
            "- **Needed from you:** _what the person must do or decide, or nothing._",
            "**Needed from you:** Nothing. You said yes on 12 December; it cost more.",
            "8. **Needed from you:**",
            "8. **Needed from you:**\n\n## Detail\n\nchoose the first",
            "8. **Needed from you:**\n9. **More:** choose one",
            "- **Needed from you:**\n- **More:** choose one",
            "8. **Needed from you:**\n## Detail\nchoose the first",
            "**Needed from you:** None needed.",
            "**Needed from you:** None; it is told in the reply.",
            "**Needed from you:** Nothing needed from you for now.",
            "**Needed from you:** nothing.\n\nThe posts are out and the rulings stand.",
            "- **Needed from you:** nothing.\n\n## Detail\n\n- **Needed from you:** none.",
        ] {
            assert!(!needs(said), "«{said}» was read as needing him");
        }
    }
}
