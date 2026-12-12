//! The cases of a file of Rust whose id moved over the merge, read by
//! its own lines alone, and of the search for Rust that takes a
//! folder's note in: what it finds, where, and under an asker's git.

use std::fs;

use super::tests::{LINKS, TREE, bound_id, change, id_by, laid, said, shared};
use super::*;
use crate::tests::{git_in, scratch};

/// A file of Rust whose id moved over the merge, its own lines' ids
/// `at_head` and `merged`.
fn moved_rust(at_head: &str, merged: &str) -> Shared {
    let id = |id: &str| (!id.is_empty()).then(|| id.to_owned());
    Shared {
        own: Some(Own {
            at_head: id(at_head),
            merged: id(merged),
        }),
        ..shared("mycelium/src/b.rs", "bbbbbbbbbbbbbbbb", "eeeeeeeeeeeeeeee")
    }
}

#[test]
fn rust_whose_own_lines_read_the_same_leaves_the_head_to_its_owners_read() {
    let page = shared(
        "mycelium/PROTOCOL.md",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
    );
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[page, rust], Some(TREE));
    assert!(
        said.contains(
            "git merges the two with no conflict as the tree 498949af634f, where a Rust \
             file's id moved and its id made with `--unified=0`, of its own lines alone, is \
             the same both ways, so lines beside its change moved and none of its own \
             (mycelium/PROTOCOL.md aaaaaaaaaaaa both ways; mycelium/src/b.rs bbbbbbbbbbbb at \
             the head and eeeeeeeeeeee over that merge, and cccccccccccc both ways by its \
             own lines alone): a gate and a second step that passed stand only where each \
             owner of such a file has read what that merge changes in it and says yes again \
             by that tree"
        ) && said.contains("a doubt is a remake, and otherwise the head is remade on main")
            && said.ends_with(
                "on a machine lent for builds: the library's tests whole and every test \
                 program the head adds or changes; the landing line quotes the line that \
                 moved and says each id both ways"
            )
            && !said.contains("so a gate and a second step that passed stand;"),
        "a head whose Rust's id moved by the lines beside its change alone wasn't left to \
         its owners' read, each id said both ways: {said}"
    );
}

#[test]
fn a_folders_note_main_moved_beside_such_rust_asks_its_two_runs_first() {
    let note = Shared {
        note: true,
        alone: true,
        ..shared(LINKS, "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa")
    };
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[note, rust], Some(TREE));
    assert!(
        said.contains(&format!(
            "({LINKS} aaaaaaaaaaaa both ways, by its own lines alone; mycelium/src/b.rs "
        )) && said.ends_with(
            "on a machine lent for builds: rumdl and `nix/tree.sh`, a folder's note being \
             among them, whose name no Rust under mycelium/ holds beside an `include` \
             macro; and, by the others, the library's tests whole and every test program \
             the head adds or changes; the landing line quotes the line that moved and \
             says each id both ways"
        ),
        "a head left to its owners' read, a folder's note among the files main moved, \
         wasn't told the two runs a note asks before the library's: {said}"
    );
}

#[test]
fn rust_whose_own_lines_read_apart_or_gave_no_id_remakes_the_head_and_says_both_ids() {
    let apart = said(
        1,
        &[moved_rust("cccccccccccccccc", "dddddddddddddddd")],
        Some(TREE),
    );
    let none = said(1, &[moved_rust("", "")], Some(TREE));
    assert!(
        apart.ends_with(
            "mycelium/src/b.rs's change reads bbbbbbbbbbbb at the head and eeeeeeeeeeee over \
             that merge: a file's id moved (and its id made with `--unified=0` besides, of \
             its own lines alone, reads cccccccccccc at the head and dddddddddddd over that \
             merge), so the head is remade on main and gated again"
        ) && !apart.contains("each owner"),
        "a head whose Rust's own lines read apart over the merge wasn't remade, both ids \
         said: {apart}"
    );
    assert!(
        none.ends_with(
            "reads no id at the head and no id over that merge), so the head is remade on \
             main and gated again"
        ) && !none.contains("each owner"),
        "two ids git gave none of were read as the same: {none}"
    );
}

#[test]
fn a_file_held_beside_rust_its_owners_could_read_remakes_the_head_by_the_held_one() {
    let note = Shared {
        around: Some("main took a line out of it".to_owned()),
        ..shared(LINKS, "aaaaaaaaaaaaaaaa", "ffffffffffffffff")
    };
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[rust, note], Some(TREE));
    assert!(
        said.contains(&format!(
            "{LINKS}'s change reads aaaaaaaaaaaa at the head and ffffffffffff over that merge"
        )) && said.ends_with(
            "(a folder's note, read with the lines around its change since main took a line \
             out of it), so the head is remade on main and gated again"
        ) && !said.contains("each owner"),
        "a head with a file whose id moved for good, beside Rust whose own lines hold, \
         wasn't remade by the one that moved: {said}"
    );
}

/// A file of Rust: two modules, what they give, and two functions.
const CODE: &str = "mod a;\nmod c;\n\npub use a::A;\npub use c::C;\n\nfn one() {}\n\nfn two() {}\n";

