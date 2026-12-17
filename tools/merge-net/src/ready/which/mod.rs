//! Which of three roads a head that moves mycelium's folder is on, by
//! what main moved under it since their base: told, and never refused.
//!
//! The folder's binding (`mycelium/AGENTS.md`) lets a head keep its
//! writers' gate and its second step where main moves under it, and
//! says what is still to run by which of the head's files main moved.
//! None of them: nothing, but where the two moved a line of the
//! old-words list and its file between them (below). Pages alone,
//! `PROTOCOL.md`, `RETRIES.md`, a page under `protocol/` or a row's
//! file under `retries/`: the three programs that read the
//! pages, the pages' own cases and rumdl, on the merge's tree, and
//! the library's tests
//! with them where the head touches the crate's code and no earlier
//! merge's tree was run. Any other file: the library's tests whole
//! and each test program the head adds or changes, on that tree. A
//! run made on a merge's tree since main last moved one of the
//! head's files is not asked again. Each holds only where git merges the two
//! with no conflict and every shared file's change is the same over
//! that merge as at the head, by `git patch-id --stable`, read as
//! below; where it isn't, the head is remade on main and gated again.
//!
//! Git's id carries three lines around each change, so a line main
//! laid beside a head's own moves the id with no conflict, though
//! none of the head's own lines differ: a row beside its row in a
//! folder's note, a line lowered beside its line of the old-words
//! list, a function under its function. On 12 December 2026 a head
//! was remade three times for such a row, about forty minutes each,
//! and on 17 December two heads lost a whole gate, step two and
//! ready each to such a line, main taking 22 merges in 20 minutes.
//! So a file whose id moved is read again with no lines around its
//! change (`--unified=0`), where it is Rust under the crate's `src`
//! or `tests`, the old-words list or prose (`kinds.rs`). The same
//! both ways then, the head's own lines stand over the merge as at
//! the head:
//! it keeps its gate and its second step, no owner's read is asked,
//! and it is told both ids both ways for its landing line. What main
//! laid beside the change is judged by what is still to run on the
//! merge's tree, as of any file main moved, and by the terms of a
//! run main moved past (`past.rs`). An id of the file's own lines
//! that moved too, or that git gave none of, remakes the head.
//!
//! Until 17 December 2026 that reading kept a road only for a
//! folder's note main took no line out of and for the old-words
//! list: a file of Rust left the head to each of its owners' read of
//! the merge, and any other file remade it. Mycelium's lead ruled
//! the one reading that day, for Rust and for prose: whether the
//! head's own lines read a line beside them, or are read by it, is
//! what the runs on the merge's tree are for, and no id's or
//! owner's to say. No run reads prose for its sense, a page, a
//! folder's note, the folder's binding, so of prose the head is told
//! that plainly, and its landing line names the file for the lead,
//! who reads what main added to them. A file a build or a check runs
//! and no run reads once the two are joined, a manifest, a script,
//! the folder's Nix, a bench, is still remade by a moved id: two
//! edits a line apart can break a build that nothing then runs.
//!
//! The first id is what holds such a file to the remake, so its
//! three lines are asked of git by their count: an asker whose
//! `diff.context` is 0 had every file's first id made of its own
//! lines alone, and a manifest kept. The merge is the plain one the
//! host makes, too, whatever the asker's tree says of how a file
//! merges: one that marks files `merge=union` had both sides' lines
//! of a conflict laid one after the other and read as none.
//!
//! A script of the second step holds one sentence of the folder's
//! binding to the tree, so where main moved the binding that script
//! is still to run on the merge's tree, with what the others ask.
//!
//! A folder's note, a `README.md` under the folder's `src` or
//! `tests`, that no Rust under `mycelium/` takes in for the compiler
//! can move no test's result. Where main moved notes alone of the
//! head's files, what is still to run is rumdl and `nix/tree.sh` on
//! the merge's tree and nothing more; where it moved a note and
//! another file, the other file says the runs as above, and those
//! two with them. Rust is read to take a note in where a file holds
//! both an `include` macro and the name `README.md`: more files than
//! take one in, and one that spells the name in parts, or reads a
//! note as it runs, unseen. A note beside such Rust asks the
//! library's tests outright, whatever else the head touches, and
//! is never read by its own lines: the compiler reads it, and no
//! run the road asks reads what it makes of two joined edits.
//! Where the search couldn't be made, the road isn't read. The
//! head that lays the first such file
//! is told so with its road, the day it asks, and not only a later
//! head whose note asks more.
//!
//! The old-words list, a line a file that each names head lowers
//! lines of, asks the program that holds it to its files
//! (`list.rs`). So do a line of it and the file it counts that the
//! head and main moved between them, one each, where no file is
//! both's (`counted.rs`).
//!
//! Until 12 December 2026 a writer worked out which road it was, and
//! made each id, by hand, and `ready` said nothing of it. It says
//! which now, with the main it read and each id made both ways, so a
//! landing line can quote them.
//!
//! This judges nothing. The runs it names are the writer's, made on a
//! machine lent for builds, and `ready` reads none of them, nor the
//! gate it says stands: what it says of a gate is of one that passed.
//! A head told it is remade is refused by nothing here, only by the
//! gate it owes at its new head. A head that holds a merge of main's
//! is read from its base with main as any other is, and nothing more
//! is known of it here.
//!
//! A git that couldn't make the merge, or gave no id for a file's
//! change at the head, is no conflict and no moved id: the head is
//! told its road wasn't read, and that it is its writer's to read.
//!
//! Whether a run made on a merge's tree still stands once main has
//! moved past the main it was made with is told beside the road
//! (`past.rs`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::state::short;

