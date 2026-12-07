//! The tests of `budgets`: when the watch's last word answers, and how
//! a person's lines are laid out from it.

use super::*;
use crate::cli::tests::{config_in, ran};
use crate::standing::{Amount, Budget, BudgetSaid, Session, Standing, Total};
use serde_json::json;
use std::collections::BTreeMap;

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
    let (answered, age) = written(&config, at + WRITTEN_LASTS).expect("recent enough");
    assert_eq!(answered["budgets"], json!([]), "{answered}");
    assert!(
        (age - WRITTEN_LASTS).abs() < 0.001,
        "the pass's age isn't the seconds since it: {age}"
    );
    assert_eq!(written(&config, at + WRITTEN_LASTS + 1.0), None);
    assert_eq!(written(&config, at - 1.0), None);
    write(crate::standing::VERSION + 1);
    assert_eq!(written(&config, at), None);
    std::fs::write(
        dir.path().join("budgets.json"),
        "{\"v\": 1, \"at\": \"2026-10",
    )
    .expect("a torn file is written");
    assert_eq!(
        written(&config, at),
        None,
        "a file that doesn't read was taken as how the budgets stand"
    );
    write(crate::standing::VERSION);
    drop(listening);
    assert_eq!(
        written(&config, at),
        None,
        "a stopped daemon's file was taken as how the budgets stand"
    );
}

/// A whole count of dollars as a pass says one.
fn amount(dollars: f64) -> Amount {
    Amount {
        dollars,
        shown: format!("${dollars}"),
        estimated: false,
    }
}

/// A budget as a pass makes one, with the facts a person's lines draw
/// on and nothing else said of it.
fn budget(name: &str, label: &str, default: bool, standing: &str) -> Budget {
    Budget {
        name: name.to_owned(),
        label: label.to_owned(),
        kind: None,
        whose: None,
        default,
        undeclared: false,
        providers: Vec::new(),
        spent: BTreeMap::new(),
        value: None,
        allowances: Vec::new(),
        standing: standing.to_owned(),
        nearest: None,
        health: None,
        words: String::new(),
        said: BudgetSaid::default(),
    }
}

/// How two budgets stand, as the watch's pass at `at` made it: the
/// pass's own type, so a part of it renamed empties no line unseen.
fn stood(at: f64) -> Standing {
    Standing {
        v: crate::standing::VERSION,
        at: crate::time::rfc3339(at),
        default: "team".to_owned(),
        total: Total {
            periods: BTreeMap::from([
                ("today".to_owned(), amount(2.0)),
                ("this month".to_owned(), amount(12.0)),
            ]),
            words: crate::standing::WORDS.to_owned(),
        },
        budgets: vec![
            budget("team", "The team's", true, "$9 of $40 this week"),
            budget("own", "Your own", false, "$3 this month"),
        ],
        sessions: BTreeMap::new(),
        session: None,
    }
}

/// A standing as the watch writes it and `--json` gives it.
fn put(standing: &Standing) -> Value {
    serde_json::to_value(standing).expect("a standing is put as JSON")
}

// A person's lines say what the pass's own standing holds, put as the
// watch writes it: the month's whole, each budget by its label with the
// default marked, and a session's spend only where one was asked for.
#[test]
fn a_person_s_lines_are_laid_out_from_the_facts() {
    let mut standing = stood(0.0);
    assert_eq!(
        said(&put(&standing)),
        "$12 this month, billed spend.\n\n  The team's, the default: $9 of $40 this week\n  \
         Your own: $3 this month\n",
        "the lines don't say what the standing holds"
    );
    let mut session = Session {
        id: "s1".to_owned(),
        budget: None,
        spent: amount(0.0),
    };
    standing.session = Some(session.clone());
    assert!(
        said(&put(&standing)).ends_with("\nSession s1 draws on nothing yet: $0 in all.\n"),
        "{}",
        said(&put(&standing))
    );
    session.budget = Some("team".to_owned());
    standing.session = Some(session);
    assert!(
        said(&put(&standing)).ends_with("\nSession s1 draws on team: $0 in all.\n"),
        "{}",
        said(&put(&standing))
    );
}

// A label is a config's word and a feed can name a budget, so one
// holding the terminal's escapes or a line break is drawn as the kit
// draws words from outside: on its one line, with no escape.
#[test]
fn a_label_from_outside_is_drawn_on_one_line_with_no_escape() {
    let mut standing = stood(0.0);
    standing.budgets = vec![budget(
        "team",
        "The\u{1b}]0;gone\u{7} team's\nSession x draws on",
        false,
        "$9\tthis week",
    )];
    let lines = said(&put(&standing));
    assert!(
        !lines.contains('\u{1b}') && !lines.contains('\u{7}') && !lines.contains('\t'),
        "a control from outside was shown: {lines:?}"
    );
    assert_eq!(
        lines.lines().count(),
        3,
        "a label's line break made a line of its own: {lines:?}"
    );
    assert!(
        lines.ends_with(" team's Session x draws on: $9 this week\n"),
        "the label's own words, or a tab as a space, weren't drawn: {lines:?}"
    );
    // A session's id and the budget it draws on are a log's words.
    standing.session = Some(Session {
        id: "s1\u{7}".to_owned(),
        budget: Some("te\nam\u{1b}".to_owned()),
        spent: amount(0.0),
    });
    let lines = said(&put(&standing));
    assert!(
        !lines.contains('\u{1b}') && !lines.contains('\u{7}'),
        "a session's control from outside was shown: {lines:?}"
    );
    assert!(
        lines.ends_with("\nSession s1 draws on te am: $0 in all.\n"),
        "a session's words weren't drawn on one line: {lines:?}"
    );
}

// The lines of the watch's last pass say so, and how long ago it was;
// the lines of a pass of the command's own, which is of now, don't.
#[test]
fn lines_from_the_watchs_pass_say_how_long_ago_it_was() {
    let standing = put(&stood(0.0));
    assert_eq!(
        as_of(30.0),
        "\nAs the watch's pass under a minute ago had it.\n",
        "a pass inside its first minute"
    );
    assert_eq!(
        shown(&standing, Some(419.0)),
        format!(
            "{}\nAs the watch's pass 6 min ago had it.\n",
            said(&standing)
        ),
        "the watch's lines don't end with how long ago its pass was"
    );
    assert_eq!(
        shown(&standing, None),
        said(&standing),
        "a pass of the command's own was said to be the watch's"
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
    let written = put(&stood(crate::time::now() - 5.0));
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
    // What the command says goes to the process's own output, which no
    // test reads, so the lines are made here as the command makes them.
    let (word, age) = super::written(&config, crate::time::now()).expect("a recent word");
    let lines = shown(&word, Some(age));
    assert!(
        lines.starts_with("$12 this month, billed spend.\n\n  The team's, the default: $9 of")
            && lines.ends_with("\nAs the watch's pass under a minute ago had it.\n"),
        "the lines aren't the watch's word, or don't say whose they are: {lines}"
    );
    let one = ran(dir.path(), &["budgets", "--session", "s1"]);
    assert_eq!(
        one.exit,
        Exit::TryAgain,
        "a session's spend was answered without a pass: {}",
        one.stderr
    );
}
