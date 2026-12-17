//! The cases of a line main laid beside a head's own, in a file of
//! the folder's Rust or its prose: the head's own lines read the
//! same over the merge, so it keeps its gate with no owner's read
//! asked, what the file asks is still to run, and of prose it is
//! told that no run reads the sense of what main laid. In a file a
//! build or a check runs the same line remakes it. A line of the
//! head's own that main laid too remakes it, and so does one main
//! changed another way, which git merges only with a conflict.

use std::fs;

use super::tests::{KEPT, LINKS, TREE, bound_id, change, id_by, kept_prose, laid, said, shared};
use super::{Own, Shared, here};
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
fn a_line_main_laid_beside_a_heads_own_keeps_its_gate_in_rust_and_in_prose() {
    // A file of Rust, a page, the folder's binding and a folder's
    // note main reworded a row of, each with what it asks: a run
    // reads what main laid beside the first, and none the sense of
    // what it laid beside the others.
    let pages = "`cargo test --test written --test mission_written --test idle_written`";
    let files = [
        ("which-beside-rust", "mycelium/src/lib.rs", false, LIBRARY),
        ("which-beside-page", "mycelium/RETRIES.md", true, pages),
        ("which-beside-binding", "mycelium/AGENTS.md", true, LIBRARY),
        (
            "which-beside-note",
            LINKS,
            true,
            "rumdl and `nix/tree.sh`, and nothing more",
        ),
    ];
    for (name, file, prose, run) in files {
        let Told { road, around, own } =
            told(name, file, &NINE.replace("seven", "seven, said main"));
        let kept = if prose {
            kept_prose(file)
        } else {
            KEPT.to_owned()
        };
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
                && road.contains(&kept)
                && road.contains(run)
                && !road.contains("remade")
                && !road.contains("each owner"),
            "a head whose own line of {file} reads the same over the merge, main having \
             laid a line two above it, didn't keep its gate with no owner's read asked, \
             both ids said both ways ({around} around, {own} its own), its run still \
             asked and, of prose, that no run reads the sense of what main laid: {road}"
        );
    }
}

/// `file` as it is read where main laid a line beside the head's
/// own: its id moved over the merge, and its own lines' didn't.
fn beside(file: &str) -> Shared {
    let own = Some("9999999999999999".to_owned());
    Shared {
        own: Some(Own {
            at_head: own.clone(),
            merged: own,
        }),
        ..shared(file, "aaaaaaaaaaaaaaaa", "ffffffffffffffff")
    }
}

#[test]
fn prose_main_laid_lines_beside_is_named_file_by_file_and_rust_with_it_left_to_its_run() {
    let [binding, page, rust] = [
        "mycelium/AGENTS.md",
        "mycelium/RETRIES.md",
        "mycelium/src/lib.rs",
    ]
    .map(beside);
    let prose = said(3, &[binding.clone(), page.clone()], Some(TREE));
    let mixed = said(3, &[binding, page, rust], Some(TREE));
    let named = "the landing line saying both ids both ways; no run reads the sense of what \
                 main laid beside the change in mycelium/AGENTS.md; mycelium/RETRIES.md, \
                 which are prose no program runs, so the landing line names each; ";
    let to_run = "still to run, on that tree, on a machine lent for builds, unless it ran";
    assert!(
        prose.contains(&format!("{named}{to_run}")),
        "a head whose two files of prose main laid lines beside wasn't told that no run \
         reads the sense of them, each named for its landing line: {prose}"
    );
    assert!(
        mixed.contains(&format!(
            "{named}what lies beside any other change is judged by what is {to_run}"
        )),
        "a head whose prose and Rust main laid lines beside wasn't told which of them no \
         run reads the sense of, and that a run judges the rest: {mixed}"
    );
}

#[test]
fn a_line_main_laid_beside_a_heads_own_remakes_it_in_a_file_a_build_or_a_check_runs() {
    // A script, a manifest, the folder's checks and the note of its
    // scripts, which a check holds to them: no run reads any once
    // the two are joined, so none is read by its own lines. Nor is
    // the page of the calls, which the sources' program holds to
    // the crate's code: Markdown a test reads is no prose.
    let files = [
        ("which-ran-calls", "mycelium/tests/calls.md"),
        ("which-ran-script", "mycelium/nix/counts.sh"),
        ("which-ran-manifest", "mycelium/Cargo.toml"),
        ("which-ran-checks", "mycelium/nix/checks.nix"),
        ("which-ran-scripts-note", "mycelium/scripts/README.md"),
    ];
    for (name, file) in files {
        let Told { road, around, .. } =
            told(name, file, &NINE.replace("seven", "seven, said main"));
        assert!(
            road.contains(&format!(
                "where {file}'s change reads {around} at the head and "
            )) && road.ends_with(
                " over that merge: a file's id moved, and only Rust, a page, a folder's \
                 note, the old-words list and prose no program runs are read once more by \
                 their own lines alone, so the head is remade on main and gated again"
            ) && !road.contains("stand"),
            "a head whose own line of {file}, which a build or a check runs, main laid a \
             line two above kept its gate, or wasn't told why it is remade: {road}"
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
        ("which-own-binding", "mycelium/AGENTS.md"),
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
