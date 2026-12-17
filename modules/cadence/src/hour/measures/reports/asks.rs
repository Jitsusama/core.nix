//! Whether a report's own words need something of Joel: what its
//! «Needed from you:» line says, and whether that is only nothing. On 16
//! and 17 December he said a row that only reports wastes his time, so a
//! report that says it needs nothing lays no look and the hour leaves it
//! off. Only a line that says nothing and no more is read so: one left
//! empty or as the template laid it, one that goes on past its nothing,
//! and a report with no such line each need him, since a misread the
//! other way hides an ask and this way costs its writer one plainer line.

/// The label a report's opening section ends on: the words of the line
/// the harness lays in a new report
/// (harness/lib/internal/quest/creation/scaffold.ts), which nothing holds
/// to this: reword that line and this follows.
const LABEL: &str = "needed from you";

/// The only words a line saying nothing is needed may hold, «nothing» or
/// «none» among them, as «Nothing needed from you for now.» does. Any
/// other word is read as naming something, so «Nothing other than a yes»,
/// «None, you decide» and «Nothing. Choose one by Friday.» each need him.
const BARE: [&str; 22] = [
    "nothing", "none", "needed", "required", "is", "from", "you", "joel", "him", "for", "now",
    "yet", "at", "this", "time", "point", "here", "today", "more", "further", "else", "right",
];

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

/// What follows the label on a line that opens with it, bold or not, in
/// a list or not, its colon inside the bold or after it; none for a line
/// that quotes the label or names it in a sentence, or one set in four
/// spaces or a tab, which markdown reads as code.
fn labelled(line: &str) -> Option<&str> {
    let code = line.starts_with("    ") || line.starts_with('\t');
    let rest = item(line)
        .unwrap_or(line)
        .trim_start()
        .trim_start_matches(['*', '_'])
        .strip_prefix(LABEL)?;
    rest.trim_start_matches(['*', '_'])
        .strip_prefix(':')
        .filter(|_| !code)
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
/// (`labelled`), with all that follows it up to the next heading. So
/// wrapped lines, a list under the label, a paragraph after a blank line
/// and a field laid after it are all what it says: more is read, not
/// less, and whatever is read past a nothing makes it an ask.
fn said(lower: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let (mut fenced, mut reading) = (false, false);
    for line in lower.lines() {
        let open = line.trim_start();
        let fence = open.starts_with("```") || open.starts_with("~~~");
        fenced ^= fence;
        if !fenced && !fence {
            if let Some(rest) = labelled(line) {
                found.push(rest.to_owned());
                reading = true;
                continue;
            }
            reading &= !heading(line);
        }
        if let Some(said) = found.last_mut().filter(|_| reading) {
            said.push(' ');
            said.push_str(line);
        }
    }
    found
}

/// Whether what a report says is needed of Joel is only nothing: «nothing»
/// or «none», and no word but the bare ones (`BARE`). «Nothing.», «None
/// needed.» and «For now, nothing.» say so; no words at all, the
/// template's own, «Nothing; it is told in the reply» and «Nothingness»
/// don't.
fn nothing(said: &str) -> bool {
    let words: Vec<&str> = said
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.iter().any(|word| matches!(*word, "nothing" | "none"))
        && words.iter().all(|word| BARE.contains(word))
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
    fn a_report_needs_joel_unless_its_own_line_says_only_nothing() {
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
            // Whatever is laid under the label is what it says, as the
            // template's own «Why:» is laid out, however it is set in.
            "- **Needed from you:**\n  1. choose one\n  2. say yes",
            "- **Needed from you:**\n  1. **Merge:** say yes\n  2. **Name:** choose one",
            "8. **Needed from you:**\n- choose one",
            "**Needed from you:**\n\n1. May it?\n2. And this?",
            "**Needed from you:**\n\n1. **May it be used** for this?",
            "- **Needed from you:**\n\n  choose one",
            "- **Needed from you:**\n- choose one\n- say yes",
            "- **Needed from you:**\n\nThe trial ran for two days; choose one.",
            "8. **Needed from you:**\n   #482 wants your review.",
            "8. **Needed from you:**\n9. **More:** choose one",
            "- **Needed from you:** _what the person must do or decide, or nothing._\n  1. choose one",
            // A nothing that names something, goes on or is taken back.
            "**Needed from you:** Nothing for the posts. Three rulings stand open.",
            "**Needed from you:** Nothing other than a yes on the merge.",
            "**Needed from you:** None, unless you want the second.",
            "**Needed from you:** Nothing, except a yes before it merges.",
            "**Needed from you:** None for 0.4, but 0.5 waits on your pick.",
            "**Needed from you:** Nothing. But choose one by Friday.",
            "**Needed from you:** Nothing for now. Choose one by Friday.",
            "**Needed from you:** Nothing. Should I merge it?",
            "**Needed from you:** None, you decide.",
            "**Needed from you:** None — Joel to decide.",
            "**Needed from you:** nothing\n\nBut choose one by Friday.",
            "**Needed from you:** nothing.\n#482 wants your review.",
            "**Needed from you:** Nothing; it is told in the reply.",
            "**Needed from you:** Nothing. You said yes on 12 December; it cost more.",
            "**Needed from you:** nothing.\n\nThe posts are out and the rulings stand.",
            "**Needed from you:** for now.",
            // A line left empty, or as the template laid it, says neither.
            "8. **Needed from you:**",
            "8. **Needed from you:**\n\n## Detail\n\nnothing",
            "- **Needed from you:** _what the person must do or decide, or nothing._",
            // A line it quotes or names isn't its own, and one in code or
            // copied below its own doesn't speak for it.
            "- **Asked:** read the «Needed from you: nothing» line.",
            "> **Needed from you:** nothing.",
            "**Needed from you:** a go.\n\n> **Needed from you:** quoted\n\n- **Needed from you:** nothing.",
            "8. **Needed from you:** a go.\n\n## Detail\n\n- **Needed from you:** nothing.",
            "```\n**Needed from you:** nothing.\n```",
            "~~~\n**Needed from you:** nothing.\n~~~",
            "    **Needed from you:** nothing.",
            "\t**Needed from you:** nothing.",
            // No line says, so it is counted as it was before.
            "7. **Next:** nobody needs you to choose.",
            "**Needs you:** nothing.",
        ] {
            assert!(needs(said), "«{said}» was read as needing nothing");
        }
        for said in [
            "8. **Needed from you:** nothing.",
            "8. **Needed from you:**\n   \"nothing\"",
            "8. **Needed from you:** none.",
            "- **Needed from you:** _Nothing._",
            "**Needed from you**: None needed.",
            "* __Needed from you:__ nothing right now",
            "+ Needed from you: Nothing more at this time.",
            "8) **Needed from you:** For now, nothing.",
            "**Needed from you:** Nothing needed from you for now.",
            "**Needed from you:** nothing.\n## Detail\nchoose the first",
            "- **Needed from you:** nothing.\n\n## Detail\n\n- **Needed from you:** none.",
        ] {
            assert!(!needs(said), "«{said}» was read as needing him");
        }
    }
}
