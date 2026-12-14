//! Tests of laying the records a machine follows: what is laid, left
//! and refused of what a branch holds, and the branch as git fetches
//! it from a remote these make.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;

use super::{AT_MOST, Branch, Did, Given, Held, Line, Published, lay};
use crate::take::Kind;

mod ending;
mod signed;

/// A commit on the line the builds are made from.
const ON: &str = "0123456789abcdef0123456789abcdef01234567";

/// A commit that line never held.
const OFF: &str = "fedcba9876543210fedcba9876543210fedcba98";

const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";

/// A branch that holds what a test gives it.
#[derive(Default)]
struct Fake {
    /// What it holds of a kind, or why its store doesn't say.
    holds: BTreeMap<&'static str, Result<Held, String>>,
    /// The one commit on the line, where a line is named.
    line: Option<&'static str>,
    /// Whether the line's store doesn't answer.
    unanswering: bool,
    /// The commits asked of the line.
    asked: Vec<String>,
}

impl Fake {
    fn holding(kind: Kind, held: Vec<u8>) -> Self {
        let mut fake = Self::default();
        fake.holds(kind, held);
        fake
    }

    fn holds(&mut self, kind: Kind, held: Vec<u8>) {
        self.holds.insert(kind.word(), Ok(Held::File(held)));
    }

    /// Held to a line whose one commit is [`ON`].
    fn with_a_line(self) -> Self {
        self.with_the_line(ON)
    }

    fn with_the_line(mut self, holding: &'static str) -> Self {
        self.line = Some(holding);
        self
    }
}

impl Published for Fake {
    fn held(&mut self, name: &str) -> Result<Held, String> {
        let kind = name.strip_suffix(".json").expect("a record's name");
        self.holds.get(kind).cloned().unwrap_or(Ok(Held::Nothing))
    }

    fn lined(&self) -> bool {
        self.line.is_some()
    }

    fn on_line(&mut self, sha: &str) -> Result<bool, String> {
        self.asked.push(sha.to_owned());
        if self.unanswering {
            return Err("the line's store doesn't say".to_owned());
        }
        Ok(self.line == Some(sha))
    }
}

/// A record of `kind` as its builder publishes it, naming `sha` and
/// `path`.
fn record(kind: Kind, sha: &str, path: &str) -> Vec<u8> {
    let record = json!({"v": 1, "kind": kind, "sha": sha, "path": path, "built": "by its builder"});
    format!("{record}\n").into_bytes()
}

/// A machine's folders: where records are laid, and this program's
/// own.
struct PlayedMachine(tempfile::TempDir);

impl PlayedMachine {
    fn new() -> Self {
        Self(tempfile::tempdir().expect("a temporary folder"))
    }

    fn given(&self) -> Given {
        Given {
            into: self.0.path().join("takes"),
            staged: self.0.path().join("state/staged"),
        }
    }

    fn file(&self, kind: Kind) -> PathBuf {
        self.given().into.join(format!("{kind}.json"))
    }

    /// What is laid of `kind`, if anything is.
    fn laid(&self, kind: Kind) -> Option<Vec<u8>> {
        fs::read(self.file(kind)).ok()
    }

    /// What a run does of each kind, where the machine has no fault.
    fn lays(&self, published: &mut dyn Published) -> Vec<Line> {
        let lines = lay(&self.given(), published).into_iter();
        lines.map(|line| line.expect("no fault")).collect()
    }
}

/// What a run did, a kind, and the commit it read.
fn did(lines: &[Line]) -> Vec<(Kind, Did, Option<&str>)> {
    let lines = lines.iter();
    lines
        .map(|line| (line.kind, line.did, line.sha.as_deref()))
        .collect()
}

