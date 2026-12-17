//! The cases of a line main laid beside a head's own, in a file of
//! the folder's Rust or its prose: the head's own lines read the
//! same over the merge, so it keeps its gate with no owner's read
//! asked, what the file asks is still to run, and of prose it is
//! told that no run reads the sense of what main laid. In a file a
//! build or a check runs the same line remakes it, whatever the
//! asker's git says of the lines around a change. A line of the
//! head's own that main laid too remakes it, and so does one main
//! changed another way, which git merges only with a conflict,
//! whatever the asker's tree says of how a file merges.

use std::fs;
use std::path::Path;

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
    told_once(name, file, mains, |_| {})
}

/// [`told`], the repository's asker having done `first` in it
/// before it asks.
fn told_once(name: &str, file: &str, mains: &str, first: impl FnOnce(&Path)) -> Told {
    let repo = scratch(name);
    let base = laid(&repo, &[(file, NINE)]);
    let ended = NINE.replace("nine", "nine, said the head");
    let head = laid(&repo, &[(file, &ended)]);
    git_in(&repo, &["checkout", "-q", &base]);
    let main = laid(&repo, &[(file, mains)]);
    let around = bound_id(&repo, &base, &head, file);
    let own = id_by(&repo, &["--unified=0"], &base, &head, file);
    first(&repo);
    let road = here(&repo, &head, &main, &change(&[file])).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    Told { road, around, own }
}

/// [`NINE`] as a main has it that changed the seventh line.
fn seventh() -> String {
    NINE.replace("seven", "seven, said main")
}

/// What the library's run is told as.
const LIBRARY: &str = "where the head touches the crate's code, the library's tests whole";

/// What the folder's binding asks before the library's run: the
/// script that holds a sentence of it to the tree.
const BOUND: &str = "`bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` from \
     mycelium/ in the crate's shell, the folder's binding being among them, a sentence of \
     which that script holds to the tree; and, besides, where the head touches the crate's \
     code, the library's tests whole";

/// What a head is told last where a file's id moved that is never
/// read by its own lines.
const NEVER: &str = " over that merge: a file's id moved, and only Rust under the crate's `src` \
     or `tests`, the old-words list and the folder's prose are read once more by their own \
     lines alone, so the head is remade on main and gated again";

