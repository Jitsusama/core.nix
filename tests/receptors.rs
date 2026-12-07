//! `mycelium receptors say` as a receptor runs it: what it leaves on disk,
//! and that it takes nothing but a source, a state, counts and times,
//! GitHub's owners and changes and calls' events, so nothing else a
//! receptor read can reach its files through it. And `mycelium receptors
//! wants` as one runs it: the cover of its source a unit a line, and
//! nothing printed where the run didn't end well.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium --realm work receptors say` and `words`, keeping its
/// state in `dir`, with no node running.
fn say(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "receptors", "say"])
        .args(words)
        .arg("--state-folder")
        .arg(dir)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .output()
        .expect("mycelium runs")
}

#[test]
fn a_receptor_says_how_it_stands_in_a_file_its_owners_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let said = say(
        dir.path(),
        &[
            "slack",
            "--state",
            "reading",
            "--hour",
            "1",
            "--today",
            "4",
            "--addressed",
            "2",
            "--every",
            "300",
            "--pid",
            &pid,
        ],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let folder = dir.path().join("receptors");
    let file = folder.join("slack.json");
    assert_eq!(
        String::from_utf8_lossy(&said.stdout).trim(),
        file.display().to_string(),
        "it says where"
    );
    let mode = |path: &Path| fs::metadata(path).expect("there").permissions().mode() & 0o777;
    assert_eq!((mode(&folder), mode(&file)), (0o700, 0o600));
    let record: serde_json::Value =
        serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
    let mut fields: Vec<&str> = record
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    // A process's start is known where /proc or libproc tells it, on Linux and
    // macOS, so only there is it kept; elsewhere the pid alone is judged.
    let mut expected = vec![
        "counts", "every", "pid", "read_at", "realm", "since", "source", "state",
    ];
    if cfg!(any(target_os = "linux", target_os = "macos")) {
        expected.insert(7, "started");
    }
    assert_eq!(fields, expected, "counts and times alone");
    assert_eq!(
        (&record["source"], &record["realm"], &record["counts"]),
        (
            &serde_json::json!("slack"),
            &serde_json::json!("work"),
            &serde_json::json!({"hour": 1, "today": 4, "addressed": 2})
        )
    );
}

#[test]
fn what_a_receptor_read_never_reaches_its_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let standing = ["--every", "300", "--pid", pid.as_str()];
    for planted in [
        vec!["slack", "--state", "reading", "--channel", "general"],
        vec![
            "slack",
            "--state",
            "reading",
            "--subject",
            "Your sign-in code",
        ],
        vec!["slack", "--state", "reading", "--from", "someone"],
        vec!["#general", "--state", "reading"],
        vec!["slack", "--state", "replied"],
        vec!["slack", "--state", "reading", "--today", "many"],
    ] {
        let words: Vec<&str> = planted.iter().chain(&standing).copied().collect();
        let said = say(dir.path(), &words);
        assert!(
            !said.status.success(),
            "{planted:?} was taken: {}",
            String::from_utf8_lossy(&said.stdout)
        );
    }
    assert!(
        !dir.path().join("receptors").exists(),
        "nothing was written"
    );
}

#[test]
fn a_receptor_of_changes_or_a_said_source_says_how_it_stands_and_names_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let standing = ["--state", "quiet", "--every", "60", "--pid", pid.as_str()];
    let folder = dir.path().join("receptors");
    for source in ["changes", "threads"] {
        let words: Vec<&str> = [source].iter().chain(&standing).copied().collect();
        let said = say(dir.path(), &words);
        assert!(said.status.success(), "a receptor of {source} is taken");
        let file = folder.join(format!("{source}.json"));
        let record: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
        assert_eq!(record["source"], serde_json::json!(source));
        assert!(record.get("wanted").is_none(), "the count is the node's");
    }
    for refused in [
        vec!["sensed"],
        vec!["mycelium"],
        vec!["node"],
        vec!["Threads"],
        vec!["changes", "--owner", "jsama", "--item", "jsama/tern#12"],
        vec!["threads", "--event", "abc123"],
        vec!["changes", "--wanted", "3"],
    ] {
        let words: Vec<&str> = refused.iter().chain(&standing).copied().collect();
        let said = say(dir.path(), &words);
        assert!(!said.status.success(), "{refused:?} was taken");
    }
    let mut left: Vec<String> = fs::read_dir(&folder)
        .expect("listed")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort_unstable();
    assert_eq!(
        left,
        ["changes.json", "threads.json"],
        "nothing is written under the tray's name, nor any item of a source that counts \
         nothing for its person"
    );
}

