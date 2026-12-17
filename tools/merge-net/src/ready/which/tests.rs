//! The cases of which road a head under mycelium's folder is on: what
//! each of the three is told, what a head that is on none is told,
//! that the ids are git's own, made both ways, and what a folder's
//! note asks, read by its own lines where main laid a row beside.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::*;
use crate::tests::{git_in, scratch};

/// The link's tests' note.
pub(super) const LINKS: &str = "mycelium/src/link/tests/README.md";

const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";
const MAIN: &str = "019dc5221e5766874eae6b68afe3e7082cd9738a";
const BASE: &str = "6a2d2e0300a13c0086959ca5eb5f51c5f8dfc0fa";
pub(super) const TREE: &str = "498949af634f1fb7a8f2ad3b9a9d5ab1c2c3d4e5";

/// A file main moved too, whose change reads `at_head` at the head
/// and `merged` over the merge.
pub(super) fn shared(file: &str, at_head: &str, merged: &str) -> Shared {
    let id = |id: &str| (!id.is_empty()).then(|| id.to_owned());
    Shared {
        file: file.to_owned(),
        at_head: id(at_head),
        merged: id(merged),
        note: false,
        list: false,
        own: None,
    }
}

/// What a head moving `moves` files is told where main moved
/// `shared` of them and git merged the two as `tree`.
pub(super) fn said(moves: usize, shared: &[Shared], tree: Option<&str>) -> String {
    told(&Under {
        head: HEAD,
        main: MAIN,
        base: BASE,
        moves,
        shared,
        counted: None,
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

/// Each reader of a page that the run of pages alone names, as
/// `mycelium/AGENTS.md` tells that run. The crate's own case, in
/// `mycelium/scripts/protocol-pages-test.sh`, holds that line to the
/// readers its tree shows. No case holds these to that line: each
/// crate's checks are built without the other's files, so a reader
/// named there is written here by hand.
const READERS: [&str; 5] = [
    "--test written",
    "--test mission_written",
    "--test idle_written",
    "`bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` from mycelium/",
    "rumdl",
];

#[test]
fn pages_alone_moved_leave_each_reader_of_a_page_to_run_and_no_other_program() {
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
    let (_, run) = said
        .split_once("made since main last moved one of them: ")
        .expect("what is still to run is told last");
    let (run, _) = run
        .split_once(", main having moved pages alone")
        .expect("the run of pages alone says that it is");
    let left: Vec<&str> = (READERS.iter().copied())
        .filter(|reader| !run.contains(reader))
        .collect();
    assert!(
        left.is_empty(),
        "a head of which main moved pages alone wasn't left each reader of a page to run: \
         {left:?} left out of: {run}"
    );
    let programs = (READERS.iter()).filter(|reader| reader.starts_with("--test "));
    assert_eq!(
        run.matches("--test ").count(),
        programs.count(),
        "the run of pages alone names a test program that reads no page: {run}"
    );
    assert!(
        said.contains("and with it 3 of the 5 files 19d3faf73563 moves under mycelium/;")
            && said.contains("as the tree 498949af634f")
            && said.contains("mycelium/protocol/the-socket.md bbbbbbbbbbbb")
            && said.contains("in the crate's shell and rumdl, main having moved pages alone,")
            && said.contains("where an earlier merge's tree was run, that tree's id, its main")
            && said.contains(
                "and with them, where the head touches the crate's code and no earlier merge's \
                 tree was run, the library's tests whole"
            )
            && said.contains("unless it ran on a merge's tree made since main last moved one")
            && said.contains("so a gate and a second step that passed stand;"),
        "a head of which main moved pages alone wasn't left the pages' run on the merge's \
         tree, its ids said: {said}"
    );
}

#[test]
fn only_the_two_pages_and_what_the_protocols_and_the_rows_folders_hold_are_pages() {
    let asked = [
        ("mycelium/PROTOCOL.md", true),
        ("mycelium/RETRIES.md", true),
        ("mycelium/protocol/the-socket.md", true),
        ("mycelium/retries/keeper-link-over-ssh.md", true),
        ("mycelium/retries/README.md", true),
        ("mycelium/AGENTS.md", false),
        ("mycelium/protocol.md", false),
        ("mycelium/retries.md", false),
        ("mycelium/tests/protocol/the-socket.md", false),
        ("mycelium/tests/retries/a-row.md", false),
        ("retries/a-row.md", false),
        ("mycelium/tests/library-readers.txt", false),
        ("mycelium/Cargo.toml", false),
        ("mycelium/Cargo.lock", false),
        ("mycelium/scripts/writers-gate.sh", false),
        ("mycelium/nix/tree.sh", false),
        ("mycelium/nix/counts.sh", false),
        ("PROTOCOL.md", false),
    ];
    let read = asked.map(|(file, _)| (file, page(file)));
    assert_eq!(
        read, asked,
        "a file was read as a page that the pages' run doesn't read, or one it reads wasn't"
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
pub(super) fn laid(repo: &Path, files: &[(&str, &str)]) -> String {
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
pub(super) fn change(files: &[&str]) -> Vec<String> {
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
pub(super) fn bound_id(repo: &Path, from: &str, to: &str, file: &str) -> String {
    id_by(repo, &[], from, to, file)
}

/// [`bound_id`], the diff asked for with `more` besides.
pub(super) fn id_by(repo: &Path, more: &[&str], from: &str, to: &str, file: &str) -> String {
    let diff = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["diff", "--relative=mycelium"])
        .args(more)
        .args([from, to, "--", file])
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
fn a_line_main_laid_beside_a_pages_own_asks_the_pages_run_and_code_moved_far_the_library() {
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
        near.contains("git merges the two with no conflict as the tree")
            && near.contains("where a file's id moved and its id made with `--unified=0`")
            && near.contains("stand and no owner's read is asked")
            && near.contains("`cargo test --test written")
            && !near.contains("remade"),
        "a main that moved a line of a page beside the head's own, merged with no \
         conflict, wasn't read as a moved id the page's own lines hold, the pages' run \
         still asked: {near}"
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

#[test]
fn only_a_readme_under_the_folders_src_or_tests_is_a_folders_note() {
    let asked = [
        ("mycelium/src/link/tests/README.md", true),
        ("mycelium/src/README.md", true),
        ("mycelium/tests/README.md", true),
        ("mycelium/tests/joined_rig/README.md", true),
        ("mycelium/README.md", false),
        ("mycelium/scripts/README.md", false),
        ("mycelium/protocol/README.md", false),
        ("mycelium/src/link/tests/NOTES.md", false),
        ("mycelium/src/link/README.md.rs", false),
        ("mycelium/srcs/README.md", false),
        ("src/README.md", false),
    ];
    let read = asked.map(|(file, _)| (file, note(file)));
    assert_eq!(
        read, asked,
        "a file was read as a folder's note that is none, or a folder's note wasn't"
    );
}

/// The link's tests' note, no Rust taking it in: where `beside`,
/// its id moved over the merge and its own lines' is the same both
/// ways.
fn note_read(beside: bool) -> Shared {
    let read = Shared {
        note: true,
        ..shared(LINKS, "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa")
    };
    if !beside {
        return read;
    }
    let own = Some("9999999999999999".to_owned());
    Shared {
        merged: Some("ffffffffffffffff".to_owned()),
        own: Some(Own {
            at_head: own.clone(),
            merged: own,
        }),
        ..read
    }
}

/// What a head whose id moved by lines beside its own is told of
/// its gate.
pub(super) const KEPT: &str = "so a gate and a second step that passed stand and no owner's read \
     is asked, the landing line saying both ids both ways; what lies beside the change is \
     judged by what is still to run, on that tree, on a machine lent for builds";

/// What a head is told of its gate where `file`, prose no program
/// runs, is its one file whose id moved by lines beside its own.
pub(super) fn kept_prose(file: &str) -> String {
    format!(
        "so a gate and a second step that passed stand and no owner's read is asked, the \
         landing line saying both ids both ways; no run reads the sense of what main laid \
         beside the change in {file}, which is prose no program runs, so the landing line \
         names it; still to run, on that tree, on a machine lent for builds"
    )
}

#[test]
fn a_search_for_rust_taking_a_note_in_that_failed_leaves_the_road_unread() {
    let failed = Err("git grep failed: no".to_owned());
    let taker = Ok(Some("mycelium/src/lib.rs".to_owned()));
    let unread = "whether Rust takes a folder's note in wasn't read: git grep failed: no";
    assert_eq!(
        [untaken(&Ok(None)), untaken(&taker), untaken(&failed)],
        [Ok(true), Ok(false), Err(unread.to_owned())],
        "a note was read as taken in or as not on a search that was never made, or one \
         that was made was read as the other"
    );
}

#[test]
fn a_note_beside_another_file_adds_rumdl_and_the_trees_rules_to_what_that_file_asks() {
    let code = shared("mycelium/src/a.rs", "dddddddddddddddd", "dddddddddddddddd");
    let page = shared(
        "mycelium/PROTOCOL.md",
        "bbbbbbbbbbbbbbbb",
        "bbbbbbbbbbbbbbbb",
    );
    let with = said(2, &[note_read(true), code.clone()], Some(TREE));
    let paged = said(2, &[note_read(false), page], Some(TREE));
    let without = said(2, &[code], Some(TREE));
    let kept = kept_prose(LINKS);
    assert!(
        with.contains(&format!(
            "({LINKS} aaaaaaaaaaaa at the head and ffffffffffff over that merge, and \
             999999999999 both ways by its own lines alone; mycelium/src/a.rs dddddddddddd \
             both ways), {kept}, unless it ran"
        )) && with.contains(
            "made since main last moved one of them: rumdl and `nix/tree.sh`, a folder's \
                 note being among them, whose name no Rust under mycelium/ holds beside an \
                 `include` macro; and, by the others, where the head touches the crate's \
                 code, the library's tests whole"
        ) && with.ends_with("the main it was made with and the counts, raw"),
        "a head of which main moved a note and a file of code wasn't left the library's \
         tests with rumdl and the tree's rules, the note's id said as its own lines': {with}"
    );
    assert!(
        paged.contains(
            "a folder's note being among them, whose name no Rust under mycelium/ holds \
             beside an `include` macro; and, by the others, `cargo test --test written"
        ) && !paged.contains("its own lines alone"),
        "a head of which main moved a note and a page wasn't left the pages' programs with \
         rumdl and the tree's rules: {paged}"
    );
    assert!(
        !without.contains("alone") && !without.contains("nix/tree.sh"),
        "a head that shares no note with main was told of one: {without}"
    );
}

#[test]
fn notes_alone_moved_leave_rumdl_and_the_trees_rules_and_no_test_to_run() {
    let other = Shared {
        file: "mycelium/tests/README.md".to_owned(),
        ..note_read(false)
    };
    let said = said(3, &[note_read(true), other], Some(TREE));
    assert!(
        said.contains(&kept_prose(LINKS))
            && said.contains(
                "made since main last moved one of them: rumdl and `nix/tree.sh`, and nothing \
                 more, main having moved of the head's files folders' notes alone, and no \
                 Rust under mycelium/ holding both an `include` macro and the name \
                 `README.md`, so none is read as taken in for the compiler and no test's \
                 result as moved with them;"
            )
            && said.ends_with("the landing line says that tree's id and the main it was made with")
            && !said.contains("library")
            && !said.contains("--test written"),
        "a head of which main moved notes alone was left a test to run, or not rumdl and \
         the tree's rules: {said}"
    );
}

/// A folder's note of six rows, a row a file.
const ROWS: &str = "- `a.rs`: a\n- `c.rs`: c\n- `e.rs`: e\n- `g.rs`: g\n- `i.rs`: i\n- `k.rs`: k\n";

/// A repository named `name` holding [`ROWS`] at `note` and `more`
/// besides, whose head lays a row for `d.rs` in the note and changes
/// a file of code, left at the base for a main to be laid on.
fn noted(name: &str, note: &str, more: &[(&str, &str)]) -> Cut {
    let repo = scratch(name);
    let mut base = vec![(note, ROWS), ("mycelium/src/a.rs", "fn a() {}\n")];
    base.extend_from_slice(more);
    let base = laid(&repo, &base);
    let head = laid(
        &repo,
        &[
            (note, &ROWS.replace("- `e.rs`", "- `d.rs`: d\n- `e.rs`")),
            ("mycelium/src/a.rs", "fn a() { head(); }\n"),
        ],
    );
    git_in(&repo, &["checkout", "-q", &base]);
    Cut {
        repo,
        base,
        head,
        moves: change(&[note, "mycelium/src/a.rs"]),
    }
}

/// A main cut from `cut`'s base whose `note` reads [`ROWS`] with
/// `old` made `new`.
fn main_noting(cut: &Cut, note: &str, old: &str, new: &str) -> String {
    git_in(&cut.repo, &["checkout", "-q", &cut.base]);
    laid(&cut.repo, &[(note, &ROWS.replace(old, new))])
}

/// What `cut`'s head is told against `main`.
fn road(cut: &Cut, main: &str) -> String {
    here(&cut.repo, &cut.head, main, &cut.moves).unwrap_or_default()
}

#[test]
fn a_row_main_laid_a_line_from_the_heads_own_leaves_the_note_its_id_and_the_head_its_road() {
    // One file holds an `include` macro and another the note's name:
    // neither holds both, so no Rust is read to take a note in.
    let cut = noted(
        "which-note",
        LINKS,
        &[
            (
                "mycelium/tests/reads.rs",
                "const PAGE: &str = include_str!(\"../PROTOCOL.md\");\n",
            ),
            (
                "mycelium/src/carry.rs",
                "const THEIRS: &str = \"README.md\";\n",
            ),
        ],
    );
    // One row between the two: git merges them with no conflict, and
    // the three lines around the head's row then hold main's.
    let beside = main_noting(&cut, LINKS, "- `g.rs`", "- `f.rs`: f\n- `g.rs`");
    // Past the three lines around the head's row: the first id holds.
    let far = main_noting(&cut, LINKS, "- `k.rs`: k\n", "- `k.rs`: k\n- `m.rs`: m\n");
    let around = bound_id(&cut.repo, &cut.base, &cut.head, LINKS);
    let own = id_by(&cut.repo, &["--unified=0"], &cut.base, &cut.head, LINKS);
    let told = road(&cut, &beside);
    let far = road(&cut, &far);
    let kept = kept_prose(LINKS);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        far.contains(&format!("({LINKS} {around})"))
            && far.contains("rumdl and `nix/tree.sh`, and nothing more")
            && !far.contains("its own lines alone")
            && !far.contains("library"),
        "a head whose note main laid a row in far from its own, the first id holding, \
         {around}, wasn't left rumdl and the tree's rules alone: {far}"
    );
    assert_ne!(
        around, own,
        "the note's id with no line around its change is the one with three"
    );
    assert!(
        told.contains("and with it 1 of the 2 files")
            && told.contains("git merges the two with no conflict as the tree")
            && told.contains(&format!("({LINKS} {around} at the head and "))
            && told.contains(&format!(
                " over that merge, and {own} both ways by its own lines alone), {kept}, \
                 unless it ran"
            ))
            && told.contains("rumdl and `nix/tree.sh`, and nothing more")
            && !told.contains("library")
            && !told.contains("remade"),
        "a head whose note main laid a row in, a line from its own, wasn't left its road, \
         the note's own lines' id, {own}, said the same both ways: {told}"
    );
}

#[test]
fn a_note_main_reworded_a_row_of_keeps_the_head_its_road_and_its_own_row_laid_too_remakes_it() {
    let cut = noted("which-note-taken", LINKS, &[]);
    // Two rows below the head's own, reworded: no conflict, a line
    // of main's taken out, and the head's own row as it was.
    let reworded = main_noting(&cut, LINKS, "- `g.rs`: g", "- `g.rs`: g, said main");
    let same_place = main_noting(&cut, LINKS, "- `e.rs`", "- `dd.rs`: dd\n- `e.rs`");
    // The head's own row, laid by main too: git merges the two as
    // one row, and over that merge the head changes nothing.
    let same_row = main_noting(&cut, LINKS, "- `e.rs`", "- `d.rs`: d\n- `e.rs`");
    let own = id_by(&cut.repo, &["--unified=0"], &cut.base, &cut.head, LINKS);
    let [reworded, same_place, same_row] =
        [reworded, same_place, same_row].map(|main| road(&cut, &main));
    let kept = kept_prose(LINKS);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        reworded.contains(&format!(
            " over that merge, and {own} both ways by its own lines alone), {kept}, unless \
             it ran"
        )) && reworded.contains("rumdl and `nix/tree.sh`, and nothing more")
            && !reworded.contains("remade"),
        "a note main reworded a row of, beside the head's own, whose own lines' id, \
         {own}, is the same both ways, didn't leave the head its road: {reworded}"
    );
    assert!(
        same_row.contains("at the head and no id over that merge")
            && same_row.ends_with(&format!(
                "of its own lines alone, reads {own} at the head and no id over that \
                 merge), so the head is remade on main and gated again"
            )),
        "a note whose own lines aren't the head's over the merge kept its road, or the \
         head wasn't told both ids both ways: {same_row}"
    );
    assert!(
        same_place.contains("git merges the two only with a conflict")
            && same_place.ends_with("the head is remade on main and gated again"),
        "a note main laid a row in at the head's own place wasn't a conflict: {same_place}"
    );
}

#[test]
fn a_note_rust_takes_in_asks_the_librarys_tests_and_the_scripts_readme_remakes_the_head() {
    let taken = noted(
        "which-note-rust",
        LINKS,
        &[(
            "mycelium/src/said.rs",
            "const SAID: &str =\n    include_str!(\n        \"link/tests/README.md\"\n    );\n",
        )],
    );
    let scripts = "mycelium/scripts/README.md";
    let outside = noted("which-note-outside", scripts, &[]);
    // Past the lines around the head's row, so the first id holds.
    let far = main_noting(&taken, LINKS, "- `k.rs`: k\n", "- `k.rs`: k\n- `m.rs`: m\n");
    let far = road(&taken, &far);
    let [taken, outside] = [(&taken, LINKS), (&outside, scripts)].map(|(cut, note)| {
        let main = main_noting(cut, note, "- `g.rs`", "- `f.rs`: f\n- `g.rs`");
        let told = road(cut, &main);
        fs::remove_dir_all(&cut.repo).unwrap();
        told
    });
    assert!(
        far.contains("the library's tests whole") && !far.contains("nix/tree.sh"),
        "a note that Rust takes in, its id unmoved, asked for no test of the library: {far}"
    );
    assert!(
        taken.contains(KEPT)
            && taken.contains("the library's tests whole")
            && !taken.contains("nix/tree.sh")
            && !taken.contains("a folder's note")
            && !taken.contains("remade"),
        "a note that Rust takes in, main having laid a row beside the head's own, wasn't \
         read by its own lines and left to the library's tests as code is, or was left a \
         note's two runs: {taken}"
    );
    assert!(
        outside.contains(": a file's id moved, and only Rust, a page, a folder's note, ")
            && outside.ends_with("so the head is remade on main and gated again")
            && !outside.contains("stand"),
        "the scripts' README, which a check holds to the scripts, main having laid a row \
         beside the head's own, was read by its own lines as prose is: {outside}"
    );
}
