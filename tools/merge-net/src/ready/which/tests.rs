//! The cases of which road a head under mycelium's folder is on: what
//! each of the three is told, what a head that is on none is told, and
//! that the ids are git's own, made both ways.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::*;
use crate::tests::{git_in, scratch};

const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";
const MAIN: &str = "019dc5221e5766874eae6b68afe3e7082cd9738a";
const BASE: &str = "6a2d2e0300a13c0086959ca5eb5f51c5f8dfc0fa";
const TREE: &str = "498949af634f1fb7a8f2ad3b9a9d5ab1c2c3d4e5";

/// A file main moved too, whose change reads `at_head` at the head
/// and `merged` over the merge.
fn shared(file: &str, at_head: &str, merged: &str) -> Shared {
    let id = |id: &str| (!id.is_empty()).then(|| id.to_owned());
    Shared {
        file: file.to_owned(),
        at_head: id(at_head),
        merged: id(merged),
    }
}

/// What a head moving `moves` files is told where main moved
/// `shared` of them and git merged the two as `tree`.
fn said(moves: usize, shared: &[Shared], tree: Option<&str>) -> String {
    told(&Under {
        head: HEAD,
        main: MAIN,
        base: BASE,
        moves,
        shared,
        tree,
    })
}

#[test]
fn a_head_whose_files_main_left_alone_runs_nothing_again_and_hears_the_main_read() {
    let said = said(3, &[], None);
    assert!(
        said.contains("main has moved to 019dc5221e57 and with it none of the 3 files")
            && said.contains("since 6a2d2e0300a1, the base of 19d3faf73563,")
            && said.ends_with("nothing is run again"),
        "a head main moved no file of wasn't told so with the main and the base read: {said}"
    );
}

#[test]
fn pages_alone_moved_leave_the_three_programs_that_read_them_and_rumdl_to_run() {
    let pages = [
        shared(
            "mycelium/PROTOCOL.md",
            "aaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaa",
        ),
        shared(
            "mycelium/protocol/the-socket.md",
            "bbbbbbbbbbbbbbbb",
            "bbbbbbbbbbbbbbbb",
        ),
        shared(
            "mycelium/RETRIES.md",
            "cccccccccccccccc",
            "cccccccccccccccc",
        ),
    ];
    let said = said(5, &pages, Some(TREE));
    assert!(
        said.contains("and with it 3 of the 5 files 19d3faf73563 moves under mycelium/;")
            && said.contains("as the tree 498949af634f")
            && said.contains("mycelium/protocol/the-socket.md bbbbbbbbbbbb")
            && said.contains("`cargo test --test written --test sources --test pinned` and rumdl")
            && said.contains("where an earlier merge's tree was run, that tree's id, its main")
            && said.contains(
                "and with them, where the head touches the crate's code and no earlier merge's \
                 tree was run, the library's tests whole"
            )
            && said.contains("unless it ran on a merge's tree made since main last moved one")
            && said.contains("so a gate and a second step that passed stand;"),
        "a head of which main moved pages alone wasn't left the pages' programs to run on \
         the merge's tree, its ids said: {said}"
    );
}

#[test]
fn only_the_two_pages_and_what_the_protocols_folder_holds_are_pages() {
    let asked = [
        ("mycelium/PROTOCOL.md", true),
        ("mycelium/RETRIES.md", true),
        ("mycelium/protocol/the-socket.md", true),
        ("mycelium/AGENTS.md", false),
        ("mycelium/protocol.md", false),
        ("mycelium/tests/protocol/the-socket.md", false),
        ("mycelium/nix/counts.sh", false),
        ("PROTOCOL.md", false),
    ];
    let read = asked.map(|(file, _)| (file, page(file)));
    assert_eq!(
        read, asked,
        "a file was read as a page that the three programs don't read, or one they read wasn't"
    );
}

#[test]
fn another_file_moved_leaves_the_librarys_tests_whole_to_run_on_the_merges_tree() {
    let files = [
        shared(
            "mycelium/PROTOCOL.md",
            "aaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaa",
        ),
        shared(
            "mycelium/src/node/mod.rs",
            "dddddddddddddddd",
            "dddddddddddddddd",
        ),
    ];
    let said = said(2, &files, Some(TREE));
    assert!(
        said.contains("still to run, on that tree")
            && said.contains(
                "where the head touches the crate's code, the library's tests whole and every \
                 test program the head adds or changes, and where it touches none, nothing;"
            )
            && said.contains("mycelium/src/node/mod.rs dddddddddddd")
            && !said.contains("--test written"),
        "a head of which main moved a file that is no page wasn't left the library's tests \
         to run on the merge's tree: {said}"
    );
}

