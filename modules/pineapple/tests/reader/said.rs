//! What the Slack reader makes of Joel's own words and of what it would
//! tell him: his resume in shadow ends only the shadow stop it names, the
//! reader's own alert echoed in his IM is never his saying, heard says
//! when Slack was last read, the switch holds replies back while stops
//! carry on, and an alert for his phone finds his own IM and, in shadow,
//! is only written down.

use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::live::{millis, records, until_a_line_and_a_round, whole};
use super::{
    PATIENCE, a_stop, answering, decisions, each, home, joel_hears_his_own_alert, joel_resumes,
    journal, reader, resumed, stand_in, stop_in, until, until_decided, until_marked_anew,
};

#[test]
fn joels_own_resume_in_shadow_ends_only_the_shadow_stop_it_names() {
    let (origin, _) = answering(joel_resumes);
    let home = home();
    // Joel's resume was said a minute ago.
    a_stop(&home, "named", "pr:example/shop#12", true, 120);
    a_stop(&home, "elsewhere", "quest:QEST-A", true, 120);
    a_stop(&home, "live", "pr:example/shop#12", false, 120);
    a_stop(&home, "later", "pr:example/shop#12", true, 30);
    let mut reading = reader(&home, &origin);
    until_decided(&home, 1);
    let began = test_pace::Timed::start();
    while resumed(&home, "named").is_null() {
        assert!(
            began.within(PATIENCE),
            "Joel's resume ended nothing: it {}",
            began.said(PATIENCE)
        );
        // The decision is written just before the resume; a short wait
        // sees it land without spinning.
        thread::sleep(Duration::from_millis(50));
    }
    until("Joel's resume was never told", || {
        told_of_joels(&home).is_some()
    });
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let told = told_of_joels(&home).unwrap_or_default();
    let left = told.split_once("; it didn't end: ");
    assert_eq!(
        left.map(|(ended, left)| (ended.split(": ").next(), left)),
        Some((Some("<5>a resume, in shadow, of named"), "later, live")),
        "the journal is told the stop it ended and, of those it names, the two it \
         didn't, said later or standing for real, and not the stop it doesn't name"
    );
    let said = decisions(&home);
    assert_eq!(each(&said, "verdict"), ["resume"], "Joel's own resume");
    assert_eq!(
        resumed(&home, "named")["by"],
        "joel",
        "the stop it names is resumed by Joel"
    );
    assert_eq!(
        resumed(&home, "elsewhere"),
        Value::Null,
        "a stop it doesn't name still stands"
    );
    assert_eq!(
        resumed(&home, "live"),
        Value::Null,
        "a reader in shadow never ends a live stop"
    );
    assert_eq!(
        resumed(&home, "later"),
        Value::Null,
        "a stop said after the resume, though found beside it, still stands"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// The first whole line the journal of `home` holds of what a resume of
/// Joel's came to, in shadow: a reader killed as it wrote may leave its
/// last cut.
pub(super) fn told_of_joels(home: &Path) -> Option<String> {
    let journal = journal(home);
    let mut lines = whole(&journal).lines();
    lines
        .find(|line| line.starts_with("<5>a resume, in shadow, "))
        .map(str::to_owned)
}

#[test]
fn joels_resume_that_ends_no_stop_tells_the_journal_what_it_named_and_left() {
    let (origin, _) = answering(joel_resumes);
    let home = home();
    a_stop(&home, "live", "pr:example/shop#12", false, 120);
    a_stop(&home, "elsewhere", "quest:QEST-A", true, 120);
    let mut reading = reader(&home, &origin);
    until_decided(&home, 1);
    until("Joel's resume was never told", || {
        told_of_joels(&home).is_some()
    });
    // Two marks on: a whole round began and ended since the line.
    until_marked_anew(&home, "judged.json");
    until_marked_anew(&home, "judged.json");
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
    let named = told_it_ended_none(&home);
    assert!(
        named.starts_with("https://example.slack.com/archives/C0ONE00001/p"),
        "and names the resume by its link: {named}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// That the journal of `home`, whose stops are a live one on
/// example/shop#12 and one in shadow elsewhere, was told of a resume
/// of Joel's on that pull request that it ended no stop, and each
/// stands; and told so once, however many rounds the reader went
/// since. Answers what the line names the resume by.
pub(super) fn told_it_ended_none(home: &Path) -> String {
    const HEAD: &str = "<5>a resume, in shadow, ended no stop (pr:example/shop#12): ";
    const TAIL: &str = "; it didn't end: live";
    let told = told_of_joels(home).unwrap_or_default();
    let journal = journal(home);
    let none = |line: &&str| line.starts_with("<5>a resume, in shadow, ended no stop");
    let times = whole(&journal).lines().filter(none).count();
    let named = told
        .strip_prefix(HEAD)
        .and_then(|rest| rest.strip_suffix(TAIL));
    assert!(
        named.is_some()
            && times == 1
            && resumed(home, "live").is_null()
            && resumed(home, "elsewhere").is_null(),
        "a resume of Joel's that ends no stop is told all the same, once, with the \
         pull request it named and the live stop on it that a reader in shadow \
         doesn't end, and never the stop it doesn't name: {times} times: {told}"
    );
    named.unwrap_or_default().to_owned()
}

/// What Slack would answer when Joel's resume of a minute ago, as
/// [`joel_resumes`] has it, comes with no permalink.
fn joel_resumes_with_no_link(line: &str, now: u64) -> Value {
    let mut found = joel_resumes(line, now);
    if let Some(resume) = found.pointer_mut("/messages/matches/0") {
        resume["permalink"] = Value::Null;
    }
    found
}

#[test]
fn joels_resume_slack_gives_no_link_for_is_named_by_its_key() {
    let (origin, _) = answering(joel_resumes_with_no_link);
    let home = home();
    a_stop(&home, "named", "everything", true, 120);
    let mut reading = reader(&home, &origin);
    until_decided(&home, 1);
    // The line is written once the stop's record is resumed and its
    // folder synced, so it is waited for whole, and not the record.
    let told = |journal: &str| {
        let mut lines = whole(journal).lines();
        lines
            .find(|line| line.starts_with("<5>a resume, in shadow, of "))
            .map(str::to_owned)
    };
    until("Joel's resume was never told", || {
        told(&journal(&home)).is_some()
    });
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let said = decisions(&home);
    let key = said[0]["key"].as_str().expect("the decision's key");
    let journal = journal(&home);
    assert!(
        key.starts_with("slack:C0ONE00001:")
            && told(&journal) == Some(format!("<5>a resume, in shadow, of named: {key}"))
            && resumed(&home, "named")["by"] == "joel",
        "a resume of Joel's that Slack says no link for is named by the key its \
         decision is written under, and not by nothing: {said:?} {journal}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// What Slack would answer when Joel's resume of a minute ago, as
/// [`joel_resumes`] has it, is found beside a stop said before it and
/// one said after, each in the thread it names.
fn joel_resumes_between_stops(line: &str, now: u64) -> Value {
    let mut found = joel_resumes(line, now);
    let matches = found
        .pointer_mut("/messages/matches")
        .and_then(Value::as_array_mut);
    if let Some(matches) = matches {
        matches.push(stop_in(now, 90, "1700000000.000001"));
        matches.push(stop_in(now, 30, "1700000000.000001"));
    }
    found
}

#[test]
fn joels_resume_ends_the_stop_of_its_round_said_before_it_and_not_the_one_said_after() {
    let (origin, _) = answering(joel_resumes_between_stops);
    let home = home();
    let mut reading = reader(&home, &origin);
    // Each is written down in turn, and the resume has ended what it
    // ends before the stop said after it is.
    until_decided(&home, 3);
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let said = decisions(&home);
    assert_eq!(
        each(&said, "verdict"),
        ["stop", "resume", "stop"],
        "a stop, Joel's own resume and a stop, as they were said"
    );
    let mut stops = records(&home.join("state/pineapple/stops"));
    stops.sort_by_key(|stop| stop["said_at"].as_str().map(str::to_owned));
    let ended: Vec<&Value> = stops.iter().map(|stop| &stop["resumed"]["by"]).collect();
    assert_eq!(
        ended,
        [&json!("joel"), &Value::Null],
        "his resume ends the stop said before it and leaves the one said after it"
    );
    assert_eq!(
        [&said[0]["gate"], &said[2]["gate"]],
        [&json!("through:first-in-thread"); 2],
        "each stop's reply is let through: the earlier was followed before his \
         resume ended it, and the later, which stands, isn't held for the stop \
         resumed beside it in its thread: {said:?}"
    );
    let journal = journal(&home);
    let at = |said: &str| -> Vec<usize> {
        let lines = journal.lines().enumerate();
        let found = lines.filter(|(_, line)| line.starts_with(said));
        found.map(|(at, _)| at).collect()
    };
    let (kept, ends) = (
        at("<5>a stop, in shadow: "),
        at("<5>a resume, in shadow, of "),
    );
    let told = ends.first().and_then(|at| journal.lines().nth(*at));
    let (ended, left) = told
        .and_then(|line| line.split_once("; it didn't end: "))
        .unwrap_or_default();
    let id = |stop: &Value| stop["id"].as_str().unwrap_or("no id").to_owned();
    assert!(
        kept.len() == 2
            && ends.len() == 1
            && kept.iter().all(|kept| *kept < ends[0])
            && ended.contains(&id(&stops[0]))
            && !ended.contains(&id(&stops[1]))
            && left == id(&stops[1]),
        "and both stops were kept before the resume was followed, as the journal has \
         them, so the one said after it was on disk by then and stands all the same: \
         the resume names the earlier alone as ended, and the later as left: {journal}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn the_readers_own_alert_in_joels_im_is_never_judged_as_his_saying() {
    let (origin, asked) = answering(joel_hears_his_own_alert);
    let home = home();
    a_stop(&home, "standing", "everything", true, 120);
    let mut reading = reader(&home, &origin);
    let began = test_pace::Timed::start();
    // Each round asks twice; three rounds give the echo every chance.
    while asked.lock().expect("what was asked").len() < 6 {
        assert!(
            began.within(PATIENCE),
            "the reader asked nothing: it {}",
            began.said(PATIENCE)
        );
        // As above, a short wait sees each round without spinning.
        thread::sleep(Duration::from_millis(50));
    }
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    assert_eq!(
        resumed(&home, "standing"),
        Value::Null,
        "the echo resumes nothing"
    );
    assert!(
        decisions(&home).is_empty(),
        "the reader's own alert is no saying: {:?}",
        decisions(&home)
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn heard_says_when_slack_was_last_read_while_nothing_is_heard() {
    let home = home();
    let heard = || {
        let said = Command::new(env!("CARGO_BIN_EXE_pineapple-slack"))
            .arg("heard")
            .env("XDG_STATE_HOME", home.join("state"))
            .output()
            .expect("heard answers");
        String::from_utf8_lossy(&said.stdout).into_owned()
    };
    assert_eq!(
        heard(),
        "nothing heard yet, and Slack hasn't been read yet\n",
        "a mark with no read_at, as before a first round"
    );
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_millis();
    let judged = json!({"since": "1.000000", "keys": [], "read_at": now - 5000});
    std::fs::write(home.join("state/pineapple/judged.json"), judged.to_string())
        .expect("the mark written");
    let said = heard();
    assert!(
        said.starts_with("nothing heard yet; Slack was last read ") && said.ends_with(" s ago\n"),
        "says how long ago it read: {said}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn heard_lists_what_a_torn_log_still_holds_and_fails_on_one_it_cant_read() {
    let home = home();
    let log = home.join("state/pineapple/decisions.jsonl");
    let heard = || {
        Command::new(env!("CARGO_BIN_EXE_pineapple-slack"))
            .arg("heard")
            .env("XDG_STATE_HOME", home.join("state"))
            .output()
            .expect("heard answers")
    };
    let decision = json!({"verdict": "stop", "link": "https://example.slack.com/p1"});
    let mut kept = format!("{decision}\n").into_bytes();
    kept.extend_from_slice(b"{\"text\":\"caf\xc3");
    std::fs::write(&log, kept).expect("a log torn inside a character");
    let said = heard();
    assert_eq!(
        (
            said.status.success(),
            String::from_utf8_lossy(&said.stdout).as_ref()
        ),
        (true, "stop\n  https://example.slack.com/p1\n"),
        "the decision before the torn line is listed, where the log read as text \
         couldn't be read at all"
    );
    std::fs::remove_file(&log).expect("the log goes");
    std::fs::create_dir(&log).expect("a folder where the log goes");
    let said = heard();
    let why = String::from_utf8_lossy(&said.stderr).into_owned();
    assert!(
        !said.status.success() && why.contains("the log can't be read"),
        "a log that is there and can't be read fails, and isn't told as nothing \
         heard: {why}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_log_of_replies_that_cant_be_read_is_said_once_however_often_the_gate_reads_it() {
    let (origin, _) = stand_in();
    let home = home();
    for log in ["replies.jsonl", "phoned.jsonl"] {
        std::fs::create_dir(home.join("state/pineapple").join(log))
            .expect("a folder where the log goes");
    }
    let mut reading = reader(&home, &origin);
    until_decided(&home, 4);
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
    let journal = journal(&home);
    let said = |log: &str| {
        let taken = format!("{log}, so it is taken as holding nothing until it reads: ");
        journal
            .lines()
            .filter(|line| line.contains(&taken))
            .map(|line| line.starts_with("<3>couldn't read "))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (said("replies.jsonl"), said("phoned.jsonl")),
        (vec![true], vec![true]),
        "the gate read its log for each of four sayings and let a reply through on \
         none kept, and the alerts read theirs each round and took none as told, \
         which the journal says of each log once, as an error: {journal}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn the_switch_holds_replies_back_and_stops_carry_on() {
    let (origin, _) = stand_in();
    let home = home();
    std::fs::write(home.join("state/pineapple/replies-switch"), "off\n")
        .expect("the switch written");
    let mut reading = reader(&home, &origin);
    until_decided(&home, 4);
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let said = decisions(&home);
    assert_eq!(
        said[1]["gate"], "held:switched-off",
        "the reply it would have sent is held back"
    );
    assert_eq!(said[1]["verdict"], "stop", "and it still stops");
    assert!(
        !home.join("state/pineapple/replies.jsonl").exists(),
        "no reply is kept as sent"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn an_alert_for_joels_phone_finds_his_own_im_and_in_shadow_sends_nothing() {
    let (origin, asked) = stand_in();
    let home = home();
    let at = millis();
    let alert = json!({"at": at, "key": "pineapple:slack:C1:1.0", "saying": "stopped",
        "shadow": false, "title": "Someone stopped your agents on quest SAFEQA",
        "words": "pineapple override", "link": "https://example.slack.com/archives/C1/p1"});
    let stale = json!({"at": at - 3_600_000, "key": "pineapple:slack:C2:1.0",
        "saying": "stopped", "shadow": false, "title": "an hour ago", "words": "",
        "link": ""});
    std::fs::write(
        home.join("state/pineapple/would-tell.jsonl"),
        format!("{stale}\n{alert}\n"),
    )
    .expect("what the launcher's daemon would tell");
    let phoned = home.join("state/pineapple/phoned.jsonl");
    let mut reading = reader(&home, &origin);
    until_decided(&home, 4);
    // Another round, to be sure the alert is told only once.
    until_a_line_and_a_round(&phoned, &asked, "Joel's phone was never written down");
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let kept = std::fs::read_to_string(&phoned).expect("what Joel's phone was told");
    let lines: Vec<Value> = kept
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "the fresh alert once, not the hour-old one: {kept}"
    );
    assert_eq!(
        (&lines[0]["im"], &lines[0]["shadow"], &lines[0]["sent"]),
        (&json!("D0SELF0001"), &json!(true), &json!(false)),
        "Joel's own IM is found, and in shadow nothing is sent"
    );
    assert_eq!(
        lines[0]["text"],
        "pineapple: Someone stopped your agents on quest SAFEQA\n\
         Said: \"pineapple override\"\n\
         Where: https://example.slack.com/archives/C1/p1",
        "in the alert's one form"
    );
    let methods = asked.lock().expect("the stand-in's list").clone();
    assert!(
        !methods.iter().any(|line| line.contains("chat.postMessage")),
        "nothing is posted in shadow: {methods:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_reader_in_shadow_writes_an_alert_down_once_that_was_written_in_shadow_and_then_live() {
    let (origin, asked) = stand_in();
    let home = home();
    let alert = |shadow: bool| {
        json!({"at": millis(), "key": "pineapple:slack:C1:1.0", "saying": "stopped",
            "shadow": shadow, "title": "Someone stopped your agents", "words": "w",
            "link": "l"})
    };
    std::fs::write(
        home.join("state/pineapple/would-tell.jsonl"),
        format!("{}\n{}\n", alert(true), alert(false)),
    )
    .expect("what the launcher's daemon would tell");
    let phoned = home.join("state/pineapple/phoned.jsonl");
    let mut reading = reader(&home, &origin);
    until_decided(&home, 4);
    // Another round, to be sure neither line is written down again.
    until_a_line_and_a_round(&phoned, &asked, "Joel's phone was never written down");
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let kept = std::fs::read_to_string(&phoned).expect("what Joel's phone was told");
    let kept: Vec<(Value, Value)> = kept
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a line is JSON"))
        .map(|line| (line["shadow"].clone(), line["sent"].clone()))
        .collect();
    assert_eq!(
        kept,
        [(json!(true), json!(false))],
        "a reader in shadow takes the line in shadow and the live one as one alert, \
         written down once and never again"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
