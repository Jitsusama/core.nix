//! What the VM tests `needs` named come to on a machine a case lays:
//! a repository, the folders its records are kept in, and a nix.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::super::before::here::{Here, passed_by, unasked};
use super::super::before::kept;
use super::super::*;
use super::before::whole;
use super::{named, stand_in};
use crate::ready::passes::Tests;

/// A machine laid for a case: the change made again on a main that
/// moved (`crate::tests::made_again`), nix-offload's folder, where
/// the change's earlier commit and another change's each keep a
/// whole pass of vm-a, and the net's state folder, empty.
struct Laid {
    repo: PathBuf,
    own: PathBuf,
    root: PathBuf,
    passed: String,
    main: String,
    head: String,
}

impl Laid {
    fn for_case(name: &str) -> Self {
        let (repo, [_, passed, other, main, head]) =
            crate::tests::made_again(&format!("here-{name}"));
        // Under git's own folder, so no commit of the case holds them.
        let (own, root) = (repo.join(".git/own"), repo.join(".git/state"));
        for folder in [&own, &root] {
            fs::create_dir_all(folder).expect("the case's folder wasn't made");
        }
        for commit in [&passed, &other] {
            fs::write(own.join(commit), whole("vm-a")).expect("the record wasn't written");
        }
        Self {
            repo,
            own,
            root,
            passed,
            main,
            head,
        }
    }

    /// What `tests`, named by a `needs` asked at the earlier commit,
    /// come to at the head where nix runs `script` and isn't asked
    /// for `unasked`: with each line said, and how many times the no
    /// was marked as one that learnt nothing.
    fn asked(
        &self,
        tests: Option<&Named>,
        script: &str,
        unasked: Option<&str>,
    ) -> (Tests, Vec<String>, usize) {
        let (said, unjudged) = (RefCell::new(Vec::new()), Cell::new(0));
        let nix = stand_in(script);
        let here = Here {
            repo: &self.repo,
            own: Some(&self.own),
            root: &self.root,
            nix: &nix,
            unasked,
            say: &|line| said.borrow_mut().push(line.to_owned()),
            unjudged: &|| unjudged.set(unjudged.get() + 1),
        };
        let heard = Heard {
            head: self.passed.clone(),
            named: tests.cloned(),
        };
        let files = ["w".to_owned()];
        let of = (self.head.as_str(), self.main.as_str(), &files[..]);
        let came = passed_by(&here, of, &heard, &Value::Null);
        (came, said.into_inner(), unjudged.get())
    }

    /// A nix that says `answer` and keeps a line for each time it ran.
    fn counted(&self, answer: &str) -> String {
        format!("echo ran >> {}; {answer}", self.ran().display())
    }

    fn ran(&self) -> PathBuf {
        self.root.join("ran")
    }

    /// What is kept of what nix said of the head.
    fn built_before(&self) -> PathBuf {
        self.root.join("built-before").join(&self.head)
    }
}

/// A nix that gives every commit one derivation.
const SAME: &str = "echo '[\"/nix/store/a.drv\"]'";

