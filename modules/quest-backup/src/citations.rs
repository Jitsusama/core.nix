//! How documents cite attachments, as core's attachmentCitations reads
//! them: any mention through attachments/, in a link, an image, a reference
//! definition, a code span, prose or a code block. A folder cites
//! everything under it, a glob the folder it starts in, and a mention
//! naming another quest cites nothing.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::records::ATTACHMENTS;
use crate::text;

// Whitespace is Unicode's and the information separators, as text::is_space
// counts it.
static LINK_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)\]\([\s\x1c-\x1f]*(<[^>\n]+>|[^)\s\x1c-\x1f]+)|^ {0,3}\[[^\]\n]+\]:[ \t]*(<[^>\n]+>|[^\s\x1c-\x1f]+)",
    )
    .expect("the link pattern is valid")
});
static MENTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"[^\s\x1c-\x1f`'"()<>\[\]|,;]*attachments/[^\s\x1c-\x1f`'"()<>\[\]|,;]*"#)
        .expect("the mention pattern is valid")
});
// A quest's id opens with QEST, or with HYPH as a hypha's does once
// its record is named in the mycelium's words; a mention under either
// names its owner.
static QUEST_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:QEST|HYPH)-\d{8}-[0-9A-Z]{6}").expect("the quest id pattern is valid")
});

/// Which of a quest's attachments its documents' texts cite.
pub fn cited_attachments(
    quest: &str,
    texts: &[String],
    attachments: &[String],
) -> BTreeSet<String> {
    let mut cited = BTreeSet::new();
    let mut credit = |mention: &str| {
        if let Some(key) = attachment_key(quest, mention) {
            let under = format!("{key}/");
            cited.extend(
                attachments
                    .iter()
                    .filter(|attachment| **attachment == key || attachment.starts_with(&under))
                    .cloned(),
            );
        }
    };
    for text in texts {
        for matched in LINK_TARGET.captures_iter(text) {
            let written = matched
                .get(1)
                .or_else(|| matched.get(2))
                .map_or("", |m| m.as_str());
            let written = written.strip_prefix('<').unwrap_or(written);
            let written = written.strip_suffix('>').unwrap_or(written);
            let target = without_query(written);
            credit(&text::percent_decoded(&target).unwrap_or(target));
        }
        for matched in MENTION.find_iter(text) {
            credit(matched.as_str());
        }
    }
    cited
}

/// The attachment path a mention cites, or None when it cites none of the
/// quest's.
fn attachment_key(quest: &str, mention: &str) -> Option<String> {
    let owner = QUEST_ID
        .find_iter(mention)
        .last()
        .map(|found| found.as_str());
    if owner.is_some_and(|owner| owner != quest) {
        return None;
    }
    let marker = format!("{ATTACHMENTS}/");
    let from = owner.and_then(|owner| mention.rfind(owner)).unwrap_or(0);
    let at = from + mention[from..].find(&marker)?;
    let mut within = without_query(&mention[at + marker.len()..]);
    if let Some(glob) = within.find(['*', '?', '[', '{']) {
        let folder = within[..glob].rfind('/').map_or(0, |slash| slash + 1);
        within.truncate(folder);
    }
    let within = without_trailing_punctuation(&within);
    let normal = if within.is_empty() {
        String::new()
    } else {
        text::normalised(&within).trim_end_matches('/').to_owned()
    };
    if normal.is_empty() || normal == "." || normal.starts_with("..") {
        return None;
    }
    Some(format!("{marker}{normal}"))
}

/// A target or mention without its fragment or query: from its first `#`
/// or `?` on, so long as no newline but a last one follows.
fn without_query(written: &str) -> String {
    let mut kept = String::with_capacity(written.len());
    let mut from = 0;
    let mut at = 0;
    while let Some(offset) = written[at..].find(['#', '?']) {
        let start = at + offset;
        let end = written[start..]
            .find('\n')
            .map_or(written.len(), |newline| start + newline);
        if end + 1 >= written.len() {
            kept.push_str(&written[from..start]);
            from = end;
            at = end;
        } else {
            at = start + 1;
        }
        if at >= written.len() {
            break;
        }
    }
    kept.push_str(&written[from..]);
    kept
}

/// A path without the sentence's punctuation trailing it, before a last
/// newline if it ends with one.
fn without_trailing_punctuation(within: &str) -> String {
    let (body, newline) = within
        .strip_suffix('\n')
        .map_or((within, ""), |body| (body, "\n"));
    let trimmed = body.trim_end_matches(['.', ':', ';', '!', '?', '*', '_']);
    format!("{trimmed}{newline}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OTHER, QUEST};

    /// The attachments a text cites, in order.
    fn cited(text: &str, attachments: &[&str]) -> Vec<String> {
        let attachments: Vec<String> = attachments.iter().map(|a| (*a).to_owned()).collect();
        cited_attachments(QUEST, &[text.to_owned()], &attachments)
            .into_iter()
            .collect()
    }

    #[test]
    fn test_counts_any_mention_through_attachments() {
        let files = [
            "attachments/a.md",
            "attachments/b.png",
            "attachments/c.md",
            "attachments/d.md",
            "attachments/e.md",
        ];
        let text = "[a](../attachments/a.md#top) ![b](attachments/b.png \"t\")\n\
                    [c]: attachments/c.md\n\
                    ```\ncat attachments/d.md\n```\n\
                    Then see attachments/e.md.\n";
        assert_eq!(cited(text, &files), files);
    }

    #[test]
    fn test_a_folder_or_a_glob_cites_what_is_under_it() {
        let files = [
            "attachments/runs/a/x.md",
            "attachments/runs/b.md",
            "attachments/other.md",
        ];
        assert_eq!(
            cited("`attachments/runs/`", &files),
            ["attachments/runs/a/x.md", "attachments/runs/b.md"]
        );
        assert_eq!(
            cited("`attachments/runs/*.md`", &files),
            ["attachments/runs/a/x.md", "attachments/runs/b.md"]
        );
    }

    #[test]
    fn test_a_bare_folder_and_another_quests_mention_cite_nothing() {
        let files = ["attachments/a.md"];
        assert!(
            cited("everything in `attachments/`", &files).is_empty(),
            "{:?}",
            cited("everything in `attachments/`", &files)
        );
        assert!(
            cited(&format!("`../{OTHER}/attachments/a.md`"), &files).is_empty(),
            "{:?}",
            cited(&format!("`../{OTHER}/attachments/a.md`"), &files)
        );
        assert_eq!(
            cited(&format!("`../{QUEST}/attachments/a.md`"), &files),
            ["attachments/a.md"]
        );
    }

    #[test]
    fn test_a_mention_of_another_record_named_as_a_hypha_cites_nothing() {
        let files = ["attachments/a.md"];
        assert_eq!(
            cited("see HYPH-20260924-BBBBBB/attachments/a.md", &files),
            Vec::<String>::new(),
            "another record's attachment, named under HYPH, was read as this one's"
        );
    }

    #[test]
    fn test_decodes_a_percent_encoded_link() {
        assert_eq!(
            cited(
                "[n](attachments/my%20notes.md)",
                &["attachments/my notes.md"]
            ),
            ["attachments/my notes.md"]
        );
    }

    #[test]
    fn test_reads_a_link_that_will_not_decode_as_written() {
        assert_eq!(
            cited("[n](attachments/a%E9.md)", &["attachments/a%E9.md"]),
            ["attachments/a%E9.md"]
        );
    }

    #[test]
    fn a_fragment_or_query_is_cut_unless_a_line_follows_it() {
        assert_eq!(without_query("a.md#top?x"), "a.md");
        assert_eq!(without_query("a.md?x\n"), "a.md\n");
        assert_eq!(without_query("a#b\nc"), "a#b\nc");
        assert_eq!(without_trailing_punctuation("a.md.;\n"), "a.md\n");
    }
}
