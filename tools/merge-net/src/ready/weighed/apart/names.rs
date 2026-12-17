//! What a yes stands by past a move of main, read from names: the
//! paths each side moved, and the paths either took away
//! (`apart.rs`).

use std::cell::RefCell;
use std::path::Path;

use crate::apart::is_prose;
use crate::ready::built::FOLDER;
use crate::ready::writers::lent::of_the_gate;
use crate::ready::{Side, gone_in, names_gone, plainly, text_at};

/// The harness's folder: a head of it is weighed again where main's
/// move met its gate, beyond the paths it moves.
pub(super) const GATED: &str = "harness/";

/// The crate's folder: a head of it is weighed again where main
/// moved a lock under it ([`locks`]) or a file its gate is made of.
pub(super) const CRATE: &str = "mycelium/";

/// The files at the top that each check's derivation is read from,
/// and the lists of modules and the `lib` outputs the flake reads,
/// held as they were when they were its lines: any head is weighed
/// again where main moved one.
const FLAKE: [&str; 6] = {
    let [darwin, home, lib, nixos] = crate::apart::BESIDE_THE_FLAKE;
    ["flake.nix", "flake.lock", darwin, home, lib, nixos]
};

/// The names of the files a crate is built from, in its folder.
const BUILT_FROM: [&str; 2] = ["Cargo.toml", "Cargo.lock"];

/// The pages that are rules, asked without their case: the names
/// a size's ceiling is held over, which two heads that each fit
/// under it can cross together
/// (`tests/rules/every-rules-file-can-be-said-whole.py`), and a
/// skill's page, which a harness reads whole.
const RULES: [&str; 4] = ["AGENTS.md", "AGENTS.override.md", "CLAUDE.md", "SKILL.md"];

/// The folder of the notes: a page under it is one only where no
/// check reads it as data, which `is_prose` answers.
const NOTES: &str = "docs/";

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
///
/// It is asked the other way too, of a file of the head's against
/// what main moved: a head that replaces a crate's lock would else
/// stand past a main that moved that crate's source, which lands
/// built from a lock its checks never met.
fn builds(file: &str, head: &[String]) -> bool {
    let folder = BUILT_FROM.iter().find_map(|name| file.strip_suffix(*name));
    folder.is_some_and(|folder| {
        let whole = folder.is_empty() || folder.ends_with('/');
        whole && head.iter().any(|own| own.starts_with(folder))
    })
}

/// Whether a head that moves `head` moves a `Cargo.toml` or a
/// `Cargo.lock`, which its yes then says of what main moved.
pub(super) fn builder(head: &[String]) -> bool {
    let mut names = head.iter().filter_map(|file| Path::new(file).file_name());
    names.any(|name| BUILT_FROM.iter().any(|built| name == *built))
}

/// Whether `file` is by its name one of [`RULES`].
pub(in crate::ready) fn ruled(file: &str) -> bool {
    let name = Path::new(file).file_name();
    name.is_some_and(|name| RULES.iter().any(|rule| name.eq_ignore_ascii_case(rule)))
}

/// Whether `file` is by its name a page both sides may move under
/// a yes that stands, where git merges the two: its name ends in
/// `.md`, it is none of [`RULES`], under [`NOTES`] it is no note a
/// check reads as data, and it lies outside the harness's folder,
/// where a page is a skill, a prompt or a folder's note that the
/// package's suite reads and counts. A page in a crate is none
/// either, which the tree answers ([`in_a_crate`]). What reads the
/// joined page is the net's round after the merge.
pub(super) fn page(file: &str) -> bool {
    let kind = Path::new(file).extension();
    let data = file.starts_with(NOTES) && !is_prose(file);
    kind.is_some_and(|kind| kind == "md") && !ruled(file) && !data && !file.starts_with(GATED)
}

/// The manifest a crate would keep in each folder above `page`.
fn manifests_over(page: &str) -> impl Iterator<Item = String> {
    let folders = Path::new(page).ancestors().skip(1);
    folders.map(|folder| folder.join(BUILT_FROM[0]).to_string_lossy().into_owned())
}

