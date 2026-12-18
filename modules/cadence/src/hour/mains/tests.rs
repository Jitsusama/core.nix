//! The cases of a main read on from what is kept of it, each over a
//! history git itself keeps, with every word git was asked noted: what a
//! reader is told is held to what git says of the main read whole, and
//! what git is asked to how little a kept main needs.

use std::cell::RefCell;
use std::process::Command;

use super::*;
use crate::axes::landings::mirror::tests::{git, git_dated};

/// A checkout in a scratch folder, the hour's folder beside it, and each
/// ask git was put, its words joined.
struct Checkout {
    scratch: tempfile::TempDir,
    asked: RefCell<Vec<String>>,
}

impl Checkout {
    /// One with a main of no commits yet.
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let here = Self {
            scratch,
            asked: RefCell::new(Vec::new()),
        };
        fs::create_dir_all(here.dir()).expect("a scratch history");
        git(&here.dir(), &["init", "-q", "-b", "main"]);
        here
    }

    fn dir(&self) -> PathBuf {
        self.scratch.path().join("checkout")
    }

    /// The hour's folder.
    fn folder(&self) -> PathBuf {
        self.scratch.path().join("cadence")
    }

    /// Commits `subject` to the branch checked out, as made at `at`.
    fn commit(&self, subject: &str, at: i64) {
        let words = ["commit", "-q", "--allow-empty", "-m", subject];
        git_dated(&self.dir(), Some(at), &words);
    }

    /// Main's tip.
    fn tip(&self) -> String {
        git(&self.dir(), &["rev-parse", "main"])
    }

    /// Git on the checkout, noting what it was asked, apart from the
    /// account's settings.
    fn git(&self, words: &[&str]) -> io::Result<String> {
        self.asked.borrow_mut().push(words.join(" "));
        let out = Command::new("git")
            .arg("-C")
            .arg(self.dir())
            .args(words)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(io::Error::other(
                String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            ))
        }
    }

    /// The main the reader calls `name`, read since `since` at `now`, by
    /// each commit's subject and how it was read, with what git was
    /// asked for it past its tip.
    fn read_as(&self, name: &str, since: i64, now: i64) -> (Vec<String>, Read, Vec<String>) {
        self.asked.borrow_mut().clear();
        let ask = Ask {
            name,
            more: &[],
            main: "main",
            since,
            now,
        };
        let (commits, how) =
            read(&self.folder(), &ask, &|words| self.git(words)).expect("the main read");
        let subjects = commits.into_iter().map(|commit| commit.said).collect();
        let asked = self.asked.borrow();
        assert!(
            asked[0].starts_with("rev-parse "),
            "main's tip wasn't asked first: {asked:?}"
        );
        // A signature's lines, which an account's settings may ask for,
        // would be read as said of the commit above them.
        let plain = "log --first-parent --no-show-signature ";
        assert!(
            asked[1..].iter().all(|words| words.starts_with(plain)),
            "a log was asked of more than main's line, or with its signatures: {asked:?}"
        );
        (subjects, how, asked[1..].to_vec())
    }

    /// [`Self::read_as`] for the reader `there`, asked at [`NOW`].
    fn read(&self, since: i64) -> (Vec<String>, Read, Vec<String>) {
        self.read_as("there", since, NOW)
    }

    /// What git itself says of main since `since`, read whole.
    fn whole(&self, since: i64) -> Vec<String> {
        let since = format!("--since=@{since}");
        let words = ["log", "--first-parent", &since, "--format=%s", "main"];
        let log = git(&self.dir(), &words);
        log.lines().map(str::to_owned).collect()
    }

    /// Where the reader `there`'s main is kept, and what is kept there.
    fn kept_at(&self) -> PathBuf {
        self.folder().join("mains/there.json")
    }

    fn kept(&self) -> serde_json::Value {
        let text = fs::read_to_string(self.kept_at()).expect("the main kept");
        serde_json::from_str(&text).expect("the main kept as JSON")
    }
}

/// When the cases ask, in seconds, and when their histories begin.
const NOW: i64 = 1_800_000_000;
const BEGAN: i64 = NOW - 1000;