mod counted;
mod kinds;
mod list;
mod taker;

pub use counted::Counted;
use kinds::{BINDING, by_own_lines, prose};
pub(in crate::ready) use kinds::{note, page};

#[cfg(test)]
use taker::taking_by;
use taker::{lays_a_taker, rust_taking_a_note};

/// The folder whose heads have these roads.
const JUDGED: &str = "mycelium/";

/// How many of a head's shared files are named before the rest are
/// counted.
const NAMED: usize = 12;

/// The shape of the diff an id is read from: the binding's own, the
/// path taken from the folder, and nothing of the asker's colour,
/// external diff or `textconv`, nor the lines its
/// `diff.interHunkContext` would lay between two changes, which a
/// git set to none of them leaves out too. The three lines around
/// a change are asked for by their count, which a git left to
/// itself lays and an asker's `diff.context` would change: they
/// are what moves the id of a file never read by its own lines.
const ID_SHAPE: [&str; 6] = [
    "--relative=mycelium",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--inter-hunk-context=0",
    "--unified=3",
];

/// [`ID_SHAPE`] with no line around a change: a file read by its
/// own lines alone.
const ALONE_SHAPE: [&str; 6] = [
    "--relative=mycelium",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--inter-hunk-context=0",
    "--unified=0",
];

/// The name of a folder's note.
const NOTE: &str = "README.md";

/// The ids of a file's change made with no line around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Own {
    /// From the base to the head, where git gave one.
    pub at_head: Option<String>,
    /// From main to the merge, where git gave one.
    pub merged: Option<String>,
}

impl Own {
    /// Whether git gave both and they are one id.
    fn same(&self) -> bool {
        self.at_head.is_some() && self.at_head == self.merged
    }
}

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
    /// Whether it is a folder's note that no Rust was read to take in
    /// for the compiler, where git made the merge.
    pub note: bool,
    /// Whether it is the old-words list, where git made the merge.
    pub list: bool,
    /// The ids of its own lines alone, where its id moved over a
    /// merge git made.
    pub own: Option<Own>,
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
    /// The files the old-words list counts that the head and main
    /// took one half of each, the file or its line, where any: none
    /// where the list is among `shared`, whose program that asks.
    pub counted: Option<&'a Counted>,
    /// The tree git merges the two as, where it does with no
    /// conflict.
    pub tree: Option<&'a str>,
}

