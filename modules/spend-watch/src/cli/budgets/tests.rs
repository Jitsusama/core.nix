//! The tests of `budgets`: when the watch's last word answers, and how
//! a person's lines are laid out from it.

use super::*;
use crate::cli::tests::{config_in, ran};
use serde_json::json;

// The daemon's last word on the budgets answers while a daemon listens
// and the word is within the trust, and not once it's older, from a
// shape this one doesn't write, from the future, or once no daemon
// listens, so a stopped daemon's file falls back to a pass of the
// command's own.
#[test]
fn the_budgets_are_answered_from_the_last_pass_while_recent() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let at = crate::time::parse("2026-10-14T12:00:00Z").expect("an instant");
    assert_eq!(written(&config, at), None);
    let write = |v: u32| {
        let written = json!({"v": v, "at": "2026-10-14T12:00:00Z", "budgets": []});
        std::fs::write(dir.path().join("budgets.json"), written.to_string())
            .expect("the budgets are written");
    };
    write(crate::standing::VERSION);
    assert_eq!(
        written(&config, at),
        None,
        "a file no daemon listens beside was taken as how the budgets stand"
    );
    let listening =
        std::os::unix::net::UnixListener::bind(config.socket()).expect("a socket to listen on");
    let answered = written(&config, at + WRITTEN_LASTS).expect("recent enough");
    assert_eq!(answered["budgets"], json!([]), "{answered}");
    assert_eq!(written(&config, at + WRITTEN_LASTS + 1.0), None);
    assert_eq!(written(&config, at - 1.0), None);
    write(crate::standing::VERSION + 1);
    assert_eq!(written(&config, at), None);
    write(crate::standing::VERSION);
    drop(listening);
    assert_eq!(
        written(&config, at),
        None,
        "a stopped daemon's file was taken as how the budgets stand"
    );
}

/// The watch's word on two budgets, as its pass at `at` wrote it.
fn word(at: f64) -> Value {
    json!({
        "v": crate::standing::VERSION,
        "at": crate::time::rfc3339(at),
        "default": "team",
        "total": {
            "today": {"dollars": 2.0, "shown": "$2"},
            "this month": {"dollars": 12.0, "shown": "$12"},
            "words": "billed spend",
        },
        "budgets": [
            {"name": "team", "label": "The team's", "default": true,
             "standing": "$9 of $40 this week"},
            {"name": "own", "label": "Your own", "default": false,
             "standing": "$3 this month"},
        ],
        "sessions": {},
    })
}

// A person's lines say what the JSON holds: the month's whole, each
// budget by its label with the default marked, and a session's spend
// only where one was asked for.
#[test]
fn a_person_s_lines_are_laid_out_from_the_facts() {
    let mut standing = word(0.0);
    assert_eq!(
        said(&standing),
        "$12 this month, billed spend.\n\n  The team's, the default: $9 of $40 this week\n  \
         Your own: $3 this month\n"
    );
    standing["session"] = json!({"id": "s1", "budget": null, "spent": {"shown": "$0"}});
    assert!(
        said(&standing).ends_with("\nSession s1 draws on nothing yet: $0 in all.\n"),
        "{}",
        said(&standing)
    );
    standing["session"]["budget"] = json!("team");
    assert!(
        said(&standing).ends_with("\nSession s1 draws on team: $0 in all.\n"),
        "{}",
        said(&standing)
    );
}

// A person's lines are the watch's last word as the JSON is, with no
// pass of the command's own: here a pass can't be made, the history
// being damaged and the watch's to build again. One session's spend is
// in no word of the watch's, so asking for it still makes the pass.
#[test]
fn a_person_s_lines_wait_on_no_pass_while_the_watch_s_word_is_recent() {
    let dir = tempfile::tempdir().expect("a folder");
    let config = config_in(dir.path());
    let path = config.history();
    std::fs::create_dir_all(path.parent().expect("a state folder")).expect("it's made");
    std::fs::write(&path, b"not a history".repeat(200)).expect("the damaged history is written");
    let _held = crate::daemon::lock(&dir.path().join("state")).expect("the lock is free");
    let _listening =
        std::os::unix::net::UnixListener::bind(config.socket()).expect("a socket to listen on");
    let passed = ran(dir.path(), &["budgets"]);
    assert_eq!(
        passed.exit,
        Exit::TryAgain,
        "with no word of the watch's, the lines came from somewhere: {}",
        passed.stderr
    );
    let written = word(crate::time::now() - 5.0);
    std::fs::write(dir.path().join("budgets.json"), written.to_string())
        .expect("the budgets are written");
    for line in [&["budgets"][..], &["budgets", "--json"]] {
        let asked = ran(dir.path(), line);
        assert_eq!(
            asked.exit,
            Exit::Done,
            "{line:?} made a pass of its own: {}",
            asked.stderr
        );
    }
    let one = ran(dir.path(), &["budgets", "--session", "s1"]);
    assert_eq!(
        one.exit,
        Exit::TryAgain,
        "a session's spend was answered without a pass: {}",
        one.stderr
    );
}