#[test]
fn a_head_git_cant_merge_with_main_is_told_it_is_remade_and_no_run() {
    let said = said(
        1,
        &[shared("mycelium/src/a.rs", "aaaaaaaaaaaaaaaa", "")],
        None,
    );
    assert!(
        said.contains("git merges the two only with a conflict")
            && said.ends_with("the head is remade on main and gated again")
            && !said.contains("still to run"),
        "a head that conflicts with main wasn't told it is remade: {said}"
    );
}

#[test]
fn a_file_whose_id_moved_over_the_merge_remakes_the_head_and_so_does_one_with_none() {
    let moved = said(
        2,
        &[
            shared("mycelium/src/a.rs", "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa"),
            shared("mycelium/src/b.rs", "bbbbbbbbbbbbbbbb", "eeeeeeeeeeeeeeee"),
        ],
        Some(TREE),
    );
    let none = said(
        1,
        &[shared("mycelium/src/b.rs", "bbbbbbbbbbbbbbbb", "")],
        Some(TREE),
    );
    let neither = said(1, &[shared("mycelium/src/b.rs", "", "")], Some(TREE));
    assert!(
        neither.contains("reads no id at the head and no id over")
            && neither.ends_with("the head is remade on main and gated again")
            && !neither.contains("still to run"),
        "a file with no id either way was read as one whose change is the same: {neither}"
    );
    assert!(
        moved.contains(
            "mycelium/src/b.rs's change reads bbbbbbbbbbbb at the head and eeeeeeeeeeee over"
        ) && moved.ends_with("the head is remade on main and gated again")
            && !moved.contains("still to run"),
        "a file whose id moved over the merge didn't remake the head: {moved}"
    );
    assert!(
        none.contains("reads bbbbbbbbbbbb at the head and no id over")
            && none.ends_with("the head is remade on main and gated again"),
        "a file with no id over the merge didn't remake the head: {none}"
    );
}

