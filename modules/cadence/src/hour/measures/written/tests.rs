//! The cases of what the hour says of the changes behind code-health's
//! medians of the merges and whom it asks of them, and of who the
//! mesh's notes say wrote a change.

use std::cell::{Cell, RefCell};

use super::super::clean;
use super::super::to_see::tests::{HOUR, MINUTE, TEN, mesh, note, put};
use super::*;
use crate::axes::landings::mirror::tests::git;
use crate::hour::owing::{by_owner, file};

mod notes;

/// Who the notes say wrote each of `changes`.
fn wrote(changes: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = |&(change, by): &(&str, &str)| (change.to_owned(), by.to_owned());
    changes.iter().map(owned).collect()
}

/// The commits of three pull requests' merges, whole.
const WIDE_MERGE: &str = "aaaaaaaaaaaa1111";
const SLOW_MERGE: &str = "bbbbbbbbbbbb2222";
const THIRD_MERGE: &str = "cccccccccccc3333";

/// Core's main with those three merged, newest last.
const LOG: &str = "aaaaaaaaaaaa1111 100 Merge pull request #11 from Jitsusama/wide\n\
                   bbbbbbbbbbbb2222 200 Merge pull request #12 from Jitsusama/slow\n\
                   cccccccccccc3333 300 Merge pull request #13 from Jitsusama/third\n";

/// What git prints of `merges`' trailers: a line for each, its commit
/// and then what its trailer says, nothing where it has none.
fn git_says(merges: &[(&str, &str)]) -> String {
    let line = |(merge, says): &(&str, &str)| format!("{merge} {says}\n");
    merges.iter().map(line).collect()
}

/// Code-health's hour with `measure` past its target in core: two
/// changes laid to the keeper and one to the portal's owner.
fn health(measure: &str) -> String {
    format!(
        r#"{{"measures":[{{"repo":"core.nix","measure":"{measure}","now":9,"target":4,
        "owner":"KEEPER1","files":[],"by_owner":{{
        "KEEPER1":["aaaaaaaaaaaa Wide: 24 files","bbbbbbbbbbbb Slow: 9 files"],
        "PORTAL1":["cccccccccccc Third: 15 files"]}}}}]}}"#
    )
}

/// Code-health's hour with the minutes to merge past their target in
/// core: three changes laid to the gate that owns the measure, which
/// holds a folder of none of them, its slowest not said first and its
/// last merged before the log begins, and one to the portal's owner.
const SLOW: &str = r#"{"measures":[{"repo":"core.nix","measure":"edit-to-merge","now":59.8,
    "target":40.3,"owner":"GATE01","files":[],"by_owner":{
    "GATE01":["aaaaaaaaaaaa Wide: 47 min","bbbbbbbbbbbb Slow: 95 min",
        "dddddddddddd Fourth: 41 min"],
    "PORTAL1":["cccccccccccc Third: 62 min"]}}]}"#;

/// Those four as the hour says them where nothing names a writer of
/// any, slowest first.
const NO_WRITER: [&str; 4] = [
    "bbbbbbbbbbbb Slow: 95 min, no writer said",
    "cccccccccccc Third: 62 min, no writer said, most of its files in PORTAL1's folders",
    "aaaaaaaaaaaa Wide: 47 min, no writer said",
    "dddddddddddd Fourth: 41 min, no writer said",
];

/// The lines the first measure of `hour` holds as its own, in order.
fn own(hour: &str) -> Vec<String> {
    let read: Value = serde_json::from_str(hour).expect("the hour didn't read");
    let lines = read["measures"][0]["files"].as_array();
    let said = |line: &Value| Some(line.as_str()?.to_owned());
    lines.into_iter().flatten().filter_map(said).collect()
}

/// How many owners the first measure of `hour` still gives a change to.
fn given(hour: &str) -> usize {
    let read: Value = serde_json::from_str(hour).expect("the hour didn't read");
    read["measures"][0]["by_owner"]
        .as_object()
        .map_or(0, serde_json::Map::len)
}

/// How many times an hour's two readers were called, and the merges
/// git was asked the trailers of.
#[derive(Default)]
struct Asked {
    git: Cell<usize>,
    mesh: Cell<usize>,
    merges: RefCell<Vec<String>>,
}

