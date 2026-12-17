//! Whether a report's own words need something of Joel: what its
//! «Needed from you:» line says, and whether that is only nothing. On 16
//! and 17 December he said a row that only reports wastes his time, so a
//! report that says it needs nothing lays no look and the hour leaves it
//! off. Only the bare word is read so, on a line in the section the
//! harness lays it in: one left empty or as the template laid it, one
//! with any word more, one under another heading and a report with no
//! such line each need him, since a misread the other way hides an ask
//! and this way costs its writer one plainer line. What this can't see:
//! the line is taken at its word, so a report that words its ask
//! anywhere else in that section (under «Next:», or a label of its
//! own) and then says nothing on this line is left off. The hour says
//! which reports it left off, the first few by name and the rest by
//! their count, so a misread shows there.

/// The label a report's opening section ends on: the words of the line
/// the harness lays in a new report
/// (harness/lib/internal/quest/creation/scaffold.ts), which nothing holds
/// to this: reword that line and this follows.
const LABEL: &str = "needed from you";

/// The heading of the section the harness lays that line in, the one a
/// report opens with: a line saying nothing under any other heading, or
/// under a later heading of this name, is a copy of another report's,
/// or an aside, and leaves no report off.
const OPENING: &str = "for the reader";

/// The words that say nothing is needed, alone on the line.
const BARE: [&str; 2] = ["nothing", "none"];

/// The marks a bare nothing may stand in: bold, slant, quotes, code and
/// a stop. Any other mark is read as saying more, as a struck-out
/// «~~nothing~~» and «nothing?» do.
const AROUND: &str = "*_.!\"'`«»“”‘’";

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

/// What a line that opens with the label says, bold or not, in a list or
/// not: what follows its colon, inside the bold or after it. Where the
/// line opens with the label in another shape (no colon straight after
/// it, a heading, or set in at all, as one nested under another item
/// is) it is the line whole, which is never a nothing, so a label the
/// report words or lays its own way counts it. None for a line that
/// quotes the label or names it later.
fn labelled(line: &str) -> Option<&str> {
    let rest = item(line)
        .unwrap_or(line)
        .trim_start_matches(['#', '*', '_', ' ', '\t'])
        .strip_prefix(LABEL)?;
    let plain = !line.starts_with(|c: char| c.is_whitespace() || c == '#');
    let said = rest.trim_start_matches(['*', '_']).strip_prefix(':');
    Some(said.filter(|_| plain).unwrap_or(line))
}

/// Whether `line` is a heading: set in by three spaces at most, one to
/// six hashes, then a space or the line's end. «#482 wants your review»
/// is none, nor is a shell's comment set in as code.
fn heading(line: &str) -> bool {
    let open = line.trim_start_matches(' ');
    let rest = open.trim_start_matches('#');
    line.len() - open.len() < 4
        && (1..=6).contains(&(open.len() - rest.len()))
        && (rest.is_empty() || rest.starts_with(' '))
}

/// Whether `line` is a rule or the line under a heading written above
/// it: one mark, of `-`, `=`, `*` or `_`, and no other. Either may end
/// the opening section, so a line after one isn't read as in it.
fn ruled(line: &str) -> bool {
    let mut marks = line.chars().filter(|c| !c.is_whitespace());
    marks
        .next()
        .is_some_and(|mark| "-=*_".contains(mark) && marks.all(|c| c == mark))
}

/// The code fence `line` opens or closes, where it does: its mark, how
/// many of it, and whether nothing follows them, as a closing one has.
/// A run of backticks with a backtick after it is code in a sentence.
fn fence(line: &str) -> Option<(char, usize, bool)> {
    let open = line.trim_start();
    let mark = open.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let run = open.chars().take_while(|c| *c == mark).count();
    let info = &open[run..];
    (run >= 3 && !(mark == '`' && info.contains('`'))).then_some((
        mark,
        run,
        info.trim().is_empty(),
    ))
}