// Nothing called what `ready` runs to hold a head to its VM tests:
// with every case passing an earlier pass could stand unasked, and
// nix could be asked of the head twice, which builds as itself.
#[test]
fn a_pass_kept_before_the_head_stands_by_what_git_the_records_and_nix_say() {
    let laid = Laid::for_case("stands");
    let one = named(&["vm-a"], &[]);
    let (at, before) = (short(&laid.head), short(&laid.passed));
    let (came, said, unjudged) = laid.asked(Some(&one), &laid.counted(SAME), None);
    let stands = format!(
        "nix builds vm-a at {at} as at {before}, an earlier commit of the same change, so \
         the pass kept there stands"
    );
    assert!(
        came == Tests::Passed && unjudged == 0 && said.contains(&stands),
        "a pass the same change kept, of a test built at the head as there, didn't stand, \
         or wasn't said to: {came:?}, {said:?}"
    );
    // What nix said is kept, so it is asked once: a nix that fails
    // would leave the test owed.
    let (again, _, _) = laid.asked(Some(&one), &laid.counted("exit 1"), None);
    let kept = fs::read_to_string(laid.built_before()).unwrap_or_default();
    let ran = fs::read_to_string(laid.ran()).unwrap_or_default();
    assert!(
        again == Tests::Passed
            && ran.lines().count() == 2
            && kept.contains(&laid.passed)
            && kept.contains("\"/nix/store/a.drv\""),
        "nix wasn't asked of the two commits once and no more, or what it said of the \
         head wasn't kept beside the commit its pass stood from: {again:?}, {ran:?}, {kept:?}"
    );
    // Built otherwise at the head than at the earlier commit, the
    // test is owed, and the refusal names it.
    let apart = Laid::for_case("apart");
    let script = format!(
        "case \"$3\" in *rev={}#*) echo '[\"/nix/store/a.drv\"]';; \
         *) echo '[\"/nix/store/b.drv\"]';; esac",
        apart.passed
    );
    let (came, said, _) = apart.asked(Some(&one), &script, None);
    assert!(
        came == Tests::Owed && said.iter().any(|said| said.contains("To run whole: vm-a;")),
        "a test the head builds otherwise than the commit that keeps its pass stood on \
         it, or wasn't named: {came:?}, {said:?}"
    );
    // A head that keeps the pass itself asks after no other, and one
    // whose needs kept no names is told to ask it again.
    fs::write(apart.own.join(&apart.head), whole("vm-a")).expect("the record wasn't written");
    let (own, said, _) = apart.asked(Some(&one), "exit 1", None);
    let (unnamed, told, _) = apart.asked(None, "exit 1", None);
    assert!(
        own == Tests::Passed
            && said.is_empty()
            && unnamed == Tests::Owed
            && told.len() == 1
            && told[0].contains("ask merge-net needs there again"),
        "a head that keeps its own pass didn't pass on it alone, or a needs that kept no \
         names wasn't asked again: {own:?}, {said:?}, {unnamed:?}, {told:?}"
    );
    for laid in [laid, apart] {
        fs::remove_dir_all(&laid.repo).expect("the case's repository wasn't cleared");
    }
}

// A nix stopped at its limit ended the ask before any test was named:
// the writer waited five minutes to be told less than the refusal
// said at once, and the no was written over a yes the head held. That
// no learnt nothing of the head only where each test owed is one nix
// said nothing of: vm-c, which no commit keeps a pass of, is owed
// whatever nix says next.
#[test]
fn a_nix_that_was_stopped_leaves_the_refusal_said_first_and_its_own_no_unjudged() {
    let laid = Laid::for_case("stopped");
    let unknown = format!(
        "whether the pass of vm-a kept at {} stands at {} isn't known: ",
        short(&laid.passed),
        short(&laid.head)
    );
    for (tests, marked) in [(&["vm-a"][..], 1), (&["vm-a", "vm-c"][..], 0)] {
        let owed = format!("To run whole: {};", tests.join(" "));
        let (came, said, unjudged) = laid.asked(Some(&named(tests, &[])), "exit 124", None);
        let refusal = said
            .iter()
            .position(|said| said.contains(&owed) && said.contains("nix-offload there --here"));
        let last = said.last().map_or("", String::as_str);
        assert!(
            came == Tests::Owed
                && refusal.is_some_and(|at| at + 2 == said.len())
                && last.starts_with(&unknown)
                && last.contains("ask merge-net ready again"),
            "a nix that was stopped didn't leave each test named with the way to its \
             pass, then what nix left to do, last: {came:?}, {said:?}"
        );
        assert_eq!(
            (unjudged, laid.built_before().exists()),
            (marked, false),
            "a no of {tests:?} wasn't marked once as one that learnt nothing where nix's \
             silence is all it stands on and never where a test is owed besides, or an \
             answer nix never gave was kept"
        );
    }
    fs::remove_dir_all(&laid.repo).expect("the case's repository wasn't cleared");
}