impl Asked {
    /// The hour `health` over the main `log`, git saying `trailers` of
    /// its merges and the mesh's notes `notes`, each call counted.
    fn read(
        &self,
        health: &str,
        log: &str,
        trailers: Result<String, String>,
        notes: Result<BTreeMap<String, String>, String>,
    ) -> String {
        let git = |merges: &[&str]| {
            self.git.set(self.git.get() + 1);
            let asked = merges.iter().map(|merge| (*merge).to_owned());
            self.merges.borrow_mut().extend(asked);
            trailers
        };
        let mesh = || {
            self.mesh.set(self.mesh.get() + 1);
            notes
        };
        read_by(health, log, git, mesh)
    }

    /// How many times git was asked, and the mesh.
    fn calls(&self) -> (usize, usize) {
        (self.git.get(), self.mesh.get())
    }
}

// Core's #13299 merged as 1ff0808c4cc4, its message ending
// `Merged-By-Loop: G9XNTT for RIHGA1`, and on 17 December 2026 the
// hour laid it to cadence's keeper: nothing read the merge.
#[test]
fn a_merges_trailer_names_its_writer_where_the_notes_say_none() {
    let trailers = git_says(&[
        (WIDE_MERGE, "GATE01 for WRITER1"),
        (SLOW_MERGE, ""),
        (THIRD_MERGE, ""),
    ]);
    let read = Asked::default().read(SLOW, LOG, Ok(trailers), Ok(wrote(&[])));
    assert_eq!(
        own(&read),
        [
            NO_WRITER[0],
            NO_WRITER[1],
            "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
            NO_WRITER[3],
        ],
        "a change whose merge names its writer wasn't said with that writer where no \
         note names one, or one neither names was said with a writer"
    );
}

// The notes took three changes G9XNTT merged for others to be its own
// (its 51bdab3d): a merger is a gate there only by its own word, and
// the merge says whose each was whatever the notes hold.
#[test]
fn a_trailer_is_believed_before_the_notes_and_the_notes_before_the_folders_owner() {
    let trailers = git_says(&[
        (WIDE_MERGE, "GATE01 for WRITER1"),
        (SLOW_MERGE, ""),
        (THIRD_MERGE, ""),
    ]);
    let notes = wrote(&[("core.nix#11", "GATE01"), ("core.nix#12", "WRITER2")]);
    let read = Asked::default().read(SLOW, LOG, Ok(trailers), Ok(notes));
    assert_eq!(
        own(&read),
        [
            "bbbbbbbbbbbb Slow: 95 min, written by WRITER2",
            NO_WRITER[1],
            "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
            NO_WRITER[3],
        ],
        "the notes' word of a change outranked its merge's own, a change only the \
         notes name the writer of wasn't said with that writer, or one neither names \
         wasn't said with whose folders hold most of it"
    );
}

#[test]
fn a_trailer_that_names_a_gate_alone_names_no_writer() {
    // A gate alone, a gate for what reads as no session's address (six
    // of core's last 3000 merges end `G9XNTT for LOOP`), and a writer
    // left blank.
    let alone = [
        (WIDE_MERGE, "GATE01"),
        (SLOW_MERGE, "GATE01 for LOOP"),
        (THIRD_MERGE, "GATE01 for "),
    ];
    let read = Asked::default().read(SLOW, LOG, Ok(git_says(&alone)), Ok(wrote(&[])));
    assert_eq!(
        own(&read),
        NO_WRITER,
        "a trailer that names a gate and no session it merged for named a writer"
    );
    // Such a merge falls to the notes, as one with no trailer does.
    let notes = wrote(&[("core.nix#11", "WRITER1")]);
    let read = Asked::default().read(SLOW, LOG, Ok(git_says(&alone)), Ok(notes));
    assert_eq!(
        own(&read)[2],
        "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
        "a change whose trailer names a gate alone wasn't said with the writer the \
         notes name"
    );
    // Of two such trailers the one the message ends on is the loop's.
    let two = [(WIDE_MERGE, "OTHER01 for DECOY01\u{1f}GATE01 for WRITER1")];
    let read = Asked::default().read(SLOW, LOG, Ok(git_says(&two)), Ok(wrote(&[])));
    assert_eq!(
        own(&read)[2],
        "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
        "of two trailers a merge holds, the one its message ends on wasn't believed"
    );
    // A trailer that says `for` twice is no loop's, and names nobody.
    let twice = [(WIDE_MERGE, "GATE01 for OTHER01 for WRITER1")];
    let read = Asked::default().read(SLOW, LOG, Ok(git_says(&twice)), Ok(wrote(&[])));
    assert_eq!(
        own(&read)[2],
        NO_WRITER[2],
        "a trailer that names two sessions after its gate named a writer"
    );
}

