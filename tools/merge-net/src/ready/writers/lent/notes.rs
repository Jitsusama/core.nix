//! Two changes read as one once their folders' notes are left out:
//! which notes those are, what a head that keeps its own side of
//! them drops, and its writer's word of the tests no check ran.

use std::path::Path;

use crate::ready::which;
use crate::state::short;

/// The shape of the diff a change's id is read from here, which is
/// a pass's (`gits.rs`).
const SHAPE: [&str; 4] = [
    "--unified=0",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
];

/// Where the writer of a head that keeps its own side of a note says
/// what the tests that read the source ended as at it.
pub(super) const WORD: &str = "MERGE_NET_SOURCES";

/// `files`, each as a path git reads letter for letter.
fn exact(files: &[String]) -> Vec<String> {
    let literal = |file: &String| format!(":(literal){file}");
    files.iter().map(literal).collect()
}

/// The files that differ from `one` to `other` in the repository at
/// `repo`: of the paths `among`, or of them all where none is named.
pub(super) fn differing(
    repo: &Path,
    one: &str,
    other: &str,
    among: &[String],
) -> Option<Vec<String>> {
    let asked = ["diff", "--name-only", "-z", "--no-renames"];
    let between = [one, other, "--"];
    let paths: Vec<&str> = among.iter().map(String::as_str).collect();
    let said = crate::said_at(repo, &[&asked[..], &between[..], &paths[..]].concat()).ok()?;
    let files = said.split('\0').filter(|file| !file.is_empty());
    Some(files.map(str::to_owned).collect())
}

/// The files the change from `base` to `head` holds, in the
/// repository at `repo`: the folders' notes among them, and the rest.
fn change_of(repo: &Path, base: &str, head: &str) -> Option<(Vec<String>, Vec<String>)> {
    let files = differing(repo, base, head, &[])?;
    Some(files.into_iter().partition(|file| which::note(file)))
}

/// The id of the lines the change from `base` to `head` holds in
/// `files`, in the repository at `repo`, read as a pass's is.
fn id_in(repo: &Path, base: &str, head: &str, files: &[String]) -> Option<String> {
    let exact = exact(files);
    let paths: Vec<&str> = exact.iter().map(String::as_str).collect();
    crate::gits::patch_of(repo, (base, head), &SHAPE, "--verbatim", &paths)
}

/// The notes the change `lender` holds, cut from `base`, where it
/// and the change `head` holds, cut from `branched`, are one change
/// without their notes, in the repository at `repo`; and whether
/// `head` keeps its own side of them. Either `head`'s own change
/// holds no line of any note, so that what lands of each is main's;
/// or each note it holds is one of `lender`'s, and each of those is
/// at `head` as `lender` has it, byte for byte. None where
/// `lender`'s holds no note, where the ids of the rest differ, or
/// where `head` holds a note neither way.
pub(super) fn left_out(
    repo: &Path,
    (base, lender): (&str, &str),
    (branched, head): (&str, &str),
) -> Option<(Vec<String>, bool)> {
    let (notes, rest) = change_of(repo, base, lender)?;
    let (touched, others) = change_of(repo, branched, head)?;
    let own = !touched.is_empty();
    let id = |from: &str, at: &str, files: &[String]| id_in(repo, from, at, files);
    let one = match (rest.is_empty(), others.is_empty()) {
        (false, false) => id(base, lender, &rest)? == id(branched, head, &others)?,
        // A change of notes alone is one with another only its own side kept.
        (true, true) => own,
        _ => false,
    };
    if notes.is_empty() || !one {
        return None;
    }
    if own {
        let folded = touched.iter().any(|note| !notes.contains(note));
        if folded || !differing(repo, lender, head, &exact(&notes))?.is_empty() {
            return None;
        }
    }
    Some((notes, own))
}

/// Each row main added to one of `notes` from `base` to `branched`
/// that `head` lacks there, in the repository at `repo`, as the note
/// and the row: what a head that keeps its own side of a note drops.
/// None where git can't say, so that no row is dropped unsaid.
pub(super) fn dropped(
    repo: &Path,
    (base, branched): (&str, &str),
    head: &str,
    notes: &[String],
) -> Option<Vec<(String, String)>> {
    let mut rows = Vec::new();
    for note in notes {
        let exact = format!(":(literal){note}");
        let between = [base, branched, "--", exact.as_str()];
        let asked = [&["diff"][..], &SHAPE[..], &between[..]].concat();
        let moved = crate::said_at(repo, &asked).ok()?;
        let added: Vec<&str> = moved
            .lines()
            .skip_while(|line| !line.starts_with("@@"))
            .filter_map(|line| line.strip_prefix('+'))
            .filter(|row| !row.trim().is_empty())
            .collect();
        if added.is_empty() {
            continue;
        }
        // A note the head took away holds none of them.
        let at = format!("{head}:{note}");
        let there = crate::said_at(repo, &["show", at.as_str()]).unwrap_or_default();
        for row in added {
            if !there.lines().any(|line| line == row) {
                rows.push((note.clone(), row.to_owned()));
            }
        }
    }
    Some(rows)
}

/// What a head that keeps its own side of the notes is told where it
/// has no word of its writer's: `head` is `lender` made again, and how
/// the word is given. Each command is said whole with the word before
/// it, so the word is given to one ask and vouches for no later head
/// in the same shell. Where this machine `builds` none of the checks
/// that read a note, a word lends nothing, so none is asked for: a
/// session sent to build the crate for one would ask again and be
/// lent nothing, with no reason said.
pub(super) fn unworded(lender: &str, head: &str, builds: bool) -> String {
    let (lender, head) = (short(lender), short(head));
    let made = format!(
        "merge-net: {head} is {lender} made again with its own side of the notes kept, and \
         is lent that head's second step, and its `needs` with it,"
    );
    if !builds {
        return format!(
            "{made} only where the checks that read its notes are built, and this machine \
             builds none of them: ask where they are built"
        );
    }
    format!(
        "{made} only on its writer's word of the tests that read the source: run `cargo \
         test --test sources` at it, then ask again as `{WORD}='N passed; 0 failed' \
         merge-net ready {head}`, whose own `needs` takes the word with it, or as \
         `{WORD}='N passed; 0 failed' merge-net needs` at it"
    )
}

/// The line a run of the tests that read the source ended on, where
/// `said` holds one that passed: `N passed; 0 failed`, of one test
/// or more. It is the writer's word and is checked for no more.
pub(super) fn worded(said: &str) -> Option<String> {
    let (before, _) = said.split_once(" passed; 0 failed")?;
    let digit = |letter: char| letter.is_ascii_digit();
    let count = before.rsplit(|letter| !digit(letter)).next()?;
    (count.parse::<u32>().ok()? > 0).then(|| format!("{count} passed; 0 failed"))
}
