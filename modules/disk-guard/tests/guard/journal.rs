use crate::odd;
use disk_guard::band::Band;
use disk_guard::journal::{Journal, Journaled, Line, Passed};
use disk_guard::pace::Paced;
use disk_guard::pass::{Outcome, Reclaimer, SessionKept};
use disk_guard::plan::{Candidate, Class};
use std::fs;
use std::path::{Path, PathBuf};

fn action(path: &str, outcome: Outcome) -> Line {
    Line::Action {
        at: 1_760_000_000.0,
        band: Band::Filling,
        path: PathBuf::from(path),
        kind: "target".to_owned(),
        size: 4096,
        outcome,
    }
}

fn reclaimed(path: &str) -> Line {
    action(path, Outcome::Reclaimed)
}

fn lines(path: &Path) -> Vec<serde_json::Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// A reach's pass that took 42.5 seconds, 30 of them resting and 9.5
/// settling two batches, and ended with 1 MiB taken and unmeasured,
/// having left `left_for_sessions` only for sessions.
fn passed(left_for_sessions: Option<SessionKept>) -> Line {
    Line::Pass(Passed {
        at: 1_760_000_010.0,
        began: 1_760_000_012.0,
        disk: "/home".into(),
        band: Band::Filling,
        end: "reached".to_owned(),
        freed: 1 << 30,
        unmeasured: 1 << 20,
        seconds: 42.5,
        paced: Paced {
            rested: 30.0,
            rests: 1,
            unlinks: 2000,
            ..Paced::default()
        },
        settled: 9.5,
        batches: 2,
        why: "reach",
        offered: 3,
        judged: 2,
        due: 2,
        surveyed: Some(7.25),
        read: Some(1 << 20),
        survey_read: Some(1 << 30),
        whole_read: Some(3 << 30),
        left_for_sessions,
        gave_way: None,
        measured: Some(Band::Filling),
    })
}

// The log says what a pass left only for sessions as the count changes,
// so passes that left three builds and passes that left none read alike
// there until the next line: each pass's row says it, and a pass with
// nothing to say of it, a producers' or a reach that stopped, says none.
#[test]
fn a_pass_s_line_says_what_it_left_only_for_sessions_or_that_it_cant_say() {
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    let left = SessionKept {
        builds: 3,
        bytes: 5 << 30,
        roots: 1,
    };
    for left in [Some(left), Some(SessionKept::default()), None] {
        journal.write(&passed(left)).unwrap();
    }
    let read = lines(&path);
    let said: Vec<_> = read.iter().map(|line| &line["left_for_sessions"]).collect();
    assert_eq!(
        said,
        [
            &json!({ "builds": 3, "bytes": 5u64 << 30, "roots": 1 }),
            &json!({ "builds": 0, "bytes": 0, "roots": 0 }),
            &json!(null),
        ],
        "a pass's line didn't say what it left for sessions, that it left none, or nothing"
    );
}

// On 11 December a pass took one install in 568 seconds and was stopped
// as it settled: its line said the seconds and that it freed nothing.
#[test]
fn a_pass_s_line_says_where_its_seconds_went_and_what_it_never_measured() {
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    Journal::new(&path, 1 << 20).write(&passed(None)).unwrap();
    let read = lines(&path);
    let said = |key: &str| read[0][key].clone();
    assert_eq!(
        [said("rested"), said("settled"), said("batches")],
        [json!(30.0), json!(9.5), json!(2)],
        "a pass's line didn't say how long it rested and settled, and in how many batches"
    );
    assert_eq!(
        [said("freed"), said("unmeasured")],
        [json!(1u64 << 30), json!(1u64 << 20)],
        "a pass's line didn't say what it took and never measured beside what it freed"
    );
    assert_eq!(
        [said("strained"), said("sync_middle"), said("sync_worst")],
        [json!(null), json!(null), json!(null)],
        "a pass no sync answered said a strain or a sync all the same"
    );
}

// Any account reads the machine's guard's journal, through a folder it
// may pass through but not list.
#[test]
fn a_journal_is_readable_by_anyone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    Journal::new(&path, 1 << 20)
        .write(&reclaimed("/tmp/left"))
        .unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o644, "a journal should be readable by every account");
}

