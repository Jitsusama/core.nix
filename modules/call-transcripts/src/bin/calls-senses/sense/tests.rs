//! What cells sense of the calls, held to each thing a unit says.

use serde_json::{Value, json};

use super::*;

/// A minute, in milliseconds.
const MINUTE: u64 = 60_000;

/// Noon on Wed 16 Dec 2026, in milliseconds, and as its stamp.
const NOON: u64 = 1_797_422_400_000;
const NOON_STAMP: &str = "1797422400.000";

/// A call started `start` minutes after noon that went on `long`
/// minutes and was written down, not summed up, with nobody the book
/// names.
fn call(start: u64, long: u64) -> Call {
    Call {
        started: NOON + start * MINUTE,
        ended: Some(NOON + (start + long) * MINUTE),
        recording: false,
        written: true,
        summed: false,
        sort: Sort::Other,
    }
}

/// The units named, of the calls called `desk`.
fn units(tails: &[&str]) -> Vec<String> {
    tails
        .iter()
        .map(|tail| format!("calls/desk/{tail}"))
        .collect()
}

/// The fields the one line says.
fn fields(lines: &[Value]) -> Value {
    let [line] = lines else {
        panic!("one line is said, not {lines:?}");
    };
    line["fields"].clone()
}

#[test]
fn a_unit_names_the_calls_or_one_call_of_the_machines_word_alone() {
    assert_eq!(wanted("calls/desk", "desk"), Some(Wanted::Calls));
    assert_eq!(wanted("calls/desk/calls", "desk"), Some(Wanted::Calls));
    assert_eq!(
        wanted("calls/desk/calls/1797422400.000", "desk"),
        Some(Wanted::Call(NOON))
    );
    for other in [
        "calls/desks/calls",
        "calls/des/calls",
        "calls/desk/",
        "calls/desk/rings",
        "calls/desk/calls/",
        "calls/desk/calls/1797422400",
        "calls/desk/calls/1797422400.0",
        "calls/desk/calls/01797422400.000",
        "calls/desk/calls/1797422400.000/more",
        "calls/desk/calls/-1.000",
        "calls/desk/calls/99999999999999999999999999.000",
        "calendar/desk/calls",
        "callsdesk",
    ] {
        assert_eq!(wanted(other, "desk"), None, "{other}");
    }
}

#[test]
fn a_call_goes_by_the_moment_it_started_and_back() {
    assert_eq!(stamp(NOON), NOON_STAMP);
    assert_eq!(stamp(1_007), "1.007");
    assert_eq!(stamp(0), "0.000");
    for at in [0, 7, 999, 1_000, NOON, NOON + 1, u64::from(u32::MAX)] {
        assert_eq!(started(&stamp(at)), Some(at), "{at}");
    }
}

#[test]
fn a_time_is_said_to_the_second_in_utc() {
    assert_eq!(time(0).as_deref(), Some("1970-01-01T00:00:00Z"));
    assert_eq!(time(NOON).as_deref(), Some("2026-12-16T12:00:00Z"));
    assert_eq!(time(NOON + 999).as_deref(), Some("2026-12-16T12:00:00Z"));
    assert_eq!(
        time(951_782_399_000).as_deref(),
        Some("2000-02-28T23:59:59Z")
    );
    assert_eq!(
        time(951_782_400_000).as_deref(),
        Some("2000-02-29T00:00:00Z")
    );
    assert_eq!(
        time(1_709_251_199_000).as_deref(),
        Some("2024-02-29T23:59:59Z")
    );
    assert_eq!(
        time(4_107_542_399_000).as_deref(),
        Some("2100-02-28T23:59:59Z")
    );
    assert_eq!(
        time(4_107_542_400_000).as_deref(),
        Some("2100-03-01T00:00:00Z")
    );
    assert_eq!(
        time(253_402_300_799_000).as_deref(),
        Some("9999-12-31T23:59:59Z")
    );
    assert_eq!(time(253_402_300_800_000), None, "past what a time holds");
}

#[test]
fn a_call_is_read_from_the_daemons_record_without_its_words() {
    let record = json!({
        "key": "call:abc", "kind": "call", "title": "Planted Title",
        "started": NOON, "ended": NOON + MINUTE, "event": "abc",
        "person": "someone@work.example", "folder": "/calls/planted",
        "transcript": "/calls/planted/transcript.md", "opening": "planted words",
        "summary": "planted summary", "transcribing": false, "recording": false,
    });
    let read = Call::read(&record).expect("a call");
    assert_eq!(
        read,
        Call {
            started: NOON,
            ended: Some(NOON + MINUTE),
            recording: false,
            written: true,
            summed: true,
            sort: Sort::Meet,
        }
    );
    let said = format!(
        "{:?} {}",
        read,
        lines(&[read], &units(&["calls"]), "desk")[0]
    );
    assert!(
        !said.contains("lanted") && !said.contains("someone@"),
        "{said}"
    );

    let other = json!({"key": "ring:1", "kind": "ring", "started": NOON});
    assert_eq!(Call::read(&other), None, "a record of another kind");
    let unstarted = json!({"key": "call:x", "kind": "call", "ended": NOON});
    assert_eq!(Call::read(&unstarted), None, "a call that says no start");
}