/// What is still to run where main moved pages alone: each reader
/// of a page that `mycelium/AGENTS.md` names for that run, where a
/// case of the crate's holds the names to what its tree shows.
const PAGES_RUN: &str = "`cargo test --test written --test mission_written --test idle_written`, \
     `bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` from mycelium/ in the \
     crate's shell and rumdl, main having moved pages alone, and with them, where the head \
     touches the crate's code and no earlier merge's tree was run, the library's tests whole \
     and every test program the head adds or changes; the landing line says that tree's id \
     and the main it was made with, and, where an earlier merge's tree was run, that tree's \
     id, its main and that the library's tests ran on it";

/// What is still to run where main moved a file that is no page.
const CODE_RUN: &str = "where the head touches the crate's code, the library's tests whole and \
     every test program the head adds or changes, and where it touches none, nothing; the \
     landing line says that tree's id, the main it was made with and the counts, raw";

/// What is still to run where main moved a folder's note Rust takes
/// in for the compiler: the library's tests whatever else the head
/// touches, since such a head may touch no other code.
const TAKEN_RUN: &str = "the library's tests whole, a folder's note Rust takes in for the \
     compiler being among them, and every test program the head adds or changes; the \
     landing line says that tree's id, the main it was made with and the counts, raw";

/// What is still to run first where main moved the folder's
/// binding.
const BOUND_FIRST: &str = "`bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` \
     from mycelium/ in the crate's shell, the folder's binding being among them, a \
     sentence of which that script holds to the tree; and, besides, ";

/// What is still to run where main moved folders' notes alone.
const NOTES_RUN: &str = "rumdl and `nix/tree.sh`, and nothing more, main having moved of the \
     head's files folders' notes alone, and no Rust under mycelium/ holding both an \
     `include` macro and the name `README.md`, so none is read as taken in for the \
     compiler and no test's result as moved with them; the landing line says that tree's \
     id and the main it was made with";

/// What is still to run first where main moved a folder's note and
/// another file.
const NOTE_FIRST: &str = "rumdl and `nix/tree.sh`, a folder's note being among them, whose \
     name no Rust under mycelium/ holds beside an `include` macro; and, by the others, ";

/// What is still to run last where main moved a folder's note and
/// the old-words list alone.
const NOTE_LAST: &str = "rumdl and `nix/tree.sh`, a folder's note being among them, whose \
     name no Rust under mycelium/ holds beside an `include` macro, and nothing more; the \
     landing line says that tree's id, the main it was made with and the sources \
     program's counts";

/// What a head that keeps no gate is told last.
const REMADE: &str = "the head is remade on main and gated again";

/// What a head whose every file's change reads the same over the
/// merge is told, before what is still to run.
const SAME: &str = "so a gate and a second step that passed stand; still to run, on that \
     tree, on a machine lent for builds";

/// What a head is told of its gate where only lines beside its own
/// moved an id.
const BESIDE: &str = "so a gate and a second step that passed stand and no owner's read is \
     asked, the landing line saying both ids both ways";

/// What such a head is told next where a run reads what main laid
/// beside each change, before what is still to run.
const BY_RUN: &str = "what lies beside the change is judged by what is still to run, on that \
     tree, on a machine lent for builds";

/// What it is told there where a run reads what main laid beside
/// some of its changes, and none the sense of the rest.
const BY_RUN_ELSE: &str = "what lies beside any other change is judged by what is still to \
     run, on that tree, on a machine lent for builds";

/// What it is told there where no run reads the sense of what main
/// laid beside any of them.
const STILL: &str = "still to run, on that tree, on a machine lent for builds";

/// What a head is told where a file's id moved that is never read
/// by its own lines.
const ONLY: &str = ", and only Rust under the crate's `src` or `tests`, the old-words list \
     and the folder's prose are read once more by their own lines alone";