#[test]
fn a_record_the_branch_holds_is_laid_whole_as_the_follower_reads_it() {
    let machine = PlayedMachine::new();
    let mut branch = Fake::holding(Kind::Mycelium, record(Kind::Mycelium, ON, MYCELIUM));
    branch.holds(Kind::Harness, record(Kind::Harness, OFF, HARNESS));
    let lines = machine.lays(&mut branch);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Laid, Some(ON)),
            (Kind::Harness, Did::Laid, Some(OFF)),
        ],
        "mycelium's is laid before the harness's"
    );
    assert!(!lines.iter().any(Line::failed), "and the run ends well");
    assert_eq!(lines[0].path.as_deref(), Some(Path::new(MYCELIUM)));
    for (kind, sha, path) in [
        (Kind::Mycelium, ON, MYCELIUM),
        (Kind::Harness, OFF, HARNESS),
    ] {
        assert_eq!(
            machine.laid(kind),
            Some(record(kind, sha, path)),
            "what is laid is what the branch holds, byte for byte"
        );
        let read = super::super::record(&machine.given().into, kind).expect("read");
        let read = read.expect("a record is there");
        assert_eq!(
            (read.sha.as_str(), read.path.as_path()),
            (sha, Path::new(path)),
            "and the follower's reader reads it"
        );
    }
    let mode = fs::metadata(machine.given().into).expect("made").mode();
    assert_eq!(
        mode & 0o777,
        0o700,
        "a folder it made is its account's alone"
    );
    let said = serde_json::to_value(&lines[0]).expect("a line");
    let line = json!({"kind": "mycelium", "did": "laid", "sha": ON, "path": MYCELIUM});
    assert_eq!(
        said, line,
        "a line says what it did, and no why where it laid"
    );
}

#[test]
fn a_record_laid_already_is_left_and_one_that_changed_is_laid_over_it() {
    let skiff = PlayedMachine::new();
    let mut branch = Fake::holding(Kind::Harness, record(Kind::Harness, ON, HARNESS));
    skiff.lays(&mut branch);
    let first = fs::metadata(skiff.file(Kind::Harness)).expect("laid").ino();
    let lines = skiff.lays(&mut branch);
    assert_eq!(
        did(&lines)[1],
        (Kind::Harness, Did::Same, Some(ON)),
        "the same record isn't laid again"
    );
    let second = fs::metadata(skiff.file(Kind::Harness)).expect("laid").ino();
    assert_eq!(first, second, "the file laid is the one left there");
    let next = "/nix/store/cccccccccccccccccccccccccccccccc-harness-0.2.0";
    branch.holds(Kind::Harness, record(Kind::Harness, OFF, next));
    let lines = skiff.lays(&mut branch);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Laid, Some(OFF)));
    assert_eq!(
        skiff.laid(Kind::Harness),
        Some(record(Kind::Harness, OFF, next)),
        "a record that changed replaces the one laid"
    );
}

#[test]
fn what_the_branch_lacks_leaves_what_is_laid() {
    let skiff = PlayedMachine::new();
    let held = record(Kind::Mycelium, ON, MYCELIUM);
    skiff.lays(&mut Fake::holding(Kind::Mycelium, held.clone()));
    let lines = skiff.lays(&mut Fake::default());
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Nothing, None),
        ],
        "a kind the branch holds no record of is said as nothing done"
    );
    assert!(!lines.iter().any(Line::failed), "which fails no run");
    assert_eq!(
        skiff.laid(Kind::Mycelium),
        Some(held),
        "and takes no machine off the build it follows"
    );
    assert_eq!(skiff.laid(Kind::Harness), None, "nor lays what none named");
    let said = serde_json::to_value(&lines[1]).expect("a line");
    assert_eq!(
        said,
        json!({"kind": "harness", "did": "nothing"}),
        "in the word the follower says of a kind it did nothing with"
    );
}

