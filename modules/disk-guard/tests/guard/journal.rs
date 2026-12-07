use disk_guard::band::Band;
use disk_guard::journal::{Journal, Journaled, Line};
use disk_guard::pass::{Outcome, Reclaimer};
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
    journal
        .write(&Line::Pass {
            at: 1_760_000_010.0,
            band: Band::Filling,
            end: "reached".to_owned(),
            freed: 1 << 30,
            seconds: 42.5,
            why: "reach",
            offered: 3,
            judged: 2,
            surveyed: Some(7.25),
            read: Some(1 << 20),
            survey_read: Some(1 << 30),
        })
        .unwrap();
    journal
        .write(&Line::Walk {
            at: 1_760_000_020.0,
            step: "holders",
            seconds: 61.5,
            read: None,
            spared: None,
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
            .map(|p| (p.clone(), dir.path().to_owned()))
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
