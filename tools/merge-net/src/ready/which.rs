//! Which of three roads a head that moves mycelium's folder is on, by
//! what main moved under it since their base: told, and never refused.
//!
//! The folder's binding (`mycelium/AGENTS.md`) lets a head keep its
//! writers' gate and its second step where main moves under it, and
//! says what is still to run by which of the head's files main moved.
//! None of them: nothing. Pages alone, `PROTOCOL.md`, a page under
//! `protocol/` or `RETRIES.md`: the three programs that read the
//! pages, and rumdl, on the merge's tree. Any other file: the
//! library's tests whole and each test program the head adds or
//! changes, on that tree. Each holds only where git merges the two
//! with no conflict and every shared file's change is the same over
//! that merge as at the head, by `git patch-id --stable`; where it
//! doesn't, the head is remade on main and gated again.
//!
//! Until 12 December 2026 a writer worked out which road it was, and
//! made each id, by hand, and `ready` said nothing of it. It says
//! which now, with the main it read and each id made both ways, so a
//! landing line can quote them.
//!
//! This judges nothing. The runs it names are the writer's, made on a
//! machine lent for builds, and `ready` reads none of them; a head
//! told it is remade is refused by nothing here, only by the gate it
//! owes at its new head. A head that holds a merge of main's is read
//! from its base with main as any other is, and nothing more is known
//! of it here.

use std::collections::BTreeSet;
use std::path::Path;

use crate::state::short;

/// The folder whose heads have these roads.
const JUDGED: &str = "mycelium/";

/// How many of a head's shared files are named before the rest are
/// counted.
const NAMED: usize = 12;

/// One file of a head's that main moved too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shared {
    /// Its path from the repository's root.
    pub file: String,
    /// The id of its change from the base to the head, where git
    /// gave one.
    pub at_head: Option<String>,
    /// The id of its change from main to the merge, where git made
    /// the merge and gave one.
    pub merged: Option<String>,
}

/// What main did under a head since their base.
#[derive(Debug, Clone, Copy)]
pub struct Under<'a> {
    /// The head asked of.
    pub head: &'a str,
    /// The main it was read against.
    pub main: &'a str,
    /// Their merge base.
    pub base: &'a str,
    /// How many files under the folder the head moves.
    pub moves: usize,
    /// Those of them main moved too.
    pub shared: &'a [Shared],
    /// The tree git merges the two as, where it does with no
    /// conflict.
    pub tree: Option<&'a str>,
}

/// What is still to run where main moved pages alone.
const PAGES_RUN: &str = "`cargo test --test written --test sources --test pinned` and rumdl, main \
     having moved pages alone; the landing line says both trees' ids, both mains and that the \
     library's tests ran on the older";

/// What is still to run where main moved a file that is no page.
const CODE_RUN: &str = "the library's tests whole and every test program the head adds or \
     changes, where it touches the crate's code; the landing line says that tree's id, the main \
     it was made with and the counts, raw";

/// What a head that keeps no gate is told last.
const REMADE: &str = "the head is remade on main and gated again";

/// Whether `file` is one of the folder's pages, which three test
/// programs and rumdl read and no other code does.
fn page(file: &str) -> bool {
    file.strip_prefix(JUDGED).is_some_and(|within| {
        within == "PROTOCOL.md" || within == "RETRIES.md" || within.starts_with("protocol/")
    })
}

/// `count` files, said as a count of them.
fn files(count: usize) -> String {
    if count == 1 {
        "1 file".to_owned()
    } else {
        format!("{count} files")
    }
}

/// An id as it is said, or that git gave none.
fn shown(id: Option<&str>) -> &str {
    id.map_or("no id", short)
}

/// Each of `each`, the first [`NAMED`] of them, with how many more
/// there are.
fn listed(each: impl ExactSizeIterator<Item = String>) -> String {
    let more = each.len().saturating_sub(NAMED);
    let named = each.take(NAMED).collect::<Vec<_>>().join("; ");
    if more == 0 {
        named
    } else {
        format!("{named}; and {more} more")
    }
}

