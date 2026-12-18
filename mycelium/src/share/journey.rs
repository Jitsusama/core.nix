//! A quest's JOURNEY.md, merged by entry rather than kept whole.
//!
//! Every session on a quest adds to its journey, so two machines adding at
//! once is the usual case, not a conflict. The file is a heading, then one
//! entry per item, newest first: a line opening `- **YYYY-MM-DD**:`, and
//! whatever lines follow it until the next. Two ends are merged against
//! the last version both had: an entry either added is kept, one either
//! took out stays out, and the entries are ordered newest first again,
//! the other end's new ones above this end's on the same day. An end
//! that may only add, as a worker is, takes none of this end's out.
//!
//! The harness now keeps a quest's journey as a file for each day and
//! machine, `attachments/journey/YYYY-MM-DD-from-MACHINE.md` in its
//! record, which only the sessions on that machine add to
//! ([`day_kept_by`]).

use std::collections::HashSet;

/// The machine whose sessions keep the journal of one day at `path` of
/// a quest's record: one under `attachments/journey/` named exactly a
/// date as `YYYY-MM-DD`, `-from-`, the machine's name whole and `.md`.
/// None in a folder under the journey's is one, and none for a machine
/// whose name would name a folder.
#[must_use]
pub fn day_kept_by(path: &str) -> Option<&str> {
    let name = path.strip_prefix("attachments/journey/")?;
    let (day, machine) = name.strip_suffix(".md")?.split_once("-from-")?;
    let dated = day.len() == 10
        && day.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    (dated && !machine.is_empty() && !machine.contains('/')).then_some(machine)
}

/// Whether file `key` of a quest is the journal a session on `worker`
/// keeps of one day ([`day_kept_by`]), under its record. No name that
/// only begins or ends as that does is one.
#[must_use]
pub fn own_day(key: &str, worker: &str) -> bool {
    key.strip_prefix("record/").and_then(day_kept_by) == Some(worker)
}

/// The journey both ends' changes make, from `ours` and `theirs` and the
/// last version both had, `base`; with no `base`, the union of the two.
#[must_use]
pub fn merged(base: Option<&str>, ours: &str, theirs: &str) -> String {
    joined(base, ours, theirs, false)
}

/// The journey `ours` makes with each entry `theirs` added since the last
/// version both had, `base`, and none of this end's taken out, whatever
/// `theirs` lacks: an entry of `base` this end took out or reworded since
/// stays as this end has it. With no `base`, the union of the two.
///
/// None where the two can't be joined with nothing lost: `theirs` holds
/// text above its first entry that `ours` doesn't, which is no entry to
/// add and would be dropped, or either ends short of a line's end, which
/// would run its last entry into the next.
#[must_use]
pub fn added(base: Option<&str>, ours: &str, theirs: &str) -> Option<String> {
    let whole = |text: &str| text.is_empty() || text.ends_with('\n');
    (split(ours).0 == split(theirs).0 && whole(ours) && whole(theirs))
        .then(|| joined(base, ours, theirs, true))
}

/// `ours` and `theirs` joined against `base`, as [`merged`] says, the
/// other end taking none of this end's entries out where it `only_adds`.
/// Each entry is looked up by its text, so a journey of many entries
/// costs no more by the entry than a short one.
fn joined(base: Option<&str>, ours: &str, theirs: &str, only_adds: bool) -> String {
    let (heading, our_entries) = split(ours);
    let (_, their_entries) = split(theirs);
    let base_held: HashSet<&str> = base
        .map(|base| split(base).1)
        .into_iter()
        .flatten()
        .collect();
    let ours_held: HashSet<&str> = our_entries.iter().copied().collect();
    let theirs_held: HashSet<&str> = their_entries.iter().copied().collect();

    let added: Vec<&str> = their_entries
        .iter()
        .filter(|entry| !base_held.contains(*entry) && !ours_held.contains(*entry))
        .copied()
        .collect();
    let taken_out =
        |entry: &&str| !only_adds && base_held.contains(*entry) && !theirs_held.contains(*entry);
    let mut entries: Vec<&str> = added;
    entries.extend(our_entries.iter().filter(|entry| !taken_out(entry)));
    // Newest first; a stable sort keeps each day's entries in the order
    // they were placed, the other end's new ones above this end's.
    entries.sort_by(|one, other| day(other).cmp(day(one)));

    let mut text = heading.to_owned();
    for entry in entries {
        text.push_str(entry);
    }
    text
}

/// The heading, everything before the first entry, and each entry with
/// the lines that follow it.
fn split(text: &str) -> (&str, Vec<&str>) {
    let starts: Vec<usize> = line_starts(text)
        .filter(|&start| is_entry(&text[start..]))
        .collect();
    let Some(&first) = starts.first() else {
        return (text, Vec::new());
    };
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    let entries = starts
        .iter()
        .zip(ends)
        .map(|(&start, end)| &text[start..end])
        .collect();
    (&text[..first], entries)
}

fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1))
}

fn is_entry(line: &str) -> bool {
    line.starts_with("- **") && line.get(14..17) == Some("**:")
}

/// The day an entry is dated, which sorts as text.
fn day(entry: &str) -> &str {
    entry.get(4..14).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADING: &str = "# 🌄 Journey\n\n";

    fn journey(entries: &[&str]) -> String {
        let mut text = HEADING.to_owned();
        for entry in entries {
            text.push_str(entry);
            text.push('\n');
        }
        text
    }

    #[test]
    fn what_each_end_added_is_kept_newest_first() {
        let base = journey(&["- **2026-10-25**: began"]);
        let ours = journey(&["- **2026-10-26**: ours", "- **2026-10-25**: began"]);
        let theirs = journey(&[
            "- **2026-10-27**: theirs, later",
            "- **2026-10-26**: theirs",
            "- **2026-10-25**: began",
        ]);
        assert_eq!(
            merged(Some(&base), &ours, &theirs),
            journey(&[
                "- **2026-10-27**: theirs, later",
                "- **2026-10-26**: theirs",
                "- **2026-10-26**: ours",
                "- **2026-10-25**: began",
            ]),
            "both ends' entries are kept, newest first, theirs above ours on a day"
        );
    }

    #[test]
    fn what_an_end_took_out_stays_out() {
        let base = journey(&["- **2026-10-26**: wrong", "- **2026-10-25**: began"]);
        let ours = base.clone();
        let theirs = journey(&["- **2026-10-25**: began"]);
        assert_eq!(
            merged(Some(&base), &ours, &theirs),
            theirs,
            "an entry the other end took out is not brought back"
        );
    }

    #[test]
    fn with_nothing_shared_it_is_the_union() {
        let ours = journey(&["- **2026-10-26**: ours", "- **2026-10-25**: both"]);
        let theirs = journey(&["- **2026-10-25**: both"]);
        assert_eq!(
            merged(None, &ours, &theirs),
            ours,
            "an entry both have is kept once"
        );
    }

    #[test]
    fn an_entry_keeps_the_lines_that_follow_it() {
        let ours = journey(&["- **2026-10-26**: one\n  more of it"]);
        let theirs = journey(&["- **2026-10-27**: two"]);
        assert_eq!(
            merged(None, &ours, &theirs),
            journey(&[
                "- **2026-10-27**: two",
                "- **2026-10-26**: one\n  more of it"
            ]),
            "a line that opens no entry belongs to the entry above it"
        );
    }
}
