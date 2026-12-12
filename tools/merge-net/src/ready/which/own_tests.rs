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
             (mycelium/src/b.rs bbbbbbbbbbbb at the head and eeeeeeeeeeee over that merge, \
             and cccccccccccc both ways by its own lines alone; mycelium/PROTOCOL.md \
             aaaaaaaaaaaa both ways): a gate and a second step that passed stand only where \
             each owner of such a file has read what that merge changes in it and says yes \
             again by that tree"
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
            "by its own lines alone; {LINKS} aaaaaaaaaaaa both ways, by its own lines alone): "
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
    let unmerged = Shared {
        merged: None,
        ..moved_rust("cccccccccccccccc", "cccccccccccccccc")
    };
    let unmerged = said(1, &[unmerged], Some(TREE));
    assert!(
        unmerged.ends_with(
            "mycelium/src/b.rs's change reads bbbbbbbbbbbb at the head and no id over that \
             merge: a file's id moved (and its id made with `--unified=0` besides, of its \
             own lines alone, reads cccccccccccc at the head and cccccccccccc over that \
             merge), so the head is remade on main and gated again"
        ) && !unmerged.contains("each owner"),
        "a change git gave no id for over the merge was read as moved by a line beside \
         it: {unmerged}"
    );
}

#[test]
fn a_file_whose_id_moved_is_named_before_the_count_that_ends_a_long_list() {
    let mut files: Vec<Shared> = (0..13)
        .map(|page| {
            shared(
                &format!("mycelium/protocol/p{page:02}.md"),
                "aaaaaaaaaaaaaaaa",
                "aaaaaaaaaaaaaaaa",
            )
        })
        .collect();
    files.push(moved_rust("cccccccccccccccc", "cccccccccccccccc"));
    let said = said(14, &files, Some(TREE));
    assert!(
        said.contains(
            "(mycelium/src/b.rs bbbbbbbbbbbb at the head and eeeeeeeeeeee over that merge, \
             and cccccccccccc both ways by its own lines alone; mycelium/protocol/p00.md \
             aaaaaaaaaaaa both ways; "
        ) && said.contains("; and 2 more): a gate and a second step"),
        "the Rust file whose owners must read, last of fourteen, was left to the count \
         that ends the list: {said}"
    );
}

#[test]
fn lines_an_asker_has_git_lay_between_hunks_lay_none_in_either_id() {
    let repo = scratch("which-between");
    let file = "mycelium/src/lib.rs";
    let lines = |changed: &[usize]| {
        (1..=16)
            .map(|line| {
                let how = if changed.contains(&line) {
                    "changed"
                } else {
                    "stood"
                };
                format!("fn {how}_{line}() {{}}\n")
            })
            .collect::<Vec<_>>()
            .concat()
    };
    let base = laid(&repo, &[(file, &lines(&[]))]);
    let head = laid(&repo, &[(file, &lines(&[2, 12]))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Two lines under the head's first change, and between its two.
    let main = laid(&repo, &[(file, &lines(&[4]))]);
    let around = bound_id(&repo, &base, &head, file);
    let own = id_by(&repo, &["--unified=0"], &base, &head, file);
    // An asker whose git joins two changes with nine lines or fewer
    // between them, and shows those lines.
    git_in(&repo, &["config", "diff.interHunkContext", "9"]);
    let said = here(&repo, &head, &main, &change(&[file])).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(&format!("({file} {around} at the head and "))
            && said.contains(&format!(
                " over that merge, and {own} both ways by its own lines alone)"
            ))
            && said.contains("stand only where each owner of such a file has read"),
        "an asker's lines between two changes moved an id: the binding's, {around}, or \
         the file's own lines', {own}, wasn't said, the last the same both ways: {said}"
    );
}

#[test]
fn a_note_git_gave_no_id_for_by_its_own_lines_at_the_head_is_said_as_that() {
    let repo = scratch("which-no-id");
    let base = laid(&repo, &[(LINKS, "one\n")]);
    let main = laid(&repo, &[(LINKS, "one\ntwo\n")]);
    // A head that is its own base changes nothing in the note, so git
    // has no id for its own lines there.
    let met = Met {
        repo: &repo,
        commit: &base,
        main: &main,
        base: &base,
        tree: &main,
    };
    let mut read = shared(LINKS, "aaaaaaaaaaaaaaaa", "ffffffffffffffff");
    as_note(&met, &Ok(None), &mut read);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        read.around.as_deref(),
        Some("git gave no id for its own lines at the head"),
        "a note git gave no id for by its own lines at the head was said to read apart, \
         or kept no word of why"
    );
}

#[test]
fn a_head_that_lays_the_first_rust_read_to_take_a_note_in_is_told_so_with_its_road() {
    let repo = scratch("which-lays");
    let plain = "mycelium/src/a.rs";
    let taker = "mycelium/src/b.rs";
    let page = "mycelium/PROTOCOL.md";
    let base = laid(&repo, &[(plain, CODE), (page, "one\n")]);
    let first = laid(&repo, &[(taker, &taking("include_str!"))]);
    let second = laid(&repo, &[(plain, &taking("include_bytes!"))]);
    let [lays, page_alone, held_before] = [
        (&first, &base, taker),
        (&first, &base, page),
        (&second, &first, plain),
    ]
    .map(|(head, main, moved)| here(&repo, head, main, &change(&[moved])).unwrap_or_default());
    let unread = lays_a_taker(
        &repo,
        &base,
        "0000000000000000000000000000000000000000",
        &[taker],
    );
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        lays.ends_with(&format!(
            "nothing is run again; and {taker}, as {} has it, holds both an `include` \
             macro and the name `README.md`, which no Rust under mycelium/ did at its \
             base: once it is main, no folder's note is read by its own lines alone, and \
             a head whose note main laid a row beside is remade; a file that takes no note \
             in keeps the name `README.md` out of it, and one that does is said to \
             mycelium's lead before it lands",
            short(&first)
        )),
        "a head that lays the first Rust read to take a folder's note in wasn't told \
         what it does to every note: {lays}"
    );
    assert!(
        !page_alone.contains("holds both") && !held_before.contains("holds both"),
        "a head that moves no Rust, or whose base held such Rust already, was told it \
         lays the first: {page_alone} / {held_before}"
    );
    assert!(
        unread.as_ref().is_some_and(|why| why.starts_with(
            "whether 000000000000 lays Rust read to take a folder's note in wasn't read: \
             git grep "
        )),
        "a search git couldn't make of the head was read as a head that lays none: \
         {unread:?}"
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
    // An asker whose git colours what it names. One whose shell has
    // git read every path as written is the business of the git every
    // read here is asked of, and is held there.
    let mut theirs = crate::gits::git();
    theirs
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_0", "color.ui")
        .env("GIT_CONFIG_VALUE_0", "always")
        .env("GIT_CONFIG_KEY_1", "color.grep")
        .env("GIT_CONFIG_VALUE_1", "always");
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
        "an asker's colour changed what the search found"
    );
    assert!(
        no_tree
            .as_ref()
            .is_err_and(|why| why.starts_with("git grep --no-color -z -l -F ")),
        "a search of a tree git doesn't hold was read as a search: {no_tree:?}"
    );
}