/// What a head is told where the id moved of a folder's note Rust
/// takes in.
const TAKEN: &str = ", and a folder's note Rust takes in for the compiler is never read by \
     its own lines alone";

/// Whether `shared`, read over a merge git made, is a folder's note
/// Rust takes in for the compiler.
fn taken(shared: &Shared) -> bool {
    note(&shared.file) && !shared.note
}

/// Whether `shared` is prose no run reads for its sense, so that
/// none reads what main laid beside a head's change in it. A
/// folder's note Rust takes in is none: the compiler reads it.
fn unread(shared: &Shared) -> bool {
    prose(&shared.file) && !taken(shared)
}

/// What a head is told, before what is still to run, where only
/// lines beside its own moved an id of each of `shared` that moved:
/// of prose among them, that no run reads the sense of what main
/// laid there, since no run could, and that its landing line names
/// the file for whoever reads main's prose. Each is named, however
/// many they are: the landing line owes each name.
fn beside(shared: &[Shared]) -> String {
    let moved = || shared.iter().filter(|shared| apart(shared));
    let plain: Vec<String> = moved()
        .filter(|shared| unread(shared))
        .map(|shared| super::plainly(&shared.file))
        .collect();
    if plain.is_empty() {
        return format!("{BESIDE}; {BY_RUN}");
    }
    let (is, named) = if plain.len() == 1 {
        ("is", "it")
    } else {
        ("are", "each")
    };
    let rest = if plain.len() == moved().count() {
        STILL
    } else {
        BY_RUN_ELSE
    };
    format!(
        "{BESIDE}; no run reads the sense of what main laid beside the change in {}, which \
         {is} prose, so the landing line names {named}; {rest}",
        plain.join("; ")
    )
}

/// [`rust_taking_a_note`], for what else holds a head to a folder's
/// note (`writers/lent.rs`).
pub(in crate::ready) fn taking_a_note(repo: &Path, tree: &str) -> Result<Option<String>, String> {
    rust_taking_a_note(repo, tree)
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
    let head = short(under.head);
    let opens = format!(
        "mycelium's road: since {}, the base of {head}, main has moved to {} and with it",
        short(under.base),
        short(under.main)
    );
    let all = files(moves);
    if shared.is_empty() {
        let none = format!("{opens} none of the {all} {head} moves under {JUDGED}");
        return counted::alone(under.counted, tree).map_or_else(
            || {
                format!(
                    "{none}, so main's moves ask nothing more of it: a gate and a second \
                     step that passed stand, and nothing is run again"
                )
            },
            |still| format!("{none}{still}"),
        );
    }
    let counted = under.counted;
    let moved = format!(
        "{opens} {} of the {all} {head} moves under {JUDGED}",
        shared.len()
    );
    let named = |file: &str| super::plainly(file);
    let Some(tree) = tree.map(short) else {
        return format!(
            "{moved} ({}); git merges the two only with a conflict, so {REMADE}",
            listed(shared.iter().map(|shared| named(&shared.file)))
        );
    };
    if let Some(remade) = remade(&moved, tree, shared) {
        return remade;
    }
    // A note asks for no test and the list for one program: what the
    // head's other files main moved ask stands, and where there is
    // none, nothing but what reads a note or the list.
    let noted = shared.iter().any(|shared| shared.note);
    let mut others = (shared.iter())
        .filter(|shared| !shared.note && !shared.list)
        .peekable();
    let rest = if others.peek().is_some() {
        let run = if others.all(|shared| page(&shared.file)) {
            PAGES_RUN
        } else if shared.iter().any(taken) {
            TAKEN_RUN
        } else {
            CODE_RUN
        };
        format!("{}{run}", first(shared))
    } else if !noted {
        String::new()
    } else if shared.iter().any(|shared| shared.list) {
        NOTE_LAST.to_owned()
    } else {
        NOTES_RUN.to_owned()
    };
    // The list's program is said first and apart: no earlier tree
    // spares its run, as one spares the others'.
    let asked = list::run(shared, &rest).or_else(|| counted::run(counted, &rest));
    let run = asked.unwrap_or_else(|| {
        format!(", unless it ran on a merge's tree made since main last moved one of them: {rest}")
    });
    let reads = if shared.iter().any(apart) {
        format!(
            "where a file's id moved and its id made with `--unified=0`, of its own lines \
             alone, is the same both ways, so main moved lines beside its change and none \
             of its own ({}), {}",
            both_ways(shared),
            beside(shared)
        )
    } else {
        let ids = listed(shared.iter().map(|shared| {
            format!(
                "{} {}",
                named(&shared.file),
                shown(shared.at_head.as_deref())
            )
        }));
        format!(
            "and each file's change reads the same over that merge as at the head ({ids}), \
             {SAME}"
        )
    };
    format!("{moved}; git merges the two with no conflict as the tree {tree}, {reads}{run}")
}

