//! Which of three roads a head that moves mycelium's folder is on, by
//! what main moved under it since their base: told, and never refused.
//!
//! The folder's binding (`mycelium/AGENTS.md`) lets a head keep its
//! writers' gate and its second step where main moves under it, and
//! says what is still to run by which of the head's files main moved.
//! None of them: nothing. Pages alone, `PROTOCOL.md`, a page under
//! `protocol/` or `RETRIES.md`: the two programs that read the
//! pages, the pages' own cases and rumdl, on the merge's tree, and
//! the library's tests
//! with them where the head touches the crate's code and no earlier
//! merge's tree was run. Any other file: the library's tests whole
//! and each test program the head adds or changes, on that tree. A
//! run made on a merge's tree since main last moved one of the
//! head's files is not asked again. Each holds only where git merges the two
//! with no conflict and every shared file's change is the same over
//! that merge as at the head, by `git patch-id --stable`; where it
//! doesn't, the head is remade on main and gated again.
//!
//! A folder's note, a `README.md` under the folder's `src` or `tests`,
//! holds a row a file, so two heads that each add a file lay rows a
//! few lines apart in it. Git's id carries three lines around each
//! change, so a row main laid beside a head's own moved the id with
//! no conflict, and on 12 December 2026 a head was remade three times
//! for it, about forty minutes each. Where such a note's id moves,
//! it is read again with no lines around the change: the same then,
//! the head's own lines stand over the merge as at the head, and it
//! keeps its road. That is tried only where main took no line out of
//! the note and no Rust under `mycelium/` takes a note in for the
//! compiler, read as a file that holds both an `include` macro and
//! the name `README.md`: more files than take one in, and one that
//! spells the name in parts, or reads a note as it runs, unseen. A
//! note held back so, or by a read git couldn't make, keeps the id
//! it had and the head is told which of them held it, so a remade
//! head can see what to move.
//!
//! A file of Rust whose id moved is read with no lines around its
//! change too, and the head told both ids both ways. The same then,
//! only a line beside the change moved, and whether the change reads
//! that line is no id's to say: the head is told it keeps its gate
//! only where each owner of the file reads the merge and says yes
//! again, and is remade otherwise.
//!
//! One file of Rust that comes to hold an `include` macro beside a
//! note's name holds every note to the id made with lines around
//! it. The head that lays the first such file is told so with its
//! road, the day it asks, and not only a later head in a remade line.
//!
//! A note no Rust takes in can move no test's result, whichever way
//! its id was read. Where main moved notes alone of the head's files,
//! what is still to run is rumdl and `nix/tree.sh` on the merge's
//! tree and nothing more; where it moved a note and another file,
//! the other file says the runs as above, and those two with them.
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
use std::process::Command;

use crate::state::short;

/// The folder whose heads have these roads.
const JUDGED: &str = "mycelium/";

/// How many of a head's shared files are named before the rest are
/// counted.
const NAMED: usize = 12;

/// The shape of the diff an id is read from: the binding's own, the
/// path taken from the folder, and nothing of the asker's colour,
/// external diff or `textconv`, nor the lines its
/// `diff.interHunkContext` would lay between two changes, which a
/// git set to none of them leaves out too.
const ID_SHAPE: [&str; 5] = [
    "--relative=mycelium",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--inter-hunk-context=0",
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
    /// Whether both ids are of its own lines alone, none around them:
    /// such a note whose id with lines around it moved.
    pub alone: bool,
    /// Why a folder's note whose id moved keeps the id made with the
    /// lines around its change.
    pub around: Option<String>,
    /// The ids of its own lines alone, where it is a file of Rust
    /// whose id moved over a merge git made.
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
    /// The tree git merges the two as, where it does with no
    /// conflict.
    pub tree: Option<&'a str>,
}

/// What is still to run where main moved pages alone: each reader
/// of a page that `mycelium/AGENTS.md` names for that run, where a
/// case of the crate's holds the names to what its tree shows.
const PAGES_RUN: &str = "`cargo test --test written --test mission_written`, \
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

/// What is said of a note read by its own lines alone.
const ALONE: &str = ", a folder's note's id made with `--unified=0` besides, of its own lines \
     alone, where main laid lines beside them and took none out of it";

/// What a head that keeps no gate is told last.
const REMADE: &str = "the head is remade on main and gated again";

/// What a head is told where only lines beside its own moved an id.
const OWNERS: &str = "a gate and a second step that passed stand only where each owner of \
     such a file has read what that merge changes in it and says yes again by that tree, \
     the writer's own read where the file is its own, and the line that moved beside the \
     change is none its own lines read or are read by, as a condition, a signature, a \
     `match`'s head or a type they name is; a doubt is a remake, and otherwise the head is \
     remade on main and gated again. Where they stand, still to run on that tree, on a \
     machine lent for builds: ";

