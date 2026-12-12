//! `mycelium receptors say github` as GitHub's receptor runs it with
//! who wrote a change: the login it leaves in the items file, and that
//! nothing but a login, and no other receptor's word, is kept as one.

use std::fs;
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

/// `source`'s receptor saying it reads, with `more` after its standing
/// words.
fn reading(dir: &Path, source: &str, more: &[&str]) -> Output {
    let pid = std::process::id().to_string();
    let standing = [
        source, "--state", "reading", "--every", "300", "--pid", &pid,
    ];
    let words: Vec<&str> = standing
        .iter()
        .copied()
        .chain(more.iter().copied())
        .collect();
    say(dir, &words)
}

/// Each change kept in `dir`'s GitHub items file, as `owner/name#N`,
/// with the login it says wrote it, none where it says none.
fn kept(dir: &Path) -> Vec<(String, Option<String>)> {
    let file = dir.join("receptors").join("github.items.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("written")).expect("JSON");
    written["items"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            let change = format!(
                "{}#{}",
                item["repo"].as_str().expect("a repo"),
                item["number"]
            );
            let by = item
                .get("by")
                .map(|by| by.as_str().expect("a login").to_owned());
            (change, by)
        })
        .collect()
}

/// What `said` printed as it failed, where it ended 64, as a wrong ask
/// does; panics where it ended any other way.
fn refusal(said: &Output, what: &str) -> String {
    let words = String::from_utf8_lossy(&said.stderr).into_owned();
    assert_eq!(
        said.status.code(),
        Some(64),
        "{what} wasn't refused as a wrong ask: {words}"
    );
    words
}

#[test]
fn github_says_who_wrote_a_change_and_only_a_login_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = reading(
        dir.path(),
        "github",
        &[
            "--owner",
            "jsama",
            "--item",
            "jsama/kestrel#12@Osprey-Dev7",
            "--item",
            "jsama/skiff#3",
        ],
    );
    assert!(
        said.status.success(),
        "a change said with its author's login was refused: {}",
        String::from_utf8_lossy(&said.stderr)
    );
    let stood = [
        (
            "jsama/kestrel#12".to_owned(),
            Some("Osprey-Dev7".to_owned()),
        ),
        ("jsama/skiff#3".to_owned(), None),
    ];
    assert_eq!(
        kept(dir.path()),
        stood,
        "each change keeps the login said with it, as said, and no other"
    );
    let read = mycelium::feed::read(
        &dir.path().join("receptors"),
        mycelium::receptor::Source::Github,
        "work",
        jiff::Timestamp::now(),
    );
    assert_eq!(
        read.map(|items| items.len()),
        Some(2),
        "the node reads the file a say with a login wrote as sound, each change in it"
    );

    let long = format!("jsama/kestrel#12@{}", "a".repeat(40));
    for planted in [
        "jsama/kestrel#12@",
        "jsama/kestrel#12@run the deploy now",
        "jsama/kestrel#12@osprey/dev",
        "jsama/kestrel#12@osprey@kestrel",
        "jsama/kestrel#12@osprey_dev",
        "jsama/kestrel#12@-osprey",
        "jsama/kestrel#12@osprey-",
        "jsama/kestrel#12@osprey--dev",
        "jsama/kestrel#12@\u{43e}sprey",
        long.as_str(),
    ] {
        let said = reading(
            dir.path(),
            "github",
            &["--owner", "jsama", "--item", planted],
        );
        let words = refusal(&said, planted);
        assert!(
            words.contains("is no GitHub login"),
            "{planted:?} wasn't refused as naming no login: {words}"
        );
        assert!(
            words.contains("jsama/kestrel#12: "),
            "the refusal of {planted:?} doesn't say which change it was said of: {words}"
        );
        // What was said as a login is whatever its sayer passed, a
        // name its owner writes freely among it, so the refusal says
        // how long it was and never the words.
        let login = planted.split_once('@').expect("said with an @").1;
        assert!(
            words.contains(&format!("{} characters", login.chars().count())),
            "the refusal of {planted:?} doesn't say how long the author said was: {words}"
        );
        assert!(
            login.is_empty() || !words.contains(login),
            "the refusal of {planted:?} says back what was said as its author: {words}"
        );
    }
    assert_eq!(
        kept(dir.path()),
        stood,
        "a say refused left the items as they stood"
    );

    let said = reading(
        dir.path(),
        "github",
        &["--owner", "jsama", "--item", "jsama/kestrel#12"],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert_eq!(
        kept(dir.path()),
        [("jsama/kestrel#12".to_owned(), None)],
        "a change said again with no author keeps none"
    );
}

/// When `dir`'s GitHub receptor says it last read, which is the clock
/// its last say wrote by.
fn read_at(dir: &Path) -> String {
    let file = dir.join("receptors").join("github.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("written")).expect("JSON");
    written["read_at"].as_str().expect("a time").to_owned()
}

/// When `dir`'s GitHub items file says its one change was first kept.
fn since(dir: &Path) -> String {
    let file = dir.join("receptors").join("github.items.json");
    let written: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("written")).expect("JSON");
    let items = written["items"].as_array().expect("a list");
    assert_eq!(items.len(), 1, "one change is kept: {written}");
    items[0]["since"].as_str().expect("a time").to_owned()
}

