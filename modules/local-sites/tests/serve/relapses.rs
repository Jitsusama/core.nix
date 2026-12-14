//! A daemon that answers and then fails, try after try (../serve.rs runs
//! these): its pages are told live and broken in turn, which is what it
//! is, and each break since the first, however long it was away before
//! it answered.

use serde_json::{Value, json};

use super::stand_in::Does;
use super::{PATIENCE, ask, away, back, own_page, served, stands, told, watch};

/// How long after the server could first ask a watch, in milliseconds,
/// the stand-in may be done with it for its hang-up to reach the server
/// inside the ten seconds after the watch came live in which a break is
/// the same outage's: the watch comes live on the stand-in's answer, no
/// sooner than the server asked.
const SAME_OUTAGE: u64 = 10_000;

#[test]
fn a_page_joining_the_outage_of_a_daemon_that_had_answered_is_told_what_it_holds() {
    let served = served("rejoined");
    let _daemon = back(&served, &[Does::AnswersOnce]);
    let mut page = own_page(&served, "away");
    watch(&mut page, "machine");
    let mut live = false;
    loop {
        let stood = stands(&mut page);
        assert!(
            !stood.is_null(),
            "a daemon that answers and then fails never told its page of both"
        );
        if live && stood["state"] == "broken" {
            break;
        }
        live = live || stood["state"] == "live";
    }
    let mut later = own_page(&served, "away");
    ask(
        &mut later,
        &json!({"id": 2, "ask": "watch", "kind": "machine"}),
    );
    let first = told(&mut later);
    assert_eq!(
        first["records"].as_array().map(Vec::len),
        Some(2),
        "a page joining a watch whose daemon had answered was first told {first}, not the \
         two records the watch holds"
    );
    let after = stands(&mut later);
    assert_eq!(
        after["state"], "broken",
        "it was told what the watch holds and not that it is broken: {after}"
    );
}

#[test]
fn a_daemon_that_answers_and_fails_again_is_said_broken_since_its_first_break() {
    let served = served("relapses");
    let daemon = back(&served, &[Does::AnswersOnce]);
    let mut page = own_page(&served, "away");
    watch(&mut page, "machine");
    let mut told: Vec<Value> = Vec::new();
    let breaks = |told: &[Value]| -> Vec<Value> {
        let broken = told.iter().filter(|line| line["state"] == "broken");
        broken.cloned().collect()
    };
    while breaks(&told).len() < 2 {
        let line = stands(&mut page);
        assert!(
            !line.is_null(),
            "a daemon that answers and fails each try told its page only {told:?}"
        );
        told.push(line);
    }
    let after_the_first = told.iter().skip_while(|line| line["state"] != "broken");
    let mut between = after_the_first.filter(|line| line["state"] == "live");
    assert!(
        between.next().is_some(),
        "no `live` was told between two breaks with an answer between them: {told:?}"
    );
    let breaks = breaks(&told);
    assert!(
        breaks[0]["since"].is_u64(),
        "it broke at no time: {}",
        breaks[0]
    );
    let since = format!(
        "a daemon that answered and failed again two seconds on was said broken as {}, not \
         since its first break, {}",
        breaks[1], breaks[0]["since"]
    );
    assert_eq!(
        breaks[1]["since"],
        breaks[0]["since"],
        "{}",
        daemon.or_too_slow(SAME_OUTAGE, &since)
    );
}

#[test]
fn a_daemon_long_away_that_answers_and_fails_again_is_still_in_that_outage() {
    let (served, mut page, first) = away("lapsed", "away");
    assert!(first["since"].is_u64(), "it broke at no time: {first}");
    // The daemon stays away for the one reason, which its page is told
    // once, as the watch first breaks. A page then watching `lasting` is
    // owed its line only after longer than ten seconds, so by that line
    // the outage has stood, untold again, for longer than that.
    let mut later = own_page(&served, "lasting");
    let longer = later.get_ref().set_read_timeout(Some(2 * PATIENCE));
    longer.expect("a longer wait for a line owed after `PAST`");
    watch(&mut later, "machine");
    assert_eq!(stands(&mut later)["state"], "broken", "lasting's page");
    let daemon = back(&served, &[Does::AnswersOnce]);
    assert_eq!(
        stands(&mut page),
        json!({"id": 1, "state": "live"}),
        "a daemon back and answering after a long outage"
    );
    let again = stands(&mut page);
    let since = format!(
        "a daemon that answered after a long outage and failed again at once was said broken \
         as {again}, not since that outage's first break, {}",
        first["since"]
    );
    assert_eq!(
        (&again["state"], &again["since"]),
        (&json!("broken"), &first["since"]),
        "{}",
        daemon.or_too_slow(SAME_OUTAGE, &since)
    );
}