#[test]
fn a_call_is_sorted_by_whether_it_names_a_meeting_or_a_person_never_which() {
    let sort = |event: Value, person: Value| {
        let record = json!({
            "kind": "call", "started": NOON, "ended": NOON + MINUTE,
            "event": event, "person": person, "transcript": "/calls/planted/t.md",
        });
        let read = Call::read(&record).expect("a call");
        let whole = fields(&lines(&[read], &units(&["calls"]), "desk"));
        let one = fields(&lines(
            &[read],
            &units(&[&format!("calls/{NOON_STAMP}")]),
            "desk",
        ));
        assert_eq!(whole["sort"], one["sort"], "the calls and the call agree");
        whole["sort"].clone()
    };
    let planted = json!("someone@planted.example");

    assert_eq!(sort(json!("plantedevent"), Value::Null), "meet");
    assert_eq!(
        sort(json!("plantedevent"), planted.clone()),
        "meet",
        "a meeting's first, as the book keys it"
    );
    assert_eq!(sort(Value::Null, planted), "tuple");
    assert_eq!(sort(Value::Null, Value::Null), "other");
    assert_eq!(
        sort(json!(""), json!("")),
        "other",
        "an empty name names none"
    );
}

#[test]
fn a_transcript_stands_once_written_whole_and_a_summary_once_it_says_something() {
    let record = |transcript: Value, transcribing: bool, summary: Value| {
        Call::read(&json!({
            "kind": "call", "started": NOON, "ended": NOON + MINUTE,
            "transcript": transcript, "transcribing": transcribing, "summary": summary,
        }))
        .expect("a call")
    };
    let path = json!("/calls/one/transcript.md");
    let written = |call: Call| (call.written, call.summed);
    assert_eq!(
        written(record(Value::Null, false, Value::Null)),
        (false, false),
        "no transcript named"
    );
    assert_eq!(
        written(record(path.clone(), true, Value::Null)),
        (false, false),
        "a transcript still being written"
    );
    assert_eq!(
        written(record(path.clone(), false, Value::Null)),
        (true, false),
        "a transcript that stands, with no summary"
    );
    assert_eq!(
        written(record(path.clone(), false, json!("  "))),
        (true, false),
        "a summary of nothing but space"
    );
    assert_eq!(
        written(record(path, false, json!("- a quote"))),
        (true, true),
        "a summary that says something"
    );
}

#[test]
fn a_call_says_its_times_and_how_it_stands() {
    let said = |call: Call| {
        fields(&lines(
            &[call],
            &units(&[&format!("calls/{NOON_STAMP}")]),
            "desk",
        ))
    };
    let ended = "2026-12-16T12:30:00Z";

    let mut on = call(0, 30);
    on.ended = None;
    on.written = false;
    assert_eq!(
        said(on),
        json!({"state": "on", "sort": "other", "starts": "2026-12-16T12:00:00Z"})
    );
    let mut recording = call(0, 30);
    recording.recording = true;
    assert_eq!(said(recording)["state"], "on", "a call taken up again");

    let mut writing = call(0, 30);
    writing.written = false;
    assert_eq!(
        said(writing),
        json!({
            "state": "writing", "sort": "other",
            "starts": "2026-12-16T12:00:00Z", "ends": ended,
        })
    );
    assert_eq!(said(call(0, 30))["state"], "written");
    let mut summed = call(0, 30);
    summed.summed = true;
    assert_eq!(said(summed)["state"], "summed");
}

#[test]
fn a_call_the_book_doesnt_hold_is_gone() {
    let said = lines(
        &[call(5, 1)],
        &units(&[&format!("calls/{NOON_STAMP}")]),
        "desk",
    );
    assert_eq!(said[0]["unit"], format!("calls/desk/calls/{NOON_STAMP}"));
    assert_eq!(fields(&said), json!({"state": "gone"}));
}

#[test]
fn the_calls_say_what_is_on_and_the_last_written_down_and_summed_up() {
    let whole = |calls: &[Call]| fields(&lines(calls, &units(&["calls"]), "desk"));
    assert_eq!(whole(&[]), json!({"underway": 0}), "no call yet");

    let mut on = call(60, 0);
    on.ended = None;
    on.written = false;
    let mut writing = call(50, 5);
    writing.written = false;
    let mut summed = call(10, 5);
    summed.summed = true;
    let mut taken_up = call(0, 100);
    taken_up.recording = true;
    let calls = [call(20, 20), on, writing, summed, call(30, 5), taken_up];
    assert_eq!(
        whole(&calls),
        json!({
            "underway": 2,
            "latest": stamp(NOON + 20 * MINUTE),
            "sort": "other",
            "ended": "2026-12-16T12:40:00Z",
            "summed": stamp(NOON + 10 * MINUTE),
        }),
        "the call that ended last of those written is the one from 12:20, \
         not the one begun after it, nor the one still on"
    );
}

#[test]
fn each_unit_is_said_once_in_the_order_first_wanted_and_anothers_never() {
    let wanted = [
        format!("calls/desk/calls/{NOON_STAMP}"),
        "calls/desk".to_owned(),
        "calls/other/calls".to_owned(),
        "calls/desk/calls".to_owned(),
        format!("calls/desk/calls/{NOON_STAMP}"),
        "calls/desk/rings".to_owned(),
    ];
    let said = lines(&[call(0, 1)], &wanted, "desk");
    let named: Vec<&str> = said
        .iter()
        .filter_map(|line| line["unit"].as_str())
        .collect();
    assert_eq!(
        named,
        [
            &format!("calls/desk/calls/{NOON_STAMP}"),
            "calls/desk/calls"
        ]
    );
}