/// What each of a report's own «Needed from you:» lines says, in lower
/// case, and whether it stands in the opening section (`OPENING`):
/// every line outside a code fence that opens with the label
/// (`labelled`), with all that follows it up to the next heading. So
/// wrapped lines, a list under the label, a paragraph after a blank line,
/// a field laid after it and code fenced under it are all what it says:
/// more is read, not less, and whatever is read past a nothing makes it
/// an ask. A fence closes only on its own mark, as long as it opened.
/// A line straight under a quote's is the quote going on, so it is read
/// whole, as a label in another shape is. Only the first heading of the
/// opening section's name opens it.
fn said(lower: &str) -> Vec<(bool, String)> {
    let mut found: Vec<(bool, String)> = Vec::new();
    let mut fenced: Option<(char, usize)> = None;
    let mut reading = false;
    let mut opening = false;
    let mut opened = false;
    let mut quoted = false;
    for line in lower.lines() {
        let under_quote = std::mem::replace(&mut quoted, line.trim_start().starts_with('>'));
        let inside = fenced.is_some();
        match (fenced, fence(line)) {
            (None, Some((mark, run, _))) => fenced = Some((mark, run)),
            (Some((mark, run)), Some((closes, long, true))) if closes == mark && long >= run => {
                fenced = None;
            }
            _ => {}
        }
        if !inside && fenced.is_none() {
            if heading(line) {
                opening = !opened && line.trim_start().trim_start_matches('#').trim() == OPENING;
                opened |= opening;
                reading = false;
            }
            opening &= !ruled(line);
            if let Some(rest) = labelled(line) {
                let rest = if under_quote { line } else { rest };
                found.push((opening, rest.to_owned()));
                reading = true;
                continue;
            }
        }
        if let Some((_, said)) = found.last_mut().filter(|_| reading) {
            said.push(' ');
            said.push_str(line);
        }
    }
    found
}

/// Whether what a report says is needed of Joel is only nothing: the
/// bare word (`BARE`) and no other, in no marks but `AROUND`'s.
/// «Nothing.», «_None._» and «"nothing"» say so; no words at all, the
/// template's own, «Nothing more.», «None needed.», «Nothing. More is
/// needed from you today.» and «Nothingness» don't. Every grammar wider
/// than the word let some ask through: «nothing else» points back at
/// one, and a second sentence can be built from a nothing's own words.
fn nothing(said: &str) -> bool {
    let word = said.trim_matches(|c: char| c.is_whitespace() || AROUND.contains(c));
    BARE.contains(&word)
}

