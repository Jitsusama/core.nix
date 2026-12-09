//! pineapple-github hearing a stop whose record it can't keep: the stop
//! stays unjudged and its thread owed, so it's read and judged again,
//! by a reader started again too, until the record is kept; and one
//! never kept is let go as a stop that may not stand, in a row of its
//! own, never as a thread nobody read.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use pineapple::github::stamp;
use serde_json::{Value, json};

use super::{LOGIN, MARK, answer_with, comment, github_reader, journal, only_stop, read_lately};
use crate::{Answered, Running, answering_whole, decisions, each, home, until};

/// What the journal says of a stop whose record couldn't be kept, naming
/// where it was said.
const UNKEPT: &str =
    "<3>couldn't keep a stop's record: https://code.example.com/example/shop/pull/12#c1: ";

/// The key of the stop a colleague said on example/shop#12.
const STOP: &str = "github:example/shop#12:comment:1";

/// Seconds since 1970.
fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}

/// A stand-in whose notifications list example/shop#12 the first
/// `listed` times they're asked and never after, as GitHub lists a
/// thread again only once it changes. On it are a colleague's stop said
/// at `at`, the same quoted ten seconds on, and a review asking Joel to
/// stop without the phrase. Its issue example/shop#7 reads, and nothing
/// is said there.
fn stand_in(listed: usize, at: u64) -> (String, Arc<Mutex<Vec<String>>>) {
    let asks = AtomicUsize::new(0);
    answering_whole(move |line, now| {
        if line.contains(" /notifications?") && asks.fetch_add(1, Ordering::SeqCst) >= listed {
            return Answered::ok(json!([]));
        }
        if line.contains(" /repos/example/shop/issues/7 ") {
            return Answered::ok(json!({"title": "Tidy the cart", "body": "",
                "html_url": "https://code.example.com/example/shop/issues/7",
                "user": {"login": "colleague", "type": "User"},
                "author_association": "MEMBER", "created_at": stamp(now - 3600)}));
        }
        let stop = format!("@{LOGIN} pineapple override");
        let said = [
            comment(1, "colleague", &stop, now, now - at),
            comment(
                2,
                "colleague",
                &format!("> {stop}\n\nsaw this"),
                now,
                now - at - 10,
            ),
        ];
        Answered::ok(answer_with(line, now, &said))
    })
}

/// Keeps any stop's record from being kept in `home`, by a file where
/// the stops' folder would be.
fn bar_stops(home: &Path) {
    let state = home.join("state/pineapple");
    std::fs::create_dir_all(&state).expect("the state folder");
    std::fs::write(state.join("stops"), "").expect("a file where the stops' folder would be");
}

/// The journal's whole lines so far: one still being written when a
/// reader is read, or was stopped, is none yet.
fn lines(home: &Path) -> Vec<String> {
    let said = journal(home);
    let whole = said.rfind('\n').map_or("", |end| &said[..end]);
    whole.lines().map(str::to_owned).collect()
}

/// How often the journal has said the stop's record couldn't be kept.
fn tried(home: &Path) -> usize {
    let said = lines(home);
    said.iter().filter(|line| line.starts_with(UNKEPT)).count()
}