/// What is still to run before what the others of `shared` ask:
/// [`NOTE_FIRST`] where a folder's note is among them, and
/// [`BOUND_FIRST`] where the folder's binding is.
fn first(shared: &[Shared]) -> String {
    let noted = shared.iter().any(|shared| shared.note);
    let bound = shared.iter().any(|shared| shared.file == BINDING);
    [(noted, NOTE_FIRST), (bound, BOUND_FIRST)]
        .into_iter()
        .filter_map(|(among, run)| among.then_some(run))
        .collect()
}

/// Whether a shared file's id moved over the merge.
fn apart(shared: &Shared) -> bool {
    shared.at_head.is_none() || shared.at_head != shared.merged
}

/// What a head is told, after `moved`, where a shared file's change
/// doesn't stand over the merge git made as `tree`, with the ids of
/// that file's own lines where they were read, and that it is no
/// file read so where it is none, or a note Rust takes in: nothing
/// where each file's change stands.
fn remade(moved: &str, tree: &str, shared: &[Shared]) -> Option<String> {
    let held = shared.iter().find(|shared| !stands(shared))?;
    let own = match held.own.as_ref() {
        Some(own) => format!(
            " (and its id made with `--unified=0` besides, of its own lines alone, reads {} \
             at the head and {} over that merge)",
            shown(own.at_head.as_deref()),
            shown(own.merged.as_deref())
        ),
        None if taken(held) => TAKEN.to_owned(),
        None if by_own_lines(&held.file) => String::new(),
        None => ONLY.to_owned(),
    };
    Some(format!(
        "{moved}; git merges the two as the tree {tree}, where {}'s change reads {} at the \
         head and {} over that merge: a file's id moved{own}, so {REMADE}",
        super::plainly(&held.file),
        shown(held.at_head.as_deref()),
        shown(held.merged.as_deref())
    ))
}

/// Each of `shared` with its ids both ways, where the id of one
/// moved over the merge and its own lines' didn't. Those whose id
/// moved are named first and each of them, however many: a landing
/// line owes both ids of each, so only the rest end in a count.
fn both_ways(shared: &[Shared]) -> String {
    let (moved, held): (Vec<&Shared>, Vec<&Shared>) =
        shared.iter().partition(|shared| apart(shared));
    let mut said: Vec<String> = (moved.into_iter())
        .map(|shared| {
            let own = shared.own.as_ref();
            format!(
                "{} {} at the head and {} over that merge, and {} both ways by its own \
                 lines alone",
                super::plainly(&shared.file),
                shown(shared.at_head.as_deref()),
                shown(shared.merged.as_deref()),
                shown(own.and_then(|own| own.at_head.as_deref()))
            )
        })
        .collect();
    if !held.is_empty() {
        said.push(listed(held.into_iter().map(|shared| {
            let file = super::plainly(&shared.file);
            format!("{file} {} both ways", shown(shared.at_head.as_deref()))
        })));
    }
    said.join("; ")
}