#[test]
fn each_line_is_one_json_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    journal.write(&reclaimed("/home/u/src/app/target")).unwrap();
    journal
        .write(&action(
            "/home/u/src/web/target",
            Outcome::Kept("cargo holds it".to_owned()),
        ))
        .unwrap();
    journal.write(&passed(None)).unwrap();
    journal
        .write(&Line::Walk {
            at: 1_760_000_020.0,
            step: "holders",
            seconds: 61.5,
            read: None,
            spared: None,
            rested: None,
            short: None,
            cut_short: false,
        })
        .unwrap();
    journal
        .write(&Line::Start {
            at: 1_760_000_030.0,
            began: 1_760_000_040.0,
            band: Band::Filling,
            path: PathBuf::from("/home"),
            why: "reach",
        })
        .unwrap();
    let read = lines(&path);
    assert_eq!(read.len(), 5);
    assert_eq!(read[2]["seconds"], 42.5);
    assert_eq!(read[0]["event"], "action");
    assert_eq!(read[0]["path"], "/home/u/src/app/target");
    assert_eq!(read[0]["band"], "filling");
    assert_eq!(read[0]["outcome"], "reclaimed");
    assert_eq!(read[1]["outcome"], "kept");
    assert_eq!(read[1]["reason"], "cargo holds it");
    assert_eq!(read[2]["event"], "pass");
    assert_eq!(read[2]["freed"], 1u64 << 30);
    assert_eq!(read[2]["why"], "reach");
    assert_eq!(read[2]["offered"], 3);
    assert_eq!(read[2]["judged"], 2);
    assert_eq!(read[2]["surveyed"], 7.25);
    assert_eq!(
        (&read[2]["read"], &read[2]["survey_read"]),
        (
            &serde_json::json!(1u64 << 20),
            &serde_json::json!(1u64 << 30)
        ),
        "a pass's line didn't say what it and its survey read"
    );
    assert_eq!(
        read[2]["whole_read"],
        3u64 << 30,
        "a pass's line didn't say what the whole guard read while it ran"
    );
    assert_eq!(read[3]["event"], "walk");
    assert_eq!(read[3]["step"], "holders");
    assert_eq!(read[3]["seconds"], 61.5);
    assert!(
        read[3]["read"].is_null(),
        "a walk that couldn't tell said it read something"
    );
    assert_eq!(
        (
            &read[4]["event"],
            &read[4]["band"],
            &read[4]["began"],
            &read[4]["path"]
        ),
        (
            &serde_json::json!("start"),
            &serde_json::json!("filling"),
            &serde_json::json!(1_760_000_040.0),
            &serde_json::json!("/home")
        ),
        "a start's line didn't say its band, when it began and its disk"
    );
}

#[test]
fn a_journal_past_its_limit_starts_again_keeping_one_before_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 500);
    for n in 0..30 {
        journal.write(&reclaimed(&format!("/home/u/{n}"))).unwrap();
    }
    let current = lines(&path);
    let previous = lines(&dir.path().join("journal.jsonl.1"));
    let size = fs::metadata(&path).unwrap().len();
    assert!(size <= 500 + 200, "came to {size} bytes, over 700");
    assert_eq!(current.last().unwrap()["path"], "/home/u/29");
    // Whole lines only, and nothing lost between the two.
    let last_before = previous.last().unwrap()["path"]
        .as_str()
        .unwrap()
        .to_owned();
    let first_now = current[0]["path"].as_str().unwrap();
    let number = |path: &str| path.rsplit('/').next().unwrap().parse::<u32>().unwrap();
    assert_eq!(number(&last_before) + 1, number(first_now));
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        names.len(),
        2,
        "only one earlier journal is kept: {names:?}"
    );
}

fn begin(path: &str, root: &str) -> Line {
    Line::Begin {
        at: 1_760_000_000.0,
        path: PathBuf::from(path),
        root: PathBuf::from(root),
    }
}

#[test]
fn what_was_begun_and_never_ended_is_found_across_both_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 400);
    journal.write(&begin("/t/a", "/t")).unwrap();
    journal.write(&reclaimed("/t/a")).unwrap();
    journal.write(&begin("/t/b", "/t")).unwrap();
    journal.write(&reclaimed("/t/x")).unwrap();
    journal.write(&begin("/t/c", "/t")).unwrap();
    journal.write(&reclaimed("/t/c")).unwrap();
    journal.write(&begin("/u/d", "/u")).unwrap();
    assert!(
        dir.path().join("journal.jsonl.1").exists(),
        "the lines span both files"
    );
    assert_eq!(
        journal.unfinished().unwrap(),
        [
            (PathBuf::from("/t/b"), PathBuf::from("/t")),
            (PathBuf::from("/u/d"), PathBuf::from("/u")),
        ]
    );
    let read = lines(&path);
    let begun = read
        .iter()
        .find(|line| line["event"] == "begin" && line["path"] == "/u/d")
        .unwrap();
    assert_eq!(begun["root"], "/u");
}

