//! The cases of what `needs` reads for a head lent a second step:
//! whose answer it is read, and which files the step is withheld for.

use std::fs;
use std::path::Path;

use super::super::super::tests::{change, folder};
use super::super::*;
use super::{RUST, laid_as, log_at, recut_over};
use crate::earlier::reads::Pass;
use crate::ready::Before;
use crate::tests::{git_in, scratch};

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