#[test]
fn what_is_no_record_is_never_laid_and_fails_the_run() {
    let machine = PlayedMachine::new();
    let laid = record(Kind::Mycelium, ON, MYCELIUM);
    machine.lays(&mut Fake::holding(Kind::Mycelium, laid.clone()));
    let later = json!({"v": 2, "kind": "mycelium", "sha": ON, "path": MYCELIUM});
    let file = |held: &[u8]| Held::File(held.to_vec());
    let unread: [(&str, Held, &str); 5] = [
        ("no JSON", file(b"<html>"), "mycelium.json"),
        (
            "another kind's",
            file(&record(Kind::Harness, ON, HARNESS)),
            "harness",
        ),
        (
            "a later version's",
            file(later.to_string().as_bytes()),
            "version",
        ),
        ("nothing at all", file(b""), "mycelium.json"),
        (
            "no plain file",
            Held::Other("mycelium.json is no plain file".into()),
            "no plain file",
        ),
    ];
    for (what, held, why) in unread {
        let mut branch = Fake::holding(Kind::Harness, record(Kind::Harness, OFF, HARNESS));
        branch.holds.insert("mycelium", Ok(held));
        let lines = machine.lays(&mut branch);
        assert_eq!(
            did(&lines),
            [
                (Kind::Mycelium, Did::Unread, None),
                (Kind::Harness, Did::Laid, Some(OFF)),
            ],
            "{what} is unread, and the other kind's record is still laid"
        );
        assert!(lines[0].failed(), "{what} fails the run");
        let said = lines[0].why.as_deref().expect("a why");
        assert!(said.contains(why), "{what} is said with why: {said}");
        assert_eq!(
            machine.laid(Kind::Mycelium).as_ref(),
            Some(&laid),
            "{what} leaves what is laid"
        );
        fs::remove_file(machine.file(Kind::Harness)).expect("laid");
    }
}

// Council 000054: a fault of the machine, a store that doesn't answer
// or a folder that can't be written, was printed as the record being
// unread, with no word of which folder and none of the commit named.
#[test]
fn a_fault_of_the_machine_is_said_as_one_and_as_no_word_on_the_record() {
    let machine = PlayedMachine::new();
    let laid = record(Kind::Mycelium, ON, MYCELIUM);
    machine.lays(&mut Fake::holding(Kind::Mycelium, laid.clone()).with_a_line());
    let next = record(Kind::Mycelium, ON, "/nix/store/c-mycelium-0.2.0");
    let mut silent = Fake::holding(Kind::Harness, record(Kind::Harness, OFF, HARNESS));
    silent
        .holds
        .insert("mycelium", Err("git ls-tree didn't end".into()));
    let mut unsure = Fake::holding(Kind::Mycelium, next.clone()).with_a_line();
    unsure.unanswering = true;
    for (what, mut branch, why) in [
        ("a tip's store unanswering", silent, "didn't end"),
        ("a line's store unanswering", unsure, "doesn't say"),
    ] {
        let did = lay(&machine.given(), &mut branch);
        let fault = did[0].as_ref().expect_err("a fault");
        assert!(fault.contains(why), "{what} is said with why: {fault}");
        assert_eq!(
            machine.laid(Kind::Mycelium).as_ref(),
            Some(&laid),
            "{what} leaves what is laid"
        );
        let harness = did[1].as_ref().expect("the other kind is still told");
        assert!(!harness.failed(), "{what} fails no other kind: {harness:?}");
    }
    // A folder it can't lay in: a plain file stands where one would be.
    let given = Given {
        into: machine.0.path().join("taken"),
        ..machine.given()
    };
    fs::write(&given.into, b"").expect("written");
    let did = lay(&given, &mut Fake::holding(Kind::Mycelium, next));
    let fault = did[0].as_ref().expect_err("a fault");
    let folder = given.into.display().to_string();
    assert!(
        fault.contains(&folder) && fault.contains(ON) && fault.contains("mycelium.json"),
        "it names the folder, the record and the commit it names: {fault}"
    );
}

