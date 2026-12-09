//! The reader over a gateway, live, with an alert the launcher's daemon
//! wrote down in shadow and then, of the same key and saying, live: the
//! line kept of it in shadow counts only that one done, so Joel's phone
//! is told the live one, once, and one left untold past its ten minutes
//! is said let go. Where no line was kept of it, the reader writes the
//! shadow one down unsent itself and tells the live one after it.

use std::path::Path;

use serde_json::{Value, json};

use super::twice::{a_round_between, sends};
use super::{
    an_alert_waits, gateway, home, journal, let_go, live_for_rounds, minutes_ago, phoned,
    sent_to_self,
};

/// Writes the alert waiting in `home` down as the launcher's daemon does
/// one that went live: in shadow `shadowed` minutes ago, with the line a
/// reader kept of that then, and live `live` minutes ago.
fn gone_live(home: &Path, shadowed: u64, live: u64) {
    let state = home.join("state/pineapple");
    let waiting = state.join("would-tell.jsonl");
    let one = std::fs::read_to_string(&waiting).expect("the alert waiting");
    let alert: Value = serde_json::from_str(one.trim()).expect("the alert, in JSON");
    let written = |shadow: bool, minutes: u64| {
        let mut said = alert.clone();
        said["shadow"] = json!(shadow);
        said["at"] = json!(minutes_ago(minutes));
        said
    };
    std::fs::write(
        &waiting,
        format!("{}\n{}\n", written(true, shadowed), written(false, live)),
    )
    .expect("the alert, in shadow and then live");
    let kept = json!({
        "at": minutes_ago(shadowed),
        "key": alert["key"],
        "saying": alert["saying"],
        "shadow": true,
        "sent": false,
        "im": "self",
    });
    std::fs::write(state.join("phoned.jsonl"), format!("{kept}\n"))
        .expect("the line kept of it in shadow");
}

/// Whether a live reader, over twelve more asks of the gateway with an
/// alert gone live a minute ago, which is some rounds past the one that
/// sends, sent Joel's phone once and left two lines kept of it, the one
/// in shadow unsent and then the live one sent, in its first round, no
/// search asked between that round's read of a thread and the send;
/// and what was sent, kept and said. With `unkept`, no line was kept of it in shadow
/// before, as where no reader was there then, so the reader meets both
/// untold.
fn told_the_live_one_alone(unkept: bool) -> (bool, String) {
    let (url, called) = gateway();
    let home = home();
    an_alert_waits(&home);
    gone_live(&home, 2, 1);
    if unkept {
        std::fs::remove_file(home.join("state/pineapple/phoned.jsonl")).expect("no line kept");
    }
    live_for_rounds(&home, &url, &called, 12);
    let sent = sent_to_self(&called);
    let kept: Vec<(Value, Value)> = phoned(&home)
        .into_iter()
        .map(|line| (line["shadow"].clone(), line["sent"].clone()))
        .collect();
    let (asked, at) = sends(&called);
    let weighed = asked.iter().position(|tool| tool == "slack_read_thread");
    let at_once = weighed
        .zip(at.first())
        .is_some_and(|(weighed, send)| weighed < *send && !a_round_between(&asked, weighed, *send));
    let alone = sent.len() == 1
        && at_once
        && kept == [(json!(true), json!(false)), (json!(false), json!(true))];
    let seen = format!("{sent:?} {kept:?} {asked:?} {}", journal(&home));
    std::fs::remove_dir_all(&home).expect("the case's home goes");
    (alone, seen)
}

#[test]
fn an_alert_written_down_in_shadow_is_told_once_it_is_written_down_live() {
    let (alone, seen) = told_the_live_one_alone(false);
    assert!(
        alone,
        "the line kept of it in shadow leaves the live one untold, so Joel's phone is \
         told it, once, however many rounds pass, and the shadow one isn't written \
         down again: {seen}"
    );
}

#[test]
fn a_live_reader_writes_a_shadow_line_down_unsent_and_tells_the_live_one_after_it() {
    let (alone, seen) = told_the_live_one_alone(true);
    assert!(
        alone,
        "a live reader takes a line the daemon wrote down in shadow as in shadow, so \
         it writes that one down unsent and sends Joel's phone the live one alone, in \
         the round that met them both: {seen}"
    );
}

#[test]
fn an_alert_gone_live_and_left_untold_for_its_ten_minutes_is_said_let_go() {
    let (url, called) = gateway();
    let home = home();
    an_alert_waits(&home);
    gone_live(&home, 15, 12);
    live_for_rounds(&home, &url, &called, 4);
    assert!(
        sent_to_self(&called).is_empty()
            && let_go(&home) == [json!("pineapple:slack:C1:1.0")]
            && journal(&home).contains("Joel's phone alert is let go, untold after ten minutes"),
        "a live alert past its ten minutes isn't sent, and the line kept of it in shadow \
         doesn't count it told, so it is said let go, once: {:?} {}",
        phoned(&home),
        journal(&home)
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
