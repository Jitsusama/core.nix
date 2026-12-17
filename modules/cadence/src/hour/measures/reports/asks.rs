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

/// The one shape a line saying only nothing takes: «nothing» or «none»,
/// then at most one phrase of each part after it, in this order, as
/// «Nothing more is needed from you for now.» does. Words in any other
/// order, or any other word, are read as naming something, so «Nothing
/// other than a yes», «None, you decide», «None. Is this right?» and
/// «Nothing yet. More is needed from you today.» each need him.
const SHAPE: [&[&[&str]]; 5] = [
    &[&["nothing"], &["none"]],
    &[&["more"], &["further"], &["else"]],
    &[
        &["is", "needed"],
        &["is", "required"],
        &["needed"],
        &["required"],
    ],
    &[&["from", "you"], &["from", "joel"], &["from", "him"]],
    &[
        &["for", "now"],
        &["right", "now"],
        &["at", "this", "time"],
        &["at", "this", "point"],
        &["now"],
        &["yet"],
        &["today"],
        &["here"],
    ],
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

/// What a line that opens with the label says, bold or not, in a list or
/// not: what follows its colon, inside the bold or after it. Where the
/// line opens with the label in another shape (no colon straight after
/// it, a heading, or set in four spaces or a tab) it is the line whole,
/// which is never a nothing, so a label the report words its own way
/// counts it. None for a line that quotes the label or names it later.
fn labelled(line: &str) -> Option<&str> {
    let rest = item(line)
        .unwrap_or(line)
        .trim_start_matches(['#', '*', '_', ' ', '\t'])
        .strip_prefix(LABEL)?;
    let plain =
        !line.starts_with("    ") && !line.starts_with('\t') && !line.trim_start().starts_with('#');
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
/// case: every line outside a code fence that opens with the label
/// (`labelled`), with all that follows it up to the next heading. So
/// wrapped lines, a list under the label, a paragraph after a blank line,
/// a field laid after it and code fenced under it are all what it says:
/// more is read, not less, and whatever is read past a nothing makes it
/// an ask. A fence closes only on its own mark, as long as it opened.
fn said(lower: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut fenced: Option<(char, usize)> = None;
    let mut reading = false;
    for line in lower.lines() {
        let inside = fenced.is_some();
        match (fenced, fence(line)) {
            (None, Some((mark, run, _))) => fenced = Some((mark, run)),
            (Some((mark, run)), Some((closes, long, true))) if closes == mark && long >= run => {
                fenced = None;
            }
            _ => {}
        }
        if !inside && fenced.is_none() {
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

/// Whether what a report says is needed of Joel is only nothing: its
/// words are the one shape (`SHAPE`) and no more, and it asks no
/// question. «Nothing.», «None needed.» and «Nothing more at this time.»
/// say so; no words at all, the template's own, «For now, nothing.»,
/// «Nothing; it is told in the reply» and «Nothingness» don't.
fn nothing(said: &str) -> bool {
    let words: Vec<&str> = said
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let mut rest = words.as_slice();
    for (at, part) in SHAPE.iter().enumerate() {
        match part.iter().find(|phrase| rest.starts_with(phrase)) {
            Some(phrase) => rest = &rest[phrase.len()..],
            None if at == 0 => return false,
            None => {}
        }
    }
    rest.is_empty() && !said.contains('?')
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
            // Code under the label is what it says; a heading ends it,
            // but not a comment set in as code or seven hashes.
            "**Needed from you:** nothing.\n```\n# then choose one\n```",
            "**Needed from you:** nothing.\n\n    # approve with:\n    nix run .#approve",
            "**Needed from you:** nothing.\n####### choose one",
            // A label worded its own way counts the report, whatever a
            // copy below it says.
            "8. **Needed from you** — a go.\n\n## Detail\n\n- **Needed from you:** nothing.",
            "**Needed from you** : nothing.",
            "1. **Posts:**\n    - **Needed from you:** choose one.\n- **Needed from you:** nothing else.",
            "### Needed from you\n\nnothing.",
            "### Needed from you: nothing.",
            "Needed from your team: nothing.", // A line left empty, or as the template laid it, says neither.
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
            "    **Needed from you:** nothing.",
            "\t**Needed from you:** nothing.",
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
            "**Needed from you**: None needed.",
            "* __Needed from you:__ nothing right now",
            "+ Needed from you: Nothing more at this time.",
            "8) **Needed from you:** None yet.",
            "**Needed from you:** Nothing now.",
            "**Needed from you:** None further required from him today.",
            "**Needed from you:** Nothing else is needed from Joel here.",
            "**Needed from you:** Nothing is required at this point.",
            "```\nx\n```\n8. **Needed from you:** nothing.",
            "   ## Aside\n**Needed from you:** nothing.\n   ## Detail\nchoose the first",
            "**Needed from you:** Nothing needed from you for now.",
            "**Needed from you:** nothing.\n## Detail\nchoose the first",
            "- **Needed from you:** nothing.\n\n## Detail\n\n- **Needed from you:** none.",
        ] {
            assert!(!needs(said), "«{said}» was read as needing him");
        }
    }
}
