//! What the Slack reader does with how far it had read when that can't
//! be trusted: a mark it can't read, one a clock set back has left later
//! than now, and one whose judged keys are spoiled. Each is said once,
//! and a stop said now is still heard. And a round weighed again, its
//! mark never kept, writes each stop down as heard when its record says,
//! and a stop whose record can't be read is followed as one standing.

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::live::records;
use super::{decisions, each, home, journal, reader, stand_in, until_decided, until_marked_anew};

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

#[test]
fn a_stop_weighed_again_is_written_down_as_heard_when_its_record_in_place_says() {
    let (origin, _) = stand_in();
    let home = home();
    let mark = home.join("state/pineapple/judged.json");
    let unjudged = std::fs::read(&mark).expect("the mark a home starts with");
    let mut first = reader(&home, &origin);
    until_decided(&home, 4);
    first.kill().expect("the reader stops");
    first.wait().expect("the reader is gone");
    // As a reader stopped before its round was kept as judged leaves it.
    std::fs::write(&mark, unjudged).expect("the mark as it was");
    let old = heard_as_said(&home.join("state/pineapple/stops"));
    let stops = records(&home.join("state/pineapple/stops"));
    let mut again = reader(&home, &origin);
    until_decided(&home, 8);
    again.kill().expect("the reader stops");
    again.wait().expect("the reader is gone");

    let said = decisions(&home);
    let as_kept = |line: &serde_json::Value| {
        stops
            .iter()
            .any(|stop| stop["id"] == line["key"] && stop["heard_at"] == line["heard_at"])
    };
    let weighed_again = said[4..].iter().filter(|line| line["verdict"] == "stop");
    assert!(
        stops.len() == 3
            && weighed_again.clone().count() == 3
            && weighed_again.clone().all(as_kept),
        "each stop weighed again, its record left as the reader before kept it, is \
         written down as heard when that record says, not when it was weighed again: \
         the stops heard since one in its thread are counted from those times, and a \
         stop said before it isn't one: {stops:?} {said:?}"
    );
    let aged: Vec<_> = weighed_again
        .filter(|line| line["key"] == old.as_str())
        .map(|line| &line["gate"])
        .collect();
    assert_eq!(
        aged,
        ["held:too-old"],
        "the stop said an hour ago, its record saying it was heard five seconds \
         after, is as old as the reader's clock says when it is weighed again, not \
         as its record does, so its thread is told nothing that late: {said:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

#[test]
fn a_stop_whose_record_cant_be_read_is_followed_as_one_standing_and_said_so() {
    let (origin, _) = stand_in();
    let home = home();
    // A file where the stops' folder goes: no record is kept in it, and
    // none is read out of it.
    std::fs::write(home.join("state/pineapple/stops"), "").expect("a file in the folder's place");
    let mut reader = reader(&home, &origin);
    until_decided(&home, 4);
    reader.kill().expect("the reader stops");
    reader.wait().expect("the reader is gone");

    let said = decisions(&home);
    let journal = journal(&home);
    let stops: Vec<_> = said
        .iter()
        .filter(|line| line["verdict"] == "stop")
        .collect();
    let unread = journal.matches("couldn't read a stop's record").count();
    assert!(
        stops.len() == 3
            && unread == 3
            && stops.iter().all(|line| {
                line["heard_at"].as_u64().is_some_and(|at| at > 0)
                    && line["gate"] != "held:resumed-since"
            }),
        "each stop whose record the reader can't read is written down as a stop \
         heard as it was weighed, its reply never held as one resumed, and the \
         journal says once for each that its record couldn't be read: {unread} \
         {said:?} {journal}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// Rewrites the record in `stops` of the stop said first as heard five
/// seconds after it was said, as a reader that was running then would
/// have kept it, and answers its id.
fn heard_as_said(stops: &std::path::Path) -> String {
    let said = |record: &serde_json::Value| -> Option<u64> {
        record["said_at"].as_str()?.split('.').next()?.parse().ok()
    };
    let (path, mut record, at) = std::fs::read_dir(stops)
        .expect("the stops' folder lists")
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let record: serde_json::Value = serde_json::from_str(&text).ok()?;
            let at = said(&record)?;
            Some((path, record, at))
        })
        .min_by_key(|(_, _, at)| *at)
        .expect("a stop's record is kept");
    record["heard_at"] = ((at + 5) * 1000).into();
    std::fs::write(&path, record.to_string()).expect("the record as heard then");
    record["id"].as_str().expect("a stop's id").to_owned()
}