/// What a head is told of its road.
#[must_use]
pub fn told(under: &Under) -> String {
    let Under {
        shared,
        tree,
        moves,
        ..
    } = *under;
    let opens = format!(
        "mycelium's road: since {}'s base, {}, main, {}, has moved",
        short(under.head),
        short(under.base),
        short(under.main)
    );
    let all = files(moves);
    if shared.is_empty() {
        return format!(
            "{opens} none of the {all} it moves under {JUDGED}, so its gate and its second \
             step stand and nothing is run again"
        );
    }
    let moved = format!(
        "{opens} {} of the {all} it moves under {JUDGED}",
        shared.len()
    );
    let named = |file: &str| super::plainly(file);
    let Some(tree) = tree.map(short) else {
        return format!(
            "{moved} ({}); git merges the two only with a conflict, so {REMADE}",
            listed(shared.iter().map(|shared| named(&shared.file)))
        );
    };
    let apart = shared
        .iter()
        .find(|shared| shared.at_head.is_none() || shared.at_head != shared.merged);
    if let Some(apart) = apart {
        return format!(
            "{moved}; git merges the two as the tree {tree}, where {}'s change reads {} at \
             the head and {} over that merge: a file's id moved, so {REMADE}",
            named(&apart.file),
            shown(apart.at_head.as_deref()),
            shown(apart.merged.as_deref())
        );
    }
    let ids = listed(shared.iter().map(|shared| {
        format!(
            "{} {}",
            named(&shared.file),
            shown(shared.at_head.as_deref())
        )
    }));
    let run = if shared.iter().all(|shared| page(&shared.file)) {
        PAGES_RUN
    } else {
        CODE_RUN
    };
    format!(
        "{moved}; git merges the two with no conflict as the tree {tree}, and each file's \
         change reads the same over that merge as at the head ({ids}), so its gate and its \
         second step stand; still to run, on that tree, on a machine lent for builds: {run}"
    )
}

/// [`told`] of `commit`, which moves `moves` under the folder, by
/// what git says of it and `main` in the repository at `repo`: each
/// id as the folder's binding makes it, the path taken from the
/// folder. What git failed at, where it did.
fn read(repo: &Path, commit: &str, main: &str, moves: &[&str]) -> Result<String, String> {
    let git = |arguments: &[&str]| crate::git_at(repo, arguments);
    let main = git(&["rev-parse", "--verify", &format!("{main}^{{commit}}")])?;
    let base = git(&["merge-base", &main, commit])?;
    // Both names of a file main renamed are its moves: a head that
    // moves either shares it.
    let since = git(&[
        "diff",
        "--name-only",
        "--no-renames",
        &base,
        &main,
        "--",
        JUDGED,
    ])?;
    let since: BTreeSet<&str> = since.lines().collect();
    let both: Vec<&str> = moves
        .iter()
        .copied()
        .filter(|file| since.contains(file))
        .collect();
    let tree = if both.is_empty() {
        None
    } else {
        crate::earlier::merged_tree(repo, &main, commit)
    };
    let relative = format!("--relative={}", JUDGED.trim_end_matches('/'));
    let id = |from: &str, to: &str, file: &str| {
        crate::gits::patch_of(repo, (from, to), &[&relative], "--stable", &[file])
    };
    let shared: Vec<Shared> = both
        .iter()
        .map(|&file| Shared {
            file: file.to_owned(),
            at_head: id(&base, commit, file),
            merged: tree.as_deref().and_then(|tree| id(&main, tree, file)),
        })
        .collect();
    Ok(told(&Under {
        head: commit,
        main: &main,
        base: &base,
        moves: moves.len(),
        shared: &shared,
        tree: tree.as_deref(),
    }))
}

/// [`told`], of `commit`, whose change past `main` is `files`, by
/// what git says in the repository at `repo`: nothing where the head
/// moves no file of the folder. Where git couldn't be read the head
/// is told that, and its road is its writer's to read.
#[must_use]
pub fn here(repo: &Path, commit: &str, main: &str, files: &[String]) -> Option<String> {
    let moves: Vec<&str> = files
        .iter()
        .map(String::as_str)
        .filter(|file| file.starts_with(JUDGED))
        .collect();
    if moves.is_empty() {
        return None;
    }
    Some(read(repo, commit, main, &moves).unwrap_or_else(|why| {
        format!(
            "mycelium's road: which of its three {} is on wasn't read here, so that is its \
             writer's to read by mycelium/AGENTS.md: {}",
            short(commit),
            super::plainly(&why)
        )
    }))
}

#[cfg(test)]
mod tests;
