//! The cases of a file whose id moved over the merge, read by its
//! own lines alone, as the road tells them, and of the search for
//! Rust that takes a folder's note in: what it finds, where, and
//! under an asker's git.

use std::fs;

use super::tests::{KEPT, LINKS, TREE, bound_id, change, id_by, laid, said, shared};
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
fn rust_whose_own_lines_read_the_same_keeps_the_gate_with_no_owners_read_asked() {
    let page = shared(
        "mycelium/PROTOCOL.md",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
    );
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[page, rust], Some(TREE));
    assert!(
        said.contains(
            "git merges the two with no conflict as the tree 498949af634f, where a file's \
             id moved and its id made with `--unified=0`, of its own lines alone, is the \
             same both ways, so main moved lines beside its change and none of its own \
             (mycelium/src/b.rs bbbbbbbbbbbb at the head and eeeeeeeeeeee over that merge, \
             and cccccccccccc both ways by its own lines alone; mycelium/PROTOCOL.md \
             aaaaaaaaaaaa both ways), so a gate and a second step that passed stand and no \
             owner's read is asked, the landing line saying both ids both ways; what lies \
             beside the change is judged by what is still to run, on that tree, on a \
             machine lent for builds, unless it ran on a merge's tree made since main last \
             moved one of them: where the head touches the crate's code, the library's \
             tests whole and every test program the head adds or changes"
        ) && !said.contains("owner of")
            && !said.contains("remade"),
        "a head whose Rust's id moved by the lines beside its change alone didn't keep \
         its gate with no owner's read asked, each id said both ways and the library's \
         run still asked: {said}"
    );
}

#[test]
fn a_folders_note_main_moved_beside_such_rust_asks_its_two_runs_first() {
    let note = Shared {
        note: true,
        ..shared(LINKS, "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa")
    };
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[note, rust], Some(TREE));
    assert!(
        said.contains(&format!(
            "by its own lines alone; {LINKS} aaaaaaaaaaaa both ways), {KEPT}, unless it \
             ran on a merge's tree made since main last moved one of them: rumdl and \
             `nix/tree.sh`, a folder's note being among them, whose name no Rust under \
             mycelium/ holds beside an `include` macro; and, by the others, where the \
             head touches the crate's code, the library's tests whole and every test \
             program the head adds or changes"
        )),
        "a head whose Rust main laid a line beside, a folder's note among the files main \
         moved, wasn't told the two runs a note asks before the library's: {said}"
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
    let unread = Shared {
        at_head: None,
        ..moved_rust("cccccccccccccccc", "cccccccccccccccc")
    };
    assert!(
        !stands(&unread),
        "a change git gave no id for at the head was read as standing by its own lines"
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
        ) && said.contains("; and 2 more), so a gate and a second step"),
        "the Rust file whose ids a landing line owes both ways, last of fourteen, was left \
         to the count that ends the list: {said}"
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
            && said.contains(KEPT),
        "an asker's lines between two changes moved an id: the binding's, {around}, or \
         the file's own lines', {own}, wasn't said, the last the same both ways: {said}"
    );
}

#[test]
fn a_change_git_gives_no_id_for_by_its_own_lines_is_read_as_none_and_never_as_the_same() {
    let repo = scratch("which-no-id");
    let base = laid(&repo, &[(LINKS, "one\n")]);
    let main = laid(&repo, &[(LINKS, "one\ntwo\n")]);
    // A head that is its own base changes nothing in the note, so git
    // has no id for its own lines there, nor over a merge that is
    // main's own tree.
    let own = own_lines(&repo, (&base, &base), (&main, &main), LINKS);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (own.at_head.as_deref(), own.merged.as_deref(), own.same()),
        (None, None, false),
        "a change git gave no id for by its own lines, at the head and over the merge, \
         was read as an id, or as the same both ways"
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
             base: once it is main, a folder's note main moved under a head is read as \
             taken in for the compiler, and asks the library's tests where it asked rumdl \
             and `nix/tree.sh` alone; a file that takes no note in keeps the name \
             `README.md` out of it, and one that does is said to mycelium's lead before it \
             lands",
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
fn a_file_whose_own_lines_moved_beside_one_whose_own_lines_hold_remakes_the_head() {
    let own = |id: &str| Some(id.to_owned());
    let note = Shared {
        note: true,
        own: Some(Own {
            at_head: own("1111111111111111"),
            merged: own("2222222222222222"),
        }),
        ..shared(LINKS, "aaaaaaaaaaaaaaaa", "ffffffffffffffff")
    };
    let rust = moved_rust("cccccccccccccccc", "cccccccccccccccc");
    let said = said(2, &[rust, note], Some(TREE));
    assert!(
        said.contains(&format!(
            "{LINKS}'s change reads aaaaaaaaaaaa at the head and ffffffffffff over that merge"
        )) && said.ends_with(
            "(and its id made with `--unified=0` besides, of its own lines alone, reads \
             111111111111 at the head and 222222222222 over that merge), so the head is \
             remade on main and gated again"
        ) && !said.contains("stand"),
        "a head with a file whose own lines moved over the merge, beside Rust whose own \
         lines hold, wasn't remade by the one that moved: {said}"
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
    let scripts = id_by(
        &repo,
        &["--unified=0"],
        &base,
        &head,
        "mycelium/nix/counts.sh",
    );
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
            && beside.contains(KEPT)
            && !beside.contains("so the head is remade"),
        "a head whose Rust main laid a line beside, two under its own, wasn't told its own \
         lines' id, {own}, the same both ways: {beside}"
    );
    assert!(
        script.contains(&format!(
            " over that merge, and {scripts} both ways by its own lines alone), {KEPT}"
        )) && !script.contains("so the head is remade"),
        "a script main laid a line beside, which is no Rust, wasn't read by its own lines \
         as Rust is, their id, {scripts}, the same both ways: {script}"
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