/// What is still to run where a head's owners' read lets its gate
/// stand, after the two a folder's note asks where one is among
/// the files main moved.
const OWNERS_RUN: &str = "the library's tests whole and every test program the head adds or \
     changes; the landing line quotes the line that moved and says each id both ways";

/// Whether `file` is one of the folder's pages, which the two test
/// programs and the script [`PAGES_RUN`] names read, and rumdl, and
/// which no Rust under the folder's `src` takes in.
fn page(file: &str) -> bool {
    file.strip_prefix(JUDGED).is_some_and(|within| {
        within == "PROTOCOL.md" || within == "RETRIES.md" || within.starts_with("protocol/")
    })
}

/// Whether `file` is a file of the folder's Rust, which alone is
/// read by its own lines where its id moved and it is no note.
fn rust(file: &str) -> bool {
    file.starts_with(JUDGED) && Path::new(file).extension().is_some_and(|kind| kind == "rs")
}

/// Whether `file` is a folder's note: a `README.md` under the
/// folder's `src` or `tests`, which says what its folder holds.
fn note(file: &str) -> bool {
    file.strip_prefix(JUDGED).is_some_and(|within| {
        (within.starts_with("src/") || within.starts_with("tests/"))
            && within.rsplit('/').next() == Some(NOTE)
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
    let head = short(under.head);
    let opens = format!(
        "mycelium's road: since {}, the base of {head}, main has moved to {} and with it",
        short(under.base),
        short(under.main)
    );
    let all = files(moves);
    if shared.is_empty() {
        return format!(
            "{opens} none of the {all} {head} moves under {JUDGED}, so main's moves ask \
             nothing more of it: a gate and a second step that passed stand, and nothing is \
             run again"
        );
    }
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
    if let Some(apart) = moved_id(&moved, tree, shared) {
        return apart;
    }
    let ids = listed(shared.iter().map(|shared| {
        format!(
            "{} {}{}",
            named(&shared.file),
            shown(shared.at_head.as_deref()),
            if shared.alone {
                ", by its own lines alone"
            } else {
                ""
            }
        )
    }));
    let alone = if shared.iter().any(|shared| shared.alone) {
        ALONE
    } else {
        ""
    };
    // A note asks for no test: what the head's other files main
    // moved ask stands, and where there is none, nothing but the two
    // that read a note.
    let mut others = shared.iter().filter(|shared| !shared.note).peekable();
    let (noted, run) = if others.peek().is_none() {
        ("", NOTES_RUN)
    } else {
        let run = if others.all(|shared| page(&shared.file)) {
            PAGES_RUN
        } else {
            CODE_RUN
        };
        let noted = if shared.iter().any(|shared| shared.note) {
            NOTE_FIRST
        } else {
            ""
        };
        (noted, run)
    };
    format!(
        "{moved}; git merges the two with no conflict as the tree {tree}, and each file's \
         change reads the same over that merge as at the head ({ids}){alone}, so a gate \
         and a second step that passed stand; still to run, on that tree, on a machine lent \
         for builds, unless it ran on a merge's tree made since main last moved one of \
         them: {noted}{run}"
    )
}

/// Whether a shared file's id moved over the merge.
fn apart(shared: &Shared) -> bool {
    shared.at_head.is_none() || shared.at_head != shared.merged
}

/// What a head is told, after `moved`, where a shared file's id
/// moved over the merge git made as `tree`: nothing where none did.
/// A file of Rust whose own lines' id is the same both ways leaves
/// the head to its owners' read; any other remakes it.
fn moved_id(moved: &str, tree: &str, shared: &[Shared]) -> Option<String> {
    let named = |file: &str| super::plainly(file);
    // An id git gave none of over the merge is no line moved beside
    // the change, whatever the file's own lines read.
    let own_held = |shared: &&Shared| {
        apart(shared) && shared.merged.is_some() && shared.own.as_ref().is_some_and(Own::same)
    };
    let held = shared
        .iter()
        .find(|shared| apart(shared) && !own_held(shared));
    if let Some(held) = held {
        let why = match (&held.around, &held.own) {
            (Some(why), _) => format!(
                " (a folder's note, read with the lines around its change since {})",
                super::plainly(why)
            ),
            (None, Some(own)) => format!(
                " (and its id made with `--unified=0` besides, of its own lines alone, reads \
                 {} at the head and {} over that merge)",
                shown(own.at_head.as_deref()),
                shown(own.merged.as_deref())
            ),
            (None, None) => String::new(),
        };
        return Some(format!(
            "{moved}; git merges the two as the tree {tree}, where {}'s change reads {} at \
             the head and {} over that merge: a file's id moved{why}, so {REMADE}",
            named(&held.file),
            shown(held.at_head.as_deref()),
            shown(held.merged.as_deref())
        ));
    }
    shared.iter().find(own_held)?;
    // Those whose id moved are named first, so the count that ends a
    // long list never holds a file its owners must read.
    let mut moved_first: Vec<&Shared> = shared.iter().collect();
    moved_first.sort_by_key(|shared| !apart(shared));
    let ids = listed(moved_first.into_iter().map(|shared| {
        let at_head = shown(shared.at_head.as_deref());
        match shared.own.as_ref().filter(|_| apart(shared)) {
            Some(own) => format!(
                "{} {at_head} at the head and {} over that merge, and {} both ways by its \
                 own lines alone",
                named(&shared.file),
                shown(shared.merged.as_deref()),
                shown(own.at_head.as_deref())
            ),
            None => format!(
                "{} {at_head} both ways{}",
                named(&shared.file),
                if shared.alone {
                    ", by its own lines alone"
                } else {
                    ""
                }
            ),
        }
    }));
    // A note among them asks its two runs here as it does of a head
    // whose gate stands with no owner's read.
    let noted = if shared.iter().any(|shared| shared.note) {
        NOTE_FIRST
    } else {
        ""
    };
    Some(format!(
        "{moved}; git merges the two with no conflict as the tree {tree}, where a Rust \
         file's id moved and its id made with `--unified=0`, of its own lines alone, is the \
         same both ways, so lines beside its change moved and none of its own ({ids}): \
         {OWNERS}{noted}{OWNERS_RUN}"
    ))
}

/// The first Rust file under the folder in `tree`, in the repository
/// at `repo`, read to take a folder's note in for the compiler: one
/// that holds both an `include` macro and the note's name, which
/// reads more files so than take one in, and sees none that spells
/// the name in parts. What git said where it couldn't search or read
/// a file.
fn rust_taking_a_note(repo: &Path, tree: &str) -> Result<Option<String>, String> {
    taking_by(crate::gits::git(), repo, tree)
}

/// [`rust_taking_a_note`], asked of `git`.
///
/// The words are searched for as they are written, with no colour,
/// and the files named by a pattern that says its own kind, which
/// [`crate::gits::git`] has git heed, so neither the asker's
/// `grep.patternType` or colour nor a word in its shell on how git
/// reads a path changes what is found.
fn taking_by(mut git: Command, repo: &Path, tree: &str) -> Result<Option<String>, String> {
    let asked = [
        "grep",
        "--no-color",
        "-z",
        "-l",
        "-F",
        "-e",
        "include_str!",
        "-e",
        "include_bytes!",
        "-e",
        "include!",
        tree,
        "--",
        ":(glob)mycelium/**/*.rs",
    ];
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let ran = git
        .arg("-C")
        .arg(repo)
        .args(asked)
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    // Git's grep leaves with 1 where no file holds a word of them,
    // and says nothing: any other end is a search it couldn't make.
    match ran.status.code() {
        Some(0) => {}
        Some(1) if ran.stderr.is_empty() => return Ok(None),
        _ => return Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
    let found = String::from_utf8_lossy(&ran.stdout);
    let within = format!("{tree}:");
    for named in found.split('\0').filter(|named| !named.is_empty()) {
        let file = named.strip_prefix(&within).unwrap_or(named);
        let text = crate::said_at(repo, &["cat-file", "blob", &format!("{tree}:{file}")])?;
        if text.contains(NOTE) {
            return Ok(Some(file.to_owned()));
        }
    }
    Ok(None)
}

/// What `commit`, cut at `base` and moving `moves`, is told besides
/// where it lays the first Rust under the folder read to take a
/// folder's note in, since from its merge no note keeps its road by
/// its own lines: nothing where it moves no Rust there, lays none
/// such, or its base held one already.
fn lays_a_taker(repo: &Path, base: &str, commit: &str, moves: &[&str]) -> Option<String> {
    if !moves.iter().copied().any(rust) {
        return None;
    }
    let laid = rust_taking_a_note(repo, commit).and_then(|at_head| match at_head {
        Some(file) => Ok(rust_taking_a_note(repo, base)?.is_none().then_some(file)),
        None => Ok(None),
    });
    let head = short(commit);
    match laid {
        Ok(None) => None,
        Ok(Some(file)) => Some(format!(
            "{}, as {head} has it, holds both an `include` macro and the name `{NOTE}`, \
             which no Rust under {JUDGED} did at its base: once it is main, no folder's \
             note is read by its own lines alone, and a head whose note main laid a row \
             beside is remade; a file that takes no note in keeps the name `{NOTE}` out of \
             it, and one that does is said to mycelium's lead before it lands",
            super::plainly(&file)
        )),
        Err(why) => Some(format!(
            "whether {head} lays Rust read to take a folder's note in wasn't read: {}",
            super::plainly(&why)
        )),
    }
}

/// Where a head and main meet, as [`read`] found it.
struct Met<'a> {
    /// The repository's top.
    repo: &'a Path,
    /// The head.
    commit: &'a str,
    /// The main it was read against.
    main: &'a str,
    /// Their merge base.
    base: &'a str,
    /// The tree git merges the two as.
    tree: &'a str,
}

/// Reads `read`, a folder's note main moved too, as one: whether any
/// Rust was read to take a note in, by `taken`, and, where its id
/// moved, its id by its own lines alone or why it keeps the one it
/// has. A read git couldn't make keeps the id too, and is said.
fn as_note(met: &Met, taken: &Result<Option<String>, String>, read: &mut Shared) {
    read.note = matches!(taken, Ok(None));
    if read.merged == read.at_head {
        return;
    }
    let taken_out = main_took_a_line(met.repo, met.base, met.main, &read.file);
    let around = match (taken, taken_out) {
        (Err(why), _) => format!("whether Rust takes a note in wasn't read: {why}"),
        (Ok(Some(rust)), _) => {
            format!("{rust} holds both an `include` macro and the name `{NOTE}`")
        }
        (_, Err(why)) => format!("what main took out of it wasn't read: {why}"),
        (_, Ok(true)) => "main took a line out of it".to_owned(),
        (Ok(None), Ok(false)) => {
            let own = own_lines(met, &read.file);
            if own.same() {
                read.at_head.clone_from(&own.at_head);
                read.merged = own.merged;
                read.alone = true;
                return;
            }
            if own.at_head.is_none() {
                "git gave no id for its own lines at the head".to_owned()
            } else {
                "its own lines read apart over that merge too".to_owned()
            }
        }
    };
    read.around = Some(around);
}

/// The ids of `file`'s change with no line around it, at the head
/// and over the merge `met` holds.
fn own_lines(met: &Met, file: &str) -> Own {
    let only = format!(":(literal){file}");
    let alone = |from: &str, to: &str| {
        crate::gits::patch_of(met.repo, (from, to), &ALONE_SHAPE, "--stable", &[&only])
    };
    Own {
        at_head: alone(met.base, met.commit),
        merged: alone(met.main, met.tree),
    }
}

/// Whether main took a line out of `file` between `base` and `main`
/// in the repository at `repo`, by git's count of them: a count git
/// gave none of, as of a file it reads as no text, is a line taken.
fn main_took_a_line(repo: &Path, base: &str, main: &str, file: &str) -> Result<bool, String> {
    let only = format!(":(literal){file}");
    let counted = crate::git_at(
        repo,
        &["diff", "--numstat", "--no-renames", base, main, "--", &only],
    )?;
    Ok(counted.split('\t').nth(1) != Some("0"))
}

/// The tree git merges `commit` into `main` as in the repository at
/// `repo`: none where the two conflict, which git says by leaving
/// with 1 having named the tree it made with the conflicts in it.
/// What git said where it couldn't make the merge at all, which is
/// no conflict: it leaves with 1 for a name that is no commit too,
/// and names no tree then.
pub(super) fn merge_of(repo: &Path, main: &str, commit: &str) -> Result<Option<String>, String> {
    let asked = ["merge-tree", "--write-tree", main, commit];
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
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
    /// the head's and the two merge with no conflict.
    pub tree: Option<String>,
    /// The head's files main moved too, each with its ids.
    pub shared: Vec<Shared>,
}

/// Whether a shared file's change stands over the merge as at the
/// head: by its id, or, for a file of Rust whose id moved, by the id
/// of its own lines alone.
pub(super) fn stands(shared: &Shared) -> bool {
    !apart(shared) || (shared.merged.is_some() && shared.own.as_ref().is_some_and(Own::same))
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
    let tree = if both.is_empty() {
        None
    } else {
        merge_of(repo, &main, commit)?
    };
    let id = |from: &str, to: &str, file: &str| {
        let only = format!(":(literal){file}");
        crate::gits::patch_of(repo, (from, to), &ID_SHAPE, "--stable", &[&only])
    };
    // Asked once, and only where main moved a note of the head's:
    // most heads share none with main.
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
            alone: false,
            around: None,
            own: None,
        };
        if let Some(tree) = tree.as_deref() {
            let met = Met {
                repo,
                commit,
                main: &main,
                base: &base,
                tree,
            };
            if note(file) {
                let taken = taken_in.get_or_insert_with(|| rust_taking_a_note(repo, tree));
                as_note(&met, taken, &mut read);
            } else if rust(file) && apart(&read) {
                read.own = Some(own_lines(&met, file));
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
mod list_tests;
#[cfg(test)]
mod own_tests;
#[cfg(test)]
mod tests;
