//! A quest's README, merged when only its sessions and trees differ.
//!
//! Every machine holding a quest writes the sessions it runs and the trees
//! it cut into the README's front matter, so two machines writing at once
//! differ there and nowhere else. Two such copies merge entry by entry:
//! each entry names the machine it belongs to (`hostId` in a session's
//! `process`, `host` on a tree), and that machine's copy decides it, so a
//! session detached or a tree released there stays gone. An entry of a
//! third machine, or of none, is kept from either copy, this end's first.
//! `updated` takes the later day. Any other difference, in the body or the
//! rest of the front matter, is not merged, and the copies are kept apart
//! as before.

/// The README both ends' entries make, from this end's copy `ours` and
/// the other end's `theirs`, where this end is machine `here` and the
/// other `there`; `None` where they differ in more than entries.
#[must_use]
pub fn merged(ours: &str, theirs: &str, here: &str, there: &str) -> Option<String> {
    let (ours_front, ours_body) = split(ours)?;
    let (theirs_front, theirs_body) = split(theirs)?;
    if ours_body != theirs_body {
        return None;
    }
    let ours_blocks = blocks(ours_front)?;
    let theirs_blocks = blocks(theirs_front)?;
    if rest(&ours_blocks) != rest(&theirs_blocks) {
        return None;
    }
    let theirs_of = |key: &str| theirs_blocks.iter().find(|block| block.key == key);
    let mut text = String::from(FENCE);
    for block in &ours_blocks {
        match theirs_of(block.key) {
            Some(other) if JOINED.contains(&block.key) => {
                text.push_str(&joined(block, other, here, there)?);
            }
            _ => text.push_str(&block.lines.concat()),
        }
    }
    for block in &theirs_blocks {
        if !ours_blocks.iter().any(|ours| ours.key == block.key) {
            text.push_str(&block.lines.concat());
        }
    }
    text.push_str(FENCE);
    text.push_str(ours_body);
    Some(text)
}

/// The line opening and closing a README's front matter.
const FENCE: &str = "---\n";

/// The front matter's keys two copies join rather than hold equal.
const JOINED: [&str; 3] = ["sessions", "trees", "updated"];

/// A top-level key of the front matter, with every line it spans, its
/// own first.
struct Block<'a> {
    key: &'a str,
    lines: Vec<&'a str>,
}

/// The lines of every block but those two copies join, in order.
fn rest<'a, 'b>(blocks: &'b [Block<'a>]) -> Vec<&'b [&'a str]> {
    blocks
        .iter()
        .filter(|block| !JOINED.contains(&block.key))
        .map(|block| block.lines.as_slice())
        .collect()
}

/// The day an `updated` block names; `None` where it spans more lines.
fn day<'a>(block: &Block<'a>) -> Option<&'a str> {
    match block.lines.as_slice() {
        [line] => line.split_once(':').map(|(_, day)| day.trim()),
        _ => None,
    }
}

/// A README's front matter, each line with its newline, and its body;
/// `None` where it has none, or its closing fence is missing.
fn split(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix(FENCE)?;
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some((&rest[..at], &rest[at + line.len()..]));
        }
        at += line.len();
    }
    None
}

/// The front matter's top-level keys, in order; `None` where a line comes
/// before any key.
fn blocks(front: &str) -> Option<Vec<Block<'_>>> {
    let mut blocks: Vec<Block<'_>> = Vec::new();
    for line in front.split_inclusive('\n') {
        let opens = !line.starts_with([' ', '\t', '-', '\n']);
        if opens {
            let key = line.split(':').next().unwrap_or(line).trim();
            blocks.push(Block {
                key,
                lines: vec![line],
            });
        } else {
            blocks.last_mut()?.lines.push(line);
        }
    }
    Some(blocks)
}

/// Block `ours` joined with the other end's `theirs` of the same key.
fn joined(ours: &Block<'_>, theirs: &Block<'_>, here: &str, there: &str) -> Option<String> {
    if ours.key == "updated" {
        let later = day(ours)?.max(day(theirs)?);
        return Some(format!("updated: {later}\n"));
    }
    let ours_items = items(ours)?;
    let theirs_items = items(theirs)?;
    let entry = |item: &[&str]| entry_of(ours.key, item);
    let mut kept: Vec<&[&str]> = Vec::new();
    for item in &ours_items {
        let (key, machine) = entry(item)?;
        if machine == there {
            if let Some(theirs) = theirs_items
                .iter()
                .find(|other| entry(other).is_some_and(|(other, _)| other == key))
            {
                kept.push(theirs);
            }
        } else {
            kept.push(item);
        }
    }
    for item in &theirs_items {
        let (key, machine) = entry(item)?;
        let ours_too = ours_items
            .iter()
            .any(|other| entry(other).is_some_and(|(other, _)| other == key));
        if !ours_too && machine != here {
            kept.push(item);
        }
    }
    Some(if kept.is_empty() {
        format!("{}: []\n", ours.key)
    } else {
        format!("{}:\n{}", ours.key, kept.concat().concat())
    })
}