/// A checkout whose main holds a root and two changes, a hundred seconds
/// apart from [`BEGAN`].
fn three() -> Checkout {
    let here = Checkout::new();
    here.commit("the root", BEGAN);
    here.commit("first (#1)", BEGAN + 100);
    here.commit("second (#2)", BEGAN + 200);
    here
}

#[test]
fn a_main_with_none_kept_is_read_whole_and_kept_to_its_tip() {
    let here = three();
    let (said, how, asked) = here.read(BEGAN + 50);
    assert_eq!(said, ["second (#2)", "first (#1)"]);
    assert_eq!(said, here.whole(BEGAN + 50));
    assert_eq!(how, Read::Whole);
    assert_eq!(asked.len(), 1, "more than one read was made: {asked:?}");
    assert!(
        asked[0].contains(&format!("--since=@{}", BEGAN + 50)),
        "the whole read wasn't made from when it was asked: {asked:?}"
    );
    assert_eq!(here.kept()["tip"].as_str(), Some(here.tip().as_str()));
}

#[test]
fn a_main_kept_is_asked_only_what_came_since_its_tip() {
    let here = three();
    here.read(BEGAN + 50);
    let kept = here.tip();
    here.commit("third (#3)", BEGAN + 300);
    here.commit("fourth (#4)", BEGAN + 400);
    let (said, how, asked) = here.read(BEGAN + 50);
    assert_eq!(
        said,
        here.whole(BEGAN + 50),
        "a main read on wasn't told as git says it whole"
    );
    assert_eq!(how, Read::On(2));
    assert_eq!(asked.len(), 1, "more than one read was made: {asked:?}");
    assert!(
        asked[0].ends_with(&format!("{kept}..{}", here.tip())) && !asked[0].contains("--since"),
        "a kept main was walked from when it was asked, not from its tip: {asked:?}"
    );
    assert_eq!(here.kept()["tip"].as_str(), Some(here.tip().as_str()));
}

#[test]
fn a_main_that_hasnt_moved_is_asked_only_its_tip() {
    let here = three();
    here.read(BEGAN + 50);
    let (said, how, asked) = here.read(BEGAN + 150);
    assert_eq!(said, here.whole(BEGAN + 150));
    assert_eq!(how, Read::AsKept);
    assert!(asked.is_empty(), "an unmoved main was read: {asked:?}");
}

/// Git's walk from `--since` stops at the first commit made before it,
/// whatever lies under that one, and so does what is told from the kept.
#[test]
fn what_is_told_stops_where_gits_own_walk_does() {
    let here = Checkout::new();
    here.commit("the root", BEGAN + 100);
    here.commit("made earlier than what it stands on", BEGAN + 50);
    here.commit("first (#1)", BEGAN + 200);
    assert_eq!(
        here.read(BEGAN).0,
        [
            "first (#1)",
            "made earlier than what it stands on",
            "the root"
        ]
    );
    here.commit("second (#2)", BEGAN + 300);
    let (said, how, _) = here.read(BEGAN + 80);
    assert_eq!(how, Read::On(1));
    assert_eq!(said, ["second (#2)", "first (#1)"]);
    assert_eq!(
        said,
        here.whole(BEGAN + 80),
        "what was told from the kept went past where git's walk stops, or short of it"
    );
}

#[test]
fn a_main_rewritten_under_its_kept_tip_is_read_whole_once() {
    let here = three();
    here.read(BEGAN);
    git(&here.dir(), &["reset", "-q", "--hard", "HEAD~1"]);
    here.commit("in its place (#3)", BEGAN + 300);
    let (said, how, asked) = here.read(BEGAN);
    assert_eq!(said, ["in its place (#3)", "first (#1)", "the root"]);
    assert_eq!(said, here.whole(BEGAN));
    assert!(
        matches!(&how, Read::Again(why) if why.contains("no longer passes through")),
        "a main that left its kept tip wasn't said to be read whole again: {how:?}"
    );
    assert_eq!(asked.len(), 2, "it wasn't read on, then whole: {asked:?}");
    let (_, how, asked) = here.read(BEGAN);
    assert_eq!(how, Read::AsKept, "it was read whole more than once");
    assert!(asked.is_empty(), "it was read again: {asked:?}");
}

