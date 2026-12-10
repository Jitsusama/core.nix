//! What the Slack reader does with how far it had read when that can't
//! be trusted: a mark it can't read, one a clock set back has left later
//! than now, and one whose judged keys are spoiled. Each is said once,
//! and a stop said now is still heard. And a round weighed again, its
//! mark never kept, writes each stop down as heard when its record says
//! and ages, counts and dates its reply by the reader's own clock; and a
//! stop with no record in place to read has its reply held for want of
//! one, as a reply that says no stop is not. One whose record couldn't
//! be kept, or can't be read where it is, is tried again each round,
//! written down the once and said again only where why has changed,
//! and written down again, with its reply where the rules let one
//! through, in the round that keeps it or finds it kept.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::live::{millis, records, whole};
use super::{
    JOEL, answer, answering, decisions, each, holds_a_line, home, journal, reader, stand_in,
    stops_of_a_round, the_one_reply, until, until_decided, until_marked_anew,
};

/// What the journal says of a stop whose record couldn't be read, and
/// of one whose record couldn't be kept, before where it was said.
const UNREAD: &str =
    "<3>couldn't read a stop's record, which lets no reply to it through: https://";
const UNKEPT: &str = "<3>couldn't keep a stop's record: https://";

/// The three warnings, one for each way the mark can't be trusted.
const UNREADABLE: &str = "how far Slack was read can't all be read";
const AHEAD: &str = "how far Slack was read starts later than ten minutes ago";
const UNJUDGED: &str = "which Slack messages were judged can't all be read";

#[test]
fn a_mark_that_cant_be_trusted_is_said_once_and_a_stop_is_still_heard() {
    let (origin, _) = stand_in();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs();
    let since = |at: u64| format!("{at}.000000");
    // From ten minutes back the last minute's three are heard, and the
    // hour-old stop isn't; from two hours back, it is too.
    let recent = ["stop", "stop-asked", "stop"].as_slice();
    let all = ["stop", "stop", "stop-asked", "stop"].as_slice();
    for (kept, says, verdicts) in [
        ("{not json".to_owned(), UNREADABLE, recent),
        (
            json!({"since": since(now + 3600), "keys": []}).to_string(),
            AHEAD,
            recent,
        ),
        (
            json!({"since": since(now - 7200), "keys": "spoiled"}).to_string(),
            UNJUDGED,
            all,
        ),
    ] {
        let home = home();
        std::fs::write(home.join("state/pineapple/judged.json"), &kept).expect("the mark written");
        let mut reader = reader(&home, &origin);
        until_decided(&home, verdicts.len());
        // The first mark may be the deciding round's own, so three marks
        // make at least two rounds more, where a warning said each round
        // would show.
        for _ in 0..3 {
            until_marked_anew(&home, "judged.json");
        }
        reader.kill().expect("the reader stops");
        reader.wait().expect("the reader is gone");
        assert_eq!(
            each(&decisions(&home), "verdict"),
            verdicts,
            "kept {kept}, what was said since is judged, once"
        );
        let said = journal(&home);
        // Only the warnings about the mark; the reader's others are not
        // this case's business.
        let warned: Vec<&str> = said
            .lines()
            .filter(|line| {
                [UNREADABLE, AHEAD, UNJUDGED]
                    .iter()
                    .any(|warning| line.starts_with(&format!("<4>{warning}")))
            })
            .collect();
        assert!(
            warned.len() == 1 && warned[0].starts_with(&format!("<4>{says}")),
            "kept {kept}, the journal warns {says:?} once, and no other warning about the \
             mark: {said}"
        );
        std::fs::remove_dir_all(&home).expect("the case's home goes");
    }
}

/// A home whose round the stand-in at `origin` answers was weighed
/// once, each stop kept and its line written, its mark then put back
/// as it was, as a reader stopped before the round was kept as judged
/// leaves it: the home, and its state.
pub(super) fn weighed_once(origin: &str) -> (PathBuf, PathBuf) {
    let home = home();
    let state = home.join("state/pineapple");
    let unjudged = std::fs::read(state.join("judged.json")).expect("the mark a home starts with");
    let mut first = reader(&home, origin);
    until_decided(&home, 4);
    first.kill().expect("the reader stops");
    first.wait().expect("the reader is gone");
    std::fs::write(state.join("judged.json"), unjudged).expect("the mark as it was");
    (home, state)
}