#[test]
fn a_record_of_mycelium_naming_a_commit_off_the_builds_line_is_refused() {
    let machine = PlayedMachine::new();
    let laid = record(Kind::Mycelium, ON, MYCELIUM);
    machine.lays(&mut Fake::holding(Kind::Mycelium, laid.clone()).with_a_line());
    // What names no commit whole is never asked of the line: git would
    // read `main~1` as a commit, and `--all` as a word of its own. Nor
    // is a name of a commit's length that isn't one: git reads the
    // third as the line's own tip.
    let long = "g".repeat(64);
    let off = [
        (OFF, 1),
        ("main~1", 0),
        ("--all", 0),
        (&ON[..12], 0),
        ("", 0),
        ("refs/records/line~00~0~0~0~0~0~0~0~0~0~0", 0),
        (long.as_str(), 0),
    ];
    for (sha, asks) in off {
        let mut branch =
            Fake::holding(Kind::Mycelium, record(Kind::Mycelium, sha, MYCELIUM)).with_a_line();
        branch.holds(Kind::Harness, record(Kind::Harness, sha, HARNESS));
        let lines = machine.lays(&mut branch);
        assert_eq!(
            did(&lines),
            [
                (Kind::Mycelium, Did::Refused, Some(sha)),
                (Kind::Harness, Did::Laid, Some(sha)),
            ],
            "{sha:?} is refused of mycelium, and only of mycelium"
        );
        assert!(lines[0].failed(), "a refusal fails the run");
        let why = lines[0].why.as_deref().expect("a why");
        assert!(
            why.contains(&format!("{sha:?}")) && why.contains("line"),
            "it says the commit and the line: {why}"
        );
        assert_eq!(branch.asked.len(), asks, "{sha:?} asked of the line");
        assert_eq!(
            machine.laid(Kind::Mycelium).as_ref(),
            Some(&laid),
            "what is laid stays"
        );
    }
    // Council 000054: the record laid already is refused too, once the
    // line no longer holds its commit, rather than said to be the same.
    let mut moved = Fake::holding(Kind::Mycelium, laid.clone()).with_the_line(OFF);
    let lines = machine.lays(&mut moved);
    assert_eq!(
        did(&lines)[0],
        (Kind::Mycelium, Did::Refused, Some(ON)),
        "a record laid whose commit left the line is refused, not the same"
    );
    assert_eq!(machine.laid(Kind::Mycelium), Some(laid), "and is left laid");
}

// Council 000054: a run given no line refused a record whose commit
// wasn't a commit's whole name, as off a line nobody named.
#[test]
fn a_run_given_no_line_lays_a_record_of_mycelium_whatever_commit_it_names() {
    let machine = PlayedMachine::new();
    for sha in [OFF, "main~1", "0123abcd"] {
        let mut branch = Fake::holding(Kind::Mycelium, record(Kind::Mycelium, sha, MYCELIUM));
        let lines = machine.lays(&mut branch);
        assert_eq!(
            did(&lines)[0],
            (Kind::Mycelium, Did::Laid, Some(sha)),
            "its commit is its writer's word where no line is named"
        );
        assert!(branch.asked.is_empty(), "and nothing is asked of a line");
    }
}

/// Runs git in `folder` as a test's own author, and says what it
/// printed.
fn git(folder: &Path, words: &[&str]) -> String {
    let ran = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false", "-C"])
        .arg(folder)
        .args(words)
        .stdin(Stdio::null())
        .output()
        .expect("git runs");
    assert!(
        ran.status.success(),
        "git {words:?}: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// A remote with a line `main` of two commits, a commit beside it,
/// and a branch `records` of its own root that tests fill.
struct Remote {
    dir: tempfile::TempDir,
    /// The first commit of `main`.
    first: String,
    /// A commit on a branch beside `main`.
    beside: String,
}

impl Remote {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let at = dir.path().join("remote");
        fs::create_dir_all(&at).expect("made");
        git(&at, &["init", "--quiet", "--initial-branch", "main"]);
        git(
            &at,
            &["commit", "--quiet", "--allow-empty", "--message", "first"],
        );
        let first = git(&at, &["rev-parse", "HEAD"]);
        git(&at, &["checkout", "--quiet", "-b", "beside"]);
        git(
            &at,
            &["commit", "--quiet", "--allow-empty", "--message", "beside"],
        );
        let beside = git(&at, &["rev-parse", "HEAD"]);
        git(&at, &["checkout", "--quiet", "main"]);
        git(
            &at,
            &["commit", "--quiet", "--allow-empty", "--message", "second"],
        );
        git(&at, &["checkout", "--quiet", "--orphan", "records"]);
        git(
            &at,
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                "--message",
                "none yet",
            ],
        );
        Self { dir, first, beside }
    }

    fn at(&self) -> PathBuf {
        self.dir.path().join("remote")
    }

    fn url(&self) -> String {
        self.at().to_str().expect("a utf-8 path").to_owned()
    }

    /// The folder the stores are kept in.
    fn own(&self) -> PathBuf {
        self.dir.path().join("state/records")
    }

    /// Publishes what the folder holds now as the tip of `records`.
    fn publishes(&self) -> String {
        git(&self.at(), &["add", "--all"]);
        git(&self.at(), &["commit", "--quiet", "--message", "published"]);
        git(&self.at(), &["rev-parse", "HEAD"])
    }

    /// Replaces the tip of `records` with a commit of what the folder
    /// holds now that the tip before is no parent of.
    fn rewrites(&self) -> String {
        git(&self.at(), &["add", "--all"]);
        git(
            &self.at(),
            &["commit", "--quiet", "--amend", "--message", "rewritten"],
        );
        git(&self.at(), &["rev-parse", "HEAD"])
    }

    fn fetched(&self, line: Option<&str>) -> Branch {
        Branch::fetched(&self.own(), &self.url(), "records", line, None).expect("fetched")
    }
}