/// The ids of `file`'s change with no line around it in the
/// repository at `repo`: from the base to the head, the two of
/// `head`, and from main to the merge's tree, the two of `merge`.
fn own_lines(repo: &Path, head: (&str, &str), merge: (&str, &str), file: &str) -> Own {
    let only = format!(":(literal){file}");
    let alone = |(from, to): (&str, &str)| {
        crate::gits::patch_of(repo, (from, to), &ALONE_SHAPE, "--stable", &[&only])
    };
    Own {
        at_head: alone(head),
        merged: alone(merge),
    }
}

/// The tree git merges `commit` into `main` as in the repository at
/// `repo`: none where the two conflict, which git says by leaving
/// with 1 having named the tree it made with the conflicts in it.
/// What git said where it couldn't make the merge at all, which is
/// no conflict: it leaves with 1 for a name that is no commit too,
/// and names no tree then.
///
/// The merge is the plain one the host makes, whatever the tree or
/// its asker says of how a file merges (`earlier/under.rs`): git
/// reads its attributes from a tree with no file in it, and the
/// asker's own default and own list of them aren't heeded. A
/// `.gitattributes` marking files `merge=union` had both sides'
/// lines of a conflict laid one after the other, and the head told
/// that git merges the two with none. What a repository's own
/// `info/attributes` says is still heeded, which no head can write.
pub(super) fn merge_of(repo: &Path, main: &str, commit: &str) -> Result<Option<String>, String> {
    let asked = ["merge-tree", "--write-tree", main, commit];
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let empty = crate::git_at(repo, &["hash-object", "-t", "tree", "/dev/null"])?;
    let ran = crate::gits::git()
        .args(["-c", "merge.default=text", "-c", "core.attributesFile="])
        .arg("-C")
        .arg(repo)
        .arg(format!("--attr-source={empty}"))
        .args(asked)
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    let said = String::from_utf8_lossy(&ran.stdout);
    match (ran.status.code(), said.lines().next()) {
        (Some(0), Some(tree)) if !tree.is_empty() => Ok(Some(tree.to_owned())),
        (Some(1), Some(tree)) if !tree.is_empty() => Ok(None),
        _ => Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
}

/// What git says of a head and the main it was read against.
pub(super) struct Meeting {
    /// The repository's top, or where it was asked, having none.
    pub repo: PathBuf,
    /// The main, by its whole name.
    pub main: String,
    /// Their merge base.
    pub base: String,
    /// The tree git merges the two as, where main moved a file of
    /// the head's, or [`Meeting::counted`] holds files, and the two
    /// merge with no conflict.
    pub tree: Option<String>,
    /// The head's files main moved too, each with its ids.
    pub shared: Vec<Shared>,
    /// The files the old-words list counts that the head and main
    /// took one half of each, where any.
    pub counted: Option<Counted>,
}

/// Whether a shared file's change stands over the merge as at the
/// head: by its id, or, where that moved, by the id of its own
/// lines alone. An id git gave none of, at the head or over the
/// merge, is no line moved beside the change, whatever the file's
/// own lines read.
pub(super) fn stands(shared: &Shared) -> bool {
    let both = shared.at_head.is_some() && shared.merged.is_some();
    !apart(shared) || (both && shared.own.as_ref().is_some_and(Own::same))
}

/// Whether a folder's note is one no Rust takes in for the compiler,
/// by what the search for such Rust `found`: what it failed at,
/// where it did. Read either way on a search never made, a note
/// would be told runs it may not ask: a head of notes alone, read
/// as taken in, is asked nothing.
fn untaken(found: &Result<Option<String>, String>) -> Result<bool, String> {
    match found {
        Ok(taker) => Ok(taker.is_none()),
        Err(why) => Err(format!(
            "whether Rust takes a folder's note in wasn't read: {why}"
        )),
    }
}

/// Where `commit`, which moves `moves` under the folder, meets `main`
/// in the repository at `repo`: each id as the folder's binding makes
/// it, the path taken from the folder. What git failed at, where it
/// did.
pub(super) fn meet(
    repo: &Path,
    commit: &str,
    main: &str,
    moves: &[&str],
) -> Result<Meeting, String> {
    // Git reads a path from the folder it runs in, and the folder's
    // writers ask from inside it: there each id's diff would name no
    // file. A repository with no checkout has no folder to be below.
    let top = crate::git_at(repo, &["rev-parse", "--show-toplevel"]).ok();
    let repo = top.as_deref().map_or(repo, Path::new);
    let git = |arguments: &[&str]| crate::git_at(repo, arguments);
    let main = git(&["rev-parse", "--verify", &format!("{main}^{{commit}}")])?;
    let base = git(&["merge-base", &main, commit])?;
    // Both names of a file main renamed are its moves: a head that
    // moves either shares it. They're read as the head's own are, as
    // the tree has them and with no path asked, so a name git would
    // quote, or an ask below the top, shares what it shares.
    let since: BTreeSet<String> = crate::touched_in(repo, &base, &main)?.into_iter().collect();
    let both: Vec<&str> = moves
        .iter()
        .copied()
        .filter(|&file| since.contains(file))
        .collect();
    let counted = counted::read(repo, (&base, commit, &main), moves, &since)?;
    let tree = if both.is_empty() && counted.is_none() {
        None
    } else {
        merge_of(repo, &main, commit)?
    };
    let id = |from: &str, to: &str, file: &str| {
        let only = format!(":(literal){file}");
        crate::gits::patch_of(repo, (from, to), &ID_SHAPE, "--stable", &[&only])
    };
    // Whether Rust takes a note in is asked once, and only where
    // main moved a note of the head's: most heads share none with
    // main.
    let mut taken_in = None;
    let mut shared = Vec::with_capacity(both.len());
    for &file in &both {
        // The head moves the file, so its change there has an id: none
        // is a diff git couldn't make, which is no moved id.
        let at_head = id(&base, commit, file).ok_or_else(|| {
            format!(
                "git gave no id for the change {} makes to {file}",
                short(commit)
            )
        })?;
        let merged = tree.as_deref().and_then(|tree| id(&main, tree, file));
        let mut read = Shared {
            file: file.to_owned(),
            at_head: Some(at_head),
            merged,
            note: false,
            list: false,
            own: None,
        };
        if let Some(tree) = tree.as_deref() {
            if note(file) {
                let found = taken_in.get_or_insert_with(|| rust_taking_a_note(repo, tree));
                read.note = untaken(found)?;
            }
            read.list = list::is(file);
            if apart(&read) && by_own_lines(file) && !taken(&read) {
                read.own = Some(own_lines(repo, (&base, commit), (&main, tree), file));
            }
        }
        shared.push(read);
    }
    Ok(Meeting {
        repo: repo.to_owned(),
        main,
        base,
        tree,
        shared,
        counted,
    })
}

/// [`told`] of `commit`, which moves `moves` under the folder, by
/// what git says of it and `main` in the repository at `repo`. What
/// git failed at, where it did.
fn read(repo: &Path, commit: &str, main: &str, moves: &[&str]) -> Result<String, String> {
    let met = meet(repo, commit, main, moves)?;
    let road = told(&Under {
        head: commit,
        main: &met.main,
        base: &met.base,
        moves: moves.len(),
        shared: &met.shared,
        counted: met.counted.as_ref(),
        tree: met.tree.as_deref(),
    });
    Ok(match lays_a_taker(&met.repo, &met.base, commit, moves) {
        Some(besides) => format!("{road}; and {besides}"),
        None => road,
    })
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

pub mod past;

#[cfg(test)]
mod beside_tests;
#[cfg(test)]
mod counted_tests;
#[cfg(test)]
mod list_tests;
#[cfg(test)]
mod own_tests;
#[cfg(test)]
mod tests;