// Serde refuses a path that isn't UTF-8, and each line panicked on its
// refusal, so a folder so named stopped the guard at every pass that came
// to it, before it was moved.
#[test]
fn a_path_that_isnt_utf8_is_journalled_and_read_again_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    let (folder, root) = (odd(b"/t\xff/caf\xe9"), odd(b"/t\xff"));
    journal
        .write(&Line::Begin {
            at: 1.0,
            path: folder.clone(),
            root: root.clone(),
        })
        .unwrap();
    assert_eq!(
        journal.unfinished().unwrap(),
        [(folder.clone(), root.clone())],
        "a folder begun by a name that isn't UTF-8 wasn't found again as it was"
    );
    // A sibling whose name reads the same as text stays apart from it.
    let sibling = odd(b"/t\xff/caf\xe8");
    journal
        .write(&Line::Begin {
            at: 1.5,
            path: sibling.clone(),
            root: root.clone(),
        })
        .unwrap();
    journal
        .write(&Line::Action {
            at: 2.0,
            band: Band::Filling,
            path: folder.clone(),
            kind: "trash".to_owned(),
            size: 4096,
            outcome: Outcome::Reclaimed,
        })
        .unwrap();
    assert_eq!(
        journal.unfinished().unwrap(),
        [(sibling, root)],
        "its action didn't end what it began alone, apart from a sibling read alike"
    );
    let cleared = journal.cleared();
    assert!(
        cleared.first().is_some_and(|one| one.path == folder),
        "what was cleared isn't remembered by its own name: {cleared:?}"
    );
    let read = lines(&path);
    assert_eq!(
        (
            &read[0]["path"],
            &read[0]["root"],
            &read[1]["path"],
            &read[2]["path"]
        ),
        (
            &serde_json::json!("/t\u{fffd}/caf\u{fffd}"),
            &serde_json::json!("/t\u{fffd}"),
            &serde_json::json!("/t\u{fffd}/caf\u{fffd}"),
            &serde_json::json!("/t\u{fffd}/caf\u{fffd}"),
        ),
        "a path that isn't UTF-8 isn't told as the text every reader shows: {read:?}"
    );
}

// A line a power cut tore can end inside a character, and a guard from
// before paths were told as text wrote their bytes as they were: read as
// UTF-8 or not at all, one such byte anywhere in the journal ended the
// read, and the guard starting emptied nothing of what the last left
// moved aside.
#[test]
fn a_journal_holding_bytes_that_arent_utf8_still_says_what_was_begun() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let starts = |folder: &str| {
        format!(r#"{{"event":"begin","at":1.0,"path":"{folder}","root":"/u"}}"#).into_bytes()
    };
    let mut written = starts("/u/first");
    written.extend(b"\n{\"event\":\"action\",\"path\":\"/u/caf\xe9\"}\n");
    written.extend(starts("/u/second"));
    // Torn inside the two bytes of an e with an acute accent.
    written.extend(b"\n{\"event\":\"begin\",\"at\":2.0,\"path\":\"/u/caf\xc3");
    fs::write(&path, written).unwrap();
    let begun = Journal::new(&path, 1 << 20)
        .unfinished()
        .unwrap_or_else(|error| panic!("the journal wasn't read for what was begun: {error}"));
    assert_eq!(
        begun,
        [
            (PathBuf::from("/u/first"), PathBuf::from("/u")),
            (PathBuf::from("/u/second"), PathBuf::from("/u")),
        ],
        "the lines around a torn one, and one holding a byte that isn't UTF-8, \
         weren't read"
    );
}

// A line a power cut or a full disk tore has no newline after it, and
// the next line written joined it. The two read as one line that says
// nothing, and that next line may be a guard's `begin`, on the disk
// before its move: what it moved aside was then never found again.
#[test]
fn a_line_written_after_a_torn_one_stands_on_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut written = br#"{"event":"begin","at":1.0,"path":"/u/first","root":"/u"}"#.to_vec();
    written.extend(b"\n{\"event\":\"action\",\"at\":2.0,\"pa");
    fs::write(&path, written).unwrap();
    let mut journal = Journal::new(&path, 1 << 20);
    journal.write(&begin("/u/second", "/u")).unwrap();
    journal.write(&begin("/u/third", "/u")).unwrap();
    assert_eq!(
        journal.unfinished().unwrap(),
        [
            (PathBuf::from("/u/first"), PathBuf::from("/u")),
            (PathBuf::from("/u/second"), PathBuf::from("/u")),
            (PathBuf::from("/u/third"), PathBuf::from("/u")),
        ],
        "a line written after a torn one wasn't read"
    );
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(
        (text.lines().count(), text.contains("\n\n")),
        (4, false),
        "a line that ended whole was given a newline too: {text:?}"
    );
}