#[test]
fn a_branch_fetched_holds_its_tips_plain_files_and_knows_the_builds_line() {
    let remote = Remote::new();
    let held = record(Kind::Mycelium, &remote.first, MYCELIUM);
    fs::write(remote.at().join("mycelium.json"), &held).expect("written");
    let tip = remote.publishes();
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(branch.held("mycelium.json"), Ok(Held::File(held)));
    assert_eq!(
        branch.held("harness.json"),
        Ok(Held::Nothing),
        "it holds no other"
    );
    let mode = fs::metadata(remote.own()).expect("made").mode();
    assert_eq!(mode & 0o777, 0o700, "its stores are its account's alone");
    assert!(branch.lined(), "it is given a line");
    let on_line = [
        (&remote.first, true, "a commit of the line"),
        (&remote.beside, false, "a commit the fetch never brought"),
        (&tip, false, "the records' own tip, which is no line's"),
    ];
    for (sha, on, what) in on_line {
        assert_eq!(branch.on_line(sha), Ok(on), "{what}");
    }
    drop(branch);
    assert!(!remote.fetched(None).lined(), "no line named, none had");
    // A tip that moved, to one that holds no record, is what the next
    // fetch reads: nothing fetched before answers for it.
    fs::remove_file(remote.at().join("mycelium.json")).expect("removed");
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes();
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(branch.held("mycelium.json"), Ok(Held::Nothing));
    assert_eq!(branch.held("harness.json"), Ok(Held::File(b"{}".to_vec())));
    let machine = PlayedMachine::new();
    let lines = machine.lays(&mut branch);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Unread, None),
        ],
        "and what it holds is laid by the same rule"
    );
    drop(branch);
    // Council 000054: a builder may publish by replacing the tip, and
    // any hand that pushes can: the tip that replaced it is the one
    // read.
    fs::write(remote.at().join("harness.json"), b"{ }").expect("written");
    let rewritten = remote.rewrites();
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(
        branch.held("harness.json"),
        Ok(Held::File(b"{ }".to_vec())),
        "a tip that replaced the one fetched before is read"
    );
    assert_eq!(branch.on_line(&rewritten), Ok(false));
}

// Council 000054: the branch is any pusher's, and what a run kept of
// it grew without end; and two runs at once read each other's fetch.
#[test]
fn a_run_keeps_the_tip_alone_and_holds_its_stores_alone() {
    let remote = Remote::new();
    let large = vec![b'x'; 300_000];
    fs::write(remote.at().join("large"), &large).expect("written");
    let before = remote.publishes();
    fs::remove_file(remote.at().join("large")).expect("removed");
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes();
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(branch.held("harness.json"), Ok(Held::File(b"{}".to_vec())));
    let tip = remote.own().join("tip");
    let has = |object: &str| {
        let asked = ["--git-dir", tip.to_str().expect("utf-8"), "cat-file", "-e"];
        let ran = Command::new("git").args(asked).arg(object).output();
        ran.expect("git runs").status.success()
    };
    assert!(
        !has(&before),
        "what the branch held before its tip is never brought"
    );
    // Held while it is read: a second run ends saying so.
    let said =
        Branch::fetched(&remote.own(), &remote.url(), "records", None, None).expect_err("held");
    assert!(said.contains("another run"), "{said}");
    drop(branch);
    // What a run before left in the tip's store is gone with it.
    fs::write(tip.join("left"), b"by a run before").expect("written");
    remote.fetched(None);
    assert!(!tip.join("left").exists(), "the tip's store is made anew");
    // Council 000055: git runs what a store's own settings name, so
    // one another account could have put there is never fetched into.
    let open = fs::Permissions::from_mode(0o777);
    fs::set_permissions(remote.own(), open).expect("set");
    let said =
        Branch::fetched(&remote.own(), &remote.url(), "records", None, None).expect_err("open");
    assert!(said.contains("no store of this account's alone"), "{said}");
}