#[test]
fn with_the_trailers_unread_a_change_falls_to_the_notes() {
    let asked = Asked::default();
    let notes = wrote(&[("core.nix#11", "WRITER1")]);
    let read = asked.read(SLOW, LOG, Err("git said no".to_owned()), Ok(notes));
    assert_eq!(
        (asked.calls(), own(&read)[2].as_str()),
        ((1, 1), "aaaaaaaaaaaa Wide: 47 min, written by WRITER1"),
        "with the trailers unread the notes weren't read once, or a change they name \
         the writer of wasn't said with that writer"
    );
    // With neither read no writer is said, and the changes are still
    // their measure's own: no folder's owner is asked for want of one.
    let neither = Asked::default();
    let unread = Err("no mesh".to_owned());
    let read = neither.read(SLOW, LOG, Err("git said no".to_owned()), unread);
    assert_eq!(
        (neither.calls(), own(&read), given(&read)),
        ((1, 1), NO_WRITER.map(str::to_owned).to_vec(), 0),
        "with the trailers and the notes both unread a writer was said, or a change \
         went back to its folders' owner"
    );
}

#[test]
fn the_trailers_are_read_in_one_call_and_the_notes_only_for_want_of_a_writer() {
    let every = [
        (WIDE_MERGE, "GATE01 for WRITER1"),
        (SLOW_MERGE, "GATE01 for WRITER2"),
        (THIRD_MERGE, "GATE01 for WRITER3"),
    ];
    let asked = Asked::default();
    asked.read(SLOW, LOG, Ok(git_says(&every)), Ok(wrote(&[])));
    assert_eq!(
        (asked.calls(), asked.merges.borrow().as_slice()),
        (
            (1, 0),
            [WIDE_MERGE, SLOW_MERGE, THIRD_MERGE]
                .map(str::to_owned)
                .as_slice()
        ),
        "git wasn't asked once, of each merge the measure names that the log holds, \
         whole, and of no other; or the mesh was opened though each has its writer"
    );
    let asked = Asked::default();
    asked.read(SLOW, LOG, Ok(git_says(&every[..2])), Ok(wrote(&[])));
    assert_eq!(
        asked.calls(),
        (1, 1),
        "the mesh wasn't opened once for a merge whose trailer names no writer"
    );
    // A change of another repository, or merged before the log begins,
    // is one the log doesn't hold: nothing is opened for it.
    let asked = Asked::default();
    let read = asked.read(SLOW, "", Ok(git_says(&every)), Ok(wrote(&[])));
    assert_eq!(
        (asked.calls(), own(&read)),
        ((0, 0), NO_WRITER.map(str::to_owned).to_vec()),
        "git or the mesh was opened for changes core's log holds no merge of, or one \
         was said with a writer"
    );
    let of_files = health("shared-files");
    let none = [
        of_files.as_str(),
        WIDE,
        r#"{"measures":[{"repo":"core.nix","measure":"edit-to-merge","by_owner":{"GATE01":[]}}]}"#,
        r#"{"measures":[{"repo":"core.nix","measure":"edit-to-merge"}]}"#,
        r#"{"measures":7}"#,
        "[]",
        "not an hour",
    ];
    for hour in none {
        let asked = Asked::default();
        asked.read(hour, LOG, Ok(git_says(&every)), Ok(wrote(&[])));
        assert_eq!(
            asked.calls(),
            (0, 0),
            "git or the mesh was opened for an hour that names no slow change: {hour}"
        );
    }
}