// A whole line holding a byte that isn't UTF-8 is none the guard wrote:
// it writes such a path as text with its bytes beside it. Read with a
// replacement character where the byte was, its path is another
// folder's name, and what a guard starting finds begun it empties.
#[test]
fn a_line_whose_own_bytes_arent_utf8_begins_and_ends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut written =
        b"{\"event\":\"begin\",\"at\":1.0,\"path\":\"/u/caf\xe9\",\"root\":\"/u\"}\n".to_vec();
    written.extend(
        "{\"event\":\"begin\",\"at\":1.0,\"path\":\"/u/caf\u{fffd}\",\"root\":\"/u\"}\n".as_bytes(),
    );
    written.extend(b"{\"event\":\"action\",\"at\":2.0,\"path\":\"/u/caf\xe9\"}\n");
    fs::write(&path, written).unwrap();
    assert_eq!(
        Journal::new(&path, 1 << 20).unfinished().unwrap(),
        [(PathBuf::from("/u/caf\u{fffd}"), PathBuf::from("/u"))],
        "a line holding a byte that isn't UTF-8 was read as another folder's"
    );
}

// A line's bytes are read only as an array of bytes. One holding anything
// else names no path, so it neither begins nor ends anything, rather than
// naming the folder its text reads as, which may be a sibling's; where
// the key holds no array at all, the text is the path, as in every line
// from before bytes were kept.
#[test]
fn bytes_a_line_holds_out_of_shape_name_no_path_and_none_at_all_leaves_its_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    fs::write(
        &path,
        [
            r#"{"event":"begin","at":1.0,"path":"/u/kept","root":"/u"}"#,
            r#"{"event":"begin","at":1.0,"path":"/u/odd","path_raw":[47,117,300],"root":"/u"}"#,
            r#"{"event":"action","at":2.0,"path":"/u/kept","path_raw":[47,"u"]}"#,
            r#"{"event":"begin","at":3.0,"path":"/u/text","path_raw":"L3U=","root":"/u"}"#,
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    assert_eq!(
        Journal::new(&path, 1 << 20).unfinished().unwrap(),
        [
            (PathBuf::from("/u/kept"), PathBuf::from("/u")),
            (PathBuf::from("/u/text"), PathBuf::from("/u")),
        ],
        "a begin whose bytes were out of shape was taken up, an action's ended what \
         its text named, or a line with no array of them lost its text"
    );
}

// The lines no pass's reclaim reads again take such a path too, told as
// its text with its bytes beside it, and one that is UTF-8 carries no
// bytes.
#[test]
fn every_line_naming_a_path_takes_one_that_isnt_utf8() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    let disk = odd(b"/mnt/d\xe9");
    for line in [
        Line::Start {
            at: 1.0,
            began: 1.0,
            band: Band::Filling,
            path: disk.clone(),
            why: "reach",
        },
        Line::Rest {
            at: 2.0,
            band: Band::Filling,
            path: disk.clone(),
            seconds: 60.0,
            ripens: false,
        },
        Line::Replaced {
            at: 3.0,
            band: Band::Filling,
            target: disk.clone(),
            count: 1,
            bytes: 5,
        },
    ] {
        journal.write(&line).unwrap();
    }
    journal.write(&reclaimed("/t/plain")).unwrap();
    let read = lines(&path);
    let bytes = serde_json::json!(b"/mnt/d\xe9".to_vec());
    let told: Vec<_> = read
        .iter()
        .map(|line| {
            let key = if line["event"] == "replaced" {
                "target"
            } else {
                "path"
            };
            (line[key].clone(), line[format!("{key}_raw")].clone())
        })
        .collect();
    let text = serde_json::json!("/mnt/d\u{fffd}");
    assert_eq!(
        told,
        [
            (text.clone(), bytes.clone()),
            (text.clone(), bytes.clone()),
            (text, bytes),
            (serde_json::json!("/t/plain"), serde_json::Value::Null),
        ],
        "a line didn't tell its path as its text and, only where it isn't UTF-8, \
         its bytes: {read:?}"
    );
}

