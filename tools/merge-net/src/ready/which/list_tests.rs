//! The old-words list on a head's road: a line main changed beside
//! the head's own leaves the head its road, and what is still to
//! run is the program that holds the list to its files.

use std::fs;
use std::path::PathBuf;

use crate::ready::which::tests::{TREE, bound_id, change, id_by, laid, said, shared};
use crate::ready::which::{Own, Shared, here};
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// The list that keeps words, which is no list of counts.
const KEPT: &str = "mycelium/tests/old-words-kept.txt";

/// A file of code the head changes the last line of.
const CODE: &str = "mycelium/src/e.rs";

/// A list of nine lines, a line a file.
const LINES: &str = "src/a.rs 3\nsrc/c.rs 4\nsrc/e.rs 5\nsrc/g.rs 6\nsrc/i.rs 7\nsrc/k.rs 8\n\
                     src/m.rs 9\nsrc/o.rs 10\nsrc/q.rs 11\n";

/// Nine lines of code.
const NINE: &str =
    "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\n// nine\n";

/// A repository, the base a head was cut at, the head and the files
/// it moves.
struct Cut {
    repo: PathBuf,
    base: String,
    head: String,
    moves: Vec<String>,
}

/// A repository named `name` holding [`LINES`] at `list` and
/// [`NINE`] as code, whose head lowers the line of `src/e.rs` in the
/// list and changes the code's last line, left at the base for a
/// main to be laid on.
fn cut(name: &str, list: &str) -> Cut {
    let repo = scratch(name);
    let base = laid(&repo, &[(list, LINES), (CODE, NINE)]);
    let head = laid(
        &repo,
        &[
            (list, &LINES.replace("src/e.rs 5", "src/e.rs 2")),
            (CODE, &NINE.replace("nine", "nine, said the head")),
        ],
    );
    git_in(&repo, &["checkout", "-q", &base]);
    Cut {
        repo,
        base,
        head,
        moves: change(&[list, CODE]),
    }
}

/// A main cut from `cut`'s base that lays `files`.
fn main_laying(cut: &Cut, files: &[(&str, &str)]) -> String {
    git_in(&cut.repo, &["checkout", "-q", &cut.base]);
    laid(&cut.repo, files)
}

/// What `cut`'s head is told against `main`.
fn road(cut: &Cut, main: &str) -> String {
    here(&cut.repo, &cut.head, main, &cut.moves).unwrap_or_default()
}

#[test]
fn a_line_main_changed_beside_the_heads_own_leaves_the_list_its_id_and_the_head_its_road() {
    let cut = cut("which-list", LIST);
    // The second line below the head's own, lowered and taken out:
    // git merges each with no conflict, and the three lines around
    // the head's line then hold main's.
    let lowered = main_laying(&cut, &[(LIST, &LINES.replace("src/i.rs 7", "src/i.rs 1"))]);
    let gone = main_laying(&cut, &[(LIST, &LINES.replace("src/i.rs 7\n", ""))]);
    // The second line above the head's own, lowered where it stands:
    // the three lines around the head's line hold main's from above.
    let above = main_laying(&cut, &[(LIST, &LINES.replace("src/a.rs 3", "src/a.rs 1"))]);
    // Past the three lines around the head's line: the first id holds.
    let far = main_laying(&cut, &[(LIST, &LINES.replace("src/q.rs 11", "src/q.rs 0"))]);
    let around = bound_id(&cut.repo, &cut.base, &cut.head, LIST);
    let own = id_by(&cut.repo, &["--unified=0"], &cut.base, &cut.head, LIST);
    let [lowered, gone, above, far] = [lowered, gone, above, far].map(|main| road(&cut, &main));
    fs::remove_dir_all(&cut.repo).unwrap();
    assert_ne!(
        around, own,
        "the list's id with no line around its change is the one with three"
    );
    assert!(
        far.contains(&format!("({LIST} {around})"))
            && far.contains(&format!("on a machine lent for builds: {ASKED}{ONLY}"))
            && !far.contains("its own lines alone")
            && !far.contains("library"),
        "a head whose list main lowered a line of far from its own, the first id holding, \
         {around}, wasn't left the sources program alone: {far}"
    );
    let beside = [
        ("lowered", &lowered),
        ("took out", &gone),
        ("lowered, above it,", &above),
    ];
    for (main, told) in beside {
        assert!(
            told.contains("and with it 1 of the 2 files")
                && told.contains("git merges the two with no conflict as the tree")
                && told.contains(&format!("({LIST} {around} at the head and "))
                && told.contains(&format!(
                    " over that merge, and {own} both ways by its own lines alone), so a \
                     gate and a second step that passed stand and no owner's read is asked,"
                ))
                && told.ends_with(&format!(
                    "still to run, on that tree, on a machine lent for builds: {ASKED}{ONLY}"
                ))
                && !told.contains("unless it ran")
                && !told.contains("library")
                && !told.contains("remade"),
            "a head whose list main {main} a line beside its own wasn't left its road, the \
             list's own lines' id, {own}, said the same both ways, and the sources program \
             to run: {told}"
        );
    }
}