/// Lays `files`, each a path and its text, in `repo` as one commit,
/// and gives the commit.
fn laid(repo: &Path, files: &[(&str, &str)]) -> String {
    for (file, text) in files {
        let path = repo.join(file);
        fs::create_dir_all(path.parent().expect("a file's path has a folder")).unwrap();
        fs::write(path, text).unwrap();
    }
    git_in(repo, &["add", "-A"]);
    git_in(repo, &["commit", "-qm", "laid"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// The names `files` hold, as a head's change is handed on.
fn change(files: &[&str]) -> Vec<String> {
    files.iter().map(|&file| file.to_owned()).collect()
}

const PAGE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\n";

/// A page whose name git quotes where it isn't asked not to.
const QUOTED: &str = "mycelium/protocol/caf\u{e9} \"said\".md";

/// A repository, the base a head was cut at, the head and the files
/// it moves.
struct Cut {
    repo: PathBuf,
    base: String,
    head: String,
    moves: Vec<String>,
}

/// A repository named `name` whose head changes the last line of two
/// pages and of a file of code, and the one line of another, left at
/// the base for a main to be laid on.
fn cut(name: &str) -> Cut {
    let repo = scratch(name);
    let base = laid(
        &repo,
        &[
            ("mycelium/PROTOCOL.md", PAGE),
            (QUOTED, PAGE),
            ("mycelium/src/a.rs", "fn a() {}\n"),
            ("mycelium/src/b.rs", PAGE),
            ("other", "o\n"),
        ],
    );
    let ended = PAGE.replace("nine", "nine, said the head");
    let head = laid(
        &repo,
        &[
            ("mycelium/PROTOCOL.md", &ended),
            (QUOTED, &ended),
            ("mycelium/src/a.rs", "fn a() { head(); }\n"),
            ("mycelium/src/b.rs", &ended),
        ],
    );
    git_in(&repo, &["checkout", "-q", &base]);
    let moves = change(&[
        "mycelium/PROTOCOL.md",
        QUOTED,
        "mycelium/src/a.rs",
        "mycelium/src/b.rs",
    ]);
    Cut {
        repo,
        base,
        head,
        moves,
    }
}

/// A main cut from `cut`'s base that changes `file`'s line `line` of
/// [`PAGE`].
fn main_moving(cut: &Cut, file: &str, line: &str) -> String {
    git_in(&cut.repo, &["checkout", "-q", &cut.base]);
    laid(
        &cut.repo,
        &[(file, &PAGE.replace(line, &format!("{line}, said main")))],
    )
}

/// The id the folder's binding makes of what `to` changes in `file`
/// from `from`, by its own two commands, the first twelve letters.
fn bound_id(repo: &Path, from: &str, to: &str, file: &str) -> String {
    let diff = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["diff", "--relative=mycelium", from, to, "--", file])
        .output()
        .unwrap()
        .stdout;
    let mut id = crate::gits::git()
        .args(["patch-id", "--stable"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    id.stdin.take().unwrap().write_all(&diff).unwrap();
    let said = String::from_utf8(id.wait_with_output().unwrap().stdout).unwrap();
    said[..12].to_owned()
}

#[test]
fn a_clean_merge_that_moves_a_files_id_remakes_the_head_and_one_of_code_asks_the_library() {
    let cut = cut("which-ids");
    let Cut { repo, head, .. } = &cut;
    // Two lines over the head's own: git merges it with no conflict,
    // and the head's change then reads main's line beside it.
    let near = main_moving(&cut, "mycelium/PROTOCOL.md", "seven");
    let code = main_moving(&cut, "mycelium/src/b.rs", "one");
    let id = bound_id(repo, &cut.base, head, "mycelium/src/b.rs");
    let [near, code] =
        [near, code].map(|main| here(repo, head, &main, &cut.moves).unwrap_or_default());
    fs::remove_dir_all(repo).unwrap();
    assert!(
        near.contains("git merges the two as the tree")
            && near.ends_with("a file's id moved, so the head is remade on main and gated again"),
        "a main that moved a line beside the head's own, merged with no conflict, wasn't \
         read as a moved id: {near}"
    );
    assert!(
        code.contains("and with it 1 of the 4 files")
            && code.contains(&format!("(mycelium/src/b.rs {id})"))
            && code.contains("where the head touches the crate's code, the library's tests")
            && !code.contains("--test written"),
        "a main that moved a file of code elsewhere in it wasn't read as the library's \
         run, the file's id the binding's own, {id}: {code}"
    );
}

#[test]
fn asked_below_the_top_or_of_a_name_git_quotes_a_head_is_read_as_from_the_top() {
    let cut = cut("which-below");
    let Cut { repo, head, .. } = &cut;
    let main = main_moving(&cut, QUOTED, "one");
    let top = here(repo, head, &main, &cut.moves).unwrap_or_default();
    let below = here(&repo.join("mycelium/src"), head, &main, &cut.moves).unwrap_or_default();
    fs::remove_dir_all(repo).unwrap();
    assert!(
        top.contains("and with it 1 of the 4 files") && top.contains("--test written"),
        "a main that moved a page whose name git quotes wasn't read as moving it: {top}"
    );
    assert_eq!(
        below, top,
        "asked from a folder below the top, a head was told another road"
    );
}

#[test]
fn a_head_is_read_from_its_base_with_main_and_its_ids_are_gits_own_made_both_ways() {
    let cut = cut("which-read");
    let Cut {
        repo,
        base,
        head,
        moves,
    } = &cut;
    let beside = laid(repo, &[("other", "main moved this\n")]);
    let page = laid(
        repo,
        &[(
            "mycelium/PROTOCOL.md",
            &PAGE.replace("one", "one, said main"),
        )],
    );
    let clash = laid(repo, &[("mycelium/src/a.rs", "fn a() { main(); }\n")]);
    let id = bound_id(repo, base, head, "mycelium/PROTOCOL.md");
    let [beside, page, clash, unread] = [&beside, &page, &clash, "no-such-main"]
        .map(|main| here(repo, head, main, moves).unwrap_or_default());
    let unasked = here(repo, head, base, &change(&["other", "tools/a"]));
    fs::remove_dir_all(repo).unwrap();
    assert!(
        beside.contains("and with it none of the 4 files") && beside.contains(&base[..12]),
        "a main that moved another file alone was read as moving the head's: {beside}"
    );
    assert!(
        page.contains("and with it 1 of the 4 files")
            && page.contains(&format!("(mycelium/PROTOCOL.md {id})"))
            && page.contains("--test written"),
        "a main that moved one page of the head's elsewhere in it wasn't read as pages \
         alone, the page's id the binding's own, {id}, both ways: {page}"
    );
    assert!(
        unread.contains("wasn't read here, so that is its writer's to read")
            && !unread.contains("stand"),
        "a main git couldn't name was read as a road: {unread}"
    );
    assert!(
        clash.contains("git merges the two only with a conflict"),
        "a main that moved the head's own line wasn't read as a conflict: {clash}"
    );
    assert_eq!(
        unasked, None,
        "a head that moves nothing under mycelium/ was told of its road"
    );
}
