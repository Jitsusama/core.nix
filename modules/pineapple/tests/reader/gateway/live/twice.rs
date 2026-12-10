//! The reader over a gateway, live, with an alert the launcher's daemon
//! wrote down twice: it's sent to Joel's phone once, and one that may
//! have gone is tried two rounds, as one written once is, and one whose
//! send met a spent rate goes the next round, not again the same one.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use super::{an_alert_waits, home, live_for_rounds, phoned, said, sent_to_self, serving, tools};

/// Where in what the reader asked of the gateway each send to Joel's
/// phone was, with all it asked.
pub(super) fn sends(called: &super::super::Called) -> (Vec<String>, Vec<usize>) {
    let asked = tools(called);
    let at = asked
        .iter()
        .enumerate()
        .filter(|(_, tool)| *tool == "slack_send_message_to_self")
        .map(|(at, _)| at)
        .collect();
    (asked, at)
}

/// Whether a round's search was asked between two of `asked`.
pub(super) fn a_round_between(asked: &[String], from: usize, to: usize) -> bool {
    asked[from..to]
        .iter()
        .any(|tool| tool == "slack_search_public_and_private")
}

/// The title the alert's second line shows, its words changed between.
const SECOND_TITLE: &str = "Someone stopped your agents again";

/// Writes the alert waiting in `home` down a second time, as the
/// launcher's daemon may: a second later, its title's words changed.
fn written_down_twice(home: &Path) {
    let waiting = home.join("state/pineapple/would-tell.jsonl");
    let line = std::fs::read_to_string(&waiting).expect("the alert waiting");
    let mut second: Value = serde_json::from_str(&line).expect("the alert, in JSON");
    second["at"] = (second["at"].as_u64().expect("when it was written") + 1_000).into();
    second["title"] = SECOND_TITLE.into();
    std::fs::write(&waiting, format!("{line}{second}\n")).expect("the alert, written down twice");
}

#[test]
fn an_alert_written_down_twice_is_sent_once() {
    let (url, called) = serving(|tool, _, now| said(tool, now));
    let home = home();
    an_alert_waits(&home);
    written_down_twice(&home);
    live_for_rounds(&home, &url, &called, 12);
    let sent = sent_to_self(&called);
    assert_eq!(sent.len(), 1, "its two lines send it once: {sent:?}");
    assert!(
        !sent[0].contains(SECOND_TITLE),
        "as its first line says, which stands for both: {sent:?}"
    );
    let phoned = phoned(&home);
    assert!(
        phoned.len() == 1 && phoned[0]["sent"] == true,
        "and it's kept as told once: {phoned:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn an_alert_written_down_twice_that_may_have_gone_is_tried_two_rounds() {
    let (url, called) = serving(|tool, _, now| {
        if tool == "slack_send_message_to_self" {
            format!("{}Slack said: not_allowed", super::super::FAILS)
        } else {
            said(tool, now)
        }
    });
    let home = home();
    an_alert_waits(&home);
    written_down_twice(&home);
    live_for_rounds(&home, &url, &called, 30);
    let (asked, sends) = sends(&called);
    // Each round tries it with its words and once without; a round's
    // search comes before its sends.
    assert!(
        sends.len() == 4 && a_round_between(&asked, sends[1], sends[2]),
        "tried in two rounds, a search between, as one written once: {asked:?}"
    );
    let phoned = phoned(&home);
    assert!(
        phoned.len() == 2 && phoned.iter().all(|one| one["sent"] == "unsure"),
        "and kept as unsure once a round, so it's left after two: {phoned:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn an_alert_written_down_twice_whose_send_met_a_spent_rate_goes_the_next_round() {
    static SENDS: AtomicUsize = AtomicUsize::new(0);
    let (url, called) = serving(|tool, _, now| {
        if tool == "slack_send_message_to_self" && SENDS.fetch_add(1, Ordering::SeqCst) < 2 {
            format!("{}Slack said: ratelimited", super::super::FAILS)
        } else {
            said(tool, now)
        }
    });
    let home = home();
    an_alert_waits(&home);
    written_down_twice(&home);
    live_for_rounds(&home, &url, &called, 12);
    let (asked, sends) = sends(&called);
    // Its first round's two tries, with its words and without, met the
    // spent rate, so it waits for the next round; its second line, of the
    // same alert, isn't tried in that round at all.
    assert!(
        sends.len() == 3 && a_round_between(&asked, sends[1], sends[2]),
        "tried with its words and without in one round, then once the next, a search \
         between, never again in the first: {asked:?}"
    );
    let phoned = phoned(&home);
    assert!(
        phoned.len() == 1 && phoned[0]["sent"] == true,
        "and kept as told once, when it went: {phoned:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
