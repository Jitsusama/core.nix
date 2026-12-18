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
//! ([`day_kept_by`]). Its entries open as a journey's do, the day
//! followed by a time, `- **YYYY-MM-DD HH:MM +HH:MM**:`, and two copies
//! of one are joined as the union of their entries ([`day_joined`]).
//!
//! A day's journal is kept in parts, so an entry writes a part and not
//! the whole day: the harness begins the day's journal anew in a file
//! named for the day, a dot and the part's number,
//! `YYYY-MM-DD.N-from-MACHINE.md`, once the part before would pass a
//! size. Each part is that machine's journal of the day as the first
//! file is, taken and joined by the same rules.

use std::collections::HashSet;

/// The machine whose sessions keep the journal of one day at `path` of
/// a quest's record: one under `attachments/journey/` named exactly a
/// date as `YYYY-MM-DD`, `-from-`, the machine's name whole and `.md`,
/// or a later part of that day's ([`later_part`]), which says a dot
/// and the part's number between the date and `-from-`. None in a
/// folder under the journey's is one, and none for a machine whose
/// name would name a folder. This is the one reading of such a name:
/// whatever tells a machine's day by its file asks here.
#[must_use]
pub fn day_kept_by(path: &str) -> Option<&str> {
    let name = path.strip_prefix("attachments/journey/")?;
    let (day, machine) = name.strip_suffix(".md")?.split_once("-from-")?;
    let (date, part) = match day.split_once('.') {
        Some((date, part)) => (date, Some(part)),
        None => (day, None),
    };
    let dated = date.len() == 10
        && date.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    let parted = part.is_none_or(later_part);
    (dated && parted && !machine.is_empty() && !machine.contains('/')).then_some(machine)
}

/// Whether `part` numbers a later part of a day's journal: digits
/// alone, the first of them no zero, saying 2 or more. The day's first
/// file says no number, so a 1, a zero first, no digit or anything
/// beside digits names no part, and one part has one name.
fn later_part(part: &str) -> bool {
    let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    digits && !part.starts_with('0') && part != "1"
}

/// Whether file `key` of a quest is the journal a session on `worker`
/// keeps of one day, or a later part of it ([`day_kept_by`]), under
/// its record. No name that only begins or ends as that does is one.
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

/// The journal of one day that the entries of `ours` and `theirs` make:
/// each entry either holds, once, newest first by the time it opens
/// with, the other end's above this end's where two open alike. Nothing
/// is taken out, as nothing says which copy is the later.
///
/// None where the two can't be joined with nothing lost, as [`added`]
/// says: text above the first entry that only one holds, or a copy that
/// ends short of a line's end.
#[must_use]
pub fn day_joined(ours: &str, theirs: &str) -> Option<String> {
    let (heading, held) = split_by(ours, is_timed);
    let (their_heading, sent) = split_by(theirs, is_timed);
    let whole = |text: &str| text.is_empty() || text.ends_with('\n');
    if heading != their_heading || !whole(ours) || !whole(theirs) {
        return None;
    }
    let known: HashSet<&str> = held.iter().copied().collect();
    let added = sent.into_iter().filter(|entry| !known.contains(entry));
    let mut entries: Vec<&str> = added.chain(held.iter().copied()).collect();
    entries.sort_by(|one, other| time(other).cmp(time(one)));
    let mut text = heading.to_owned();
    text.extend(entries);
    Some(text)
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
    split_by(text, is_entry)
}

