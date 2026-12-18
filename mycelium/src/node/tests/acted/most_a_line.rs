//! An act whose machine says the most runs it begins for one line
//! of the person's to whoever asks it (`most_a_line`): run that
//! often for the session they wrote to, refused the next, and run
//! again once they write to that session again.
//!
//! A line vouches for its session for as long as its row's seconds
//! last, so an act that raises a window, or opens a page before the
//! person, ran as often as that session asked it in those seconds.
//! Holding its runs apart by seconds (`apart_s`) bounds that and
//! keeps every other session's ask out too. The count is one
//! session's against its own line: each session written to has its
//! own, a run is counted only as it begins, and the person's next
//! line to a session begins that session's count again.

use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::WORKER;
use super::super::steer_asked::answered_telling;
use super::dialled::{ACT, ASKER, act_from};
use super::typed_within::{act_asked_by, runs_for, skiff_that_dialled, stands_on};
use super::*;

/// Has skiff declare [`ACT`] as words that say skiff ran, for a
/// session the person wrote to in the last half hour and at most
/// `most` times for each line of theirs, beside what it declares
/// already.
pub(super) fn declares_most(skiff: &Shared<Memory>, most: u32) {
    let declares = fs::read(&skiff.declared).expect("skiff declares");
    let mut declares: Value = serde_json::from_slice(&declares).expect("it is JSON");
    declares["acts"] = json!({ACT: {"runs": [stored("printf"), "skiff ran"],
                                    "typed_within_s": 1800, "most_a_line": most}});
    fs::write(&skiff.declared, declares.to_string()).expect("its acts are declared");
}

/// Has the person write a typed line to `address` from skiff's
/// launcher, which its node proves, and holds the steer to having
/// been told on [`WORKER`].
async fn person_writes_to(skiff: &Shared<Memory>, address: &str) {
    let line = json!({"text": "open it", "from": "joel", "typed": true});
    assert_eq!(
        answered_telling(skiff, address, Some("launcher"), line).await,
        json!({"Ok": {"Steered": {"machine": WORKER}}}),
        "wanted the person's typed line told to {address} on {WORKER}"
    );
}

/// What refuses [`ACT`] to the session at `address` once skiff began
/// it `times` for the person's newest line to that session, which
/// is the most its row lets a line.
pub(super) fn spent(times: &str, address: &str) -> String {
    format!(
        "skiff ran {ACT} {times} for the person's newest line to {address}, its most a \
         line. Tell their steward what it would do, or ask once they write to {address} \
         from there"
    )
}

// The person writes one line to a session, and that session asks,
// again and again, an act that does something before them. Its row
// says two runs a line: two begin, and the third is refused, machine
// first, saying how many ran for that line and ending on what its
// asker does now, never on a command for the person. The log keeps
// the refusal once. A refusal is one line read whole, under 240
// characters, and a machine's name runs to 34 letters, an act's
// here to 24 and a count to ten digits: it fits at those.
#[tokio::test]
async fn an_act_runs_the_most_its_row_lets_a_line_and_is_refused_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_most(&skiff, 2);
    person_writes_to(&skiff, ASKER).await;
    for nth in ["first", "second"] {
        let of = format!("the {nth} run for the person's line");
        runs_for(&skiff, act_from(WORKER, "skiff"), &of).await;
    }
    let before = crate::lines::said().len();
    let why = refused(&skiff, act_from(WORKER, "skiff")).await;
    assert_eq!(why, spent("2 times", ASKER));
    let kept: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.starts_with("a run is refused"))
        .cloned()
        .collect();
    assert_eq!(
        kept,
        [format!("a run is refused: {why}")],
        "the log keeps it once, as its asker heard it"
    );
    let longest = why.len() + (34 - "skiff".len()) + (24 - ACT.len()) + (10 - "2".len());
    assert!(
        longest < 240,
        "wanted it under 240 characters at long names: {longest}"
    );
    // Asked again, it is refused again: a refusal counts nothing.
    assert_eq!(
        refused(&skiff, act_asked_by(ASKER, WORKER)).await,
        spent("2 times", ASKER)
    );
}