/// Reads the journal from inside each reclaim, as a guard dying there
/// would leave it.
struct Peeking {
    journal: PathBuf,
    seen: Vec<Vec<(PathBuf, PathBuf)>>,
}

impl Reclaimer for Peeking {
    fn reclaim(&mut self, _: &Candidate) -> Outcome {
        self.seen
            .push(Journal::new(&self.journal, 1 << 20).unfinished().unwrap());
        Outcome::Reclaimed
    }
}

/// Takes a tenth of a second over each candidate, as a big folder takes
/// hours.
struct Slow;

impl Reclaimer for Slow {
    fn reclaim(&mut self, _: &Candidate) -> Outcome {
        // A tenth of a second over each candidate, as a big folder takes hours.
        std::thread::sleep(std::time::Duration::from_millis(100));
        Outcome::Reclaimed
    }
}

// On 16 November a laptop's pass began at 20:44 and ran to 23:34, and each
// of its thousand lines said 20:44: what it took at 22:46 read as taken two
// hours before, and the one reading the journal for 22:31 to 22:46 found
// nothing. Each line says when its own candidate was done, counted from
// the pass's start in its own clock.
#[test]
fn each_action_is_stamped_when_it_was_done_not_when_its_pass_began() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    let mut journaled = Journaled {
        inner: Slow,
        journal: &mut journal,
        roots: std::collections::HashMap::new(),
        at: 1_000.0,
        since: std::time::Instant::now(),
        band: Band::Filling,
    };
    for name in ["one", "two"] {
        journaled.reclaim(&candidate(&dir.path().join(name)));
    }
    let stamps: Vec<f64> = lines(&path)
        .iter()
        .map(|line| line["at"].as_f64().unwrap())
        .collect();
    assert!(
        stamps[0] >= 1_000.1 && stamps[1] >= stamps[0] + 0.1 && stamps[1] < 1_010.0,
        "stamped by the pass's start, not each action's end: {stamps:?}"
    );
}

fn candidate(path: &Path) -> Candidate {
    Candidate {
        path: path.to_owned(),
        class: Class::Scratch { healthy: None },
        idle: 0.0,
        size: 5,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    }
}

#[test]
fn a_directory_is_begun_before_it_is_reclaimed_and_ended_after() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let (run, file) = (dir.path().join("run"), dir.path().join("out.log"));
    fs::create_dir(&run).unwrap();
    fs::write(&file, "x").unwrap();
    let mut journal = Journal::new(&path, 1 << 20);
    let mut journaled = Journaled {
        inner: Peeking {
            journal: path.clone(),
            seen: Vec::new(),
        },
        journal: &mut journal,
        roots: [&run, &file]
            .into_iter()
            .map(|p| (candidate(p).key(), dir.path().to_owned()))
            .collect(),
        at: 1.0,
        since: std::time::Instant::now(),
        band: Band::Filling,
    };
    assert_eq!(journaled.reclaim(&candidate(&run)), Outcome::Reclaimed);
    assert_eq!(journaled.reclaim(&candidate(&file)), Outcome::Reclaimed);
    assert_eq!(
        journaled.inner.seen,
        [vec![(run.clone(), dir.path().to_owned())], vec![]],
        "a directory is begun before it's touched; a file, unlinked at once, isn't"
    );
    assert!(journal.unfinished().unwrap().is_empty(), "both ended");
    let read = lines(&path);
    assert_eq!(read.len(), 3);
    assert_eq!(read[2]["kind"], "scratch");
}

// A delete is anchored to the root of the offer it is for, told by
// its kind too: an entry may lie at a command's very name, under
// another root, and found by its path alone it was begun under the
// command's. The command itself deletes nothing there, so it begins
// nothing: begun as a delete, a guard that died while it ran had the
// next one resume a delete outside its root.
#[test]
fn a_directory_is_begun_under_the_root_of_its_own_offer_whatever_shares_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let named = dir.path().join("work#sweep");
    fs::create_dir(&named).unwrap();
    let (entries, runs_in) = (dir.path().to_owned(), dir.path().join("work"));
    let command = Candidate {
        class: Class::Producer {
            every: None,
            from: None,
        },
        ..candidate(&named)
    };
    let mut journal = Journal::new(&path, 1 << 20);
    let mut journaled = Journaled {
        inner: Peeking {
            journal: path.clone(),
            seen: Vec::new(),
        },
        journal: &mut journal,
        roots: [
            (candidate(&named).key(), entries.clone()),
            (command.key(), runs_in),
        ]
        .into(),
        at: 1.0,
        since: std::time::Instant::now(),
        band: Band::Filling,
    };
    assert_eq!(journaled.reclaim(&candidate(&named)), Outcome::Reclaimed);
    assert_eq!(journaled.reclaim(&command), Outcome::Reclaimed);
    assert_eq!(
        journaled.inner.seen,
        [vec![(named, entries)], vec![]],
        "the entry is begun under its own offer's root, and the command begins no delete"
    );
}