/// `text` split as [`split`] says, an entry being what begins at a line
/// that `opens` one.
fn split_by(text: &str, opens: fn(&str) -> bool) -> (&str, Vec<&str>) {
    let starts: Vec<usize> = line_starts(text)
        .filter(|&start| opens(&text[start..]))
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

/// Whether a line opens an entry of a day's journal: as a journey's
/// does, or with more on its line between the day and the `**:`, as a
/// time is.
fn is_timed(line: &str) -> bool {
    let rest = line.lines().next().and_then(|line| line.get(14..));
    let timed = |rest: &str| rest.starts_with(' ') && rest.contains("**:");
    line.starts_with("- **") && rest.is_some_and(|rest| rest.starts_with("**:") || timed(rest))
}

/// The day and time an entry of a day's journal opens with, which sort
/// as text in the journal of one machine.
fn time(entry: &str) -> &str {
    let opened = entry.get(4..).and_then(|rest| rest.split_once("**:"));
    opened.map_or("", |(time, _)| time)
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
    fn a_days_journal_is_named_for_its_day_and_its_machine() {
        let kept_by = |name: &str| {
            let path = format!("attachments/journey/{name}");
            day_kept_by(&path).map(str::to_owned)
        };
        let tern = kept_by("2026-12-09-from-tern.md");
        assert_eq!(tern.as_deref(), Some("tern"));
        assert_eq!(
            kept_by("2026-12-09-from-a-from-tern.md").as_deref(),
            Some("a-from-tern"),
            "a machine is named whole, from the first -from-"
        );
        for nearly in [
            "2026-12-9-from-tern.md",
            "2026-12-09-from-tern.md.txt",
            "2026-12-09-from-.md",
            "2026-12-09.md",
            "more/2026-12-09-from-tern.md",
            "2026-12-09-from-more/tern.md",
        ] {
            assert_eq!(kept_by(nearly), None, "{nearly} is no day's journal");
        }
        assert_eq!(day_kept_by("2026-12-09-from-tern.md"), None);
        let key = "record/attachments/journey/2026-12-09-from-tern.md";
        assert!(own_day(key, "tern"), "tern's own, by its key");
        assert!(!own_day(key, "ern") && !own_day(key, ""), "and no other's");
        let bare = "attachments/journey/2026-12-09-from-tern.md";
        assert!(!own_day(bare, "tern"), "and only in a record");
    }

    // The harness begins a machine's journal of a day anew at a size,
    // so an entry lays a part and not the whole day. A part read as
    // no machine's day is left on a worker given its quest only to
    // read, and is not joined by entry where two copies of it stand.
    #[test]
    fn a_later_part_of_a_day_is_its_machines_and_no_name_numbered_nearly_so() {
        let kept_by = |name: &str| {
            let path = format!("attachments/journey/{name}");
            day_kept_by(&path).map(str::to_owned)
        };
        for part in ["2", "9", "10", "137", "2000000000000000000000"] {
            let name = format!("2026-12-09.{part}-from-tern.md");
            assert_eq!(
                kept_by(&name).as_deref(),
                Some("tern"),
                "{name} is part {part} of tern's day"
            );
        }
        assert_eq!(
            kept_by("2026-12-09.2-from-a.b-from-tern.md").as_deref(),
            Some("a.b-from-tern"),
            "a part's machine is named whole, from the first -from-"
        );
        for nearly in [
            "2026-12-09.1-from-tern.md",
            "2026-12-09.0-from-tern.md",
            "2026-12-09.02-from-tern.md",
            "2026-12-09.2x-from-tern.md",
            "2026-12-09.x2-from-tern.md",
            "2026-12-09.2.3-from-tern.md",
            "2026-12-09..2-from-tern.md",
            "2026-12-09.-from-tern.md",
            "2026-12-09.+2-from-tern.md",
            "2026-12-09.-2-from-tern.md",
            "2026-12-09. 2-from-tern.md",
            "2026-12-09.\u{662}-from-tern.md",
            "2026-12-09-2-from-tern.md",
            "2026-12-09.2.md",
            "2026-12-09.2-from-.md",
            "2026-12-9.2-from-tern.md",
            "2026.2-12-09-from-tern.md",
            "more/2026-12-09.2-from-tern.md",
        ] {
            assert_eq!(kept_by(nearly), None, "{nearly} is no part of a day");
        }
        let key = "record/attachments/journey/2026-12-09.2-from-tern.md";
        assert!(own_day(key, "tern"), "a part is tern's own, by its key");
        assert!(
            !own_day(key, "ern") && !own_day(key, "2-from-tern") && !own_day(key, ""),
            "and no other's"
        );
        let bare = "attachments/journey/2026-12-09.2-from-tern.md";
        assert!(!own_day(bare, "tern"), "and only in a record");
    }

    /// A day's journal holding `entries`, each opening with its time.
    fn journal(entries: &[&str]) -> String {
        let entry = |entry: &&str| format!("- **2026-12-18 {entry}\n");
        HEADING.to_owned() + &entries.iter().map(entry).collect::<String>()
    }

    #[test]
    fn a_days_journal_is_joined_as_every_entry_either_holds() {
        let ours = journal(&["08:06 -05:00**: four", "05:10 -05:00**: one\n  more of it"]);
        let theirs = journal(&[
            "06:25 -05:00**: three",
            "05:40 -05:00**: two",
            "05:10 -05:00**: one\n  more of it",
        ]);
        assert_eq!(
            day_joined(&ours, &theirs),
            Some(journal(&[
                "08:06 -05:00**: four",
                "06:25 -05:00**: three",
                "05:40 -05:00**: two",
                "05:10 -05:00**: one\n  more of it",
            ])),
            "each entry once, newest first, with the lines that follow it"
        );
        let alike = journal(&[
            "08:06 -05:00**: theirs",
            "05:10 -05:00**: one\n  more of it",
        ]);
        assert_eq!(
            day_joined(&ours, &alike),
            Some(journal(&[
                "08:06 -05:00**: theirs",
                "08:06 -05:00**: four",
                "05:10 -05:00**: one\n  more of it",
            ])),
            "the other end's above this end's where two open alike"
        );
        let undated = "- **2026-12-18**: with no time\n";
        assert_eq!(
            day_joined(&(ours.clone() + undated), &ours),
            Some(ours.clone() + undated),
            "an entry dated as a journey's is one too"
        );
    }

    #[test]
    fn a_days_journal_that_would_lose_text_is_not_joined() {
        let ours = journal(&["08:06 -05:00**: four"]);
        let headed = ours.replacen(HEADING, "# Another\n\n", 1);
        assert_eq!(day_joined(&ours, &headed), None, "another heading");
        assert_eq!(day_joined("one\n", "two\n"), None, "no entries at all");
        let short = ours.trim_end();
        assert_eq!(day_joined(&ours, short), None, "theirs ends short");
        assert_eq!(day_joined(short, &ours), None, "ours ends short");
        assert_eq!(
            day_joined(&ours, &ours),
            Some(ours.clone()),
            "the same text is itself"
        );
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
