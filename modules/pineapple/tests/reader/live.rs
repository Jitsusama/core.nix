//! pineapple-slack let go live, against the same stand-in: its stops
//! stand, the one reply the rules let through is posted in the thread that
//! asked, an alert goes to Joel's own IM once, and his Slack resume still
//! ends no live stop until Slack resumes are let go live. That reply is
//! posted only once every stop of its round stands, what is written
//! down after it of a message that says no stop is heard as it's
//! written, and a stop resumed meanwhile is told nothing. A stop a
//! reader in shadow kept before stands for real once weighed live,
//! unless Joel resumed it.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::kept::{as_said, weighed_once};
use super::{
    Answered, PATIENCE, TORN, a_stop, answer, answering, answering_whole, decisions, each, home,
    joel_resumes, journal, reader_with, resumed, stop_in, stops_of_a_round, the_one_reply, until,
    until_a_line, until_decided,
};

/// What Slack would answer with the reader let go live: a post taken, and
/// everything else as `answer` says.
fn live(line: &str, now: u64) -> Value {
    if line.starts_with("POST /api/chat.postMessage ") {
        return json!({"ok": true, "ts": "1800000000.000001"});
    }
    answer(line, now)
}

/// As `live`, but with Slack refusing each post.
fn refusing(line: &str, now: u64) -> Value {
    if line.starts_with("POST /api/chat.postMessage ") {
        return json!({"ok": false, "error": "channel_not_found"});
    }
    answer(line, now)
}

#[test]
fn a_reply_slack_doesnt_take_is_told_with_the_message_it_answered() {
    let (origin, _) = answering(refusing);
    let home = home();
    let mut reading = reader_with(&home, &origin, &["--live"]);
    // Each line whole: the round has a second reply refused just after
    // the first, and the reader may be killed within that line.
    let refusals = |journal: &str| -> Vec<String> {
        let lines = whole(journal).lines();
        lines
            .filter_map(|line| line.strip_prefix("<3>Slack didn't take a reply: "))
            .map(str::to_owned)
            .collect()
    };
    until("no reply was refused", || {
        !refusals(&journal(&home)).is_empty()
    });
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let said = decisions(&home);
    let through = |line: &&Value| {
        let gate = line["gate"].as_str().unwrap_or_default();
        gate.starts_with("through:")
    };
    let links: Vec<&str> = said
        .iter()
        .filter(through)
        .filter_map(|line| line["link"].as_str())
        .collect();
    let refused = refusals(&journal(&home));
    let names_one = |refused: &String| {
        let named = |link: &&str| refused.starts_with(&format!("{link}: "));
        links.iter().any(named) && refused.contains("channel_not_found")
    };
    assert!(
        !refused.is_empty()
            && links.iter().all(|link| link.starts_with("https://"))
            && refused.iter().all(names_one),
        "each reply let through that Slack refused is told with the message it \
         answered, so which reply was refused can be told from the journal: \
         {refused:?} {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// What of a journal is whole lines: all but what follows its last
/// line end, which a reader killed as it wrote may have left cut.
pub(super) fn whole(journal: &str) -> &str {
    journal.rsplit_once('\n').map_or("", |(whole, _)| whole)
}

/// Sets a line torn inside a character ahead of what the log at `path`
/// holds, so a reader finds the rest only if it reads on past it.
pub(super) fn torn_first(path: &Path) {
    let held = std::fs::read(path).expect("the log the case wrote");
    std::fs::write(path, [TORN, b"\n", &held].concat()).expect("a torn line set first");
}

/// As `live`, but with nothing said in Slack for a search to find.
fn quiet_live(line: &str, now: u64) -> Value {
    if line.contains("/api/search.messages") {
        return json!({"ok": true, "messages": {"matches": []}});
    }
    live(line, now)
}

/// The forms posted to the stand-in, as Slack would read them.
fn posted(asked: &Mutex<Vec<String>>) -> Vec<Value> {
    asked
        .lock()
        .expect("what was asked")
        .iter()
        .filter(|line| line.starts_with("POST /api/chat.postMessage "))
        .filter_map(|line| line.split_once(" HTTP/1.1 "))
        .map(|(_, form)| {
            let fields = form
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, value)| (decoded(name), Value::String(decoded(value))));
            Value::Object(fields.collect())
        })
        .collect()
}