#[test]
fn a_list_whose_own_lines_read_apart_and_a_file_that_is_no_list_remake_the_head() {
    let cut = cut("which-list-apart", LIST);
    // The head's own line, lowered by main as the head lowers it, and
    // a line far below: git merges the two with no conflict, and
    // over the merge the head changes nothing of the list.
    let same = LINES
        .replace("src/e.rs 5", "src/e.rs 2")
        .replace("src/q.rs 11", "src/q.rs 0");
    let taken = main_laying(&cut, &[(LIST, &same)]);
    let own = id_by(&cut.repo, &["--unified=0"], &cut.base, &cut.head, LIST);
    let told = road(&cut, &taken);
    fs::remove_dir_all(&cut.repo).unwrap();
    let kept = self::cut("which-list-kept", KEPT);
    let below = main_laying(&kept, &[(KEPT, &LINES.replace("src/i.rs 7", "src/i.rs 1"))]);
    let other = road(&kept, &below);
    fs::remove_dir_all(&kept.repo).unwrap();
    assert!(
        told.contains(&format!("where {LIST}'s change reads "))
            && told.ends_with(&format!(
                "over that merge: a file's id moved (and its id made with `--unified=0` \
                 besides, of its own lines alone, reads {own} at the head and no id over \
                 that merge), so the head is remade on main and gated again"
            )),
        "a head whose line of the list main had lowered as it does kept its road, or wasn't \
         told the list's own lines read apart: {told}"
    );
    assert!(
        other.contains(&format!("where {KEPT}'s change reads "))
            && other.ends_with(
                ": a file's id moved, and only Rust under the crate's `src` or `tests`, \
                 the old-words list and the folder's prose are read once more by their \
                 own lines alone, so the head is remade on main and gated again"
            )
            && !other.contains("--test sources")
            && !other.contains("stand"),
        "a file beside the list that is no list of counts, main having lowered a line \
         beside the head's own, was read by its own lines, or its head not remade: {other}"
    );
}

#[test]
fn the_list_beside_code_main_moved_asks_the_sources_program_before_what_the_code_asks() {
    let cut = cut("which-list-code", LIST);
    // The second line below the head's own in the list, and the code's first
    // line, far from the head's last: the code's id holds.
    let main = main_laying(
        &cut,
        &[
            (LIST, &LINES.replace("src/i.rs 7", "src/i.rs 1")),
            (CODE, &NINE.replace("one", "one, said main")),
        ],
    );
    let told = road(&cut, &main);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        told.contains("and with it 2 of the 2 files")
            && told.contains("stand and no owner's read is asked")
            && told.contains(&format!(
                "on a machine lent for builds: {ASKED}{UNLESS}where the head touches the \
                 crate's code, the library's tests whole"
            ))
            && told.ends_with("the main it was made with and the counts, raw")
            && !told.contains("nothing more"),
        "a head of which main moved the list and a file of code wasn't left the sources \
         program with the library's tests: {told}"
    );
}