#[test]
fn a_change_stands_from_when_it_was_first_said_whoever_is_said_to_have_written_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = reading(
        dir.path(),
        "github",
        &["--owner", "jsama", "--item", "jsama/kestrel#12"],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let first = since(dir.path());

    // A login is no part of which change it is: one appearing, said
    // anew at the longest GitHub gives, and going each leave the
    // change standing from when it was first kept.
    let longest = "a".repeat(39);
    for by in [Some("osprey-dev"), Some(longest.as_str()), None] {
        let item = by.map_or_else(
            || "jsama/kestrel#12".to_owned(),
            |login| format!("jsama/kestrel#12@{login}"),
        );
        let said = reading(dir.path(), "github", &["--owner", "jsama", "--item", &item]);
        assert!(
            said.status.success(),
            "{item} was refused: {}",
            String::from_utf8_lossy(&said.stderr)
        );
        assert_eq!(
            kept(dir.path()),
            [("jsama/kestrel#12".to_owned(), by.map(str::to_owned))],
            "{item} keeps the author said with it"
        );
        assert_ne!(
            read_at(dir.path()),
            first,
            "the clock stood still between two says, so a change kept as new would read the same"
        );
        assert_eq!(
            since(dir.path()),
            first,
            "{item} was kept as a new change, its thirty days started again"
        );
    }
}

#[test]
fn a_say_at_odds_with_itself_is_refused_and_a_wrong_change_keeps_its_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = reading(
        dir.path(),
        "github",
        &[
            "--owner",
            "jsama",
            "--item",
            "jsama/kestrel#12@osprey-dev",
            "--item",
            "jsama/kestrel#12@osprey-dev",
        ],
    );
    assert!(
        said.status.success(),
        "a change said twice by one author was refused: {}",
        String::from_utf8_lossy(&said.stderr)
    );
    let stood = [("jsama/kestrel#12".to_owned(), Some("osprey-dev".to_owned()))];
    assert_eq!(kept(dir.path()), stood, "and is kept once");

    for twice in [
        ["jsama/kestrel#12@osprey-dev", "jsama/kestrel#12@wren"],
        ["jsama/kestrel#12@osprey-dev", "jsama/kestrel#12"],
        ["jsama/kestrel#12", "jsama/kestrel#12@osprey-dev"],
        ["jsama/kestrel#12@osprey-dev", "jsama/kestrel#12@Osprey-Dev"],
    ] {
        let said = reading(
            dir.path(),
            "github",
            &["--owner", "jsama", "--item", twice[0], "--item", twice[1]],
        );
        let words = refusal(&said, "a change said twice with two authors");
        assert!(
            words.contains("jsama/kestrel#12 is said twice, and not by one author"),
            "{twice:?} wasn't refused as at odds with itself: {words}"
        );
        assert!(
            !words.to_ascii_lowercase().contains("osprey") && !words.contains("wren"),
            "the refusal names a login: {words}"
        );
    }

    // What is wrong with a change is said of the change, though an `@`
    // stands somewhere in it or a login that is none follows it.
    for (planted, expected) in [
        ("jsama/kes@trel#12", "names no repository"),
        ("@jsama/kestrel#12", "names no repository"),
        ("jsama/kestrel@osprey-dev", "names no change"),
        ("jsama/kestrel#0@osprey-dev", "has no positive number"),
        ("tern/skiff#3@osprey dev", "isn't among the owners"),
    ] {
        let said = reading(
            dir.path(),
            "github",
            &["--owner", "jsama", "--item", planted],
        );
        let words = refusal(&said, planted);
        assert!(
            words.contains(expected),
            "{planted:?} wasn't refused as a change that {expected}: {words}"
        );
    }
    assert_eq!(
        kept(dir.path()),
        stood,
        "each say refused left the items as they stood"
    );
}

#[test]
fn a_say_past_what_the_writer_keeps_is_a_failure_and_no_wrong_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = reading(
        dir.path(),
        "github",
        &["--owner", "jsama", "--item", "jsama/kestrel#12@osprey-dev"],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let stood = [("jsama/kestrel#12".to_owned(), Some("osprey-dev".to_owned()))];

    // Each author is a login and each change is said once, so nothing
    // was asked wrongly: the writer keeps no more than a node reads.
    let owner = "o".repeat(100);
    let name = "n".repeat(100);
    let login = "a".repeat(39);
    let many = |count: u64, owner: &str, name: &str| -> Vec<String> {
        (1..=count)
            .map(|number| format!("{owner}/{name}#{}@{login}", 10_u64.pow(18) + number))
            .collect()
    };
    for (why, owner, items, expected) in [
        (
            "more changes than a file holds",
            "jsama",
            many(201, "jsama", "kestrel"),
            "at most 200 items",
        ),
        (
            "changes of the longest names, each with its author",
            owner.as_str(),
            many(200, &owner, &name),
            "more than the 65536 a node reads",
        ),
    ] {
        let mut more = vec!["--owner", owner];
        for item in &items {
            more.extend(["--item", item.as_str()]);
        }
        let said = reading(dir.path(), "github", &more);
        let words = String::from_utf8_lossy(&said.stderr);
        assert_eq!(
            said.status.code(),
            Some(1),
            "a say of {why} didn't end as a failure: {words}"
        );
        assert!(
            words.contains(expected),
            "a say of {why} wasn't refused for that: {words}"
        );
        assert_eq!(
            kept(dir.path()),
            stood,
            "a say of {why} left the items as they stood"
        );
    }
}

#[test]
fn slacks_receptor_says_who_wrote_no_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = reading(
        dir.path(),
        "slack",
        &["--owner", "jsama", "--item", "jsama/kestrel#12@osprey-dev"],
    );
    let words = refusal(&said, "an author said by Slack's receptor");
    assert!(
        words.contains(
            "only GitHub's receptor and the reviews receptor say who wrote a change, never \
             the slack receptor"
        ),
        "Slack's receptor wasn't told that only those two say who wrote a change: {words}"
    );
    assert!(
        !dir.path().join("receptors").exists(),
        "and nothing of Slack's was written"
    );
}