// What git is asked for is the one thing no stand-in holds: a merge's
// message as a loop ends it, read by git itself.
#[test]
fn git_says_each_merges_trailer_in_one_run() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let at = dir.path();
    git(at, &["init", "-q", "-b", "main"]);
    let merge = |number: &str, ends_on: &str| {
        let subject = format!("Merge pull request #{number} from Jitsusama/a-branch");
        let message = ["-m", subject.as_str(), "-m", "Its Title", "-m", ends_on];
        git(
            at,
            &[["commit", "-q", "--allow-empty"].as_slice(), &message].concat(),
        );
        git(at, &["rev-parse", "HEAD"])
    };
    // A merge before those asked of, which git says nothing of unless
    // it walks back from them.
    merge("10", "Merged-By-Loop: GATE01 for OTHER01");
    let handed = merge("11", "Merged-By-Loop: GATE01 for WRITER1");
    let bare = merge("12", "Co-Authored-By: A Session <session@example.org>");
    let alone = merge("13", "Merged-By-Loop: GATE01");
    let clone = at.join(".git");
    let said = trailers(&clone, &[&handed, &bare, &alone]);
    assert_eq!(
        said,
        Ok(format!(
            "{handed} GATE01 for WRITER1\n{bare} \n{alone} GATE01\n"
        )),
        "git didn't say each merge it was asked of on a line, in the order asked, with \
         what its trailer says and nothing of a merge that has none, or said one it \
         wasn't asked of"
    );
    assert_eq!(
        by_trailer(&said.unwrap_or_default()),
        wrote(&[(&handed[..SHORT], "WRITER1")]),
        "the writer a merge's trailer names wasn't read by the first of its commit, or \
         a merge with no trailer, or a gate's alone, named one"
    );
    // Read whole, as the hour reads it: main's log, the clone, and a
    // mesh that isn't there, which a trailer that names the writer
    // leaves unopened.
    let short = &handed[..SHORT];
    let log = format!("{handed} 100 Merge pull request #11 from Jitsusama/a-branch\n");
    let hour = json!({"measures": [{
        "repo": "core.nix", "measure": "edit-to-merge", "now": 59.8, "target": 40.3,
        "owner": "GATE01", "by_owner": {"GATE01": [format!("{short} Wide: 47 min")]},
    }]})
    .to_string();
    assert_eq!(
        own(&read(&hour, &log, &clone, &at.join("nowhere"), TEN / 1000)),
        [format!("{short} Wide: 47 min, written by WRITER1")],
        "an hour read over a clone of core didn't say a slow change with the writer \
         its merge's trailer names"
    );
    let lacking = "0123456789abcdef0123456789abcdef01234567";
    assert!(
        trailers(&clone, &[&handed, lacking]).is_err(),
        "a merge the clone lacks wasn't a read that failed"
    );
}

#[test]
fn the_journal_says_why_a_read_failed_and_what_a_change_then_falls_to() {
    assert_eq!(
        (trailers_unread("git said no"), notes_unread("no mesh")),
        (
            "cadence: the trailers of the merges behind the median of minutes to merge \
             weren't read, so a slow change's writer is the one the mesh's landing notes \
             name: git said no"
                .to_owned(),
            "cadence: the mesh's landing notes weren't read, so a slow change behind the \
             median of minutes to merge whose merge's trailer names no writer is said \
             with none: no mesh"
                .to_owned(),
        ),
        "the journal didn't say which read failed, why, and what a change falls to"
    );
}

// Asked of each slow change's writer on 17 December 2026, at 59.8
// minutes against at most 40.3, each reply cadence's keeper read
// (G9XNTT 51bdab3d, U9EFJ1 5531a760, B619F2B9 4cd1b432, FTAFFO
// 9e3b8e6c) said the minutes were the wait for a lent machine and step
// two's run, and none the change: a whole turn each, of one figure.
#[test]
fn no_writer_is_sent_an_ask_of_the_minutes_to_merge() {
    let trailers = git_says(&[(WIDE_MERGE, "GATE01 for WRITER1")]);
    let notes = wrote(&[("core.nix#13", "WRITER3")]);
    let read = Asked::default().read(SLOW, LOG, Ok(trailers), Ok(notes));
    let hour = clean(&read);
    let mut ledger = Vec::new();
    let told = file(&mut ledger, &hour, "2026-12-17", 1000);
    let others = told.iter().filter(|(whom, _)| whom != "GATE01").count();
    assert_eq!(
        (others, by_owner(&hour[0]).len(), given(&read)),
        (0, 0, 0),
        "a slow change's writer, or its folders' owner, was asked of the minutes to \
         merge: {told:?}"
    );
}

