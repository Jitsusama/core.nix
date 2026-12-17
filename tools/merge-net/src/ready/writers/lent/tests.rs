//! The cases of a pass lent to a head made again: which earlier head
//! lends one, what the head is told, and what its yes says of it.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::tests::{change, folder, left, line};
use super::super::{at, its_own};
use super::*;
use crate::earlier::reads::Pass;
use crate::ready::Before;
use crate::tests::{git_in, scratch};

/// The file of Rust each case's head changes.
const RUST: &str = "mycelium/src/lib.rs";

/// What a head with no gate of its own is owed, in each case's words.
const OWED: &str = "it owes its gate";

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

/// A repository where a head and main each rewrote a row of a page,
/// one beside the other, so git merges the two only with a conflict
/// there, and the head was made again on main by hand.
struct Recut {
    repo: PathBuf,
    /// The page both rewrote, and with [`RUST`] the head's change.
    files: Vec<String>,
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

/// A [`Recut`] named for `case`, whose rows are `page`'s, whose main
/// holds each of `before` from the base on and has since laid the
/// file `since` beside its row.
fn recut_over(case: &str, page: &str, before: &[(&str, &str)], since: &str) -> Recut {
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
    let main = laid_as(&repo, &[(page, &rows("one, main's", "two")), (since, "")]);
    let both = rows("one, main's", "two, its own");
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let again = laid_as(&repo, &[(page, &both), (RUST, made)]);
    git_in(&repo, &["checkout", "-q", "-b", "astray", "main"]);
    let astray = laid_as(&repo, &[(page, &both), (RUST, "fn a() {}\nfn c() {}\n")]);
    Recut {
        repo,
        files: change(&[page, RUST]),
        base,
        earlier,
        main,
        again,
        astray,
    }
}

impl Recut {
    /// What `head`, owed its gate, is told by the logs in `folder`,
    /// on a machine that builds the checks that read a page.
    fn lent_in(&self, folder: &Path, head: &str) -> Result<Option<String>, String> {
        let (repo, main) = (self.repo.as_path(), self.main.as_str());
        let passed = |lender: &str| its_own(repo, lender, main, &self.files, Some(folder));
        or(repo, (head, main), folder, OWED.to_owned(), &passed, true)
    }

