//! The root's list of folders, when its lines are all a change moved.
//!
//! `checks.nix` names each folder's `checks.nix` in one list, a line
//! each, and every check reads the file. So a folder registered there
//! evaluated every check again in each gate until a record past it was
//! kept, some 25 minutes: in the 48 hours to 17 December the file moved
//! fifteen times, each time by one line of the list, five of them in one
//! hour. A line that comes or goes gives or takes that folder's checks
//! and moves no other check's derivation, but where a check may use any
//! gathered file or the checks' names, and such a check's record keeps
//! every gathered file (`gathered.rs`), about 230 of 1,654 that day. So
//! a change that moved only lines of the list reaches, by that file, the
//! checks whose record holds every file the list named, and no other.
//! Anything else moved in the file reaches them all, as it did.
//!
//! A folder named twice, or a name two folders give, stops every
//! evaluation, so it fails the checks such a gate still evaluates: those
//! that keep every file, and the checks the new folder gives, which no
//! record holds.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::ROOT;
use crate::reads::{Reads, Touched};

/// The line the root's list of folders opens with, as nixfmt leaves it.
const OPENS: &str = "folders = [";

/// The line that ends it.
const ENDS: &str = "];";

/// The files the root's list named before a change that moved its lines
/// alone; none where the change left the file be or moved anything else
/// of it.
#[derive(Debug, Default)]
pub struct Listed(Option<BTreeSet<String>>);

impl Listed {
    /// Of the change from `head` to `to`, a commit or, when none, the
    /// working tree at `root`, which touched `touched`. Where git or the
    /// tree can't give the file on either side, the change is taken as
    /// one that moved more than the list.
    pub fn of(root: &str, head: &str, to: Option<&str>, touched: &[(String, Touched)]) -> Self {
        let changed = (ROOT.to_owned(), Touched::Changed);
        if !touched.contains(&changed) {
            return Self(None);
        }
        let sides = at(root, Some(head)).zip(at(root, to));
        Self(sides.and_then(|(before, after)| lines_alone(&before, &after)))
    }

    /// Whether a change to `file`, touched so, could move what `reads`
    /// holds, as `Reads::reached_by` says of every file but the root's
    /// where only lines of its list moved: that reaches a record holding
    /// every file the list named.
    pub fn reaches(
        &self,
        reads: &Reads,
        (file, touched): (&str, Touched),
        came_or_went: &dyn Fn(&str) -> bool,
    ) -> bool {
        match &self.0 {
            Some(named) if file == ROOT && touched == Touched::Changed => {
                named.iter().all(|one| reads.read.contains(one))
            }
            _ => reads.reached_by(file, touched, came_or_went),
        }
    }
}

/// The root's `checks.nix` as `commit` holds it, or as the working tree
/// at `root` does when there is none.
fn at(root: &str, commit: Option<&str>) -> Option<String> {
    match commit {
        Some(commit) => crate::run("git", &["-C", root, "show", &format!("{commit}:{ROOT}")]).ok(),
        // A tree whose file can't be read is one the change can't be said
        // to have moved by its list alone, so the file reaches every check.
        None => fs::read_to_string(Path::new(root).join(ROOT)).ok(),
    }
}

/// The files the list in `before` names, where `after` differs from it
/// in lines of that list alone.
fn lines_alone(before: &str, after: &str) -> Option<BTreeSet<String>> {
    let (around, named) = parted(before)?;
    let (still, _) = parted(after)?;
    (around == still).then_some(named)
}

/// The lines of `text` outside its list of folders, with the two the
/// list lies between, and the files the list names; none where it has
/// no such list or more than one, or a line of the list is anything but
/// a folder's file.
fn parted(text: &str) -> Option<(Vec<&str>, BTreeSet<String>)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut opening = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim() == OPENS);
    let (opens, _) = opening.next()?;
    if opening.next().is_some() {
        return None;
    }
    let within = lines[opens + 1..]
        .iter()
        .position(|line| line.trim() == ENDS)?;
    let ends = opens + 1 + within;
    let named = lines[opens + 1..ends]
        .iter()
        .map(|line| named(line))
        .collect::<Option<_>>()?;
    Some(([&lines[..=opens], &lines[ends..]].concat(), named))
}

/// The file a line of the list names, from the repository's root: a
/// folder's `checks.nix` by a plain path under it, and none where the
/// line is a comment, an expression or a path that climbs.
fn named(line: &str) -> Option<String> {
    let path = line.trim().strip_prefix("./")?;
    let plain = path.split('/').all(|part| {
        !part.is_empty()
            && part.chars().any(|one| one != '.')
            && part
                .chars()
                .all(|one| one.is_ascii_alphanumeric() || "-_.".contains(one))
    });
    (plain && path.ends_with("/checks.nix")).then(|| path.to_owned())
}

#[cfg(test)]
mod tests;