/// The first of `pages` that lies in a crate in the tree `joined`
/// of the repository at `repo`, if one does: a `Cargo.toml` lies in
/// a folder above it. A crate's page is one its build may compile
/// in and its suite read and count, as `mycelium/tests/calls.md` is
/// read row by row, so two heads that each pass alone can fail
/// joined. No tree is read where no page is shared. Git names each
/// manifest it holds as the tree has it, so the page is told by the
/// one above it.
pub(super) fn in_a_crate(
    repo: &Path,
    joined: &str,
    pages: &[String],
) -> Result<Option<String>, String> {
    let over = pages.iter().flat_map(|page| manifests_over(page));
    let manifests: Vec<String> = over.collect();
    if manifests.is_empty() {
        return Ok(None);
    }
    let named = manifests.iter().map(String::as_str);
    let asked: Vec<&str> = ["ls-tree", "--full-tree", "--name-only", "-z", joined, "--"]
        .into_iter()
        .chain(named)
        .collect();
    let said = crate::said_at(repo, &asked)?;
    let held: Vec<&str> = said.split('\0').filter(|name| !name.is_empty()).collect();
    let within =
        |page: &&String| manifests_over(page).any(|manifest| held.contains(&manifest.as_str()));
    match pages.iter().find(within) {
        Some(page) => Ok(Some(page.clone())),
        None if held.is_empty() => Ok(None),
        None => Err(format!(
            "git holds a crate's manifest above a page both moved, and names it as no \
             page here lies under: {}",
            plainly(&held.join(", "))
        )),
    }
}

/// What keeps a head that moves `head` from standing past a main
/// that moved `main`, by their names alone and as the head is told
/// it, or nothing where it may stand: the head moves a file, and
/// main moved none the head moves but a [`page`], none of this
/// program's own, none of [`FLAKE`], no `Cargo.toml` or
/// `Cargo.lock` a file of the head's is built from nor a file built
/// from one the head moves, and under a head of the crate's no lock
/// under the crate's folder nor a file its gate is made of. The
/// first of main's files that stops it is the one named: until 17
/// December such a head heard only that main moved, and the stops
/// most likely on a night main moves fast, a module named in
/// `flake.nix` or a mend of this program, could be counted by
/// nobody. The two at the
/// top and the harness's install files are asked one way: a head
/// that moves one stands past a main that moved another file.
/// Ready's gate for the crate reads its scripts from main for
/// every head, so a yes that stood past a move of one would
/// land a head judged by a script main has since replaced; the list
/// is the one a lent gate is held to. A path taken away or renamed
/// is named among what its side moved. A head of the harness's is
/// asked after by more than names, and told what met it
/// (`left_alone`).
pub(super) fn stopped_by(head: &[String], main: &[String]) -> Option<String> {
    if head.is_empty() {
        return Some("the head moves no file a yes could stand by".to_owned());
    }
    let of_crate = under(head, CRATE);
    let how = |file: &String| match file.as_str() {
        name if name.starts_with(FOLDER) => Some("a file of merge-net's own"),
        _ if head.contains(file) && !page(file) => Some("which the head moves too"),
        name if FLAKE[..2].contains(&name) => Some("which every check is read from"),
        crate::apart::LIB_OUTPUTS => Some("the `lib` outputs the flake reads"),
        name if FLAKE.contains(&name) => Some("a list of modules the flake reads"),
        _ if builds(file, head) => Some("which a file the head moves is built from"),
        name if of_crate && locks(name) => Some("a lock the crate under mycelium/ is built from"),
        name if of_crate && of_the_gate(name) => Some("which the crate's gate is made of"),
        _ => None,
    };
    let met = main.iter().find_map(|file| Some((file, how(file)?)));
    // A path is the tree's own text.
    let moved = met.map(|(file, how)| format!("moved {}, {how}", plainly(file)));
    moved.or_else(|| {
        let own = head.iter().find(|own| builds(own, main))?;
        Some(format!(
            "moved a file built from {}, which the head moves",
            plainly(own)
        ))
    })
}

/// The pages of `head` that `main` moved too, in main's order.
pub(super) fn pages_of_both(head: &[String], main: &[String]) -> Vec<String> {
    let both = main.iter().filter(|file| head.contains(file) && page(file));
    both.cloned().collect()
}

/// The file either side moved that names a path the other took
/// away or renamed, as the head is told it, or nothing where none
/// does, in the repository at `repo`: the head at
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
) -> Result<Option<String>, String> {
    let (renamed, taken) = (gone_in(repo, base, commit)?, gone_in(repo, at, is)?);
    if renamed.is_empty() && taken.is_empty() {
        return Ok(None);
    }
    let of_both = |path: &&String| head.contains(*path) && main.contains(*path);
    if let Some(path) = renamed.iter().chain(&taken).find(of_both) {
        return Ok(Some(format!(
            "both moved {}, which one of the two took away or renamed",
            plainly(path)
        )));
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
    let named = naming.first().map(|file| {
        format!(
            "{}, which one of the two moved, names a path the other took away or renamed",
            plainly(file)
        )
    });
    unshown.take().map_or(Ok(named), Err)
}