/// The list as main moved it too, its change reading `at_head` at
/// the head and `merged` over the merge.
fn list_read(at_head: &str, merged: &str) -> Shared {
    Shared {
        list: true,
        ..shared(LIST, at_head, merged)
    }
}

/// The list's program, as it is asked wherever main moved the list.
const ASKED: &str = "`cargo test --test sources`, whatever ran on an earlier merge's tree, \
                     main having moved the old-words list, which that program holds to the \
                     files it counts, the head's or not";

/// What follows [`ASKED`] where nothing else is.
const ONLY: &str = ", and nothing more, the list being the only file of the head's main \
                    moved that a test reads; the landing line says that tree's id, the main \
                    it was made with and the program's counts";

/// What follows [`ASKED`] before the runs an earlier tree may spare.
const UNLESS: &str = "; and, unless they ran on a merge's tree made since main last moved \
                      one of the others, ";

#[test]
fn the_list_beside_a_note_or_pages_asks_its_program_with_theirs() {
    let note = || Shared {
        note: true,
        ..shared("mycelium/src/README.md", "aaaaaaaaaaaa", "aaaaaaaaaaaa")
    };
    let list = || list_read("cccccccccccc", "cccccccccccc");
    let page = shared("mycelium/PROTOCOL.md", "bbbbbbbbbbbb", "bbbbbbbbbbbb");
    let with_note = said(2, &[note(), list()], Some(TREE));
    let with_pages = said(3, &[note(), list(), page], Some(TREE));
    assert!(
        with_note.ends_with(&format!(
            "on a machine lent for builds: {ASKED}{UNLESS}rumdl and `nix/tree.sh`, a \
             folder's note being among them, whose name no Rust under mycelium/ holds \
             beside an `include` macro, and nothing more; the landing line says that \
             tree's id, the main it was made with and the sources program's counts"
        )) && !with_note.contains("library"),
        "a head of which main moved a note and the list alone wasn't left the list's \
         program and then the note's two runs alone: {with_note}"
    );
    assert!(
        with_pages.contains(&format!(
            "on a machine lent for builds: {ASKED}{UNLESS}rumdl and `nix/tree.sh`, a \
             folder's note being among them, whose name no Rust under mycelium/ holds \
             beside an `include` macro; and, by the others, `cargo test --test written \
             --test mission_written --test idle_written`"
        )),
        "a head of which main moved a note, the list and a page wasn't left the list's \
         program, the note's runs and then the pages': {with_pages}"
    );
}

#[test]
fn the_list_beside_code_main_laid_a_line_beside_asks_its_program_before_the_librarys_tests() {
    let own = Some("dddddddddddd".to_owned());
    let code = Shared {
        own: Some(Own {
            at_head: own.clone(),
            merged: own,
        }),
        ..shared(CODE, "eeeeeeeeeeee", "ffffffffffff")
    };
    let list = || list_read("cccccccccccc", "cccccccccccc");
    let note = Shared {
        note: true,
        ..shared("mycelium/src/README.md", "aaaaaaaaaaaa", "aaaaaaaaaaaa")
    };
    let with_note = said(3, &[code.clone(), note, list()], Some(TREE));
    let told = said(2, &[code, list()], Some(TREE));
    assert!(
        with_note.contains(&format!(
            "on a machine lent for builds: {ASKED}{UNLESS}rumdl and `nix/tree.sh`, a \
             folder's note being among them, whose name no Rust under mycelium/ holds \
             beside an `include` macro; and, by the others, where the head touches the \
             crate's code, the library's tests whole"
        )),
        "a head whose code main laid a line beside, main having moved a note and the \
         list too, wasn't asked the list's program, then the note's runs, then the \
         library's tests: {with_note}"
    );
    assert!(
        told.contains(&format!(
            "on a machine lent for builds: {ASKED}{UNLESS}where the head touches the \
             crate's code, the library's tests whole and every test program the head adds \
             or changes"
        )),
        "a head whose code main laid a line beside, main having moved the list too, \
         wasn't asked the list's program before the library's tests: {told}"
    );
}