// A row that says one run a line: the session's second ask is
// refused, and the person's next line to it lets one more.
#[tokio::test]
async fn the_persons_next_line_to_a_session_begins_its_count_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_most(&skiff, 1);
    person_writes_to(&skiff, ASKER).await;
    let asks = || act_from(WORKER, "skiff");
    runs_for(&skiff, asks(), "the one run for the person's line").await;
    assert_eq!(refused(&skiff, asks()).await, spent("once", ASKER));
    person_writes_to(&skiff, ASKER).await;
    runs_for(&skiff, asks(), "the one run for their next line").await;
    assert_eq!(refused(&skiff, asks()).await, spent("once", ASKER));
}

// The count is one session's against its own line. A session that
// spent its line keeps no other session the person wrote to from
// the act, which seconds between runs would; and a line to that
// other session lets the first no run more.
#[tokio::test]
async fn one_sessions_runs_spend_nothing_of_the_persons_line_to_another() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_most(&skiff, 1);
    stands_on(&skiff, "s-beside", "B3S1D3", WORKER);
    person_writes_to(&skiff, ASKER).await;
    let first = || act_from(WORKER, "skiff");
    runs_for(&skiff, first(), "the first session's one run").await;
    assert_eq!(refused(&skiff, first()).await, spent("once", ASKER));
    person_writes_to(&skiff, "B3S1D3").await;
    runs_for(
        &skiff,
        act_asked_by("B3S1D3", WORKER),
        "the act run for the other session the person wrote to",
    )
    .await;
    assert_eq!(
        refused(&skiff, act_asked_by("B3S1D3", WORKER)).await,
        spent("once", "B3S1D3")
    );
    assert_eq!(
        refused(&skiff, first()).await,
        spent("once", ASKER),
        "a line to another session lets the first no run more"
    );
}

// A run is counted as it begins. An ask refused for anything else,
// as one for an act that takes a word and was handed none, began
// nothing and spends nothing of the line: the ask that follows it
// with a word runs, and is the one the row lets.
#[tokio::test]
async fn an_ask_refused_before_its_act_begins_spends_nothing_of_the_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    let declares = fs::read(&skiff.declared).expect("skiff declares");
    let mut declares: Value = serde_json::from_slice(&declares).expect("it is JSON");
    declares["acts"] = json!({ACT: {"runs": [stored("printf"), "%s"],
                                    "takes": {"https": ["pages.example"]},
                                    "typed_within_s": 1800, "most_a_line": 1}});
    fs::write(&skiff.declared, declares.to_string()).expect("its acts are declared");
    person_writes_to(&skiff, ASKER).await;
    let wordless = refused(&skiff, act_from(WORKER, "skiff")).await;
    assert!(
        !wordless.contains("its most a line"),
        "wanted the ask with no word refused for its word: {wordless}"
    );
    let with_a_word = || {
        let mut run = act_from(WORKER, "skiff");
        if let Some(act) = run.act.as_deref_mut() {
            act.with = Some("https://pages.example/a".to_owned());
        }
        run
    };
    let ran = skiff.run(with_a_word()).await;
    let (on, said) = ran.unwrap_or_else(|why| panic!("wanted the one run of the line: {why}"));
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "https://pages.example/a", Ran::Exited(0)),
        "wanted the act run with its word"
    );
    assert_eq!(refused(&skiff, with_a_word()).await, spent("once", ASKER));
}

// The key holds sessions to the person's line, and the person is no
// session: an act they ask at the machine's own socket runs as often
// as they ask it, counted against no line.
#[tokio::test]
async fn the_person_asking_at_their_own_machine_is_held_to_no_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"], "typed_within_s": 60,
                            "most_a_line": 1}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for nth in ["first", "second", "third"] {
        let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
        let came = came.unwrap_or_else(|why| panic!("wanted the person's {nth} ask run: {why}"));
        assert_eq!(
            (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
            ("ran", Some(Ran::Exited(0))),
            "the person is held to no count of their own"
        );
    }
}
