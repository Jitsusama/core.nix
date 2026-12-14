//! A line of the old-words list and the file it counts, moved one by
//! a head and one by main, on a head's road (`mod.rs`).
//!
//! The road reads the files both moved. A head that lowers a file's
//! line of the list while main moves that file shares neither with
//! main, and neither does a head that moves a file whose line main
//! lowers: git merges the two with no conflict and each side's
//! checks passed, though the merge may hold more old words in the
//! file than its line lets it. Only the `sources` program holds a
//! line to its file, so it is still to run on the merge's tree,
//! unless it ran on one made since main last moved the list or one
//! of those files.
//!
//! Where both moved the list this reads nothing: the list is then a
//! file of both's, and its program is asked by that (`list.rs`).

use std::collections::BTreeSet;
use std::path::Path;

use super::{JUDGED, NAMED, REMADE, list};
use crate::ready::plainly;
use crate::state::short;

/// What follows the program's ask where main moved no file of the
/// head's.
const ONLY: &str = ", and nothing more, main having moved no file of the head's; the landing \
     line says that tree's id, the main it was made with and the program's counts";

/// What follows the program's ask before the runs the head's files
/// that main moved ask.
const UNLESS: &str = "; and, unless they ran on a merge's tree made since main last moved \
     a file of the head's, ";

/// The files the list counts whose lines one of a head and main
/// changed while the other moved the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counted {
    /// Each file, from the repository's root, in the paths' order.
    pub files: Vec<String>,
    /// Whether main moved the files and the head their lines: not,
    /// where the head moved the files and main their lines.
    pub by_main: bool,
}

impl Counted {
    /// Whether `touched`, what main moved since a run, holds the
    /// list or one of the files: either moved since, the run read
    /// another line or another file than the merge holds.
    pub(super) fn moved_in(&self, touched: &BTreeSet<String>) -> bool {
        touched.contains(list::LIST) || self.files.iter().any(|file| touched.contains(file))
    }

    /// The list's program, as it is asked for these files: unless it
    /// ran since main last moved the list or one of them. Where main
    /// moved the files the list is left unsaid: a main that moves it
    /// under a head that does makes it a file of both's.
    fn asked(&self) -> String {
        let named: Vec<String> = (self.files.iter().take(NAMED))
            .map(|file| plainly(file))
            .collect();
        let more = self.files.len().saturating_sub(NAMED);
        let files = if more == 0 {
            named.join(", ")
        } else {
            format!("{} and {more} more", named.join(", "))
        };
        let one = self.files.len() == 1;
        let held = if one {
            "a line and a file"
        } else {
            "lines and files"
        };
        let since = match (self.by_main, one) {
            (true, true) => {
                format!("{files}, counted by a line of the old-words list the head changes")
            }
            (true, false) => {
                format!("{files}, counted by lines of the old-words list the head changes")
            }
            (false, true) => format!(
                "the old-words list or {files}, the file the head moves whose line of the \
                 list main changed"
            ),
            (false, false) => format!(
                "the old-words list or one of {files}, the files the head moves whose lines \
                 of the list main changed"
            ),
        };
        format!(
            "`cargo test --test sources`, unless it ran on a merge's tree made since main \
             last moved {since}, {held} that program alone holds to each other"
        )
    }
}

/// What a head no file of which main moved is told after that is
/// said, where `counted` holds files: the program to run on `tree`,
/// which git merges the two as, or that it is remade where git
/// merges them only with a conflict. Nothing where none is counted.
pub(super) fn alone(counted: Option<&Counted>, tree: Option<&str>) -> Option<String> {
    let counted = counted?;
    Some(match tree {
        Some(tree) => format!(
            "; git merges the two with no conflict as the tree {}, so a gate and a second \
             step that passed stand; still to run, on that tree, on a machine lent for \
             builds: {}{ONLY}",
            short(tree),
            counted.asked()
        ),
        None => format!("; git merges the two only with a conflict, so {REMADE}"),
    })
}

/// What is still to run where `counted` holds files, after the
/// machine it runs on is said: the list's program first and apart,
/// then `rest`, what the head's files that main moved ask.
pub(super) fn run(counted: Option<&Counted>, rest: &str) -> Option<String> {
    counted.map(|counted| format!(": {}{UNLESS}{rest}", counted.asked()))
}

/// The list's program before what the other files ask, where
/// `counted` holds files.
pub(super) fn first(counted: Option<&Counted>) -> String {
    counted.map_or_else(String::new, |counted| {
        format!("{}; and, by the others, ", counted.asked())
    })
}

/// The files whose line of the list reads otherwise at `to` than at
/// `from`, in the repository at `repo`: each path a line laid or
/// taken out opens with, a line that opens `#` being the list's own
/// words. The changes are read as a run past's terms read them, the
/// list as text whatever git takes it for.
fn lines(repo: &Path, from: &str, to: &str) -> Result<BTreeSet<String>, String> {
    let changes = super::past::lines::between(repo, from, to, Some(list::LIST))?;
    Ok(changes
        .iter()
        .flat_map(|change| change.out.iter().chain(&change.laid))
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split(' ').next().filter(|path| !path.is_empty()))
        .map(|path| format!("{JUDGED}{path}"))
        .collect())
}

/// The files the list counts that `commit`, which moves `moves`, and
/// `main`, which moved `since` from their `base`, took one half of
/// each: main the file and the head its line, where the head alone
/// moves the list, or the head the file and main its line, where
/// main alone does. None where both or neither moved the list.
pub(super) fn read(
    repo: &Path,
    (base, commit, main): (&str, &str, &str),
    moves: &[&str],
    since: &BTreeSet<String>,
) -> Result<Option<Counted>, String> {
    let (to, by_main) = match (moves.contains(&list::LIST), since.contains(list::LIST)) {
        (true, false) => (commit, true),
        (false, true) => (main, false),
        _ => return Ok(None),
    };
    let other = |file: &String| {
        if by_main {
            since.contains(file)
        } else {
            moves.contains(&file.as_str())
        }
    };
    let files: Vec<String> = lines(repo, base, to)?.into_iter().filter(other).collect();
    Ok((!files.is_empty()).then_some(Counted { files, by_main }))
}