#[test]
fn counts_that_cant_be_are_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let said = say(
        dir.path(),
        &[
            "slack",
            "--state",
            "reading",
            "--today",
            "1",
            "--addressed",
            "5",
            "--every",
            "300",
            "--pid",
            &pid,
        ],
    );
    assert!(!said.status.success(), "more addressed than came in");
    assert!(!dir.path().join("receptors").join("slack.json").exists());
}

/// GitHub's receptor saying it reads, with `more` after its standing words.
fn github(dir: &Path, more: &[&str]) -> Output {
    let pid = std::process::id().to_string();
    let standing = [
        "github", "--state", "reading", "--every", "300", "--pid", &pid,
    ];
    let words: Vec<&str> = standing
        .iter()
        .copied()
        .chain(more.iter().copied())
        .collect();
    say(dir, &words)
}

/// The changes kept in `dir`'s GitHub items file, as `owner/name#N`.
fn kept(dir: &Path) -> Vec<String> {
    let file = dir.join("receptors").join("github.items.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("written")).expect("JSON");
    written["items"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            format!(
                "{}#{}",
                item["repo"].as_str().expect("a repo"),
                item["number"]
            )
        })
        .collect()
}

#[test]
fn the_changes_asking_review_are_kept_whole_in_a_file_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = github(
        dir.path(),
        &[
            "--owner",
            "jsama",
            "--owner",
            "tern",
            "--item",
            "jsama/kestrel#12",
            "--item",
            "tern/skiff#3",
        ],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let file = dir.path().join("receptors").join("github.items.json");
    assert!(
        String::from_utf8_lossy(&said.stdout).contains(&file.display().to_string()),
        "it says where"
    );
    let mode = fs::metadata(&file).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "its owner's alone");
    assert_eq!(kept(dir.path()), ["jsama/kestrel#12", "tern/skiff#3"]);

    let said = github(dir.path(), &[]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert_eq!(
        kept(dir.path()),
        ["jsama/kestrel#12", "tern/skiff#3"],
        "no owners leave the items be"
    );

    let said = github(dir.path(), &["--owner", "jsama"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert!(
        kept(dir.path()).is_empty(),
        "owners named with no item clear them"
    );
}

#[test]
fn a_change_that_isnt_an_owned_one_by_number_is_refused_and_nothing_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for planted in [
        vec![
            "--owner",
            "jsama",
            "--item",
            "jsama/kestrel#12 Fix the sign-in",
        ],
        vec!["--owner", "jsama", "--item", "Fix the sign-in"],
        vec!["--owner", "jsama", "--item", "tern/skiff#3"],
        vec!["--owner", "jsama", "--item", "jsamax/kestrel#3"],
        vec!["--owner", "jsama", "--item", "jsama/kestrel#0"],
        vec!["--owner", "jsama", "--item", "jsama/kestrel#-4"],
        vec!["--owner", "jsama", "--item", "jsama/kestrel"],
        vec!["--item", "jsama/kestrel#12"],
    ] {
        let said = github(dir.path(), &planted);
        assert!(
            !said.status.success(),
            "{planted:?} was taken: {}",
            String::from_utf8_lossy(&said.stdout)
        );
    }
    assert!(
        !dir.path().join("receptors").exists(),
        "nothing was written"
    );
    let pid = std::process::id().to_string();
    let said = say(
        dir.path(),
        &[
            "mail", "--state", "reading", "--every", "300", "--pid", &pid, "--owner", "jsama",
        ],
    );
    assert!(
        !said.status.success(),
        "only GitHub's, Slack's and the reviews receptor keep changes"
    );
    let refusal = String::from_utf8_lossy(&said.stderr);
    assert!(
        refusal.contains("the mail receptor keeps no changes"),
        "{refusal}"
    );
}

#[test]
fn slack_names_a_change_asking_review_and_never_an_event() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let standing = [
        "slack", "--state", "reading", "--every", "120", "--pid", &pid,
    ];
    let slack = |more: &[&str]| {
        let words: Vec<&str> = standing
            .iter()
            .copied()
            .chain(more.iter().copied())
            .collect();
        say(dir.path(), &words)
    };
    let said = slack(&["--owner", "jsama", "--item", "jsama/kestrel#12"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let file = dir.path().join("receptors").join("slack.items.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
    assert_eq!(written["items"][0]["repo"], "jsama/kestrel");
    assert_eq!(written["items"][0]["reason"], "review-asked");

    let said = slack(&["--event", "abc123defghi"]);
    assert_eq!(
        said.status.code(),
        Some(64),
        "slack named an event: asked wrongly"
    );
    let refusal = String::from_utf8_lossy(&said.stderr);
    assert!(
        refusal.contains("the slack receptor keeps no events"),
        "{refusal}"
    );
    let said = slack(&["--owner", "jsama", "--item", "tern/skiff#3"]);
    assert_eq!(
        said.status.code(),
        Some(64),
        "slack named another owner's change"
    );
}

/// The words of `source` reading every two minutes, and `more`.
fn reading<'a>(source: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    let mut words = vec![source, "--state", "reading", "--every", "120"];
    words.extend_from_slice(more);
    words
}

#[test]
fn words_a_receptor_may_not_say_end_as_asked_wrongly_and_a_gone_process_as_failed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    for words in [
        reading("calls", &["--pid", &pid, "--event", "Standup"]),
        reading(
            "github",
            &["--pid", &pid, "--owner", "jsama", "--item", "foo"],
        ),
        reading(
            "slack",
            &["--pid", &pid, "--today", "1", "--addressed", "5"],
        ),
    ] {
        let said = say(dir.path(), &words);
        let refusal = String::from_utf8_lossy(&said.stderr);
        assert_eq!(said.status.code(), Some(64), "{words:?}: {refusal}");
        assert!(refusal.starts_with("mycelium: "), "{words:?}: {refusal}");
    }
    // Whether a process runs is the machine's to say, not the words'.
    let said = say(dir.path(), &reading("slack", &["--pid", "4194304"]));
    let refusal = String::from_utf8_lossy(&said.stderr);
    assert_eq!(said.status.code(), Some(1), "{refusal}");
    assert!(refusal.contains("isn't running"), "{refusal}");
}

/// Calls' receptor saying it reads, with `more` after its standing words.
fn calls(dir: &Path, more: &[&str]) -> Output {
    let pid = std::process::id().to_string();
    let standing = [
        "calls", "--state", "reading", "--every", "60", "--pid", &pid,
    ];
    let words: Vec<&str> = standing
        .iter()
        .copied()
        .chain(more.iter().copied())
        .collect();
    say(dir, &words)
}

/// The events kept in `dir`'s calls items file, by id.
fn events(dir: &Path) -> Vec<String> {
    let file = dir.join("receptors").join("calls.items.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("written")).expect("JSON");
    written["items"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| item["event"].as_str().expect("an event").to_owned())
        .collect()
}

/// An event's id as Google gives a recurring one's instance.
const EVENT: &str = "6kq3ehb1c4p0bt2oq1i5u4tq4c_20261118T150000Z";

#[test]
fn the_calls_summarized_are_kept_whole_by_their_events_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = calls(dir.path(), &["--event", EVENT, "--event", "abc123"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let file = dir.path().join("receptors").join("calls.items.json");
    let mode = fs::metadata(&file).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "its owner's alone");
    assert_eq!(events(dir.path()), [EVENT, "abc123"]);
    let text = fs::read_to_string(&file).expect("written");
    assert!(
        text.contains("\"reason\":\"summary-written\"") && !text.contains("repo"),
        "{text}"
    );

    let said = calls(dir.path(), &["--event", "abc123"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert_eq!(events(dir.path()), ["abc123"], "an event not named stayed");
    let pid = std::process::id().to_string();
    for state in ["failing", "off"] {
        let unread = say(
            dir.path(),
            &[
                "calls", "--state", state, "--every", "60", "--pid", &pid, "--event", EVENT,
            ],
        );
        assert!(
            unread.status.success(),
            "{}",
            String::from_utf8_lossy(&unread.stderr)
        );
        assert_eq!(
            events(dir.path()),
            ["abc123"],
            "a say {state}, which read nothing, changed the events"
        );
        let titled = say(
            dir.path(),
            &[
                "calls",
                "--state",
                state,
                "--every",
                "60",
                "--pid",
                &pid,
                "--event",
                "Pay review with Tern",
            ],
        );
        assert!(
            !titled.status.success(),
            "a title passed as an event was taken on a say {state}"
        );
    }
    let quiet = say(
        dir.path(),
        &[
            "calls", "--state", "quiet", "--every", "60", "--pid", &pid, "--event", EVENT,
        ],
    );
    assert!(
        quiet.status.success(),
        "{}",
        String::from_utf8_lossy(&quiet.stderr)
    );
    assert_eq!(
        events(dir.path()),
        [EVENT],
        "a quiet say didn't write its events"
    );
    let said = calls(dir.path(), &[]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert!(events(dir.path()).is_empty(), "no event named left one");
}

#[test]
fn an_event_that_isnt_an_id_or_said_by_another_source_is_refused_and_nothing_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for planted in [
        vec!["--event", "Pay review with Tern"],
        vec!["--event", ""],
        vec!["--event", "abc-def"],
        vec!["--event", EVENT, "--event", "abc/def"],
        vec!["--owner", "jsama"],
        vec!["--owner", "jsama", "--item", "jsama/kestrel#12"],
    ] {
        let said = calls(dir.path(), &planted);
        assert!(
            !said.status.success(),
            "{planted:?} was taken: {}",
            String::from_utf8_lossy(&said.stdout)
        );
    }
    for planted in [
        vec!["--event", EVENT],
        vec!["--owner", "jsama", "--event", EVENT],
    ] {
        let said = github(dir.path(), &planted);
        assert!(
            !said.status.success(),
            "GitHub's receptor named an event: {planted:?}"
        );
    }
    assert!(
        !dir.path().join("receptors").exists(),
        "nothing was written"
    );
}

#[test]
fn a_process_that_isnt_running_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut ended = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("mycelium runs");
    ended.wait().expect("it ended");
    let pid = ended.id().to_string();
    let said = say(
        dir.path(),
        &["slack", "--state", "quiet", "--every", "300", "--pid", &pid],
    );
    assert!(!said.status.success(), "a process gone can't keep it");
    assert!(!dir.path().join("receptors").join("slack.json").exists());
}

#[test]
fn a_record_refused_keeps_none_of_the_items_named_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut ended = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("mycelium runs");
    ended.wait().expect("it ended");
    let gone = ended.id().to_string();
    let here = std::process::id().to_string();
    let items = ["--owner", "jsama", "--item", "jsama/kestrel#12"];
    let empty = tempfile::tempdir().expect("a temporary folder");
    let kept_before = github(
        dir.path(),
        &["--owner", "jsama", "--item", "jsama/kestrel#11"],
    );
    assert!(kept_before.status.success(), "a sound say was refused");
    for (why, standing) in [
        (
            "its process is gone",
            vec!["--every", "300", "--pid", &gone],
        ),
        ("it reads too often", vec!["--every", "0", "--pid", &here]),
        (
            "it counts more addressed than it has",
            vec![
                "--every",
                "300",
                "--pid",
                &here,
                "--today",
                "1",
                "--addressed",
                "2",
            ],
        ),
    ] {
        let words: Vec<&str> = ["github", "--state", "reading"]
            .into_iter()
            .chain(standing)
            .chain(items)
            .collect();
        for folder in [empty.path(), dir.path()] {
            let said = say(folder, &words);
            assert!(!said.status.success(), "a record was taken though {why}");
        }
        assert!(
            !empty
                .path()
                .join("receptors")
                .join("github.items.json")
                .exists(),
            "items were kept beside a record refused because {why}"
        );
        assert_eq!(
            kept(dir.path()),
            ["jsama/kestrel#11"],
            "the items kept before were changed by a record refused because {why}"
        );
    }
}

/// A node's socket at `dir`'s `node.sock` that answers its one client's
/// ask of the daemon interface with `records` of the cover.
fn node_holding(dir: &Path, records: serde_json::Value) -> std::path::PathBuf {
    use std::io::{BufRead as _, BufReader, Write as _};
    let socket = dir.join("node.sock");
    let listening = std::os::unix::net::UnixListener::bind(&socket).expect("it binds");
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        let mut reading = BufReader::new(&stream);
        // A hello, then the one ask.
        for _ in 0..2 {
            reading.read_line(&mut String::new()).expect("it asks");
        }
        let answer = serde_json::json!({"id": 1, "records": records});
        (&stream)
            .write_all(format!("{answer}\n").as_bytes())
            .expect("it is answered");
    });
    socket
}