// Council 000055: only the refusal after the wait was proved, so a
// run that refused at once passed.
#[test]
fn a_second_run_waits_for_the_first_to_let_the_stores_go() {
    let remote = Remote::new();
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes();
    let first = remote.fetched(None);
    let (own, url) = (remote.own(), remote.url());
    let (tell, told) = mpsc::channel();
    let second = std::thread::spawn(move || {
        tell.send(()).expect("told");
        Branch::fetched(&own, &url, "records", None, None)
    });
    told.recv().expect("the second run is starting");
    // Held a moment into the second's wait. Were the second slow to
    // start it would find the stores free, which passes all the same:
    // this never fails a run that waits.
    std::thread::sleep(Duration::from_millis(300));
    drop(first);
    let mut second = second
        .join()
        .expect("it ran")
        .expect("it has the stores once they are let go");
    assert_eq!(second.held("harness.json"), Ok(Held::File(b"{}".to_vec())));
}

// Council 000055: a store that doesn't answer was proved a fault only
// of a stand-in, so the real one could have said a word on the record.
#[test]
fn a_store_that_doesnt_answer_is_a_fault_and_says_which_store() {
    let remote = Remote::new();
    let held = record(Kind::Mycelium, &remote.first, MYCELIUM);
    fs::write(remote.at().join("mycelium.json"), held).expect("written");
    remote.publishes();
    let mut branch = remote.fetched(Some("main"));
    let (tip, line) = (remote.own().join("tip"), remote.own().join("line"));
    fs::remove_file(line.join("HEAD")).expect("the line's store is broken");
    let said = branch.on_line(&remote.first).expect_err("a fault");
    let named = line.display().to_string();
    assert!(
        said.contains(&named) && said.contains("doesn't say"),
        "{said}"
    );
    fs::remove_dir_all(&tip).expect("the tip's store is gone");
    let said = branch.held("mycelium.json").expect_err("a fault");
    let named = tip.display().to_string();
    assert!(
        said.contains(&named) && said.contains("mycelium.json"),
        "{said}"
    );
    let machine = PlayedMachine::new();
    let did = lay(&machine.given(), &mut branch);
    assert!(
        did.iter().all(Result::is_err),
        "so no line is printed of either kind: {did:?}"
    );
    assert_eq!(machine.laid(Kind::Mycelium), None, "and nothing is laid");
}

// Council 000054: a git that was killed left its lock in the store, and
// every fetch after failed on it until a hand took it away.
#[test]
fn a_fetch_of_the_line_that_fails_leaves_no_store_to_fail_the_next() {
    let remote = Remote::new();
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes();
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(branch.on_line(&remote.first), Ok(true));
    drop(branch);
    let line = remote.own().join("line");
    let left = line.join("refs/records/line.lock");
    fs::write(&left, b"").expect("a lock a killed git left");
    // The line moved, so the fetch has its tip to write.
    let at = remote.at();
    git(&at, &["checkout", "--quiet", "main"]);
    let third = ["commit", "--quiet", "--allow-empty", "--message", "third"];
    git(&at, &third);
    git(&at, &["checkout", "--quiet", "records"]);
    let said = Branch::fetched(&remote.own(), &remote.url(), "records", Some("main"), None)
        .expect_err("the lock fails the fetch");
    assert!(
        said.contains("main") && said.contains("isn't fetched"),
        "{said}"
    );
    assert!(!line.exists(), "the store that failed is removed");
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(
        branch.on_line(&remote.first),
        Ok(true),
        "and the next run fetches the line anew"
    );
    drop(branch);
    // A line taken back to a commit before is fetched as it stands.
    let third = git(&at, &["rev-parse", "main"]);
    git(
        &at,
        &["branch", "--quiet", "--force", "main", &remote.first],
    );
    // The line's store still holds `third`: this is where a commit
    // it holds is said to be off the line.
    let mut branch = remote.fetched(Some("main"));
    assert_eq!(
        (branch.on_line(&remote.first), branch.on_line(&third)),
        (Ok(true), Ok(false)),
        "a commit the line no longer holds is off it"
    );
}