/// What the reader's mark holds, or nothing while it can't be read.
fn mark(home: &Path) -> Value {
    std::fs::read_to_string(home.join("state/pineapple").join(MARK))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Whether the mark says `key` was judged.
fn judged(home: &Path, key: &str) -> bool {
    mark(home)["keys"]
        .as_array()
        .is_some_and(|keys| keys.iter().any(|kept| kept == key))
}

/// Stops the reader.
fn stopped(mut reading: Running) {
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
}

/// How often the stand-in was asked for the comments of example/shop#12.
fn reads(asked: &Mutex<Vec<String>>) -> usize {
    let asked = asked.lock().expect("what was asked");
    let comments = " /repos/example/shop/issues/12/comments?";
    asked.iter().filter(|line| line.contains(comments)).count()
}

#[test]
fn github_a_stop_whose_record_couldnt_be_kept_is_judged_again_until_it_is() {
    let (origin, asked) = stand_in(1, seconds() - 90);
    let home = home();
    bar_stops(&home);
    let first = github_reader(&home, &origin, &[]);
    // Tried twice, so once in a round nothing listed its thread in.
    until("the stop was never tried again", || tried(&home) >= 2);
    until("its thread was never owed", || {
        mark(&home)["owed"][0]["number"] == 12
    });
    stopped(first);
    let kept = mark(&home);
    assert!(
        !judged(&home, STOP) && judged(&home, "github:example/shop#12:comment:2"),
        "the stop stays unjudged, and what else was said there is judged: {kept}"
    );
    assert!(
        kept["owed"][0]["tries"].as_u64() >= Some(1) && kept.get("read_at").is_none(),
        "its thread is owed as one that failed, so GitHub isn't said to be read whole: {kept}"
    );

    // Started again, it reads what it owes, though nothing lists it.
    let (before, read) = (tried(&home), reads(&asked));
    let again = github_reader(&home, &origin, &[]);
    until("a reader started again never tried the stop", || {
        tried(&home) > before
    });
    assert!(reads(&asked) > read, "by reading its thread again");
    std::fs::remove_file(home.join("state/pineapple/stops")).expect("the stops' folder freed");
    until("the stop was never kept", || only_stop(&home).is_ok());
    until("its thread stayed owed", || {
        mark(&home).get("owed").is_none() && judged(&home, STOP)
    });
    stopped(again);
    let ended = "<5>github:example/shop#12 is owed no more: read again, nothing said there \
                 is a stop left unkept";
    let said = lines(&home);
    assert_eq!(
        said.iter().filter(|line| *line == ended).count(),
        1,
        "the journal says, once, that its thread is owed no more: {said:?}"
    );

    let record: Value = serde_json::from_str(&only_stop(&home).expect("the stop's record"))
        .expect("the record is JSON");
    assert_eq!(
        (&record["shadow"], &record["said_by"]),
        (&json!(true), &json!("colleague")),
        "the stop stands, in shadow, as its sayer's: {record}"
    );
    let said = decisions(&home);
    let verdicts = each(&said, "verdict");
    assert_eq!(
        verdicts[..3],
        ["stop", "waved:quoted", "stop-asked"],
        "the first round judges all three, oldest first"
    );
    assert!(
        verdicts.len() >= 6 && verdicts[3..].iter().all(|verdict| *verdict == "stop"),
        "each try writes the stop down again, and nothing else twice: {verdicts:?}"
    );
    let journal = lines(&home);
    let stood = "<5>a stop, in shadow: https://code.example.com/example/shop/pull/12#c1";
    assert_eq!(
        journal.iter().filter(|line| *line == stood).count(),
        1,
        "the journal says the stop once, when it stands: {journal:?}"
    );
    assert!(
        !journal
            .iter()
            .any(|line| line.contains("so the rest is read again later"))
            && !home.join("state/pineapple/missed-github.json").exists(),
        "its thread was read, so nothing is said unread, and Joel is told nothing: {journal:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// A home last read half a minute ago, and when, that can keep no stop
/// and owes example/shop#12 from a minute before then, a try from let
/// go; and a stand-in no notification of which lists it, with a stop
/// said there since: a try from `tries` in all. It owes example/shop#7
/// too, never yet tried, so that is read first and the stop's thread
/// isn't the first a round lists.
fn a_try_from(tries: u32) -> (std::path::PathBuf, u64, String, Arc<Mutex<Vec<String>>>) {
    let (home, last) = read_lately();
    let (origin, asked) = stand_in(0, last - 20);
    bar_stops(&home);
    let owed = json!({"repo": "example/shop", "number": 12, "pull": true,
        "from": last - 60, "read_from": last - 60, "at": last - 3 * 60 * 60,
        "tries": tries - 1, "skip": 0});
    let first = json!({"repo": "example/shop", "number": 7, "pull": false,
        "from": last - 60, "read_from": last - 60, "at": last - 60, "tries": 0, "skip": 0});
    let seeded = json!({"since": last, "keys": [], "owed": [owed, first]});
    std::fs::write(home.join("state/pineapple").join(MARK), seeded.to_string()).expect("the mark");
    (home, last, origin, asked)
}

#[test]
fn github_a_stop_never_kept_whose_row_cant_be_written_is_owed_still_and_says_so() {
    // The try at which a thread that only went unread is let go untold.
    let (home, _, origin, _) = a_try_from(24);
    std::fs::write(home.join("state/mission"), "").expect("a file where the rows' folder is");
    let reading = github_reader(&home, &origin, &["--live"]);
    // Held as it was when its try was seen, a round or so on at most.
    let mut kept = Value::Null;
    until("its try was never made", || {
        kept = mark(&home);
        kept["owed"][0]["tries"] == 24
    });
    stopped(reading);

    let (owed, said) = (&kept["owed"], lines(&home));
    assert!(
        owed.as_array().is_some_and(|owed| owed.len() == 1)
            && owed[0]["number"] == 12
            && owed[0]["unkept"] == true
            && owed[0]["skip"].as_u64().is_some_and(|skip| skip <= 31),
        "not let go untold, at the try one that only went unread is: the stop's \
         thread alone is owed still, as one whose stop couldn't be kept: {kept}"
    );
    let still = "<4>github:example/shop#12 is owed still, as a stop said there couldn't be \
                 kept and Joel's row saying so isn't written, until its record is kept or \
                 the row is";
    assert!(
        said.iter().any(|line| line == still),
        "the journal says why it's owed still, as a stop that couldn't be kept: {said:?}"
    );
    assert!(
        said.iter().any(|line| {
            line.starts_with("<3>couldn't write Joel's row in ")
                && line.contains(": The safe word heard a stop said on example/shop#12 ")
        }),
        "and what the row would have told him: {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn github_a_stop_never_kept_is_let_go_live_as_one_that_may_not_stand() {
    let (home, last, origin, asked) = a_try_from(12);
    let reading = github_reader(&home, &origin, &["--live"]);
    let gone = format!(
        "<3>a stop said on github:example/shop#12 couldn't be kept in 12 tries since {}, each \
         failing to read it or to keep its record, so it may not stand: look there for a stop",
        stamp(last - 3 * 60 * 60)
    );
    until("the stop was never let go", || lines(&home).contains(&gone));
    // Rounds on, nothing reads its thread again.
    let whole = || mark(&home)["read_at"].as_u64();
    until("it was never read whole again", || whole().is_some());
    let first = whole();
    until("no round came after", || whole() > first);
    stopped(reading);

    let waiting = home.join("state/mission/waiting/pineapple-github-missed.json");
    let rows: Value = std::fs::read_to_string(&waiting)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let row = &rows["items"][0];
    let (id, why) = (
        row["id"].as_str().unwrap_or_default(),
        row["why"].as_str().unwrap_or_default(),
    );
    assert!(
        id.starts_with("pineapple-github-missed-unkept-")
            && id.contains(&format!("-{}-", (last - 60) * 1000)),
        "a row of the stop's own kind, from where its thread was judged: {rows}"
    );
    assert_eq!(
        (rows["items"].as_array().map(Vec::len), &row["title"]),
        (
            Some(1),
            &json!("The Safe Word Couldn't Keep a Stop on GitHub")
        ),
        "one row, saying what it couldn't do: {rows}"
    );
    assert!(
        why.starts_with("The safe word heard a stop said on example/shop#12 ")
            && why.ends_with("however often it tried, so that stop may not stand")
            && !why.contains("never read"),
        "it says the stop was heard and may not stand, not that anything went unread: {rows}"
    );
    assert_eq!(
        row["steps"][0],
        json!(format!(
            "Read {origin}/example/shop/pull/12 for the stop said then"
        )),
        "it carries the thread's link, so Joel reads the stop himself: {rows}"
    );
    let kept = mark(&home);
    assert!(
        kept.get("owed").is_none() && !judged(&home, STOP),
        "its thread is owed no longer, its stop never judged as done: {kept}"
    );
    assert_eq!(
        (tried(&home), reads(&asked)),
        (1, 1),
        "tried the once more, at its last try, and never read again"
    );
    let said = lines(&home);
    assert!(
        !said.iter().any(|line| line.contains(" is owed no more")),
        "nothing is said owed no more: not the thread let go, told of in its row, nor \
         the one beside it that only went unread and was then read: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.starts_with("<5>a stop")),
        "and no stop is said to stand: {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn github_a_stop_whose_record_is_kept_already_is_judged_and_its_thread_never_owed() {
    let said_at = seconds() - 90;
    let (origin, _) = stand_in(usize::MAX, said_at);
    let home = home();
    let first = github_reader(&home, &origin, &[]);
    until("the stop was never kept", || {
        only_stop(&home).is_ok() && judged(&home, STOP)
    });
    stopped(first);
    // As a reader stopped once it kept the stop, before it marked it.
    let unmarked = json!({"since": said_at - 10, "keys": []});
    std::fs::write(
        home.join("state/pineapple").join(MARK),
        unmarked.to_string(),
    )
    .expect("the mark");
    let again = github_reader(&home, &origin, &[]);
    until("the stop was never judged again", || judged(&home, STOP));
    stopped(again);

    let (kept, said) = (mark(&home), lines(&home));
    let stood = |line: &&String| line.starts_with("<5>a stop, in shadow: ");
    assert!(
        kept.get("owed").is_none() && tried(&home) == 0 && said.iter().filter(stood).count() == 1,
        "a stop whose record is there already is judged as done, its thread owed \
         nothing, and it's said to stand the once: {kept} {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
