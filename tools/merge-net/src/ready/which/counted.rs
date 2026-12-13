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
//! unless it ran on one made since main last moved its half of the
//! two.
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
     one of those files, ";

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
    /// Whether `touched`, what main moved since a run, holds main's
    /// half of the two: one of the files, or the list.
    pub(super) fn moved_in(&self, touched: &BTreeSet<String>) -> bool {
        if self.by_main {
            self.files.iter().any(|file| touched.contains(file))
        } else {
            touched.contains(list::LIST)
        }
    }

    /// The list's program, as it is asked for these files: unless it
    /// ran since main last moved its half of the two.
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
        let (line, counts, held) = if self.files.len() == 1 {
            ("a line", "line that counts", "a line and a file")
        } else {
            ("lines", "lines that count", "lines and files")
        };
        let since = if self.by_main {
            format!("{files}, counted by {line} of the old-words list the head changes")
        } else {
            format!(
                "the old-words list, where it changed the {counts} {files}, which the head \
                 moves"
            )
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
/// words.
fn lines(repo: &Path, from: &str, to: &str) -> Result<BTreeSet<String>, String> {
    let only = format!(":(literal){}", list::LIST);
    let asked = [
        "diff",
        "--unified=0",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--no-renames",
        from,
        to,
        "--",
        &only,
    ];
    let changed = crate::git_at(repo, &asked)?;
    // What stands above the first change names the file, twice, in
    // lines that open as a change does.
    Ok(changed
        .lines()
        .skip_while(|line| !line.starts_with("@@"))
        .filter_map(|line| line.strip_prefix(['+', '-']))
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