/// A form's field as it was before it was encoded.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match (byte, hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                at += 1;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Waits until the log at `path` holds a line and the reader has gone a
/// whole round more, or says what never came. A round asks Slack both
/// its searches, so four more asked of the stand-in since the line was
/// there mean one round began and ended after it: what the case waited
/// for would have happened again by then, were it to.
pub(super) fn until_a_line_and_a_round(path: &Path, asked: &Mutex<Vec<String>>, what: &str) {
    until_a_line(path, || what.to_owned());
    let searches = || {
        let asked = asked.lock().expect("what was asked");
        let searched = |line: &&String| line.contains("/api/search.messages");
        asked.iter().filter(searched).count()
    };
    let (since, began) = (searches(), test_pace::Timed::start());
    while searches() < since + 4 {
        assert!(
            began.within(PATIENCE),
            "the reader went no whole round once its line was there, with {} searches \
             asked since: it {}",
            searches() - since,
            began.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn let_go_live_its_stops_stand_and_one_reply_is_posted_in_the_thread_that_asked() {
    let (origin, asked) = answering(live);
    let home = home();
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_decided(&home, 4);
    until_a_line_and_a_round(
        &home.join("state/pineapple/replies.jsonl"),
        &asked,
        "no reply was said",
    );
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let said = decisions(&home);
    assert_eq!(
        each(&said, "verdict"),
        ["stop", "stop", "stop-asked", "stop"],
        "judged as in shadow"
    );
    assert_eq!(said[1]["shadow"], false, "it isn't in shadow");
    let stops: Vec<Value> = std::fs::read_dir(home.join("state/pineapple/stops"))
        .expect("the stops folder")
        .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
        .filter_map(|record| serde_json::from_str(&record).ok())
        .collect();
    assert_eq!(
        stops.iter().map(|stop| &stop["shadow"]).collect::<Vec<_>>(),
        [&json!(false); 3],
        "each stop stands for real"
    );
    assert_eq!(
        posted(&asked),
        [json!({
            "channel": "C0ONE00001",
            "thread_ts": "1700000000.000001",
            "text": "Automated reply, not Joel: his agents have stopped work on pull request \
                     example/shop#12. Only he can restart them, and he's been told.",
            "unfurl_links": "false",
            "unfurl_media": "false",
        })],
        "one reply, in Joel's words, in the thread that asked"
    );
    assert_eq!(the_one_reply(&home)["shadow"], false, "kept as said");
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// Each stop's record in place in `stops`. None where the folder isn't
/// there yet.
pub(super) fn records(stops: &Path) -> Vec<Value> {
    let Ok(records) = std::fs::read_dir(stops) else {
        return Vec::new();
    };
    records
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .filter_map(|record| serde_json::from_str::<Value>(&record).ok())
        .collect()
}

/// Where each stop that stands for real in `stops` was said, by its
/// link, in order: one whose record is in place, not resumed and not in
/// shadow.
fn standing(stops: &Path) -> Vec<String> {
    let mut links: Vec<String> = records(stops)
        .into_iter()
        .filter(|stop| stop["resumed"].is_null() && stop["shadow"] == false)
        .filter_map(|stop| stop["where"].as_str().map(str::to_owned))
        .collect();
    links.sort();
    links
}

/// The link of each stop `answer` has Slack find in a round at `now`,
/// in order: the hour-old one, the one the reply answers, and the one
/// said again after it in the same thread.
fn every_stop(now: u64) -> Vec<String> {
    let mut links: Vec<String> = stops_of_a_round(now)
        .iter()
        .filter_map(|stop| stop["permalink"].as_str().map(str::to_owned))
        .collect();
    links.sort();
    links
}

#[test]
fn let_go_live_every_stop_of_a_round_stands_before_slack_is_asked_to_take_a_reply() {
    let home = home();
    let stops = home.join("state/pineapple/stops");
    let kept = stops.clone();
    let stood = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&stood);
    // The reader waits on the stand-in's answer to its post, so what
    // stands as the stand-in is asked is what stood before the reader
    // asked it.
    let (origin, asked) = answering_whole(move |line, now| {
        if line.starts_with("POST /api/chat.postMessage ") {
            let standing = (standing(&stops), every_stop(now), millis());
            seen.lock().expect("what stood at each post").push(standing);
            // Slack takes a moment over the post, so a line written
            // after it is heard later than anything weighed before it.
            thread::sleep(Duration::from_millis(50));
        }
        Answered::ok(live(line, now))
    });
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_a_line_and_a_round(
        &home.join("state/pineapple/replies.jsonl"),
        &asked,
        "no reply was said",
    );
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let stood = stood.lock().expect("what stood at each post");
    assert_eq!(stood.len(), 1, "one reply was asked of Slack: {stood:?}");
    let (standing, every, posted) = &stood[0];
    assert_eq!(
        standing, every,
        "each stop of the round stood for real before Slack was asked to take a reply, \
         which Slack may be ten seconds over: the one the reply answers, and the one said \
         after it, which would otherwise wait behind that reply"
    );
    let said = decisions(&home);
    let as_kept = |stop: &Value| {
        said.iter()
            .any(|line| line["key"] == stop["id"] && line["heard_at"] == stop["heard_at"])
    };
    assert!(
        records(&kept).iter().all(as_kept),
        "each stop's line says it was heard when its record does, so the stops heard \
         since one in its thread are counted from either: {said:?}"
    );
    let asks: Vec<u64> = said
        .iter()
        .filter(|line| line["verdict"] != "stop")
        .filter_map(|line| line["heard_at"].as_u64())
        .collect();
    assert!(
        asks.len() == 1 && asks[0] >= posted + 50,
        "the ask without the phrase, said before the last stop and written down after \
         the reply, is heard as its line is written, after the fifty milliseconds \
         Slack was over the post before it: Joel may have pressed its row away \
         meanwhile, and a line heard before that press is never shown: {asks:?} \
         {posted:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// The clock now, in milliseconds, as the reader stamps what it hears.
pub(super) fn millis() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch");
    u64::try_from(now.as_millis()).expect("a time in range")
}

/// The thread the later of [`two_threads`]' stops is said in.
const LATER: &str = "1700000000.000003";

/// What Slack would answer, the reader let go live, when what it finds
/// is two stops of the last minute, each in a thread of its own.
fn two_threads(line: &str, now: u64) -> Value {
    if line.contains("/api/search.messages") {
        let matches = [
            stop_in(now, 40, "1700000000.000001"),
            stop_in(now, 20, LATER),
        ];
        return json!({"ok": true, "messages": {"matches": matches}});
    }
    live(line, now)
}

/// Marks resumed, as Joel's press in the launcher does, each stop in
/// `stops` said in the thread [`LATER`].
fn press_resume(stops: &Path) {
    for entry in std::fs::read_dir(stops).expect("the stops folder") {
        let path = entry.expect("a record's entry").path();
        let Some(mut stop) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|record| serde_json::from_str::<Value>(&record).ok())
        else {
            continue;
        };
        if stop["where"]
            .as_str()
            .is_some_and(|link| link.contains(LATER))
        {
            stop["resumed"] = json!({"at": millis(), "by": "launcher"});
            std::fs::write(&path, stop.to_string()).expect("the stop marked resumed");
        }
    }
}

#[test]
fn let_go_live_a_stop_joel_resumes_while_an_earlier_reply_is_posted_is_told_nothing() {
    let home = home();
    let stops = home.join("state/pineapple/stops");
    // The reader waits on the stand-in's answer to its post, so the
    // later stop, kept before any reply, is resumed before its own
    // reply is weighed.
    let (origin, asked) = answering_whole(move |line, now| {
        if line.starts_with("POST /api/chat.postMessage ") {
            press_resume(&stops);
        }
        Answered::ok(two_threads(line, now))
    });
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_decided(&home, 2);
    until_a_line_and_a_round(
        &home.join("state/pineapple/replies.jsonl"),
        &asked,
        "no reply was said",
    );
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let threads: Vec<Value> = posted(&asked)
        .iter()
        .map(|post| post["thread_ts"].clone())
        .collect();
    let said = decisions(&home);
    assert!(
        threads == [json!("1700000000.000001")]
            && each(&said, "verdict") == ["stop", "stop"]
            && said[1]["gate"] == "held:resumed-since",
        "the stop Joel resumed while Slack was over the reply to the one before it is \
         written down as a stop and its thread told nothing: his agents are no longer \
         stopped for it, which the reply would say they are: {threads:?} {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn let_go_live_a_stop_kept_in_shadow_stands_for_real_unless_joel_resumed_it() {
    let (origin, asked) = answering(live);
    // A reader in shadow weighs the round and is stopped before it is
    // kept as judged, as one started again to be let go live may be.
    let (home, state) = weighed_once(&origin);
    let stops = state.join("stops");
    // Joel resumed the last of the three while it was in shadow. The
    // ledger holds the reply the reader in shadow would have sent.
    let (last, mut record, _) = as_said(&stops).swap_remove(2);
    record["resumed"] = json!({"at": millis(), "by": "joel"});
    std::fs::write(&last, record.to_string()).expect("the stop marked resumed");
    let would: Vec<Value> = std::fs::read_to_string(state.join("replies.jsonl"))
        .expect("the ledger of a reader in shadow")
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let answered = as_said(&stops).swap_remove(1).1["id"].clone();
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_decided(&home, 8);
    until_a_line_and_a_round(&state.join("replies.jsonl"), &asked, "no reply was said");
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    // Each record as it is now: whether it is live, and whether it
    // was resumed.
    let kept: Vec<(bool, bool)> = as_said(&stops)
        .iter()
        .map(|(_, stop, _)| (stop["shadow"] == false, !stop["resumed"].is_null()))
        .collect();
    let threads: Vec<Value> = posted(&asked)
        .iter()
        .map(|post| post["thread_ts"].clone())
        .collect();
    assert!(
        kept == [(true, false), (true, false), (false, true)]
            && would.iter().any(|line| line["key"] == answered)
            && would.iter().all(|line| line["shadow"] == true)
            && threads == [json!("1700000000.000001")],
        "a stop said live is kept over the record a reader in shadow kept of it, which \
         held nothing, so his agents are stopped as its thread is told: the reply a \
         reader in shadow would have sent there went nowhere, and holds this one \
         back from nothing; the one Joel resumed in shadow is left as he left it: \
         {kept:?} {would:?} {threads:?} {:?}",
        decisions(&home)
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn let_go_live_an_alert_goes_to_joels_own_im_once() {
    let (origin, asked) = answering(quiet_live);
    let home = home();
    let at = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("after the epoch")
            .as_millis(),
    )
    .expect("a time in range");
    let alert = json!({"at": at, "key": "pineapple:slack:C1:1.0", "saying": "stopped",
        "shadow": false, "title": "Someone stopped your agents on quest SAFEQA",
        "words": "pineapple override", "link": "https://example.slack.com/archives/C1/p1"});
    // Each log holds a torn line: the alert is found past the one in what
    // would be told, and told once only if what was told is read past its.
    let would_tell = home.join("state/pineapple/would-tell.jsonl");
    std::fs::write(&would_tell, format!("{alert}\n")).expect("what the daemon would tell");
    torn_first(&would_tell);
    let phoned = home.join("state/pineapple/phoned.jsonl");
    std::fs::write(&phoned, TORN).expect("a torn log of what was told");
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_a_line_and_a_round(&phoned, &asked, "Joel's phone was never told");
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    let kept = std::fs::read(&phoned).expect("what Joel's phone was told");
    let kept = String::from_utf8_lossy(&kept);
    let torn = String::from_utf8_lossy(TORN);
    let lines: Vec<Value> = kept
        .lines()
        .filter(|line| *line != torn)
        .map(|line| serde_json::from_str(line).expect("a line told is JSON"))
        .collect();
    assert_eq!(
        lines
            .iter()
            .map(|line| (&line["im"], &line["shadow"], &line["sent"]))
            .collect::<Vec<_>>(),
        [(&json!("D0SELF0001"), &json!(false), &json!(true))],
        "told once, in Joel's own IM: {kept}"
    );
    assert_eq!(
        posted(&asked),
        [json!({
            "channel": "D0SELF0001",
            "text": "pineapple: Someone stopped your agents on quest SAFEQA\n\
                     Said: \"pineapple override\"\n\
                     Where: https://example.slack.com/archives/C1/p1",
            "unfurl_links": "false",
            "unfurl_media": "false",
        })],
        "the one post is the alert's one form, in Joel's own IM"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn let_go_live_joels_slack_resume_still_ends_no_live_stop() {
    let (origin, asked) = answering(joel_resumes);
    let home = home();
    a_stop(&home, "named", "pr:example/shop#12", true, 120);
    a_stop(&home, "live", "pr:example/shop#12", false, 120);
    let mut reading = reader_with(&home, &origin, &["--live"]);
    until_decided(&home, 1);
    let began = test_pace::Timed::start();
    while resumed(&home, "named").is_null() {
        assert!(
            began.within(PATIENCE),
            "Joel's resume ended nothing: it {}",
            began.said(PATIENCE)
        );
        // As above, a short wait sees it land without spinning.
        thread::sleep(Duration::from_millis(50));
    }
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");

    assert_eq!(
        resumed(&home, "live"),
        Value::Null,
        "until Slack resumes are let go live, a live stop waits for Joel's press"
    );
    assert!(posted(&asked).is_empty(), "nobody is answered for a resume");
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