#[test]
fn one_ask_reaches_the_measures_owner_with_the_three_slowest() {
    let trailers = git_says(&[(WIDE_MERGE, "GATE01 for WRITER1")]);
    let notes = wrote(&[("core.nix#13", "WRITER3")]);
    let read = Asked::default().read(SLOW, LOG, Ok(trailers), Ok(notes));
    let mut ledger = Vec::new();
    let told = file(&mut ledger, &clean(&read), "2026-12-17", 1000);
    let filed: Vec<(&str, Option<&str>)> = ledger
        .iter()
        .map(|entry| (entry.key.as_str(), entry.owner.as_deref()))
        .collect();
    assert_eq!(
        (told.len(), filed),
        (
            1,
            vec![("hour:clean:core.nix:edit-to-merge", Some("GATE01"))]
        ),
        "the slow changes weren't one ask of the measure's owner, under its own key"
    );
    let (whom, text) = &told[0];
    let at = |line: &str| text.find(line);
    let slowest = [
        at("bbbbbbbbbbbb Slow: 95 min, no writer said"),
        at("cccccccccccc Third: 62 min, written by WRITER3"),
        at("aaaaaaaaaaaa Wide: 47 min, written by WRITER1"),
    ];
    assert!(
        whom == "GATE01"
            && slowest.iter().all(Option::is_some)
            && slowest.is_sorted()
            && at("Fourth").is_none(),
        "the owner wasn't told the three slowest, slowest first, each with its writer \
         beside it, and no fourth: {text}"
    );
}

#[test]
fn only_the_median_of_minutes_has_a_writer_said_beside_its_changes() {
    let trailers = [(WIDE_MERGE, "GATE01 for WRITER1")];
    for measure in ["shared-files", "suppressions"] {
        let health = health(measure);
        let asked = Asked::default();
        assert_eq!(
            asked.read(&health, LOG, Ok(git_says(&trailers)), Ok(wrote(&[]))),
            health,
            "an entry of {measure}, which names no change, was said anew because it \
             opens as a merge does"
        );
    }
    let wide = Asked::default().read(WIDE, LOG, Ok(git_says(&trailers)), Ok(wrote(&[])));
    assert_eq!(
        own(&wide)[0],
        "aaaaaaaaaaaa Wide: 24 of 30 files",
        "a wide change, which is no writer's to answer for, was said with one"
    );
}

#[test]
fn a_change_nothing_names_the_writer_of_is_said_with_none() {
    let none = [
        ("of another repository", "world#11", LOG),
        ("of a merge the log lacks", "core.nix#14", LOG),
        (
            "of a commit that merged no pull request",
            "core.nix#11",
            "aaaaaaaaaaaa1111 100 Revert \"Merge pull request #11 from Jitsusama/wide\"\n",
        ),
    ];
    for (what, change, log) in none {
        let notes = wrote(&[(change, "WRITER1")]);
        let read = Asked::default().read(SLOW, log, Ok(git_says(&[])), Ok(notes));
        assert_eq!(
            own(&read),
            NO_WRITER,
            "a writer said {what} was said beside a change"
        );
    }
}

/// Code-health's hour with files-per-change past its target in core:
/// four changes, laid to two folders' owners, each owner's widest
/// first, one with a title that holds what parts a line from its
/// owner twice running, and what parts a title from its figure.
const WIDE: &str = r#"{"measures":[{"repo":"core.nix","measure":"files-per-change",
    "now":9,"target":4,"owner":"KEEPER1","files":["dddddddddddd Fourth: 7 of 9 files"],
    "by_owner":{
    "KEEPER1":["aaaaaaaaaaaa Wide: 24 of 30 files","bbbbbbbbbbbb Slow: 9 of 9 files",
        "dddddddddddd Fourth: 7 of 9 files"],
    "PORTAL1":["cccccccccccc Third · · and: more: 15 of 40 files"]}}]}"#;

// The middle change's width is no one writer's to move: asked of
// each writer at 19:10 UTC on 15 December, seventeen sessions
// answered within two minutes, a whole turn each, of one figure.
// It is its keeper's, whole, the widest changes behind it.
#[test]
fn the_changes_behind_files_per_change_are_asked_of_its_keeper_alone() {
    let asked = Asked::default();
    let trailers = git_says(&[(WIDE_MERGE, "GATE01 for WRITER1")]);
    let notes = wrote(&[("core.nix#11", "WRITER1"), ("core.nix#13", "WRITER1")]);
    let read = asked.read(WIDE, LOG, Ok(trailers), Ok(notes));
    let wide = &clean(&read)[0];
    assert_eq!(
        wide.behind,
        [
            "aaaaaaaaaaaa Wide: 24 of 30 files",
            "cccccccccccc Third and: more: 15 of 40 files",
            "bbbbbbbbbbbb Slow: 9 of 9 files",
        ],
        "the three widest changes behind files-per-change weren't said widest first \
         by the figure after each title, whoever's folders hold them, or one kept \
         what parts a line from an owner"
    );
    assert!(
        by_owner(wide).is_empty() && wide.owner == "KEEPER1",
        "a change behind files-per-change was asked of a session other than the \
         measure's keeper: {:?}",
        by_owner(wide)
    );
    assert_eq!(
        asked.calls(),
        (0, 0),
        "git or the mesh was opened for an hour whose only changes are wide ones"
    );
}