/// Runs `mycelium --realm work receptors wants` and `words`, asking the
/// node at `socket`.
fn wants(dir: &Path, socket: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["receptors", "wants"])
        .args(words)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .output()
        .expect("mycelium runs")
}

#[test]
fn a_receptor_is_told_the_cover_of_its_source_a_unit_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = |unit: &str| serde_json::json!({"kind": "wanted", "heard": 7, "unit": unit});
    let socket = node_holding(
        dir.path(),
        serde_json::json!([
            record("changes/git.example/jsama/tern/4"),
            record("refs/git.example/jsama/tern"),
            record("changes/git.example/jsama/skiff"),
        ]),
    );
    let told = wants(dir.path(), &socket, &["changes"]);
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "changes/git.example/jsama/skiff\nchanges/git.example/jsama/tern/4\n",
        "its source's units alone, a line each, in their order, and nothing of who wants them"
    );
}

#[test]
fn a_receptor_is_told_a_change_by_its_number_beside_the_repository_that_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = |unit: &str| serde_json::json!({"kind": "wanted", "heard": 7, "unit": unit});
    let socket = node_holding(
        dir.path(),
        serde_json::json!([
            record("changes/git.example/jsama/tern/4"),
            record("changes/git.example/jsama/tern"),
            record("changes/git.example/jsama/tern/4"),
        ]),
    );
    let told = wants(dir.path(), &socket, &["changes"]);
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "changes/git.example/jsama/tern\nchanges/git.example/jsama/tern/4\n",
        "each unit once: a repository is read as its open changes, so one wanted by its \
         number is read by it too"
    );
}