#[test]
fn a_line_main_laid_beside_a_heads_own_keeps_its_gate_in_rust_and_in_prose() {
    // A file of Rust, a page, the folder's binding and a folder's
    // note main reworded a row of, each with what it asks: a run
    // reads what main laid beside the first, and none the sense of
    // what it laid beside the others, though a script holds one
    // sentence of the binding to the tree and is asked for it.
    let pages = "`cargo test --test written --test mission_written --test idle_written`";
    let files = [
        ("which-beside-rust", "mycelium/src/lib.rs", false, LIBRARY),
        ("which-beside-page", "mycelium/RETRIES.md", true, pages),
        ("which-beside-binding", "mycelium/AGENTS.md", true, BOUND),
        (
            "which-beside-note",
            LINKS,
            true,
            "rumdl and `nix/tree.sh`, and nothing more",
        ),
    ];
    for (name, file, prose, run) in files {
        let Told { road, around, own } = told(name, file, &seventh());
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
                 which are prose, so the landing line names each; ";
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
    // the crate's code: Markdown a test reads is no prose. Nor is
    // Rust the library's tests never build, a bench or a file
    // among the scripts or the Nix, nor a file among the pages
    // that is no Markdown.
    let files = [
        ("which-ran-calls", "mycelium/tests/calls.md"),
        ("which-ran-script", "mycelium/nix/counts.sh"),
        ("which-ran-manifest", "mycelium/Cargo.toml"),
        ("which-ran-checks", "mycelium/nix/checks.nix"),
        ("which-ran-scripts-note", "mycelium/scripts/README.md"),
        ("which-ran-scripts-rust", "mycelium/scripts/held.rs"),
        ("which-ran-nix-rust", "mycelium/nix/told.rs"),
        ("which-ran-bench", "mycelium/benches/heard.rs"),
        ("which-ran-rows", "mycelium/retries/rows.json"),
    ];
    for (name, file) in files {
        let Told { road, around, .. } = told(name, file, &seventh());
        assert!(
            road.contains(&format!(
                "where {file}'s change reads {around} at the head and "
            )) && road.ends_with(NEVER)
                && !road.contains("stand"),
            "a head whose own line of {file}, which a build or a check runs, main laid a \
             line two above kept its gate, or wasn't told why it is remade: {road}"
        );
    }
}

#[test]
fn an_asker_whose_git_lays_no_line_around_a_change_has_a_manifest_remade_all_the_same() {
    // With `diff.context` at none the asker's git makes the first
    // id of the file's own lines alone, which main's line beside
    // them never moves: the lines around a change are asked of git
    // by their count, and not left to its config.
    let file = "mycelium/Cargo.toml";
    let Told { road, around, .. } = told_once("which-no-context", file, &seventh(), |repo| {
        git_in(repo, &["config", "diff.context", "0"]);
    });
    assert!(
        road.contains(&format!(
            "where {file}'s change reads {around} at the head and "
        )) && road.ends_with(NEVER)
            && !road.contains("stand"),
        "a head whose own line of {file} main laid a line two above kept its gate where \
         its asker's git lays no line around a change: {road}"
    );
}

#[test]
fn a_search_for_rust_taking_a_note_in_that_git_couldnt_make_leaves_the_road_unread() {
    // A setting git's search can't read ends it, and no other call
    // the road makes reads the setting.
    let Told { road, .. } = told_once("which-no-search", LINKS, &seventh(), |repo| {
        git_in(repo, &["config", "grep.lineNumber", "neither"]);
    });
    assert!(
        road.contains("which of its three")
            && road.contains("wasn't read here, so that is its writer's to read")
            && road.contains("whether Rust takes a folder's note in wasn't read: git grep ")
            && !road.contains("stand"),
        "a head whose note main moved was told a road, the search for Rust taking a note \
         in having failed: {road}"
    );
}

#[test]
fn a_note_rust_takes_in_asks_the_librarys_tests_outright_whatever_else_the_head_touches() {
    // A folder's note read with no word that none takes it in.
    let taken = shared(LINKS, "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa");
    let alone = said(1, &[taken], Some(TREE));
    assert!(
        alone.contains(
            "made since main last moved one of them: the library's tests whole, a folder's \
             note Rust takes in for the compiler being among them, and every test program \
             the head adds or changes; the landing line says"
        ) && !alone.contains("nothing"),
        "a head of which main moved a note Rust takes in was left the library's tests \
         only where it touches the crate's code, and nothing where it touches none: {alone}"
    );
}

#[test]
fn every_file_whose_id_moved_is_named_with_both_its_ids_however_many_there_are() {
    let pages: Vec<Shared> = (0..14)
        .map(|page| beside(&format!("mycelium/protocol/p{page:02}.md")))
        .collect();
    let said = said(14, &pages, Some(TREE));
    let unnamed: Vec<&str> = pages
        .iter()
        .map(|page| page.file.as_str())
        .filter(|file| {
            let ids = format!("{file} aaaaaaaaaaaa at the head and ffffffffffff over that merge");
            !said.contains(&ids) || said.matches(file).count() != 2
        })
        .collect();
    assert!(
        unnamed.is_empty() && !said.contains(" more)") && !said.contains(" more,"),
        "a head fourteen of whose pages main laid lines beside, each owed both ids and \
         its name on the landing line, was left {unnamed:?} to a count: {said}"
    );
}

#[test]
fn a_line_of_a_heads_own_that_main_changed_another_way_is_a_conflict_and_remakes_it() {
    // The conflict is read before any file's kind is, so each kind
    // is remade alike. The last asker's tree has git lay both sides'
    // lines one after the other and call it no conflict: the merge
    // is the plain one the host makes, whatever a tree says of it.
    let mains = NINE.replace("nine", "nine, said main");
    let rust = "mycelium/src/lib.rs";
    let plain = [
        ("which-clash", rust),
        ("which-clash-page", "mycelium/RETRIES.md"),
        ("which-clash-script", "mycelium/nix/counts.sh"),
        ("which-clash-note", LINKS),
    ]
    .map(|(name, file)| ("no word", file, told(name, file, &mains)));
    let joined = told_once("which-clash-union", rust, &mains, |repo| {
        fs::write(repo.join(".gitattributes"), "* merge=union\n").unwrap();
    });
    let every = plain.into_iter().chain([("`merge=union`", rust, joined)]);
    for (asker, file, Told { road, .. }) in every {
        assert!(
            road.ends_with(&format!(
                "({file}); git merges the two only with a conflict, so the head is remade \
                 on main and gated again"
            )) && !road.contains("stand"),
            "a head whose own line of {file} main changed another way, its asker's tree \
             saying {asker} of how a file merges, wasn't told it is remade: {road}"
        );
    }
}

#[test]
fn a_line_of_a_heads_own_that_main_laid_too_remakes_it_in_each_kind_read_by_its_own_lines() {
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
