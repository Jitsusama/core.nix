//! The cases of a line main laid beside a head's own, in any file of
//! the folder: the head's own lines read the same over the merge, so
//! it keeps its gate with no owner's read asked, whatever the file
//! is, and what the file asks is still to run. A line of the head's
//! own that main laid too remakes it, and so does one main changed
//! another way, which git merges only with a conflict.

use std::fs;

use super::here;
use super::tests::{KEPT, LINKS, bound_id, change, id_by, laid};
use crate::tests::{git_in, scratch};

/// Nine lines. Each head changes the last and each main the seventh,
/// two above it: git merges the two with no conflict, and the three
/// lines around the head's own then hold main's.
const NINE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\n";

/// What a head is told, with its file's id and its own lines' id.
struct Told {
    /// The road.
    road: String,
    /// The file's id at the head, three lines around its change.
    around: String,
    /// The file's id at the head with no line around its change.
    own: String,
}

/// What a head that changes the last line of `file` is told in a
/// repository named `name`, main having laid `mains` in the file.
fn told(name: &str, file: &str, mains: &str) -> Told {
    let repo = scratch(name);
    let base = laid(&repo, &[(file, NINE)]);
    let ended = NINE.replace("nine", "nine, said the head");
    let head = laid(&repo, &[(file, &ended)]);
    git_in(&repo, &["checkout", "-q", &base]);
    let main = laid(&repo, &[(file, mains)]);
    let around = bound_id(&repo, &base, &head, file);
    let own = id_by(&repo, &["--unified=0"], &base, &head, file);
    let road = here(&repo, &head, &main, &change(&[file])).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    Told { road, around, own }
}

/// What the library's run is told as.
const LIBRARY: &str = "where the head touches the crate's code, the library's tests whole";

#[test]
fn a_line_main_laid_beside_a_heads_own_keeps_its_gate_whatever_the_file_is() {
    // A file of Rust, a page, a script, the folder's binding and a
    // folder's note main reworded a row of, each with what it asks.
    let files = [
        ("which-beside-rust", "mycelium/src/lib.rs", LIBRARY),
        (
            "which-beside-page",
            "mycelium/RETRIES.md",
            "`cargo test --test written --test mission_written --test idle_written`",
        ),
        ("which-beside-script", "mycelium/nix/counts.sh", LIBRARY),
        ("which-beside-binding", "mycelium/AGENTS.md", LIBRARY),
        (
            "which-beside-note",
            LINKS,
            "rumdl and `nix/tree.sh`, and nothing more",
        ),
    ];
    for (name, file, run) in files {
        let Told { road, around, own } =
            told(name, file, &NINE.replace("seven", "seven, said main"));
        assert_ne!(
            around, own,
            "{file}'s id with no line around its change is the one with three"
        );
        assert!(
            road.contains("git merges the two with no conflict as the tree")
                && road.contains(&format!("({file} {around} at the head and "))
                && road.contains(&format!(
                    " over that merge, and {own} both ways by its own lines alone)"
                ))
                && road.contains(KEPT)
                && road.contains(run)
                && !road.contains("remade")
                && !road.contains("each owner"),
            "a head whose own line of {file} reads the same over the merge, main having \
             laid a line two above it, didn't keep its gate with no owner's read asked, \
             both ids said both ways ({around} around, {own} its own) and its run still \
             asked: {road}"
        );
    }
}

#[test]
fn a_line_of_a_heads_own_that_main_changed_another_way_is_a_conflict_and_remakes_it() {
    let mains = NINE.replace("nine", "nine, said main");
    let files = [
        ("which-clash-rust", "mycelium/src/lib.rs"),
        ("which-clash-page", "mycelium/RETRIES.md"),
        ("which-clash-script", "mycelium/nix/counts.sh"),
        ("which-clash-note", LINKS),
    ];
    for (name, file) in files {
        let Told { road, .. } = told(name, file, &mains);
        assert!(
            road.ends_with(&format!(
                "({file}); git merges the two only with a conflict, so the head is remade \
                 on main and gated again"
            )) && !road.contains("stand"),
            "a head whose own line of {file} main changed another way, which git merges \
             only with a conflict, wasn't told it is remade: {road}"
        );
    }
}

#[test]
fn a_line_of_a_heads_own_that_main_laid_too_remakes_it_whatever_the_file_is() {
    // The head's own line, laid by main as the head lays it, and the
    // first reworded: git merges the two with no conflict, and over
    // that merge the head changes nothing.
    let mains = NINE
        .replace("nine", "nine, said the head")
        .replace("one", "one, said main");
    let files = [
        ("which-own-rust", "mycelium/src/lib.rs"),
        ("which-own-page", "mycelium/RETRIES.md"),
        ("which-own-script", "mycelium/nix/counts.sh"),
        ("which-own-note", LINKS),
    ];
    for (name, file) in files {
        let Told { road, around, own } = told(name, file, &mains);
        assert!(
            road.contains(&format!(
                "where {file}'s change reads {around} at the head and no id over that merge"
            )) && road.ends_with(&format!(
                ": a file's id moved (and its id made with `--unified=0` besides, of its \
                 own lines alone, reads {own} at the head and no id over that merge), so \
                 the head is remade on main and gated again"
            )),
            "a head whose own line of {file} main laid too kept a road, or wasn't told \
             both ids both ways: {road}"
        );
    }
}