/// The misses' readers ask from different times, so a main rewritten is
/// read whole from as far back as was kept, not from the first to ask.
#[test]
fn a_main_rewritten_is_read_whole_for_each_of_its_readers_at_once() {
    let here = three();
    here.read(BEGAN);
    git(&here.dir(), &["reset", "-q", "--hard", "HEAD~1"]);
    here.commit("in its place (#3)", BEGAN + 300);
    let (said, how, _) = here.read(BEGAN + 250);
    assert_eq!(said, ["in its place (#3)"]);
    assert!(matches!(how, Read::Again(_)), "{how:?}");
    let (said, how, _) = here.read(BEGAN);
    assert_eq!(said, here.whole(BEGAN));
    assert_eq!(
        how,
        Read::AsKept,
        "a main read whole again for one reader was read whole for the next too"
    );
}

#[test]
fn a_main_put_back_behind_its_kept_tip_is_read_whole() {
    let here = three();
    here.read(BEGAN);
    git(&here.dir(), &["reset", "-q", "--hard", "HEAD~1"]);
    let (said, how, _) = here.read(BEGAN);
    assert_eq!(said, ["first (#1)", "the root"]);
    assert!(matches!(how, Read::Again(_)), "{how:?}");
}

/// Main's first-parent line moved off the tip kept, which main still
/// holds, through the branch it merged: read on, the commits kept under
/// that tip would be told as main's line still.
#[test]
fn a_kept_tip_main_reaches_only_through_a_merged_branch_is_read_whole() {
    let here = three();
    here.read(BEGAN);
    let dir = here.dir();
    git(&dir, &["checkout", "-q", "-b", "side", "HEAD~2"]);
    here.commit("beside (#3)", BEGAN + 300);
    let merge = ["merge", "-q", "--no-ff", "-m", "Take main in (#4)", "main"];
    git_dated(&dir, Some(BEGAN + 400), &merge);
    git(&dir, &["checkout", "-q", "-B", "main"]);
    let (said, how, _) = here.read(BEGAN);
    assert_eq!(said, ["Take main in (#4)", "beside (#3)", "the root"]);
    assert_eq!(said, here.whole(BEGAN));
    assert!(matches!(how, Read::Again(_)), "{how:?}");
}

#[test]
fn a_kept_tip_git_doesnt_know_is_read_whole() {
    let here = three();
    here.read(BEGAN);
    let mut kept = here.kept();
    kept["tip"] = "0".repeat(40).into();
    kept["commits"][0]["said"] = "a line of a main that is gone (#9)".into();
    fs::write(here.kept_at(), kept.to_string()).expect("kept");
    let (said, how, _) = here.read(BEGAN);
    assert_eq!(said, here.whole(BEGAN));
    assert!(
        matches!(&how, Read::Again(why) if why.contains("couldn't read on from")),
        "{how:?}"
    );
}

#[test]
fn what_was_kept_torn_or_for_another_ask_is_read_whole() {
    let here = three();
    here.read(BEGAN);
    fs::write(here.kept_at(), "{\"tip\": ").expect("torn");
    let (said, how, _) = here.read(BEGAN);
    assert_eq!(said, here.whole(BEGAN));
    assert!(
        matches!(&how, Read::Again(why) if why.contains("there.json")),
        "a torn file wasn't named: {how:?}"
    );
    let ask = Ask {
        name: "there",
        more: &["--name-only"],
        main: "main",
        since: BEGAN,
        now: NOW,
    };
    let (commits, how) = read(&here.folder(), &ask, &|words| here.git(words)).expect("read");
    assert_eq!(commits.len(), 3);
    assert!(
        matches!(&how, Read::Again(why) if why.contains("another ask")),
        "subjects kept were told to a reader asking each commit's files too: {how:?}"
    );
}

