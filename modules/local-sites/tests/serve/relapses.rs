//! A daemon that answers and then fails, try after try (../serve.rs runs
//! this): its pages are told live and broken in turn, which is what it
//! is, and each break since the first.

use serde_json::Value;

use super::stand_in::Does;
use super::{back, own_page, served, stands, watch};

/// How long after the server could first ask a watch, in milliseconds,
/// the stand-in may be done with it for its hang-up to reach the server
/// inside the ten seconds after the last break told in which a break is
/// the same outage's: those ten, less the two the server waits before it
/// asks again, which the stand-in counts from.
const SAME_OUTAGE: u64 = 8000;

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