// The gate was the checks' system alone, though each line said of it
// named a machine that builds its own checks, and such a machine
// dropped the earlier pass without a word.
#[test]
fn a_machine_that_builds_none_of_its_own_checks_asks_nix_nothing_and_says_so() {
    assert_eq!(
        unasked(true, true),
        None,
        "a machine that builds the checks' system and its own checks asks nix nothing"
    );
    let laid = Laid::for_case("unasked");
    let one = named(&["vm-a"], &[]);
    let said_of = |system: bool, itself: bool| {
        let why = unasked(system, itself);
        let (came, said, unjudged) = laid.asked(Some(&one), &laid.counted(SAME), why);
        (why.is_some(), came, unjudged, said)
    };
    let unknown = format!(
        "whether the pass of vm-a kept at {} stands at {} isn't known: this machine doesn't \
         build its own checks, so nix isn't asked here; ask merge-net ready of that head on \
         a machine that does, or pass each VM test there",
        short(&laid.passed),
        short(&laid.head)
    );
    for (system, itself) in [(true, false), (false, true), (false, false)] {
        let (gated, came, unjudged, said) = said_of(system, itself);
        assert!(
            gated && came == Tests::Owed && unjudged == 0 && said.first() == Some(&unknown),
            "a machine that builds the checks' system ({system}) and its own checks \
             ({itself}) asked nix, let an earlier pass stand, or didn't say first that it \
             asks nothing: {came:?}, {said:?}"
        );
    }
    assert!(
        !laid.ran().exists() && !laid.built_before().exists(),
        "nix ran on a machine that asks it nothing, or something was kept of it"
    );
    // What nix said where it was asked is not read where it isn't.
    let same = vec!["/nix/store/a.drv".to_owned()];
    let built = (same.clone(), same);
    kept::keep(&laid.root, (&laid.passed, &laid.head), &["vm-a"], &built)
        .expect("nothing was kept");
    let (_, came, _, said) = said_of(true, false);
    assert!(
        came == Tests::Owed && said.first() == Some(&unknown),
        "an earlier pass stood, on what nix was kept as saying, on a machine that asks \
         nix nothing: {came:?}, {said:?}"
    );
    fs::remove_dir_all(&laid.repo).expect("the case's repository wasn't cleared");
}

#[test]
fn what_nix_said_is_read_for_the_tests_it_was_kept_of_and_forgotten_in_a_week() {
    let root = super::parted::folder("kept");
    let (earlier, old, new) = ("e".repeat(40), "a".repeat(40), "b".repeat(40));
    let built = (
        vec!["/nix/store/a.drv".to_owned()],
        vec!["/nix/store/b.drv".to_owned()],
    );
    kept::keep(&root, (&earlier, &old), &["vm-a"], &built).expect("nothing was kept");
    let file = root.join("built-before").join(&old);
    let long_ago = SystemTime::now() - Duration::from_hours(8 * 24);
    let written = fs::File::options().write(true).open(&file);
    written
        .and_then(|file| file.set_modified(long_ago))
        .expect("the file's time wasn't set");
    kept::keep(&root, (&earlier, &new), &["vm-a"], &built).expect("nothing was kept");
    let read = |head: &str, tests: &[&str]| kept::read(&root, (&earlier, head), tests);
    assert_eq!(
        [
            read(&new, &["vm-a"]),
            read(&new, &["vm-a", "vm-b"]),
            read(&old, &["vm-a"]),
            read("no commit", &["vm-a"]),
        ],
        [Some(built.clone()), None, None, None],
        "what nix said of a head wasn't read back for its test alone, or was for a head \
         last written eight days ago"
    );
    // An answer short of a derivation for each test is not kept.
    let fewer = (built.0, Vec::new());
    kept::keep(&root, (&old, &new), &["vm-a"], &fewer).expect("keeping it failed");
    assert_eq!(
        kept::read(&root, (&old, &new), &["vm-a"]),
        None,
        "an answer that isn't a derivation for each test at both commits was kept"
    );
    fs::remove_dir_all(&root).expect("the case's folder wasn't cleared");
}