/// The lines of the stops `home`'s round says, as a second reader
/// writes them weighing it again, after the four the first wrote.
fn weighed_again(home: &Path, origin: &str) -> Vec<Value> {
    let mut again = reader(home, origin);
    until_decided(home, 8);
    again.kill().expect("the reader stops");
    again.wait().expect("the reader is gone");
    decisions(home)[4..]
        .iter()
        .filter(|line| line["verdict"] == "stop")
        .cloned()
        .collect()
}

#[test]
fn a_stop_weighed_again_is_written_down_as_heard_when_its_record_in_place_says() {
    let (origin, _) = stand_in();
    let (home, state) = weighed_once(&origin);
    // One record says another time than any reader's clock would.
    heard_then(&state.join("stops"), 0, |said| (said + 5) * 1000);
    let stops = records(&state.join("stops"));
    let again = weighed_again(&home, &origin);

    let as_kept = |line: &Value| {
        stops
            .iter()
            .any(|stop| stop["id"] == line["key"] && stop["heard_at"] == line["heard_at"])
    };
    assert!(
        stops.len() == 3 && again.len() == 3 && again.iter().all(as_kept),
        "each stop weighed again, its record left as the reader before kept it, is \
         written down as heard when that record says, not when it was weighed again: \
         the stops heard since one in its thread are counted from those times, and a \
         stop said before it isn't one: {stops:?} {again:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_stop_weighed_again_has_its_reply_aged_counted_and_dated_by_the_readers_clock() {
    let (origin, _) = stand_in();
    let (home, state) = weighed_once(&origin);
    let day = 24 * 60 * 60;
    // The hour-old stop's record says it was heard as it was said, and
    // the minute-old one's that it was heard two days before that.
    heard_then(&state.join("stops"), 0, |said| (said + 5) * 1000);
    let fresh = heard_then(&state.join("stops"), 1, |said| (said - 2 * day) * 1000);
    // Three replies in other threads, a little more than a day ago: a
    // day's worth by a clock two days back, and none by this one.
    let before = millis() / 1000;
    let others: Vec<String> = (1..=3)
        .map(|nth| {
            let other = json!({
                "at": before - day - 100, "thread": format!("slack:C0OTHER001:{nth}.0"),
                "reply": "what-stopped", "key": format!("slack:C0OTHER001:{nth}.5"),
                "shadow": true, "post": null,
            });
            format!("{other}\n")
        })
        .collect();
    std::fs::write(state.join("replies.jsonl"), others.concat()).expect("the replies a day ago");
    let again = weighed_again(&home, &origin);

    assert_eq!(
        each(&again, "gate"),
        [
            "held:too-old",
            "through:first-in-thread",
            "held:repeat-in-thread"
        ],
        "the stop said an hour ago, its record saying it was heard five seconds \
         after, is as old as the reader's clock says when it is weighed again, so its \
         thread is told nothing that late; and the one said a minute ago is answered, \
         the replies of more than a day ago not counted against it though its record \
         says it was heard before them: {again:?}"
    );
    let replies = std::fs::read_to_string(state.join("replies.jsonl")).expect("the replies");
    let dated: Vec<u64> = replies
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["key"] == fresh.as_str())
        .filter_map(|line| line["at"].as_u64())
        .collect();
    assert!(
        dated.len() == 1 && dated[0] >= before,
        "its reply's line is dated as the reader's clock says when it went, not as \
         its record says the stop was heard, so it counts against the day it was \
         said in: {dated:?} {before} {replies}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_reader_in_shadow_weighs_a_reply_that_went_out_as_one_it_would_have_sent() {
    let (origin, _) = stand_in();
    let (home, state) = weighed_once(&origin);
    // The ledger as a live reader leaves it: its reply's line says
    // it went out.
    let ledger = state.join("replies.jsonl");
    let went: Vec<String> = std::fs::read_to_string(&ledger)
        .expect("the ledger of the first weighing")
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .map(|mut line| {
            line["shadow"] = json!(false);
            format!("{line}\n")
        })
        .collect();
    std::fs::write(&ledger, went.concat()).expect("the ledger of replies that went");
    let again = weighed_again(&home, &origin);
    assert!(
        went.len() == 1
            && each(&again, "gate")
                == [
                    "held:too-old",
                    "held:repeat-in-thread",
                    "held:repeat-in-thread"
                ],
        "a reader in shadow weighs each line of the ledger, so a reply that went \
         out holds back the one it would send in that thread, as one it only would \
         have sent does: {again:?} {went:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// A link to nowhere at `stops`: no record is kept through it, and
/// none is there to read.
fn a_link_to_nowhere(stops: &Path) {
    std::os::unix::fs::symlink(stops.with_file_name("nowhere"), stops)
        .expect("a link in the folder's place");
}

/// A file at `stops`: no record is kept in it, and none can be read
/// out of it.
fn a_file(stops: &Path) {
    std::fs::write(stops, "").expect("a file in the folder's place");
}

#[test]
fn a_stop_never_kept_has_its_reply_held_whether_no_record_is_there_or_none_can_be_read() {
    let (origin, _) = stand_in();
    // Where the stops' folder goes; and how many of the three stops the
    // journal says couldn't be read.
    for (bar, unread) in [(a_link_to_nowhere as fn(&Path), 0), (a_file, 3)] {
        let home = home();
        bar(&home.join("state/pineapple/stops"));
        let before = millis();
        let mut reader = reader(&home, &origin);
        until_decided(&home, 4);
        reader.kill().expect("the reader stops");
        reader.wait().expect("the reader is gone");
        let after = millis();

        let said = decisions(&home);
        let journal = journal(&home);
        let stops: Vec<Value> = said
            .iter()
            .filter(|line| line["verdict"] == "stop")
            .cloned()
            .collect();
        assert_eq!(
            each(&stops, "gate"),
            ["held:too-old", "held:not-kept", "held:not-kept"],
            "a stop whose record couldn't be kept has its reply held, as no record \
             says his agents have stopped for it, and so holds no later stop's reply \
             back as said already: {said:?} {journal}"
        );
        // How many lines open so, and how many of them differ.
        let told = |opens: &str| {
            let lines: Vec<&str> = journal
                .lines()
                .filter(|line| line.starts_with(opens))
                .collect();
            (lines.len(), lines.iter().collect::<BTreeSet<_>>().len())
        };
        let heard = |line: &Value| line["heard_at"].as_u64();
        assert!(
            told(UNKEPT) == (3, 3)
                && told(UNREAD) == (unread, unread)
                && stops
                    .iter()
                    .all(|line| heard(line).is_some_and(|at| before <= at && at <= after)),
            "each is written down as a stop heard while this reader ran, and the \
             journal says of each once, by where it was said, that its record couldn't \
             be kept, and that it couldn't be read only where what is there can't be, \
             {unread} times: {before} {after} {said:?} {journal}"
        );
        std::fs::remove_dir_all(&home).expect("the case's home goes");
    }
}

/// Waits for three marks: the first may be a round already under way,
/// so three make at least two rounds more, each trying again what it
/// couldn't keep.
fn rounds_on(home: &Path) {
    for _ in 0..3 {
        until_marked_anew(home, "judged.json");
    }
}

/// How many whole lines of `home`'s journal open as `opens`, and how
/// many of them differ.
fn told(home: &Path, opens: &str) -> (usize, usize) {
    let journal = journal(home);
    let lines: Vec<&str> = whole(&journal)
        .lines()
        .filter(|line| line.starts_with(opens))
        .collect();
    (lines.len(), lines.iter().collect::<BTreeSet<_>>().len())
}

/// Puts a link to `folder` in `stops`' place, in one step, so no
/// round finds nothing there.
fn linked_to(stops: &Path, folder: &Path) {
    let link = stops.with_file_name("stops-next");
    std::os::unix::fs::symlink(folder, &link).expect("a link beside the stops");
    std::fs::rename(&link, stops).expect("the link takes their place");
}

#[test]
fn a_stop_whose_record_couldnt_be_kept_is_tried_each_round_and_answered_once_it_is_kept() {
    let (origin, _) = stand_in();
    let home = home();
    let stops = home.join("state/pineapple/stops");
    a_file(&stops);
    let mut reader = reader(&home, &origin);
    until_decided(&home, 4);
    rounds_on(&home);
    let (barred, said_barred) = (decisions(&home), told(&home, UNKEPT));
    let stop = |line: &&Value| line["verdict"] == "stop";
    let first: Vec<Value> = barred.iter().filter(stop).cloned().collect();
    // Barred another way: a folder in each record's place, which is
    // named for its key, anything but letters, digits and dots a dash.
    let named = stops.with_file_name("named");
    for key in each(&first, "key") {
        std::fs::create_dir_all(named.join(format!("{}.json", key.replace(':', "-"))))
            .expect("a folder in a record's place");
    }
    linked_to(&stops, &named);
    rounds_on(&home);
    let (linked, said_linked) = (decisions(&home), told(&home, UNKEPT));
    // A folder records can be kept in, so the rounds after keep each.
    let open = stops.with_file_name("open");
    std::fs::create_dir(&open).expect("a folder to keep records in");
    linked_to(&stops, &open);
    until_decided(&home, 7);
    rounds_on(&home);
    reader.kill().expect("the reader stops");
    reader.wait().expect("the reader is gone");

    assert!(
        barred.len() == 4
            && linked.len() == 4
            && each(&first, "gate") == ["held:too-old", "held:not-kept", "held:not-kept"]
            && (said_barred, said_linked) == ((3, 3), (6, 6)),
        "rounds on, each stop whose record couldn't be kept is written down the once, \
         no reply to it let through, and the journal says of each once that it \
         couldn't be kept, and once more when why has changed: {barred:?} {linked:?} \
         {said_barred:?} {said_linked:?}"
    );
    let said = decisions(&home);
    let kept = records(&stops);
    let again = &said[4..];
    // The round that opens the folder may keep some and the next the
    // rest, so the lines are held each by its own stop, in no order.
    let late = |line: &Value| {
        let record = kept.iter().find(|stop| stop["id"] == line["key"]);
        let then = first.iter().find(|one| one["key"] == line["key"]);
        record.is_some_and(|stop| stop["heard_at"] == line["heard_at"])
            && then.is_some_and(|one| one["heard_at"].as_u64() < line["heard_at"].as_u64())
    };
    let keys: BTreeSet<&str> = each(again, "key").into_iter().collect();
    let mut gates = each(again, "gate");
    gates.sort_unstable();
    let answered = again
        .iter()
        .find(|line| line["gate"] == "through:first-in-thread")
        .map(|line| line["key"].clone());
    assert!(
        said.len() == 7
            && kept.len() == 3
            && each(again, "verdict") == ["stop"; 3]
            && gates
                == [
                    "held:repeat-in-thread",
                    "held:too-old",
                    "through:first-in-thread"
                ]
            && keys.len() == 3
            && again.iter().all(late)
            && Some(the_one_reply(&home)["key"].clone()) == answered
            && told(&home, UNKEPT) == (6, 6)
            && told(&home, "<5>a stop, in shadow: https://") == (3, 3),
        "once records can be kept there each of the three is kept, none of them kept as \
         judged while it had no record, and written down again, as heard when its \
         record says and not when it first couldn't be kept; the thread is told once \
         his agents have stopped, now that a record says so; rounds on, nothing more \
         is written or said of them: {said:?} {kept:?} {}",
        journal(&home)
    );
    // The stop said a minute ago and the one said after it in its
    // thread, as the daemon's rows count them from these lines.
    let rows = pineapple::tell::rows(
        &pineapple::tell::kept(&home.join("state/pineapple")),
        millis(),
        &pineapple::vocabulary::Words::default(),
    );
    let row = rows.iter().find(|row| row["stop"] == first[1]["key"]);
    assert!(
        row.is_some_and(|row| row["count"] == 2),
        "and its row counts the stop said after it in its thread, first written \
         down before its own record says it was heard: {rows:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_stop_whose_record_in_place_cant_be_read_is_tried_each_round_until_it_reads() {
    let (origin, _) = stand_in();
    let (home, state) = weighed_once(&origin);
    // No reply went out yet, as far as the ledger says, and the stop
    // said a minute ago has a link to itself where its record was
    // kept, which nothing reads through, its record set aside.
    std::fs::remove_file(state.join("replies.jsonl")).expect("the ledger goes");
    let (barred, record, _) = as_said(&state.join("stops")).swap_remove(1);
    let aside = state.join("set-aside.json");
    std::fs::rename(&barred, &aside).expect("the record set aside");
    std::os::unix::fs::symlink(&barred, &barred).expect("a link to itself in its place");
    let mut reader = reader(&home, &origin);
    until_decided(&home, 8);
    rounds_on(&home);
    let unread = decisions(&home);
    // Back in one step, as it was kept: the next round finds it so.
    std::fs::rename(&aside, &barred).expect("the record back in its place");
    until_decided(&home, 9);
    rounds_on(&home);
    reader.kill().expect("the reader stops");
    reader.wait().expect("the reader is gone");

    let said = decisions(&home);
    let stops: Vec<&Value> = unread[4..]
        .iter()
        .filter(|line| line["verdict"] == "stop")
        .collect();
    assert!(
        unread.len() == 8
            && stops.len() == 3
            && stops[1]["key"] == record["id"]
            && stops[1]["gate"] == "held:not-kept"
            && stops[2]["gate"] == "through:first-in-thread",
        "rounds on, the stop whose record can't be read where it is has been written \
         down the once, its reply held, and the one said after it answered: {unread:?}"
    );
    let found = &said[8];
    assert!(
        said.len() == 9
            && found["key"] == record["id"]
            && found["heard_at"] == record["heard_at"]
            && found["gate"] == "held:repeat-in-thread"
            && the_one_reply(&home)["key"] == stops[2]["key"]
            && told(&home, UNKEPT) == (1, 1)
            && told(&home, UNREAD) == (1, 1),
        "it wasn't kept as judged while its record couldn't be read: the round that \
         reads it finds it kept and writes it down again, as heard when its record \
         says, with no second reply to its thread; rounds on, nothing more is \
         written of it, and the journal said once that it couldn't be kept and once \
         that it couldn't be read: {said:?} {}",
        journal(&home)
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// What Slack would answer when someone other than Joel asks him, by
/// his tag, to resume, a minute ago in the thread about example/shop#12.
fn another_asks_him_to_resume(line: &str, now: u64) -> Value {
    let ts = format!("{}.000500", now - 60);
    let ask = json!({
        "channel": {"id": "C0ONE00001"}, "ts": ts, "user": "U0OTHER001",
        "text": format!("<@{JOEL}> pineapple resume"),
        "permalink": format!(
            "https://example.slack.com/archives/C0ONE00001/p{}\
             ?thread_ts=1700000000.000001&cid=C0ONE00001",
            ts.replace('.', "")
        ),
    });
    if line.contains("/api/search.messages") {
        json!({"ok": true, "messages": {"matches": [ask]}})
    } else {
        answer(line, now)
    }
}

/// What Slack would answer when the one stop it finds, said a minute
/// ago, comes with no permalink.
fn a_stop_slack_gives_no_link_for(line: &str, now: u64) -> Value {
    if line.contains("/api/search.messages") {
        let [_, mut stop, _] = stops_of_a_round(now);
        stop["permalink"] = Value::Null;
        json!({"ok": true, "messages": {"matches": [stop]}})
    } else {
        answer(line, now)
    }
}

#[test]
fn a_stop_slack_gives_no_link_for_is_named_by_its_key_whether_its_record_is_kept_or_cant_be() {
    let (origin, _) = answering(a_stop_slack_gives_no_link_for);
    for barred in [true, false] {
        let home = home();
        if barred {
            a_file(&home.join("state/pineapple/stops"));
        }
        let mut reader = reader(&home, &origin);
        until_decided(&home, 1);
        if !barred {
            until("no reply to the stop was kept", || {
                holds_a_line(&home.join("state/pineapple/replies.jsonl"))
            });
        }
        reader.kill().expect("the reader stops");
        reader.wait().expect("the reader is gone");

        let said = decisions(&home);
        let journal = journal(&home);
        let key = said[0]["key"].as_str().expect("the decision's key");
        // How many lines open so and then name the key, a failure's
        // reason after it where the line gives one.
        let told = |opens: &str| {
            journal
                .lines()
                .filter_map(|line| line.strip_prefix(opens)?.strip_prefix(key))
                .filter(|rest| rest.is_empty() || rest.starts_with(": "))
                .count()
        };
        let lines = if barred {
            [
                told(UNKEPT.trim_end_matches("https://")),
                told(UNREAD.trim_end_matches("https://")),
            ]
        } else {
            [
                told("<5>a stop, in shadow: "),
                told("<5>a reply, in shadow: "),
            ]
        };
        assert!(
            key.starts_with("slack:C0ONE00001:")
                && lines == [1, 1]
                && (each(&said, "gate") == ["held:not-kept"]) == barred,
            "a stop Slack says no link for is named by the key its decision is written \
             under, in the lines for a record that can't be kept or read where it is \
             barred ({barred}), and in those for a stop kept and its reply where it \
             isn't, so each can still be told from the journal: {said:?} {journal}"
        );
        std::fs::remove_dir_all(&home).expect("the case's home goes");
    }
}

#[test]
fn an_ask_of_joel_to_resume_keeps_no_record_and_has_its_reply_let_through_all_the_same() {
    let (origin, _) = answering(another_asks_him_to_resume);
    let home = home();
    let mut reader = reader(&home, &origin);
    until_decided(&home, 1);
    until("no reply to the ask was kept", || {
        holds_a_line(&home.join("state/pineapple/replies.jsonl"))
    });
    reader.kill().expect("the reader stops");
    reader.wait().expect("the reader is gone");

    let said = decisions(&home);
    let reply = the_one_reply(&home);
    assert!(
        each(&said, "verdict") == ["resume-asked"]
            && each(&said, "gate") == ["through:first-in-thread"]
            && reply["reply"] == "joel-asked"
            && reply["key"] == said[0]["key"]
            && !home.join("state/pineapple/stops").exists(),
        "an ask to resume says no stop, so it has no record to read and none is \
         kept, and its reply isn't held for want of one: the reply that would tell \
         the thread Joel was asked is let through: {said:?} {reply}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_stop_whose_record_in_place_cant_be_read_has_its_reply_held_and_is_said() {
    let (origin, _) = stand_in();
    let (home, state) = weighed_once(&origin);
    // No reply went out yet, as far as the ledger says, and the stop
    // said a minute ago has a folder where its record was kept.
    std::fs::remove_file(state.join("replies.jsonl")).expect("the ledger goes");
    let (barred, record, _) = as_said(&state.join("stops")).swap_remove(1);
    std::fs::remove_file(&barred).expect("the record goes");
    std::fs::create_dir(&barred).expect("a folder in the record's place");
    let stops = records(&state.join("stops"));
    let before = millis();
    let again = weighed_again(&home, &origin);

    assert_eq!(
        each(&again, "gate"),
        ["held:too-old", "held:not-kept", "through:first-in-thread"],
        "the stop whose record can't be read has its reply held, as it may have \
         been resumed, and the one said after it in its thread, its record read, is \
         answered as the first there: {again:?}"
    );
    let journal = journal(&home);
    let unread: Vec<&str> = journal
        .lines()
        .filter(|line| line.starts_with(UNREAD))
        .collect();
    let link = record["where"].as_str().expect("where the stop was said");
    assert!(
        unread.len() == 1
            && unread[0].contains(link)
            && again[1]["heard_at"].as_u64().is_some_and(|at| at >= before)
            && stops
                .iter()
                .any(|stop| stop["id"] == again[2]["key"]
                    && stop["heard_at"] == again[2]["heard_at"]),
        "it is written down as heard when it was weighed again, the journal saying \
         once, of it alone, that its record couldn't be read; the one after it is \
         heard as its own record says: {before} {link} {unread:?} {again:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// Each stop's record in `stops`: where it is kept, what it says and
/// the second it was said in, in the order they were said.
pub(super) fn as_said(stops: &Path) -> Vec<(PathBuf, Value, u64)> {
    let said = |record: &Value| -> Option<u64> {
        record["said_at"].as_str()?.split('.').next()?.parse().ok()
    };
    let mut kept: Vec<(PathBuf, Value, u64)> = std::fs::read_dir(stops)
        .expect("the stops' folder lists")
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let record: Value = serde_json::from_str(&text).ok()?;
            let at = said(&record)?;
            Some((path, record, at))
        })
        .collect();
    kept.sort_by_key(|(_, _, at)| *at);
    kept
}

/// Rewrites the record in `stops` of the stop said `nth`, the first
/// being none before it, as heard when `heard` says of the second it
/// was said in, in milliseconds, as a reader running then would have
/// kept it, and answers its id.
fn heard_then(stops: &Path, nth: usize, heard: impl Fn(u64) -> u64) -> String {
    let (path, mut record, at) = as_said(stops).swap_remove(nth);
    record["heard_at"] = heard(at).into();
    std::fs::write(&path, record.to_string()).expect("the record as heard then");
    record["id"].as_str().expect("a stop's id").to_owned()
}