#[test]
fn a_line_main_laid_beside_rusts_change_is_told_with_its_own_lines_id_the_same_both_ways() {
    let repo = scratch("which-own");
    let file = "mycelium/src/lib.rs";
    let with = CODE.replace("mod a;\n", "mod a;\nmod b;\n");
    let base = laid(&repo, &[(file, CODE), ("mycelium/nix/counts.sh", CODE)]);
    let head = laid(&repo, &[(file, &with), ("mycelium/nix/counts.sh", &with)]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Two lines under the head's own: git merges the two with no
    // conflict, and the lines around the head's then hold main's.
    let under = CODE.replace("pub use a::A;", "pub use a::Z;\npub use a::A;");
    let beside = laid(&repo, &[(file, &under)]);
    git_in(&repo, &["checkout", "-q", &base]);
    let script = laid(&repo, &[("mycelium/nix/counts.sh", &under)]);
    git_in(&repo, &["checkout", "-q", &base]);
    // The head's own line, laid by main too, with another: over that
    // merge the head changes nothing.
    let same_line = laid(&repo, &[(file, &with.replace("fn two", "fn three"))]);
    let around = bound_id(&repo, &base, &head, file);
    let own = id_by(&repo, &["--unified=0"], &base, &head, file);
    let moves = change(&[file, "mycelium/nix/counts.sh"]);
    let [beside, script, same_line] = [beside, script, same_line]
        .map(|main| here(&repo, &head, &main, &moves).unwrap_or_default());
    fs::remove_dir_all(&repo).unwrap();
    assert_ne!(
        around, own,
        "the file's id with no line around its change is the one with three"
    );
    assert!(
        beside.contains(&format!("({file} {around} at the head and "))
            && beside.contains(&format!(
                " over that merge, and {own} both ways by its own lines alone)"
            ))
            && beside.contains("stand only where each owner of such a file has read")
            && !beside.contains("so the head is remade"),
        "a head whose Rust main laid a line beside, two under its own, wasn't told its own \
         lines' id, {own}, the same both ways: {beside}"
    );
    assert!(
        script.ends_with("a file's id moved, so the head is remade on main and gated again"),
        "a script main laid a line beside, which is no Rust, was read by its own lines: \
         {script}"
    );
    assert!(
        same_line.ends_with(&format!(
            "its own lines alone, reads {own} at the head and no id over that merge), so \
             the head is remade on main and gated again"
        )),
        "a head whose own line main laid too kept a road by an id git gave none of: \
         {same_line}"
    );
}

/// What `macro_word` taking a note in reads as in a file of Rust.
fn taking(macro_word: &str) -> String {
    format!("const NOTE: &[u8] = {macro_word}(\"README.md\");\n")
}

#[test]
fn the_search_finds_each_macro_in_rust_under_the_folder_alone_and_says_a_search_git_couldnt_make() {
    let repo = scratch("which-search");
    let outside = laid(
        &repo,
        &[
            ("mycelium/src/a.rs", "const NAME: &str = \"README.md\";\n"),
            (
                "mycelium/src/b.rs",
                "const B: &str = include_str!(\"b\");\n",
            ),
            ("mycelium/notes.md", &taking("include_str!")),
            ("tools/x.rs", &taking("include_bytes!")),
        ],
    );
    let top = laid(&repo, &[("mycelium/build.rs", &taking("include_bytes!"))]);
    fs::remove_file(repo.join("mycelium/build.rs")).unwrap();
    let deep = "mycelium/src/deep/more/c.rs";
    let below = laid(&repo, &[(deep, &taking("include!"))]);
    let found = [&outside, &top, &below].map(|tree| rust_taking_a_note(&repo, tree));
    // An asker whose git colours what it names, reads patterns
    // another way and reads every path as written.
    let mut theirs = crate::gits::git();
    theirs
        .env("GIT_LITERAL_PATHSPECS", "1")
        .env("GIT_CONFIG_COUNT", "3")
        .env("GIT_CONFIG_KEY_0", "color.ui")
        .env("GIT_CONFIG_VALUE_0", "always")
        .env("GIT_CONFIG_KEY_1", "color.grep")
        .env("GIT_CONFIG_VALUE_1", "always")
        .env("GIT_CONFIG_KEY_2", "grep.patternType")
        .env("GIT_CONFIG_VALUE_2", "extended");
    let told = taking_by(theirs, &repo, &below);
    let no_tree = rust_taking_a_note(&repo, "0000000000000000000000000000000000000000");
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        found,
        [
            Ok(None),
            Ok(Some("mycelium/build.rs".to_owned())),
            Ok(Some(deep.to_owned()))
        ],
        "the search found Rust outside the folder, a page, or a file with one word of the \
         two, or missed a macro, a file at the folder's top or one folders deep"
    );
    assert_eq!(
        told,
        Ok(Some(deep.to_owned())),
        "an asker's colour, pattern type or literal paths changed what the search found"
    );
    assert!(
        no_tree
            .as_ref()
            .is_err_and(|why| why.starts_with("git grep --no-color -z -l -F ")),
        "a search of a tree git doesn't hold was read as a search: {no_tree:?}"
    );
}