#[test]
fn every_wide_change_is_kept_widest_first_and_one_that_says_no_width_last() {
    let hour = r#"{"measures":[{"measure":"files-per-change","by_owner":{
        "FIRST01":["aaaaaaaaaaaa A title alone","bbbbbbbbbbbb Narrow: 5 of 6 files"],
        "SECOND1":["cccccccccccc Wide: 12 of 17 files","dddddddddddd Old: 9 files",
            "0aaaaaaaaaaa Even: 5 of 8 files"]}}]}"#;
    let kept: Value = serde_json::from_str(&of_its_keeper(hour)).expect("no hour was kept");
    assert_eq!(
        (
            &kept["measures"][0]["files"],
            &kept["measures"][0]["by_owner"]
        ),
        (
            &json!([
                "cccccccccccc Wide: 12 of 17 files",
                "dddddddddddd Old: 9 files",
                "0aaaaaaaaaaa Even: 5 of 8 files",
                "bbbbbbbbbbbb Narrow: 5 of 6 files",
                "aaaaaaaaaaaa A title alone",
            ]),
            &json!({}),
        ),
        "each owner's wide changes weren't all made the measure's own, widest first \
         by the figure each opens with, two as wide by their own words and not \
         their folders' owners' names, or an owner was left with one"
    );
    let none = [
        health("shared-files"),
        SLOW.to_owned(),
        r#"{"measures":[{"measure":"files-per-change","by_owner":{"KEEPER1":[]}}]}"#.to_owned(),
        r#"{"measures":[{"measure":"files-per-change","files":["a.rs"]}]}"#.to_owned(),
        "not an hour".to_owned(),
    ];
    for hour in none {
        assert_eq!(
            of_its_keeper(&hour),
            hour,
            "an hour that names no wide change wasn't handed back as it was"
        );
    }
}

#[test]
fn the_slow_changes_are_their_measures_own_beside_the_wide_ones() {
    let measure = |hour: &str| {
        let read: Value = serde_json::from_str(hour).expect("the hour didn't read");
        read["measures"][0].clone()
    };
    let both = json!({ "measures": [measure(SLOW), measure(WIDE)] }).to_string();
    let trailers = git_says(&[(WIDE_MERGE, "GATE01 for WRITER1")]);
    let read = Asked::default().read(&both, LOG, Ok(trailers), Ok(wrote(&[])));
    let said = clean(&read);
    assert_eq!(
        said[0].behind,
        [
            NO_WRITER[0],
            NO_WRITER[1],
            "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
        ],
        "the three slowest weren't said slowest first, each with its writer beside \
         it, in an hour that also names wide ones"
    );
    assert!(
        by_owner(&said[0]).is_empty() && by_owner(&said[1]).is_empty() && said[1].behind.len() == 3,
        "the slow changes or the wide ones of an hour that names both weren't their \
         measures' own: {:?} {:?}",
        said[0].behind,
        said[1].behind
    );
    // With neither the trailers nor the mesh read the slow ones are
    // still their measure's own, and so are the wide ones.
    let (no_git, no_mesh) = (Err("git said no".to_owned()), Err("no mesh".to_owned()));
    let neither = clean(&Asked::default().read(&both, LOG, no_git, no_mesh));
    assert!(
        by_owner(&neither[0]).is_empty() && by_owner(&neither[1]).is_empty(),
        "with the trailers and the mesh unread a slow change went to its folders' \
         owner, or a wide one went back to one: {:?} {:?}",
        neither[0].behind,
        neither[1].behind
    );
}