/// A list's items, each with its lines; `None` where the list is written
/// inline, or a line comes before its first item.
fn items<'a>(block: &Block<'a>) -> Option<Vec<Vec<&'a str>>> {
    let (_, inline) = block.lines[0].split_once(':')?;
    let inline = inline.trim();
    if !inline.is_empty() && inline != "[]" {
        return None;
    }
    let mut items: Vec<Vec<&str>> = Vec::new();
    let mut indent = None;
    for line in &block.lines[1..] {
        let depth = line.len() - line.trim_start().len();
        let starts = line.trim_start().starts_with("- ") && *indent.get_or_insert(depth) == depth;
        if starts {
            items.push(vec![line]);
        } else {
            items.last_mut()?.push(line);
        }
    }
    if !inline.is_empty() && !items.is_empty() {
        return None;
    }
    Some(items)
}

/// An item's key and the machine it names: a session's `id` and the
/// `hostId` it runs under, or a tree's machine and path and that machine;
/// `None` where the item names none, or no machine, so it can't be joined.
fn entry_of(list: &str, item: &[&str]) -> Option<(String, String)> {
    let field = |name: &str| {
        item.iter().find_map(|line| {
            let line = line.trim_start();
            let line = line.strip_prefix("- ").unwrap_or(line);
            line.strip_prefix(name)?
                .strip_prefix(':')
                .map(|value| value.trim().trim_matches('"').to_owned())
        })
    };
    if list == "sessions" {
        Some((field("id")?, field("hostId")?))
    } else {
        let machine = field("host")?;
        Some((format!("{machine}\n{}", field("path")?), machine))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "# 🧭 A Quest\n\n## 📍 Summary\n\nWhat it is for.\n";

    fn session(id: &str, machine: &str, status: &str) -> String {
        format!(
            "  - id: {id}\n    cwd: /srv/work\n    status: {status}\n    process:\n      hostId: {machine}\n      pid: 7\n"
        )
    }

    fn tree(path: &str, machine: &str) -> String {
        format!("  - path: {path}\n    providerId: git-worktree\n    host: {machine}\n")
    }

    fn readme(updated: &str, sessions: &[String], trees: &[String], body: &str) -> String {
        let list = |key: &str, items: &[String]| {
            if items.is_empty() {
                format!("{key}: []\n")
            } else {
                format!("{key}:\n{}", items.concat())
            }
        };
        format!(
            "---\nid: QEST-20261119-A2VLJN\nstatus: active\nupdated: {updated}\n{}{}---\n{body}",
            list("sessions", sessions),
            list("trees", trees),
        )
    }

    #[test]
    fn each_machines_new_session_is_kept() {
        let ours = readme(
            "2026-12-03",
            &[session("a", "kestrel", "active")],
            &[],
            BODY,
        );
        let theirs = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        assert_eq!(
            merged(&ours, &theirs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[
                    session("a", "kestrel", "active"),
                    session("b", "skiff", "active")
                ],
                &[],
                BODY
            )),
            "both sessions, this end's first"
        );
    }

    #[test]
    fn a_session_detached_on_its_machine_stays_detached() {
        // kestrel detached its session a; skiff's copy still lists it.
        let kestrels = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        let skiffs = readme(
            "2026-12-03",
            &[
                session("a", "kestrel", "active"),
                session("b", "skiff", "active"),
            ],
            &[],
            BODY,
        );
        let gone = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(gone.clone()),
            "kestrel merging keeps its detach"
        );
        assert_eq!(
            merged(&skiffs, &kestrels, "skiff", "kestrel"),
            Some(gone),
            "and skiff merging takes it"
        );
    }

    #[test]
    fn the_machine_a_session_runs_on_decides_its_entry() {
        let kestrels = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        let skiffs = readme("2026-12-03", &[session("b", "skiff", "ended")], &[], BODY);
        let ended = readme("2026-12-03", &[session("b", "skiff", "ended")], &[], BODY);
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(ended.clone()),
            "skiff's word on its own session stands on kestrel"
        );
        assert_eq!(
            merged(&skiffs, &kestrels, "skiff", "kestrel"),
            Some(ended),
            "and on skiff"
        );
    }

    #[test]
    fn a_third_machines_session_merges_only_where_the_copies_agree() {
        let both = readme(
            "2026-12-03",
            &[session("c", "tern", "active")],
            &[],
            BODY,
        );
        let skiffs = readme(
            "2026-12-03",
            &[
                session("c", "tern", "active"),
                session("b", "skiff", "active"),
            ],
            &[],
            BODY,
        );
        assert_eq!(
            merged(&both, &skiffs, "kestrel", "skiff"),
            Some(skiffs.clone()),
            "tern's session, the same on both, is kept"
        );
        // tern detached c, and the word reached skiff but not kestrel:
        // neither end can tell which copy is tern's latest.
        let detached = readme(
            "2026-12-03",
            &[session("b", "skiff", "active")],
            &[],
            BODY,
        );
        assert_eq!(
            merged(&both, &detached, "kestrel", "skiff"),
            None,
            "a third machine's entry on one copy only is not merged"
        );
        let ended = both.replace("status: active\n    process", "status: ended\n    process");
        assert_eq!(
            merged(&both, &ended, "kestrel", "skiff"),
            None,
            "nor one the copies differ on"
        );
    }

    #[test]
    fn a_session_carried_between_the_machines_is_not_merged() {
        // Session x moved from kestrel to skiff, keeping its id.
        let kestrels = readme(
            "2026-12-03",
            &[session("x", "kestrel", "active")],
            &[],
            BODY,
        );
        let skiffs = readme("2026-12-03", &[session("x", "skiff", "active")], &[], BODY);
        assert_eq!(merged(&kestrels, &skiffs, "kestrel", "skiff"), None);
        assert_eq!(merged(&skiffs, &kestrels, "skiff", "kestrel"), None);
    }

    #[test]
    fn a_machine_is_known_by_its_short_name_in_any_case() {
        let kestrels = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        let skiffs = readme("2026-12-03", &[session("b", "Skiff", "ended")], &[], BODY);
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel.local", "skiff.local"),
            Some(skiffs.clone()),
            "skiff.local's word on skiff's session stands"
        );
    }

    #[test]
    fn a_list_missing_from_one_copy_is_an_empty_one() {
        let kestrels = readme(
            "2026-12-03",
            &[
                session("a", "kestrel", "active"),
                session("b", "skiff", "active"),
            ],
            &[],
            BODY,
        );
        let skiffs = readme("2026-12-03", &[], &[], BODY).replace("sessions: []\n", "");
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[session("a", "kestrel", "active")],
                &[],
                BODY
            )),
            "skiff holding no sessions detached its own"
        );
    }

    #[test]
    fn a_session_whose_process_names_no_machine_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        // A hostId deeper than the process's is not the session's machine.
        let theirs = ours.replace(
            "sessions: []\n",
            "sessions:\n  - id: b\n    process:\n      pid: 7\n    lent:\n      hostId: skiff\n",
        );
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }

    #[test]
    fn trees_join_by_machine_and_a_released_one_stays_released() {
        let kestrels = readme(
            "2026-12-03",
            &[],
            &[tree("/srv/one", "kestrel"), tree("/srv/two", "skiff")],
            BODY,
        );
        // skiff released two and cut three; it still lists kestrel's one.
        let skiffs = readme(
            "2026-12-03",
            &[],
            &[tree("/srv/one", "kestrel"), tree("/srv/three", "skiff")],
            BODY,
        );
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[],
                &[tree("/srv/one", "kestrel"), tree("/srv/three", "skiff")],
                BODY
            )),
            "skiff's release and its new tree both stand"
        );
    }

    #[test]
    fn updated_takes_the_later_day() {
        let ours = readme(
            "2026-12-02",
            &[session("a", "kestrel", "active")],
            &[],
            BODY,
        );
        let theirs = readme("2026-12-03", &[], &[], BODY);
        assert_eq!(
            merged(&ours, &theirs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[session("a", "kestrel", "active")],
                &[],
                BODY
            )),
            "the later day, and an empty list on the other end takes nothing of this end's"
        );
    }

    /// That `ours` merges with a copy differing only in a session, so a
    /// `None` after it is the difference's and not the merge's.
    fn merges_without_the_difference(ours: &str) {
        let theirs = ours.replace(
            "sessions: []",
            &format!("sessions:\n{}", session("b", "skiff", "active")),
        );
        assert!(
            merged(ours, &theirs, "kestrel", "skiff").is_some(),
            "a copy differing only in a session merges"
        );
    }

    #[test]
    fn a_different_body_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = readme("2026-12-03", &[], &[], "# 🧭 A Quest\n\nChanged.\n");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }

    #[test]
    fn other_front_matter_differing_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = ours.replace("status: active", "status: paused");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }

    #[test]
    fn a_readme_without_front_matter_is_not_merged() {
        merges_without_the_difference(&readme("2026-12-03", &[], &[], BODY));
        assert_eq!(merged(BODY, "# Other\n", "kestrel", "skiff"), None);
    }

    #[test]
    fn a_list_written_inline_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = ours.replace("sessions: []", "sessions: [{id: a}]");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }
}