#[test]
fn a_receptor_told_no_cover_prints_nothing_and_ends_by_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("none.sock");
    // A word that is no source is asked wrongly, whether or not a node
    // is there.
    for unsound in ["Changes", "changes/git.example", "pull-requests"] {
        let told = wants(dir.path(), &nowhere, &[unsound]);
        let refusal = String::from_utf8_lossy(&told.stderr);
        assert_eq!(told.status.code(), Some(64), "{unsound}: {refusal}");
        assert!(
            refusal.contains("1 to 16 lowercase letters"),
            "{unsound}: {refusal}"
        );
        assert!(told.stdout.is_empty(), "{unsound} printed something");
    }
    // No node: the run failed, and a reader must not take that as no
    // unit being wanted.
    let told = wants(dir.path(), &nowhere, &["changes"]);
    let refusal = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "{refusal}");
    assert!(refusal.contains("no node answers"), "{refusal}");
    assert!(told.stdout.is_empty(), "something was printed with no node");
    // A node that says something that is no unit is believed about none.
    let socket = node_holding(
        dir.path(),
        serde_json::json!([
            {"unit": "changes/git.example/jsama/tern/4"},
            {"unit": "changes/git.example/jsama/tern --force"},
        ]),
    );
    let told = wants(dir.path(), &socket, &["changes"]);
    let refusal = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "{refusal}");
    assert!(refusal.contains("may need updating"), "{refusal}");
    assert!(
        told.stdout.is_empty(),
        "a unit was printed of an unsound answer"
    );
}

#[test]
fn a_cover_holding_none_of_a_source_prints_no_line_and_ends_well() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = node_holding(
        dir.path(),
        serde_json::json!([{"unit": "refs/git.example/jsama/tern"}]),
    );
    let told = wants(dir.path(), &socket, &["changes"]);
    assert_eq!(
        (told.status.code(), &told.stdout[..], &told.stderr[..]),
        (Some(0), &b""[..], &b""[..]),
        "no cell senses the source: no line, nothing said, and the run ended well"
    );
}

#[test]
fn a_socket_that_cant_be_dialled_fails_as_a_run_and_not_as_a_wrong_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Longer than any socket's address may be, which the system
    // refuses as it does a wrong word.
    let unreachable = dir.path().join("n".repeat(200));
    let told = wants(dir.path(), &unreachable, &["changes"]);
    let refusal = String::from_utf8_lossy(&told.stderr);
    assert_eq!(
        told.status.code(),
        Some(1),
        "the source was sound, so nothing was asked wrongly: {refusal}"
    );
    assert!(refusal.contains("no node answers"), "{refusal}");
    assert!(told.stdout.is_empty(), "something was printed with no node");
}