/// Whether a report's own words need something of Joel: a «Needed from
/// you:» line of its own says something other than nothing (`said`,
/// `nothing`), or it has no such line. One with no such line needs him as
/// every report did before the line was read: the writers' guide holds
/// nobody to the label, and the measure is for an ask that went unseen.
/// One with several needs him where any of them does, since a report may
/// copy another's line below its own, and one with none in its opening
/// section needs him, since a copy further down can't speak for it. One
/// holding a comment (`<!--`) needs him too: what a comment hides from
/// its reader this would still read. So does one with a fence's mark
/// set in four spaces or a tab: whether that opens a fence, closes one
/// or is code itself depends on the list around it, which nothing here
/// reads, and a fence misread hides every label after it. So only a
/// report whose opening section holds such a line, and whose every such
/// line says nothing, is left off.
pub(super) fn needs_him(text: &str) -> bool {
    let lower = text.to_lowercase();
    let said = said(&lower);
    let set_in =
        |line: &str| line.starts_with("    ") || line.trim_start_matches(' ').starts_with('\t');
    lower.contains("<!--")
        || lower
            .lines()
            .any(|line| set_in(line) && fence(line).is_some())
        || !said.iter().any(|(opening, _)| *opening)
        || said.iter().any(|(_, said)| !nothing(said))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a report whose opening section ends on `said` needs him.
    fn needs(said: &str) -> bool {
        needs_him(&format!(
            "## For the Reader\n\n7. **Next:** x.\n{said}\n\n## Detail\n"
        ))
    }

    #[test]
    fn a_report_needs_joel_where_its_own_line_says_more_than_nothing() {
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
            "**Needed from you:** For now, nothing.",
            // Words of a nothing in another order, or as a question, ask.
            "**Needed from you:** None. Is this right?",
            "**Needed from you:** Nothing more needed from you, right?",
            "**Needed from you:** Nothing needed from you?",
            "**Needed from you:** Nothing yet. More is needed from you today.",
            "**Needed from you:** None. Joel is needed here.",
            "**Needed from you:** None, Joel is needed here.",
            "**Needed from you:** Nothing. More is needed from you today.",
            "**Needed from you:** None. Needed from Joel here.",
            "**Needed from you:** ~~nothing~~",
            "**Needed from you:** [nothing](https://a/choose)",
            // Any word beyond the bare nothing is counted, though some
            // ask nothing: «nothing else» points back at an ask.
            "**Needed from you:** nothing else.",
            "**Needed from you**: None needed.",
            "* __Needed from you:__ nothing right now",
            "+ Needed from you: Nothing more at this time.",
            "8) **Needed from you:** None yet.",
            "**Needed from you:** None further required from him today.",
            "**Needed from you:** Nothing else is needed from Joel here.",
            "**Needed from you:** Nothing needed from you for now.",
            // A field or a list laid after a nothing is read with it.
            "- **Needed from you:** nothing.\n- **Also:** choose one by Friday.",
            "8. **Needed from you:** nothing.\n   1. choose one\n   2. say yes",
            // Code under the label is what it says; a heading ends it,
            // but not a comment set in as code or seven hashes.
            "**Needed from you:** nothing.\n```\n# then choose one\n```",
            "**Needed from you:** nothing.\n\n    # approve with:\n    nix run .#approve",
            "**Needed from you:** nothing.\n####### choose one",
            "**Needed from you:** nothing.\n---\nchoose one",
        ] {
            assert!(needs(said), "«{said}» was read as needing nothing");
        }
    }

    #[test]
    fn a_report_needs_joel_where_no_line_plainly_its_own_says_nothing() {
        for said in [
            // A label worded its own way counts the report, whatever a
            // copy below it says.
            "8. **Needed from you** — a go.\n\n## Detail\n\n- **Needed from you:** nothing.",
            "**Needed from you** : nothing.",
            "1. **Posts:**\n    - **Needed from you:** choose one.\n- **Needed from you:** nothing else.",
            "### Needed from you\n\nnothing.",
            "### Needed from you: nothing.",
            "Needed from your team: nothing.",
            "8. **What I need:** choose one.\n\n## Detail\n\n**Needed from you:** nothing.",
            "8. **What I need:** choose one.\n  - **Needed from you:** nothing.",
            "   ## Aside\n**Needed from you:** nothing.\n   ## Detail\nchoose the first",
            "8. **What I need:** choose one.\n\nDetail\n------\n**Needed from you:** nothing.",
            "8. **What I need:** choose one.\n\n* * *\n**Needed from you:** nothing.",
            "8. **What I need:** choose one.\n> Its child says:\n**Needed from you:** nothing.",
            "\u{a0}\u{a0}- **Needed from you:** nothing.",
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
            "````\n```\n**Needed from you:** nothing.\n```\n````",
            "```\n~~~\n**Needed from you:** nothing.\n~~~\n```",
            "```sh\n```sh\n**Needed from you:** nothing.\n```",
            "```cargo test``` failed.\n**Needed from you:** a go.\n\n```\n**Needed from you:** nothing.\n```",
            "\n    **Needed from you:** nothing.",
            "\n\t**Needed from you:** nothing.",
            // A line set in under the item above it is read whole.
            "    **Needed from you:** nothing.",
            "\t**Needed from you:** nothing.",
            "  - **Needed from you:** nothing.",
            // A comment hides a line from its reader, so one counts it.
            "<!--\n- **Needed from you:** nothing.\n-->",
            "8. **What I need:** choose one.\n<!--\n- **Needed from you:** nothing.\n-->",
            "8. **Needed from you:** nothing. <!-- but choose one -->",
            "8. **What I need:** choose one.\n<!--\n- **Needed from you:** nothing.\n## Old\n-->",
            "<!-- choose one -->\n8. **Needed from you:** nothing.",
            // A fence of tildes, or of one mark inside another's, holds
            // a line whatever heading stands in it.
            "~~~\n**Needed from you:** nothing.\n\n## Old\n~~~",
            "```\n~~~\n**Needed from you:** nothing.\n\n## Old\n```",
            // A fence's mark set in may open, close or be code, so it
            // counts the report; so does a label behind a hash.
            "**Needed from you:** nothing.\n\n## Detail\n\n```md\n    ```\n```\n\n## More\n\n**Needed from you:** a yes.",
            "#Needed from you: nothing.",
            // Only the first heading of the opening's name opens it.
            "8. **What I need:** choose one.\n\n## Detail\n\n### For the Reader\n\n- **Needed from you:** nothing.",
            // No line says, so it is counted as it was before.
            "7. **Next:** nobody needs you to choose.",
            "**Needs you:** nothing.",
        ] {
            assert!(needs(said), "«{said}» was read as needing nothing");
        }
    }

    #[test]
    fn a_report_needs_nothing_where_its_own_line_says_only_nothing() {
        for said in [
            "8. **Needed from you:** nothing.",
            "8. **Needed from you:**\n   \"nothing\"",
            "8. **Needed from you:** none.",
            "- **Needed from you:** _Nothing._",
            "**Needed from you**: None.",
            "* __Needed from you:__ nothing",
            "+ Needed from you: Nothing!",
            "8) **Needed from you:** `none`",
            "```\nx\n```\n8. **Needed from you:** nothing.",
            "**Needed from you:** nothing.\n   ## Detail\nchoose the first",
            "**Needed from you:** nothing.\n## Detail\nchoose the first",
            "- **Needed from you:** nothing.\n\n## Detail\n\n- **Needed from you:** none.",
        ] {
            assert!(!needs(said), "«{said}» was read as needing him");
        }
    }
}