#[test]
fn what_more_is_asked_of_each_commit_is_kept_under_its_subject() {
    let here = three();
    fs::write(here.dir().join("a file"), "x\n").expect("a file");
    git(&here.dir(), &["add", "."]);
    git_dated(
        &here.dir(),
        Some(BEGAN + 300),
        &["commit", "-q", "-m", "moves a file (#3)"],
    );
    let ask = |since| Ask {
        name: "there",
        more: &["--name-only"],
        main: "main",
        since,
        now: NOW,
    };
    let folder = here.folder();
    let first = read(&folder, &ask(BEGAN + 250), &|words| here.git(words)).expect("read");
    assert_eq!(first.0[0].said, "moves a file (#3)\n\na file");
    assert_eq!(first.0[0].at, BEGAN + 300);
    assert_eq!(first.0[0].sha, here.tip());
    here.commit("moves none (#4)", BEGAN + 400);
    let (commits, how) = read(&folder, &ask(BEGAN + 250), &|words| here.git(words)).expect("read");
    assert_eq!(how, Read::On(1));
    let said: Vec<&str> = commits.iter().map(|commit| commit.said.as_str()).collect();
    assert_eq!(said, ["moves none (#4)", "moves a file (#3)\n\na file"]);
}

/// Two readers asking from different times, each once an hour, are both
/// told from what is kept; one asking from before it is read whole, with
/// nothing said; and what no reader has asked for in two spans is let go.
#[test]
fn what_is_kept_reaches_back_as_far_as_its_readers_lately_asked() {
    let here = three();
    let (early, late) = (BEGAN + 50, BEGAN + 150);
    assert_eq!(here.read(late).1, Read::Whole);
    assert_eq!(
        here.read(early).1,
        Read::Whole,
        "a reader asking from before what was kept wasn't read whole, or was said to be again"
    );
    for hour in 1..4 {
        let now = NOW + hour * 3600;
        for since in [late, early] {
            let (said, how, _) = here.read_as("there", since, now);
            assert_eq!(said, here.whole(since));
            assert_eq!(
                how,
                Read::AsKept,
                "one reader's ask cut what another's wants"
            );
        }
    }
    // Two spans on in which only the later reader asks.
    for span in 1..3 {
        let (said, how, _) = here.read_as("there", late, NOW + 3 * 3600 + span * SPAN);
        assert_eq!((said, how), (here.whole(late), Read::AsKept));
    }
    let kept = here.kept();
    assert_eq!(
        (
            kept["from"].as_i64(),
            kept["commits"].as_array().map(Vec::len)
        ),
        (Some(late), Some(1)),
        "what no reader asked for in two spans was kept on"
    );
    let (said, how, _) = here.read_as("there", early, NOW + 3 * 3600 + 2 * SPAN);
    assert_eq!((said, how), (here.whole(early), Read::Whole));
}

/// A clock put back mustn't leave a span that never ends.
#[test]
fn a_span_begun_after_now_is_begun_again() {
    let here = three();
    here.read_as("there", BEGAN, NOW + 10 * SPAN);
    here.read_as("there", BEGAN + 150, NOW);
    assert_eq!(
        here.kept()["span_began"].as_i64(),
        Some(NOW),
        "a span begun after now was kept on"
    );
}

#[test]
fn a_name_no_file_can_take_keeps_nothing() {
    let here = three();
    for name in ["../outside", "a/b", ".hidden", ""] {
        for _ in 0..2 {
            let (said, how, _) = here.read_as(name, BEGAN, NOW);
            assert_eq!(said, here.whole(BEGAN));
            assert_eq!(how, Read::Whole, "{name:?} was kept");
        }
    }
    assert!(
        !here.folder().exists(),
        "a main was kept under a name no file can take"
    );
    assert!(
        !here.scratch.path().join("outside.json").exists(),
        "a main was kept outside the folder its name was to stay in"
    );
}

#[test]
fn a_main_that_wont_read_is_an_error_and_leaves_what_was_kept() {
    let here = three();
    here.read(BEGAN);
    let before = here.kept();
    let ask = |main, more| Ask {
        name: "there",
        more,
        main,
        since: BEGAN - 1,
        now: NOW,
    };
    let no_tip = read(&here.folder(), &ask("no-such-main", &[]), &|words| {
        here.git(words)
    });
    assert!(no_tip.is_err(), "a main git doesn't know was read");
    let no_log = read(&here.folder(), &ask("main", &["--no-such-word"]), &|w| {
        here.git(w)
    });
    assert!(no_log.is_err(), "a main whose log failed was read");
    assert_eq!(
        here.kept(),
        before,
        "a main that didn't read lost what was kept"
    );
}