#[test]
fn the_journal_keeps_the_last_twenty_things_cleared_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut journal = Journal::new(&dir.path().join("journal.jsonl"), 1 << 20);
    for n in 0..25 {
        journal.write(&reclaimed(&format!("/t/{n}"))).unwrap();
        journal
            .write(&action("/kept", Outcome::Kept("in use".to_owned())))
            .unwrap();
    }
    let cleared = journal.cleared();
    assert_eq!(cleared.len(), 20);
    assert_eq!(cleared[0].path, PathBuf::from("/t/24"));
    assert_eq!(cleared[19].path, PathBuf::from("/t/5"));
    assert_eq!(cleared[0].kind, "target");
    assert_eq!(cleared[0].bytes, 4096);
    let at = cleared[0].at;
    assert!(
        (at - 1_760_000_000.0).abs() < 1e-6,
        "came to {at}, not 1760000000"
    );
}

#[test]
fn what_frees_nothing_is_not_counted_as_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let mut journal = Journal::new(&dir.path().join("journal.jsonl"), 1 << 20);
    journal
        .write(&Line::Action {
            at: 1.0,
            band: Band::Filling,
            path: PathBuf::from("/#garbage"),
            kind: "garbage".to_owned(),
            size: 0,
            outcome: Outcome::Reclaimed,
        })
        .unwrap();
    assert!(journal.cleared().is_empty(), "{:?}", journal.cleared());
}

#[test]
fn a_journal_opened_again_remembers_what_was_cleared_across_its_earlier_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 400);
    for n in 0..4 {
        journal.write(&reclaimed(&format!("/t/{n}"))).unwrap();
    }
    assert!(
        dir.path().join("journal.jsonl.1").exists(),
        "set aside once"
    );
    let again = Journal::new(&path, 400);
    let paths: Vec<_> = again.cleared().into_iter().map(|one| one.path).collect();
    assert_eq!(paths, ["/t/3", "/t/2", "/t/1", "/t/0"].map(PathBuf::from));
}

// A journal opened again remembers nothing from a whole line holding a
// byte that isn't UTF-8, which no guard writes: read with a replacement
// character there, the status told of a folder cleared that never was,
// while `journal` and what was left unfinished skipped the same line.
#[test]
fn a_journal_opened_again_remembers_nothing_from_a_line_that_isnt_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    journal.write(&reclaimed("/t/before")).unwrap();
    journal.write(&reclaimed("/t/cafX")).unwrap();
    journal.write(&reclaimed("/t/after")).unwrap();
    let odd: Vec<u8> = fs::read(&path)
        .unwrap()
        .into_iter()
        .map(|byte| if byte == b'X' { 0xe9 } else { byte })
        .collect();
    fs::write(&path, odd).unwrap();
    let again = Journal::new(&path, 1 << 20);
    let paths: Vec<_> = again.cleared().into_iter().map(|one| one.path).collect();
    assert_eq!(
        paths,
        ["/t/after", "/t/before"].map(PathBuf::from),
        "a line that isn't text was remembered as a folder cleared, or cost another line"
    );
}

#[test]
fn nothing_journalled_has_nothing_unfinished() {
    let dir = tempfile::tempdir().unwrap();
    let journal = Journal::new(&dir.path().join("journal.jsonl"), 400);
    assert_eq!(
        journal.unfinished().unwrap(),
        Vec::<(PathBuf, PathBuf)>::new()
    );
}

#[test]
fn a_journal_carries_on_from_what_an_earlier_run_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    Journal::new(&path, 1 << 20)
        .write(&reclaimed("/a"))
        .unwrap();
    Journal::new(&path, 1 << 20)
        .write(&reclaimed("/b"))
        .unwrap();
    assert_eq!(lines(&path).len(), 2);
}