    /// The pages `head` is apart in from the merge the earlier head
    /// lends by, where `builds` says this machine builds their checks.
    fn apart_in(&self, head: &str, builds: bool) -> Result<Vec<String>, String> {
        let earlier = (self.base.as_str(), self.earlier.as_str());
        kept(&self.repo, earlier, (&self.main, head), builds)
    }
}

/// Keep the log of a gate's run at `head` that ended `rc` with `tip`
/// laid over it in `folder`, under the name the gate gives that
/// head's log, and give that name.
fn log_at(folder: &Path, head: &str, rc: &str, tip: &str) -> String {
    let log = left(rc, &line(head, tip)).log.unwrap_or_default();
    let name = format!("gate-{}.log", &head[..8]);
    fs::write(folder.join(&name), log).expect("the log wasn't written");
    name
}

#[test]
fn a_head_made_again_with_only_a_page_apart_is_lent_the_earlier_heads_gate_and_says_so() {
    let made = recut_over("lent-gate", "mycelium/RETRIES.md", &[], "other");
    let folder = folder("lent-gate");
    let log = log_at(&folder, &made.earlier, "rc=0", "none");
    let (earlier, onto) = (short(&made.earlier), short(&made.main));

    assert_eq!(
        (made.lent_in(&folder, &made.astray), with(&[], &[])),
        (
            Err(format!(
                "{OWED}; {log} there is a pass at {earlier}, which lends this head \
                 nothing: git's merge of {earlier} with {onto}, this head's base on main, \
                 differs from this head's tree in {RUST}, which is no page of mycelium's; \
                 so lay the gate again, at this head"
            )),
            Vec::new()
        ),
        "a head whose Rust is another than the earlier head's was lent its gate, or wasn't \
         told which file is no page and what to do"
    );

    let told = made.lent_in(&folder, &made.again);
    let told = told.expect("only a page is apart").unwrap_or_default();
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
             only in the pages RETRIES.md apart; it merges as it stands, and made again \
             with any other file apart it lays its gate and its second step again"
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
    assert_eq!(
        logs(&folder, &made.astray),
        [(log, made.earlier.clone())],
        "a head that was lent a gate left a log of its own, which could lend on"
    );
    // Asked as `ready` asks, it is lent wherever the pages' checks are built.
    let named = Some(folder.as_os_str());
    assert_eq!(
        at(&made.repo, &made.again, &made.main, &made.files, named).is_ok(),
        crate::ready::merged::builds_here(),
        "the head's ask didn't read the folder's other logs for a lender"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&made.repo);
}

#[test]
fn a_gate_main_has_moved_a_file_of_between_the_two_bases_lends_nothing() {
    let moved = "mycelium/scripts/writers-gate.sh";
    let made = recut_over("lent-regated", "mycelium/RETRIES.md", &[], moved);
    let folder = folder("lent-regated");
    let log = log_at(&folder, &made.earlier, "rc=0", "none");
    assert_eq!(
        made.lent_in(&folder, &made.again),
        Err(format!(
            "{OWED}; {log} there is a pass at {}, which lends this head nothing: main moved \
             {moved}, which the gate is made of, between that head's base and this one's; \
             so lay the gate again, at this head",
            short(&made.earlier)
        )),
        "a gate run before main moved its own script was lent to a head cut after"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&made.repo);
}

/// The two scripts that cut and test the pages, which stand in the
/// folder of the gate's scripts, though the gate is made of neither.
const OF_THE_PAGES: [&str; 2] = [
    "mycelium/scripts/protocol-pages-test.sh",
    "mycelium/scripts/protocol-pages.sh",
];

#[test]
fn a_gate_is_lent_across_a_script_of_the_pages_that_main_moved_between_the_two_bases() {
    let cases = ["lent-past-cases", "lent-past-cut"];
    for (case, moved) in cases.into_iter().zip(OF_THE_PAGES) {
        let made = recut_over(case, "mycelium/RETRIES.md", &[], moved);
        let folder = folder(case);
        log_at(&folder, &made.earlier, "rc=0", "none");
        let told = made.lent_in(&folder, &made.again);
        assert!(
            matches!(&told, Ok(Some(told)) if told.contains("is lent that one")),
            "a head made again once main moved {moved}, which the gate isn't made of, wasn't \
             lent the earlier head's gate: {told:?}"
        );
        let _ = fs::remove_dir_all(&folder);
        let _ = fs::remove_dir_all(&made.repo);
    }
}

#[test]
fn a_gate_main_moved_a_script_of_lends_nothing_though_it_moved_one_of_the_pages_too() {
    let repo = scratch("lent-past-both");
    // Git says what moved in the order of its bytes, so the gate's
    // script here is one that comes after both of the pages': were it
    // to come before, a mend that read only the first file moved
    // would pass this case too.
    let gate = "mycelium/scripts/writers-gate.sh";
    let base = laid_as(&repo, &[(RUST, "fn a() {}\n")]);
    let moved = [(OF_THE_PAGES[0], ""), (OF_THE_PAGES[1], ""), (gate, "")];
    let branched = laid_as(&repo, &moved);
    assert_eq!(
        regated(&repo, &base, &branched),
        Err(format!(
            "main moved {gate}, which the gate is made of, between that head's base and \
             this one's"
        )),
        "a gate whose own script main moved wasn't held back by it, or was held back by a \
         script of the pages"
    );
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn a_gate_lends_nothing_where_main_moved_a_file_of_the_change_that_is_no_page() {
    let (page, more) = ("mycelium/RETRIES.md", "mycelium/src/more.rs");
    let rows = |one: &str, two: &str| format!("{one}\n{two}\nthree\n");
    let lines = |first: &str, last: &str| format!("{first}\n2\n3\n4\n5\n6\n{last}\n");
    let rust = "fn a() {}\nfn b() {}\n";
    let repo = scratch("lent-moved-code");
    let first = (rows("one", "two"), lines("1", "7"));
    let base = laid_as(
        &repo,
        &[(page, &first.0), (more, &first.1), (RUST, "fn a() {}\n")],
    );
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let its = (rows("one", "two, its own"), lines("1", "7, its own"));
    let earlier = laid_as(&repo, &[(page, &its.0), (more, &its.1), (RUST, rust)]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let mains = (rows("one, main's", "two"), lines("1, main's", "7"));
    let main = laid_as(&repo, &[(page, &mains.0), (more, &mains.1)]);
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let both = (
        rows("one, main's", "two, its own"),
        lines("1, main's", "7, its own"),
    );
    let again = laid_as(&repo, &[(page, &both.0), (more, &both.1), (RUST, rust)]);
    let made = Recut {
        repo,
        files: change(&[page, more, RUST]),
        base,
        earlier,
        main,
        again,
        astray: String::new(),
    };
    let folder = folder("lent-moved-code");
    let log = log_at(&folder, &made.earlier, "rc=0", "none");
    // Git merges main's line and the head's with no conflict: the
    // trees agree but for the page, and still no gate read the file.
    assert_eq!(
        made.apart_in(&made.again, true),
        Ok(vec![page.to_owned()]),
        "the two trees are apart in more than the page, which proves nothing of main's move"
    );
    assert_eq!(
        made.lent_in(&folder, &made.again),
        Err(format!(
            "{OWED}; {log} there is a pass at {}, which lends this head nothing: main moved \
             {more}, a file of this change that is no page, between that head's base and \
             this one's, which no gate read as it lands; so lay the gate again, at this head",
            short(&made.earlier)
        )),
        "a gate was lent across a file of the change main moved between the two bases"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&made.repo);
}

#[test]
fn a_log_that_is_no_pass_lends_nothing_and_a_head_whose_own_run_failed_is_lent_none() {
    let made = recut_over("lent-own-failed", "mycelium/RETRIES.md", &[], "other");
    let folder = folder("lent-own-failed");
    for (rc, tip) in [("rc=1", "none"), ("rc=0", "a-tip")] {
        log_at(&folder, &made.earlier, rc, tip);
        assert_eq!(
            made.lent_in(&folder, &made.again),
            Err(OWED.to_owned()),
            "a log of the earlier head's that ended {rc} with the tip {tip} lent its gate"
        );
    }
    log_at(&folder, &made.earlier, "rc=0", "none");
    log_at(&folder, &made.again, "rc=1", "none");
    let named = Some(folder.as_os_str());
    let refused = at(&made.repo, &made.again, &made.main, &made.files, named)
        .expect_err("its own run ended 1");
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
    let made = recut_over("lent-step", page, &[], "other");
    assert_eq!(
        made.apart_in(&made.again, true),
        Ok(vec![page.to_owned()]),
        "a head made again with one page apart wasn't read as the earlier head's change"
    );
    let unbuilt = made.apart_in(&made.again, false);
    let unbuilt = unbuilt.expect_err("no check reads the page here");
    assert!(
        unbuilt.ends_with(
            "differs from this head's tree in the pages protocol/the-socket.md, and this \
             machine builds none of the checks that read them"
        ),
        "a pass was lent across a page on a machine that builds no check of it: {unbuilt}"
    );
    assert!(
        made.apart_in(&made.astray, true).is_err(),
        "a head with another line of Rust was read as the earlier head's change"
    );
    // The head made again lends nothing back to the one cut before it.
    let later = (made.main.as_str(), made.again.as_str());
    assert_eq!(
        kept(&made.repo, later, (&made.base, &made.earlier), true),
        Err(format!(
            "its base on main, {}, isn't under this head's, {}",
            short(&made.main),
            short(&made.base)
        )),
        "a head was lent a pass by one cut from a later main than its own"
    );
    // A step is kept as lent only by a commit the ask stands on.
    let lent = recut(&made.repo, &made.main, &made.earlier, &made.again);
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
    let _ = fs::remove_dir_all(&made.repo);
}

#[test]
fn a_folders_note_apart_lends_only_while_no_rust_takes_a_note_in() {
    let note = "mycelium/src/README.md";
    let made = recut_over("lent-note", note, &[], "other");
    let pages = made.apart_in(&made.again, true);
    assert_eq!(
        pages.as_deref().map(|pages| checks(pages, &[])),
        Ok(vec![PAGES[0], PAGES[1], PAGES[2], NOTES]),
        "a folder's note apart didn't lend, or the check that reads notes wasn't built"
    );
    let _ = fs::remove_dir_all(&made.repo);

    let taker = "const NOTE: &str = include_str!(\"README.md\");\n";
    let taker = [("mycelium/src/taker.rs", taker)];
    let read = recut_over("lent-note-taken", note, &taker, "other");
    let refused = read.apart_in(&read.again, true);
    let refused = refused.expect_err("a file of Rust takes a note in");
    assert!(
        refused.ends_with(
            "differs from this head's tree in mycelium/src/README.md, a folder's note, and \
             mycelium/src/taker.rs is read to take one in for the compiler"
        ),
        "a note apart lent a pass though Rust takes a note in for the compiler: {refused}"
    );
    let _ = fs::remove_dir_all(&read.repo);
}

#[test]
fn a_head_that_has_a_note_as_main_does_is_lent_the_step_of_the_change_that_held_a_row_in_it() {
    let note = "mycelium/src/README.md";
    let (made, whole) = ("fn a() {}\nfn b() {}\n", "What it holds.\n");
    let repo = scratch("lent-unnoted");
    let base = laid_as(&repo, &[(note, "a: one\n"), (RUST, "fn a() {}\n")]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let earlier = laid_as(&repo, &[(note, "a: one\nb: two\n"), (RUST, made)]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid_as(&repo, &[(note, whole)]);
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let again = laid_as(&repo, &[(RUST, made)]);
    git_in(&repo, &["checkout", "-q", "-b", "adding", "main"]);
    let adding = laid_as(&repo, &[(note, "What it holds.\nb: two\n"), (RUST, made)]);
    git_in(&repo, &["checkout", "-q", "-b", "astray", "main"]);
    let astray = laid_as(&repo, &[(RUST, "fn a() {}\nfn c() {}\n")]);

    let out = |head: &str| left_out(&repo, (&base, &earlier), (&main, head));
    assert_eq!(
        [out(&again), out(&adding), out(&astray)],
        [Some((vec![note.to_owned()], false)), None, None],
        "a head with the note as main has it wasn't read as the change that held a row in \
         it, or one that adds a line to the note or holds other Rust was"
    );
    let notes = (vec![note.to_owned()], None);
    assert_eq!(
        step(&repo, (&main, &earlier, &again), notes, true),
        Some(base),
        "a head with the note as main has it wasn't lent the earlier head's second step"
    );
    assert_eq!(
        with(&[&earlier], &[]),
        [PAGES[0], PAGES[1], PAGES[2], NOTES],
        "the check that reads notes wasn't built at what the head lands as, or more was"
    );
    let lender = short(&earlier);
    assert_eq!(
        (beside("ready: yes"), stamped(80)),
        (
            format!(
                "ready: yes; lent to it, a head made again, from git's merge of an earlier \
                 one with its base on main: the changed-checks run at {lender}, whose \
                 change is this head's once the notes src/README.md are left out of both, \
                 each of which this head holds as its base on main does; the two are apart \
                 only in src/README.md; the tests that read mycelium's source, its notes \
                 among it, were not run on the tree this head lands as: they run in the \
                 run its writer lays on main once it lands; it merges as it stands, and \
                 made again with any other file apart it lays its gate and its second \
                 step again"
            ),
            format!(", lent by {lender}: step two; apart in src/README.md")
        ),
        "the yes didn't name the head that earned the step, the note left out and the \
         tests no check ran"
    );
    assert_eq!(
        unnoted(&repo, &main, &earlier, &again).is_some(),
        crate::ready::merged::builds_here(),
        "the step wasn't lent wherever what reads a note is built, or was where it isn't"
    );
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn a_notes_head_made_again_with_its_own_side_kept_is_lent_its_step_and_says_each_row_dropped() {
    let (note, other) = ("mycelium/src/README.md", "mycelium/tests/README.md");
    let (rowed, plain) = ("What it holds.\na: one\n", "What it holds.\n");
    let repo = scratch("lent-own-side");
    let base = laid_as(&repo, &[(note, rowed), (other, "Tests.\n"), (RUST, "")]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let earlier = laid_as(&repo, &[(note, plain)]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid_as(&repo, &[(note, "What it holds.\na: one\nb: two\n")]);
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let again = laid_as(&repo, &[(note, plain)]);
    git_in(&repo, &["checkout", "-q", "-b", "edited", "main"]);
    let edited = laid_as(&repo, &[(note, "What it holds, said anew.\n")]);
    git_in(&repo, &["checkout", "-q", "-b", "folding", "main"]);
    let folding = laid_as(&repo, &[(note, plain), (other, "Tests, folded.\n")]);

    let out = |head: &str| left_out(&repo, (&base, &earlier), (&main, head));
    let notes = vec![note.to_owned()];
    assert_eq!(
        [out(&again), out(&edited), out(&folding)],
        [Some((notes.clone(), true)), None, None],
        "a notes head made again with its own side kept wasn't read as its change, or one \
         that words a note anew or folds a note the gated head left was"
    );
    assert_eq!(
        dropped(&repo, (&base, &main), &again, &notes),
        Some(vec![(note.to_owned(), "b: two".to_owned())]),
        "the row main added to the note since, which the head's own side drops, wasn't named"
    );
    let said = "test result: ok. 41 passed; 0 failed; 0 ignored";
    let word = worded(said);
    assert_eq!(
        [word.as_deref(), worded("0 passed; 0 failed").as_deref()],
        [Some("41 passed; 0 failed"), None],
        "a writer's word of the source's tests wasn't read, or a run of none was a pass"
    );
    assert_eq!(
        step(&repo, (&main, &earlier, &again), (notes, word), true),
        Some(base),
        "a notes head made again with its own side kept wasn't lent its second step"
    );
    assert_eq!(
        with(&[&earlier], &[]),
        [PAGES[0], PAGES[1], PAGES[2], NOTES, COUNTS],
        "the tree's rules and the counts weren't built at what the head lands as"
    );
    let lender = short(&earlier);
    assert_eq!(
        LENT.with_borrow(|kept| kept.iter().flat_map(Lent::drops).collect::<Vec<_>>()),
        [format!(
            "src/README.md keeps this head's own side, which drops a row origin's main \
             added since {lender} was cut: b: two"
        )],
        "the row dropped wasn't said in a line of its own"
    );
    assert_eq!(
        beside("ready: yes"),
        format!(
            "ready: yes; lent to it, a head made again, from git's merge of an earlier one \
             with its base on main: the changed-checks run at {lender}, whose change is \
             this head's once the notes src/README.md are left out of both, this head's \
             own side kept in each, which drops 1 row origin's main added to them since, \
             said above; the two are apart only in src/README.md; the \
             tests that read mycelium's source, its notes among it, were not run on the \
             tree this head lands as: by its writer's word they passed at this head (41 \
             passed; 0 failed), and they run in the run its writer lays on main once it \
             lands; it merges as it stands, and made again with any other file apart it \
             lays its gate and its second step again"
        ),
        "the yes didn't say whose side of the note was kept, that a row was dropped and \
         on whose word the source's tests passed"
    );
    let _ = fs::remove_dir_all(&repo);
}

/// What `needs` reads of an earlier commit: whose run names what
/// moved, lent or not, or which files a step lent is withheld for.
type Read = Option<Pass>;

/// What `needs` reads for a head judged `before`.
fn read_by(before: &Before) -> Read {
    crate::earlier::reads::read(before)
}

/// How `earlier/mod.rs` judges `head`, cut from `main`, for `needs`
/// where a run passed at `lender`, the files it shares sorted, and
/// what `needs` reads for it.
fn needs_reads(repo: &Path, (head, main): (&str, &str), lender: &str) -> (Before, Read) {
    let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
    let recent = [lender.to_owned()];
    let judged = crate::earlier::judged_among(repo, head, main, &|_| true, &recent, &record);
    let mut before = judged.expect("git reads the head's change").before;
    if let Before::Shares(_, shared) = &mut before {
        shared.sort();
    }
    let read = read_by(&before);
    (before, read)
}

/// A head made again past a second file main moved.
struct Past {
    /// The head that was gated.
    earlier: String,
    /// The pages that head lends across, where their checks are built.
    apart: Result<Vec<String>, String>,
    /// How the head made again is judged for `needs`, and what it is
    /// read.
    judged: (Before, Read),
}

/// A head whose change is a row of `page` and the first line of
/// `own`, made again by hand in a repository named `case` on a main
/// that rewrote the row beside its own and the last line of `mains`:
/// far from the head's line where the two are one file.
fn remade_past(case: &str, page: &str, (own, mains): (&str, &str)) -> Past {
    let rows = |one: &str, two: &str| format!("{one}\n{two}\nthree\n");
    let lines = |first: &str, last: &str| format!("{first}\nb\nc\nd\ne\nf\ng\nh\n{last}\n");
    let repo = scratch(case);
    let held = [rows("one", "two"), lines("a", "z")];
    let far = [(own, held[1].as_str()), (mains, held[1].as_str())];
    let base = laid_as(&repo, &[MANIFEST, (page, &held[0]), far[0], far[1]]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let its = [rows("one", "two, its own"), lines("a, its own", "z")];
    let earlier = laid_as(&repo, &[(page, &its[0]), (own, &its[1])]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let moved = [rows("one, main's", "two"), lines("a", "z, main's")];
    let main = laid_as(&repo, &[(page, &moved[0]), (mains, &moved[1])]);
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let last = if own == mains { "z, main's" } else { "z" };
    let both = [
        rows("one, main's", "two, its own"),
        lines("a, its own", last),
    ];
    let again = laid_as(&repo, &[(page, &both[0]), (own, &both[1])]);
    let apart = kept(&repo, (&base, &earlier), (&main, &again), true);
    let judged = needs_reads(&repo, (&again, &main), &earlier);
    let _ = fs::remove_dir_all(&repo);
    Past {
        earlier,
        apart,
        judged,
    }
}

/// The manifest that makes mycelium's folder a crate in a case's tree.
const MANIFEST: (&str, &str) = ("mycelium/Cargo.toml", "[package]\nname = \"mycelium\"\n");

#[test]
fn a_step_lent_across_a_page_main_moved_carries_the_needs_of_the_head_that_lent_it() {
    let page = "mycelium/RETRIES.md";
    let made = recut_over("lent-needs", page, &[MANIFEST], "other");
    let shares = Before::Shares(made.earlier.clone(), change(&[page]));
    // A gate's lend is no second step's: it carries no answer.
    let folder = folder("lent-needs");
    log_at(&folder, &made.earlier, "rc=0", "none");
    let gate = made.lent_in(&folder, &made.again);
    assert_eq!(
        (gate.is_ok(), read_by(&shares)),
        (true, None),
        "a head lent a gate alone was read the needs of the head that lent it"
    );
    // A step is lent only where this machine builds the pages' checks:
    // elsewhere the head is no earlier head's, and is read none's needs.
    let builds = crate::ready::merged::builds_here();
    let judged = |by: &str, shared: &[&str], beyond: &[&str]| {
        if !builds {
            return (Before::Unchecked, None);
        }
        let read = match beyond {
            [] => Pass::Lends(by.to_owned()),
            beyond => Pass::Withholds(by.to_owned(), change(beyond)),
        };
        (Before::Shares(by.to_owned(), change(shared)), Some(read))
    };
    let reads = |head: &str| needs_reads(&made.repo, (head, &made.main), &made.earlier);
    assert_eq!(
        [reads(&made.again), reads(&made.astray)],
        [
            judged(&made.earlier, &[page], &[]),
            (Before::Unchecked, None)
        ],
        "a head lent an earlier head's second step across the one page main moved of its \
         change wasn't read that head's needs, or one that is another change was"
    );
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&made.repo);

    // The lend stands, and main moved a second file far from the
    // change's own lines. A page of the change git merges with no
    // conflict is the lender's merge, byte for byte, and is read with
    // the rest. A line of the change's code, or code of its crate that
    // is none of the change's, no run read with it, so needs is asked
    // of the head still.
    let (merged, code, beside) = (
        "mycelium/PROTOCOL.md",
        "mycelium/src/far.rs",
        "mycelium/src/unrelated.rs",
    );
    let cases = [
        ("lent-needs-page", (merged, merged), [merged, page], None),
        ("lent-needs-code", (code, code), [page, code], Some(code)),
        (
            "lent-needs-beside",
            (code, beside),
            [page, beside],
            Some(beside),
        ),
    ];
    for (case, files, shared, beyond) in cases {
        let past = remade_past(case, page, files);
        assert_eq!(
            (past.apart, past.judged),
            (
                Ok(change(&[page])),
                judged(&past.earlier, &shared, beyond.as_slice())
            ),
            "{case}: a head made again past {} wasn't lent across its page alone, wasn't \
             judged to share {shared:?} with main, or was read another needs than it is \
             owed",
            files.1
        );
    }
}

#[test]
fn a_notes_head_lent_its_step_is_read_the_lenders_needs_for_the_notes_it_is_lent_across() {
    let (note, other) = ("mycelium/src/README.md", "mycelium/tests/README.md");
    let (rowed, plain) = ("What it holds.\na: one\n", "What it holds.\n");
    let repo = scratch("lent-needs-own-side");
    let base = laid_as(&repo, &[(note, rowed), (other, "Tests.\n"), (RUST, "")]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let earlier = laid_as(&repo, &[(note, plain)]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid_as(&repo, &[(note, "What it holds.\na: one\nb: two\n")]);
    git_in(&repo, &["checkout", "-q", "-b", "again"]);
    let again = laid_as(&repo, &[(note, plain)]);
    // Its own side kept, it is lent the step, and so the needs, only on
    // its writer's word, and is sent for the word only where the word
    // lends: where this machine builds the checks that read a note.
    let told = std::cell::RefCell::new(Vec::new());
    let noted = |word: Option<&str>, builds: bool| {
        let say = |said: String| told.borrow_mut().push(said);
        let given = (word.and_then(worded), builds);
        noted_on(&repo, (&main, &earlier, &again), given, say)
    };
    let word = Some("41 passed; 0 failed");
    let unlent = [noted(None, true), noted(None, false), noted(word, false)];
    let none_kept = LENT.with_borrow(Vec::is_empty);
    let stepped = noted(word, true);
    let _ = fs::remove_dir_all(&repo);
    let (lender, head) = (short(&earlier), short(&again));
    assert_eq!(
        (unlent, none_kept, told.take()),
        (
            [None, None, None],
            true,
            vec![
                format!(
                    "merge-net: {head} is {lender} made again with its own side of the \
                     notes kept, and is lent that head's second step, and its `needs` \
                     with it, only on its writer's word of the tests that read the \
                     source: run `cargo test --test sources` at it, then ask again as \
                     `MERGE_NET_SOURCES='N passed; 0 failed' merge-net ready {head}`, \
                     whose own `needs` takes the word with it, or as \
                     `MERGE_NET_SOURCES='N passed; 0 failed' merge-net needs` at it"
                ),
                format!(
                    "merge-net: {head} is {lender} made again with its own side of the \
                     notes kept, and is lent that head's second step, and its `needs` \
                     with it, only where the checks that read its notes are built, and \
                     this machine builds none of them: ask where they are built"
                ),
            ]
        ),
        "a head that keeps its own side of the notes was lent a step with no word of its \
         writer's, or on one where no check that reads a note is built; or wasn't told \
         how the word is given, or was sent for a word that lends nothing here"
    );
    assert_eq!(
        stepped,
        Some(base),
        "the notes head wasn't lent its second step on its writer's word"
    );

    let shares = |by: &str, files: &[&str]| Before::Shares(by.to_owned(), change(files));
    assert_eq!(
        [
            read_by(&shares(&earlier, &[note])),
            read_by(&shares(&earlier, &[note, RUST])),
            read_by(&shares(&earlier, &[other])),
            read_by(&shares(&again, &[note])),
            read_by(&Before::Clean(earlier.clone())),
            read_by(&Before::Unchecked),
        ],
        [
            Some(Pass::Lends(earlier.clone())),
            Some(Pass::Withholds(earlier.clone(), change(&[RUST]))),
            Some(Pass::Withholds(earlier.clone(), change(&[other]))),
            None,
            Some(Pass::Speaks(earlier.clone())),
            None
        ],
        "a notes head lent its step wasn't read the lender's needs where main moved only \
         the note it is lent across; or was where main moved a file it isn't lent \
         across, by a head that lent it nothing, or where no head's run speaks"
    );
}

// Council 000061, F2, F7 and F18: what a pass is lent across is read
// from the plain merge, whatever the tree marks.
#[test]
fn a_lenders_merge_is_the_plain_one_whatever_the_tree_marks() {
    let repo = scratch("lent-union");
    let marks = (".gitattributes", "u.txt merge=union\n");
    let base = laid_as(&repo, &[marks, ("u.txt", "a\nb\nc\n")]);
    git_in(&repo, &["branch", "topic"]);
    let branched = laid_as(&repo, &[("u.txt", "a\nmain's\nc\n")]);
    git_in(&repo, &["checkout", "-q", "topic"]);
    let lender = laid_as(&repo, &[("u.txt", "a\nits\nc\n")]);
    // The asker's own git makes one file of both lines.
    let from = format!("--merge-base={base}");
    let own = ["merge-tree", "--write-tree", &from, &branched, &lender];
    git_in(&repo, &own);
    let clashed = merged(&repo, (&base, &lender), &branched).map(|(_, clashed)| clashed);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        clashed,
        Ok(vec!["u.txt".to_owned()]),
        "a lender's merge was made as the tree marks its file, by union, where the \
         plain merge clashes"
    );
}
