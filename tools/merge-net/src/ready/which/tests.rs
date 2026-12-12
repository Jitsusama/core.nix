//! The cases of which road a head under mycelium's folder is on: what
//! each of the three is told, what a head that is on none is told, and
//! that the ids are git's own, made both ways.

use std::fs;
use std::path::Path;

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
        said.contains("main, 019dc5221e57, has moved none of the 3 files")
            && said.contains("since 19d3faf73563's base, 6a2d2e0300a1")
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
        said.contains("has moved 3 of the 5 files")
            && said.contains("as the tree 498949af634f")
            && said.contains("mycelium/protocol/the-socket.md bbbbbbbbbbbb")
            && said.contains("`cargo test --test written --test sources --test pinned` and rumdl")
            && !said.contains("the library's tests whole"),
        "a head of which main moved pages alone wasn't left the pages' programs to run on \
         the merge's tree, its ids said: {said}"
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
            && said.contains("the library's tests whole and every test program the head adds")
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

#[test]
fn a_head_is_read_from_its_base_with_main_and_its_ids_are_gits_own_made_both_ways() {
    let repo = scratch("which-read");
    let base = laid(
        &repo,
        &[
            ("mycelium/PROTOCOL.md", PAGE),
            ("mycelium/src/a.rs", "fn a() {}\n"),
            ("other", "o\n"),
        ],
    );
    let head = laid(
        &repo,
        &[
            (
                "mycelium/PROTOCOL.md",
                &PAGE.replace("nine", "nine, said the head"),
            ),
            ("mycelium/src/a.rs", "fn a() { head(); }\n"),
        ],
    );
    let moves = change(&["mycelium/PROTOCOL.md", "mycelium/src/a.rs"]);
    git_in(&repo, &["checkout", "-q", &base]);
    let beside = laid(&repo, &[("other", "main moved this\n")]);
    let page = laid(
        &repo,
        &[(
            "mycelium/PROTOCOL.md",
            &PAGE.replace("one", "one, said main"),
        )],
    );
    let clash = laid(&repo, &[("mycelium/src/a.rs", "fn a() { main(); }\n")]);
    let at_head = git_in(
        &repo,
        &[
            "diff",
            "--relative=mycelium",
            &base,
            &head,
            "--",
            "mycelium/PROTOCOL.md",
        ],
    );
    let [beside, page, clash] =
        [beside, page, clash].map(|main| here(&repo, &head, &main, &moves).unwrap_or_default());
    let unasked = here(&repo, &head, &base, &change(&["other", "tools/a"]));
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        beside.contains("has moved none of the 2 files") && beside.contains(&base[..12]),
        "a main that moved another file alone was read as moving the head's: {beside}"
    );
    assert!(
        !at_head.is_empty()
            && page.contains("has moved 1 of the 2 files")
            && page.contains("(mycelium/PROTOCOL.md ")
            && page.contains("--test written"),
        "a main that moved one page of the head's elsewhere in it wasn't read as pages \
         alone, the page's id the same both ways: {page}"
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