#[test]
fn a_link_a_program_a_folder_or_a_file_past_a_records_size_is_no_record() {
    let remote = Remote::new();
    let at = remote.at();
    let held = record(Kind::Harness, ON, HARNESS);
    let size = usize::try_from(AT_MOST).expect("a size");
    fs::write(at.join("largest.json"), vec![b' '; size]).expect("written");
    fs::write(at.join("past.json"), vec![b' '; size + 1]).expect("written");
    std::os::unix::fs::symlink("largest.json", at.join("link.json")).expect("linked");
    fs::write(at.join("program.json"), &held).expect("written");
    let runs = fs::Permissions::from_mode(0o755);
    fs::set_permissions(at.join("program.json"), runs).expect("set");
    fs::create_dir(at.join("folder.json")).expect("made");
    fs::write(at.join("folder.json/harness.json"), &held).expect("written");
    remote.publishes();
    let mut branch = remote.fetched(None);
    assert_eq!(
        branch.held("largest.json"),
        Ok(Held::File(vec![b' '; size])),
        "a file of the most a record may be is held"
    );
    for (name, why) in [
        ("past.json", "past the 65536 bytes"),
        ("link.json", "no plain file"),
        ("program.json", "no plain file"),
        ("folder.json", "no plain file"),
    ] {
        let Ok(Held::Other(said)) = branch.held(name) else {
            panic!("{name} is no record");
        };
        assert!(said.contains(name) && said.contains(why), "{name}: {said}");
    }
}

#[test]
fn a_branch_that_isnt_there_or_a_name_git_would_read_as_a_word_isnt_fetched() {
    let remote = Remote::new();
    let (store, url) = (remote.own(), remote.url());
    let unfetched = [
        (
            url.as_str(),
            "--upload-pack=touch",
            None,
            "no name for the records' branch",
        ),
        (
            url.as_str(),
            "records",
            Some("-main"),
            "no name for the builds' line",
        ),
        (url.as_str(), "records:refs/heads/main", None, "no name"),
        (url.as_str(), "", None, "no name"),
        ("--upload-pack=touch", "records", None, "no remote"),
        ("", "records", None, "no remote"),
        (url.as_str(), "published", Some("main"), "published"),
        (url.as_str(), "records", Some("mainline"), "mainline"),
    ];
    for (remote, branch, line, why) in unfetched {
        let said = Branch::fetched(&store, remote, branch, line, None).expect_err("unfetched");
        assert!(said.contains(why), "{remote:?} {branch:?} {line:?}: {said}");
        if why.starts_with("no ") {
            assert!(!store.exists(), "a name that is none makes nothing");
        }
    }
    // A fetch that failed leaves no tip of a run before to be read.
    fs::write(remote.at().join("mycelium.json"), b"{}").expect("written");
    remote.publishes();
    remote.fetched(Some("main"));
    git(&remote.at(), &["checkout", "--quiet", "main"]);
    git(&remote.at(), &["branch", "--quiet", "-D", "records"]);
    let said = Branch::fetched(&store, &url, "records", Some("main"), None).expect_err("gone");
    assert!(
        said.contains("records") && said.contains("isn't fetched"),
        "{said}"
    );
    // Council 000055: the name and password a URL carries went to the
    // journal with every fetch that failed.
    let keyed = "https://reader:hunter2@127.0.0.1:1/mycelium.git";
    let said = Branch::fetched(&store, keyed, "records", None, None).expect_err("unreached");
    assert!(
        said.contains("of https://127.0.0.1:1/mycelium.git isn't") && !said.contains("hunter2"),
        "{said}"
    );
}
