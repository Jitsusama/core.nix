//! The cases of a pass lent to a head made again: which earlier head
//! lends one, what the head is told, and what its yes says of it.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::tests::{change, folder, left, line};
use super::super::{at, its_own};
use super::*;
use crate::tests::{git_in, scratch};

/// The file of Rust each case's head changes.
const RUST: &str = "mycelium/src/lib.rs";

/// Write each of `files` in `repo` as the words beside it, and give
/// the commit that holds them on the line `repo` stands on.
fn laid_as(repo: &Path, files: &[(&str, &str)]) -> String {
    for (file, words) in files {
        let path = repo.join(file);
        fs::create_dir_all(path.parent().expect("a file has a folder")).unwrap();
        fs::write(path, words).unwrap();
    }
    git_in(repo, &["add", "-A"]);
    git_in(repo, &["commit", "-qm", "laid"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository where a head and main each rewrote a row of `page`,
/// one beside the other, so git merges the two only with a conflict
/// there, and the head was made again on main by hand.
struct Recut {
    repo: PathBuf,
    /// Where the earlier head was cut from main.
    base: String,
    /// The head that was gated, cut from `base`.
    earlier: String,
    main: String,
    /// The head made again on `main`: the earlier head's Rust, and
    /// both rows.
    again: String,
    /// One made again with another line of Rust than the earlier
    /// head's.
    astray: String,
}

/// A [`Recut`] named for `case`, whose rows are `page`'s and whose
/// main holds each of `before` from the base on.
fn recut_over(case: &str, page: &str, before: &[(&str, &str)]) -> Recut {
    let repo = scratch(case);
    let rows = |one: &str, two: &str| format!("{one}\n{two}\nthree\n");
    let first = rows("one", "two");
    let mut held = vec![(page, first.as_str()), (RUST, "fn a() {}\n")];
    held.extend_from_slice(before);
    let base = laid_as(&repo, &held);
    let made = "fn a() {}\nfn b() {}\n";
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let earlier = laid_as(&repo, &[(page, &rows("one", "two, its own")), (RUST, made)]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid_as(&repo, &[(page, &rows("one, main's", "two")), ("other", "")]);
    let both = rows("one, main's", "two, its own");
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let again = laid_as(&repo, &[(page, &both), (RUST, made)]);
    git_in(&repo, &["checkout", "-q", "-b", "astray", "main"]);
    let astray = laid_as(&repo, &[(page, &both), (RUST, "fn a() {}\nfn c() {}\n")]);
    Recut {
        repo,
        base,
        earlier,
        main,
        again,
        astray,
    }
}

/// Keep a pass of the gate's at `head` in `folder`, under the name
/// the gate gives that head's log.
fn pass_at(folder: &Path, head: &str, rc: &str) {
    let log = left(rc, &line(head, "none"))
        .log
        .expect("a run leaves a log");
    fs::write(folder.join(format!("gate-{}.log", &head[..8])), log).unwrap();
}

#[test]
fn a_head_made_again_with_only_a_page_apart_is_lent_the_earlier_heads_gate_and_says_so() {
    let page = "mycelium/RETRIES.md";
    let made = recut_over("lent-gate", page, &[]);
    let (repo, main) = (made.repo.as_path(), made.main.as_str());
    let folder = folder("lent-gate");
    pass_at(&folder, &made.earlier, "rc=0");
    let files = change(&[page, RUST]);
    let passed = |lender: &str| its_own(repo, lender, main, &files, Some(&folder));
    let asked = |head: &str| {
        let owed = "it owes its gate".to_owned();
        or(repo, (head, main), &folder, owed, &passed, true)
    };
    let (earlier, onto) = (short(&made.earlier), short(main));
    let log = format!("gate-{}.log", &made.earlier[..8]);

    let astray = asked(&made.astray);
    assert_eq!(
        (astray, with(&[], &[])),
        (
            Err(format!(
                "it owes its gate; {log} there is a pass at {earlier}, which lends this head \
                 nothing: git's merge of {earlier} with {onto}, this head's base on main, \
                 differs from this head's tree in {RUST}, which is no page of mycelium's"
            )),
            Vec::new()
        ),
        "a head whose Rust is another than the earlier head's was lent its gate, or wasn't \
         told which file is no page"
    );

    let told = asked(&made.again)
        .expect("only a page is apart")
        .unwrap_or_default();
    let lent = format!(
        "; {} has no run of its own and is lent that one: its tree differs from git's merge \
         of {earlier} with {onto}, its own base on main, only in the pages RETRIES.md, which \
         no pass read, so mycelium-says-its-pages, mycelium-protocol-reads-as-one, \
         mycelium-markdown-is-clean are built at what it lands as",
        short(&made.again)
    );
    assert!(
        told.starts_with(&format!("the writers' gate passed at {earlier}"))
            && told.ends_with(&lent),
        "a head made again with one page apart wasn't told whose gate it is lent: {told}"
    );
    assert_eq!(
        with(&[], &["a-check".to_owned()]),
        ["a-check", PAGES[0], PAGES[1], PAGES[2]],
        "the checks that read the page weren't built at what the head lands as"
    );
    assert_eq!(
        beside("ready: yes"),
        format!(
            "ready: yes; lent to it, a head made again, from git's merge of an earlier one \
             with its base on main: the writers' gate that passed at {earlier}, by {log}, \
             only in the pages RETRIES.md apart"
        ),
        "the line of a yes didn't say the gate was lent, by which head and log, and the page"
    );
    assert_eq!(
        [stamped(62), stamped(60), stamped(30)],
        [
            format!(", lent by {earlier}: {log}; apart in RETRIES.md"),
            format!(", lent by {earlier}: {log}; apart in 1 page"),
            format!(", lent by {earlier}"),
        ],
        "the status didn't say the lender, the log and the page in the room it had"
    );
    // Asked as `ready` asks, the same is said wherever this is built.
    let builds = crate::ready::merged::builds_here();
    let named = Some(folder.as_os_str());
    assert_eq!(
        at(repo, &made.again, main, &files, named).is_ok(),
        builds,
        "the head's ask didn't read the folder's other logs for a lender"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(repo);
}

#[test]
fn a_head_whose_own_run_failed_is_never_lent_another_heads_pass() {
    let page = "mycelium/RETRIES.md";
    let made = recut_over("lent-own-failed", page, &[]);
    let folder = folder("lent-own-failed");
    pass_at(&folder, &made.earlier, "rc=0");
    pass_at(&folder, &made.again, "rc=1");
    let files = change(&[page, RUST]);
    let said = at(
        &made.repo,
        &made.again,
        &made.main,
        &files,
        Some(folder.as_os_str()),
    );
    let refused = said.expect_err("its own run ended 1");
    assert!(
        refused.contains("its log ends this head's own run with rc=1") && !refused.contains("lend"),
        "a head whose own run failed was read against another head's log: {refused}"
    );
    assert_eq!(
        beside("ready: yes"),
        "ready: yes",
        "a pass was kept as lent to a head whose own run failed"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&made.repo);
}

#[test]
fn a_second_step_is_lent_only_across_pages_a_machine_that_reads_them_builds() {
    let page = "mycelium/protocol/the-socket.md";
    let made = recut_over("lent-step", page, &[]);
    let repo = made.repo.as_path();
    let earlier = (made.base.as_str(), made.earlier.as_str());
    let over = |head: &str, builds| kept(repo, earlier, (&made.main, head), builds);
    assert_eq!(
        over(&made.again, true),
        Ok(vec![page.to_owned()]),
        "a head made again with one page apart wasn't read as the earlier head's change"
    );
    let unbuilt = over(&made.again, false).expect_err("no check reads the page here");
    assert!(
        unbuilt.ends_with(
            "differs from this head's tree in the pages protocol/the-socket.md, and this \
             machine builds none of the checks that read them"
        ),
        "a pass was lent across a page on a machine that builds no check of it: {unbuilt}"
    );
    assert!(
        over(&made.astray, true).is_err(),
        "a head with another line of Rust was read as the earlier head's change"
    );
    // The earlier head's base isn't under a head cut before it.
    let older = kept(
        repo,
        (&made.main, &made.again),
        (&made.base, &made.earlier),
        true,
    );
    assert_eq!(
        older,
        Err(format!(
            "its base on main, {}, isn't under this head's, {}",
            short(&made.main),
            short(&made.base)
        )),
        "a head was lent a pass by one cut from a later main than its own"
    );
    // A step is kept as lent only by a commit the ask stands on.
    let lent = recut(repo, &made.main, &made.earlier, &made.again);
    let built = if lent { PAGES.to_vec() } else { Vec::new() };
    assert_eq!(
        (lent, with(&[&made.earlier], &[])),
        (crate::ready::merged::builds_here(), change(&built)),
        "the earlier head's second step wasn't lent across the page, or its checks unbuilt"
    );
    assert_eq!(
        with(&[&made.astray], &[]),
        Vec::<String>::new(),
        "a second step no pass of this ask's lent was kept as lent"
    );
    let _ = fs::remove_dir_all(repo);
}

#[test]
fn a_folders_note_apart_lends_only_while_no_rust_takes_a_note_in() {
    let note = "mycelium/src/README.md";
    let made = recut_over("lent-note", note, &[]);
    let earlier = (made.base.as_str(), made.earlier.as_str());
    let pages = kept(&made.repo, earlier, (&made.main, &made.again), true);
    assert_eq!(
        pages.as_deref().map(checks),
        Ok(vec![PAGES[0], PAGES[1], PAGES[2], NOTES]),
        "a folder's note apart didn't lend, or the check that reads notes wasn't built"
    );
    let _ = fs::remove_dir_all(&made.repo);

    let taker = (
        "mycelium/src/taker.rs",
        "const NOTE: &str = include_str!(\"README.md\");\n",
    );
    let taken = recut_over("lent-note-taken", note, &[taker]);
    let earlier = (taken.base.as_str(), taken.earlier.as_str());
    let refused = kept(&taken.repo, earlier, (&taken.main, &taken.again), true)
        .expect_err("a file of Rust takes a note in");
    assert!(
        refused.ends_with(
            "differs from this head's tree in mycelium/src/README.md, a folder's note, and \
             mycelium/src/taker.rs is read to take one in for the compiler"
        ),
        "a note apart lent a pass though Rust takes a note in for the compiler: {refused}"
    );
    let _ = fs::remove_dir_all(&taken.repo);
}