#[test]
fn an_hour_that_names_no_slow_change_is_handed_back_as_it_was() {
    let trailers = [(WIDE_MERGE, "GATE01 for WRITER1")];
    let of_files = health("shared-files");
    let in_its_target = r#"{"measures":[{"repo":"core.nix","measure":"edit-to-merge",
        "now":30,"target":40.3,"owner":"GATE01","files":[],"by_owner":{}}]}"#;
    let none = [
        "",
        "not an hour",
        r#"{"measures":7}"#,
        "[]",
        "7",
        of_files.as_str(),
        in_its_target,
    ];
    for hour in none {
        assert_eq!(
            Asked::default().read(hour, LOG, Ok(git_says(&trailers)), Ok(wrote(&[]))),
            hour,
            "an hour that names no slow change wasn't handed back as it was"
        );
    }
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let nowhere = dir.path().join("nowhere");
    assert_eq!(
        read(&of_files, LOG, &nowhere, &nowhere, TEN / 1000),
        of_files,
        "an hour that names no slow change, read where there's neither a clone nor a \
         mesh, wasn't handed back as it was"
    );
}

#[test]
fn a_landing_is_read_two_days_back_and_a_mesh_unread_names_no_writer() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let root = &dir.path().join("pi/agentic-harness.pi");
    // No clone of core is here, so the trailers go unread and each
    // change falls to the notes.
    let no_clone = &dir.path().join("core.git");
    // Landed forty hours before the hour, and forty-nine, the second
    // spoken of again within the two days.
    let wide = mesh("WRITER1", "core.nix#11", None, true);
    put(root, "2026-12-06", TEN, "WRITER1", &wide);
    let third = mesh("WRITER2", "core.nix#13", None, false);
    put(root, "2026-12-05", TEN - 9 * HOUR, "WRITER2", &third);
    let recap = "WRITER2 landed core.nix#13 yesterday. For the person: none.";
    put(root, "2026-12-06", TEN + HOUR, "WRITER2", recap);
    let now = (TEN + 40 * HOUR) / 1000;
    assert_eq!(
        own(&read(SLOW, LOG, no_clone, dir.path(), now)),
        [
            NO_WRITER[0],
            NO_WRITER[1],
            "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
            NO_WRITER[3],
        ],
        "a change landed forty hours before the hour wasn't said with its writer, or \
         one landed past two days was, as one read as landed anew by a later word of it"
    );
    assert_eq!(
        own(&read(SLOW, LOG, no_clone, &dir.path().join("nowhere"), now)),
        NO_WRITER,
        "with the mesh unread a change was said with a writer"
    );
}

#[test]
fn a_change_merged_for_its_writer_is_said_as_the_writers_only_once_who_landed_it_says() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let root = &dir.path().join("pi/agentic-harness.pi");
    let no_clone = &dir.path().join("core.git");
    let now = (TEN + 2 * HOUR) / 1000;
    // A gate merges two changes and says whose the second was: it
    // merges for others, by its own word. A writer merges its own.
    for (minutes, by, change) in [
        (0, "GATE01", "core.nix#11"),
        (1, "GATE01", "core.nix#12"),
        (3, "WRITER3", "core.nix#13"),
    ] {
        let merge = mesh(by, change, None, true);
        put(root, "2026-12-06", TEN + minutes * MINUTE, by, &merge);
    }
    let slow = "WRITER2 landed core.nix#12. For the person: none.";
    put(root, "2026-12-06", TEN + 2 * MINUTE, "GATE01", slow);
    let unsaid = [
        "bbbbbbbbbbbb Slow: 95 min, written by WRITER2",
        "cccccccccccc Third: 62 min, written by WRITER3",
        NO_WRITER[2],
        NO_WRITER[3],
    ];
    assert_eq!(
        own(&read(SLOW, LOG, no_clone, dir.path(), now)),
        unsaid,
        "a change a gate merged and named no writer of was said as the gate's, which \
         didn't write it; or one whose writer the gate said, or one its writer merged, \
         wasn't said with that writer"
    );
    let decoy = "DECOY01 landed core.nix#11. For the person: none.";
    put(root, "2026-12-06", TEN + 4 * MINUTE, "STRANGE1", decoy);
    assert_eq!(
        own(&read(SLOW, LOG, no_clone, dir.path(), now)),
        unsaid,
        "a session that didn't land a change said whose it was and was believed"
    );
    let wide = "WRITER1 landed core.nix#11. For the person: none.";
    put(root, "2026-12-06", TEN + 5 * MINUTE, "GATE01", wide);
    assert_eq!(
        own(&read(SLOW, LOG, no_clone, dir.path(), now))[2],
        "aaaaaaaaaaaa Wide: 47 min, written by WRITER1",
        "a change its gate said the writer of wasn't said with that writer"
    );
}
