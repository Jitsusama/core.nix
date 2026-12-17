//! What a yes stands by past a move of main, read from names: the
//! paths each side moved, and the paths either took away
//! (`apart.rs`).

use std::cell::RefCell;
use std::path::Path;

use crate::ready::built::FOLDER;
use crate::ready::writers::lent::of_the_gate;
use crate::ready::{Side, gone_in, names_gone, text_at};

/// The harness's folder: a head of it is weighed again where main's
/// move met its gate, beyond the paths it moves.
pub(super) const GATED: &str = "harness/";

/// The crate's folder: a head of it is weighed again where main
/// moved a lock under it ([`locks`]) or a file its gate is made of.
pub(super) const CRATE: &str = "mycelium/";

/// The files at the top that each check's derivation is read from,
/// and the lists of modules the flake reads, held as they were when
/// they were its lines: any head is weighed again where main moved one.
const FLAKE: [&str; 5] = {
    let [darwin, home, nixos] = crate::apart::MODULE_LISTS;
    ["flake.nix", "flake.lock", darwin, home, nixos]
};

/// The names of the files a crate is built from, in its folder.
const BUILT_FROM: [&str; 2] = ["Cargo.toml", "Cargo.lock"];

/// The pages that are rules a size's ceiling judges: two heads that
/// each fit under it can cross it together.
const RULES: [&str; 2] = ["AGENTS.md", "SKILL.md"];

/// Whether one of `files` lies under `folder`.
pub(super) fn under(files: &[String], folder: &str) -> bool {
    files.iter().any(|file| file.starts_with(folder))
}

/// Whether `file` is a lock the crate is built from: one named
/// `Cargo.lock` at the top or under the crate's folder.
fn locks(file: &str) -> bool {
    file == "Cargo.lock" || (file.starts_with(CRATE) && file.ends_with("/Cargo.lock"))
}

/// Whether `file` is what a path of `head` is built from: a crate's
/// `Cargo.toml` or `Cargo.lock` in a folder above it, the top among
/// them. A head of any crate's would else stand past a main that
/// replaced that crate's own lock, and land built from one its
/// checks never met. A crate the head's reads by a path is not
/// asked after: that reach is given up with the rest.
fn builds(file: &str, head: &[String]) -> bool {
    let folder = BUILT_FROM.iter().find_map(|name| file.strip_suffix(*name));
    folder.is_some_and(|folder| {
        let whole = folder.is_empty() || folder.ends_with('/');
        whole && head.iter().any(|own| own.starts_with(folder))
    })
}

/// Whether `file` is a page both sides may move under a yes that
/// stands, where git merges the two: its name ends in `.md`, it is
/// none of [`RULES`] and it lies outside the harness's folder,
/// where a page is a skill, a prompt or a folder's note that the
/// package's suite reads and counts. What reads the joined page is
/// the net's round after the merge, and for the crate's pages its
/// writer's landed run.
pub(super) fn page(file: &str) -> bool {
    let named = Path::new(file);
    let kind = named.extension();
    let rules = named
        .file_name()
        .is_some_and(|name| RULES.iter().any(|rule| name == *rule));
    kind.is_some_and(|kind| kind == "md") && !rules && !file.starts_with(GATED)
}

/// Whether a head that moves `head` may stand past a main that moved
/// `main`, by their names alone: the head moves a file, and main
/// moved none the head moves but a [`page`], none of this program's
/// own, neither of [`FLAKE`], no `Cargo.toml` or `Cargo.lock` a
/// file of the head's is built from, and under a head of the
/// crate's no lock under the crate's folder nor a file its gate is
/// made of. Ready's gate for the crate reads its scripts from main
/// for every head, so a yes that stood past a move of one would
/// land a head judged by a script main has since replaced; the list
/// is the one a lent gate is held to. A path taken away or renamed
/// is named among what its side moved. A head of the harness's is
/// asked after by more than names, and told what met it
/// (`left_alone`).
pub(super) fn may_stand(head: &[String], main: &[String]) -> bool {
    let of_crate = under(head, CRATE);
    let meets = |file: &String| {
        (head.contains(file) && !page(file))
            || FLAKE.contains(&file.as_str())
            || builds(file, head)
            || (of_crate && (locks(file) || of_the_gate(file)))
    };
    !head.is_empty() && !under(main, FOLDER) && !main.iter().any(meets)
}

/// The pages of `head` that `main` moved too, in main's order.
pub(super) fn pages_of_both(head: &[String], main: &[String]) -> Vec<String> {
    let both = main.iter().filter(|file| head.contains(file) && page(file));
    both.cloned().collect()
}

/// Whether a file either side moved names a path the other took
/// away or renamed, in the repository at `repo`: the head at
/// `commit` since `base`, which moved the files `head`, and origin's
/// main from `at` to `is`, which moved `main`. Git merges such a
/// pair with no conflict and lands a name of nothing, which is the
/// break `shared` in `ready/mod.rs` was written for. No file is
/// read where neither side took a path away. A path both moved
/// that one of them took away is answered the same: only a
/// [`page`] comes this far, and git follows its rename, so the
/// other's lines would land under a name the yes never said.
pub(super) fn names_a_path_gone(
    repo: &Path,
    (base, commit): (&str, &str),
    (at, is): (&str, &str),
    (head, main): (&[String], &[String]),
) -> Result<bool, String> {
    let (renamed, taken) = (gone_in(repo, base, commit)?, gone_in(repo, at, is)?);
    if renamed.is_empty() && taken.is_empty() {
        return Ok(false);
    }
    let of_both = |path: &String| head.contains(path) && main.contains(path);
    if renamed.iter().chain(&taken).any(of_both) {
        return Ok(true);
    }
    // A file a commit lacks holds nothing there. One git couldn't
    // show is no empty file: it is said, and the head weighed again.
    let unshown = RefCell::new(None);
    let shown = |rev: &str, file: &str| match text_at(repo, rev, file) {
        Ok(text) => text,
        Err(why) => {
            unshown.replace(Some(why));
            String::new()
        }
    };
    let (heads, mains) = (
        |file: &str| shown(commit, file),
        |file: &str| shown(is, file),
    );
    let (ours, theirs) = (
        Side {
            changed: head,
            gone: &renamed,
            text: &heads,
        },
        Side {
            changed: main,
            gone: &taken,
            text: &mains,
        },
    );
    let naming = names_gone(&ours, &theirs);
    unshown.take().map_or(Ok(!naming.is_empty()), Err)
}
