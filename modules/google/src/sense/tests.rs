//! What cells sense of the calendar, held to each thing a unit says.

use serde_json::{Value, json};

use super::*;

/// An hour, in milliseconds.
const HOUR: i64 = 3_600_000;

/// Noon on Wed 16 Dec 2026, in milliseconds, and as a field says it.
const NOON: i64 = 1_797_422_400_000;
const NOON_SAID: &str = "2026-12-16T12:00:00Z";

/// A meeting from `start` to `end`, both hours after noon, with one
/// other on it, answered yes.
fn meeting(id: &str, start: i64, end: i64) -> Event {
    Event {
        id: id.to_owned(),
        start: NOON + start * HOUR,
        end: NOON + end * HOUR,
        all_day: false,
        answer: Some(Answer::Yes),
        guests: 1,
    }
}

/// The units named, of the calendar called `work`.
fn units(tails: &[&str]) -> Vec<String> {
    tails
        .iter()
        .map(|tail| format!("calendar/work/{tail}"))
        .collect()
}

/// The lines of `units` at noon, heard then, with `marks` kept.
fn read(events: &[Event], tails: &[&str], marks: &mut Marks) -> Vec<Value> {
    lines(events, &units(tails), "work", NOON, NOON, marks)
}

/// The fields the one line says.
fn fields(lines: &[Value]) -> Value {
    assert_eq!(lines.len(), 1, "one line is said: {lines:?}");
    lines[0]["fields"].clone()
}

#[test]
fn a_unit_names_the_calendar_or_one_meeting_of_the_machines_word_alone() {
    assert_eq!(wanted("calendar/work", "work"), Some(Wanted::Calendar));
    assert_eq!(
        wanted("calendar/work/events", "work"),
        Some(Wanted::Calendar)
    );
    assert_eq!(
        wanted("calendar/work/events/ABC123", "work"),
        Some(Wanted::Event("ABC123".to_owned()))
    );
    assert_eq!(
        wanted("calendar/work/events/ABC123/20261216.150000", "work"),
        Some(Wanted::Event("ABC123/20261216.150000".to_owned()))
    );
    let longest = "A".repeat(32);
    assert!(
        wanted(&format!("calendar/work/events/{longest}"), "work").is_some(),
        "an id of 32 letters names a meeting"
    );
    for unit in [
        "calendar/home/events",
        "calendar/home",
        "calendar/works/events",
        "calendar/works",
        "calendar/work/",
        "calendar/work/events/",
        "calendar/work/eventsABC",
        "calendar/work/people/ABC123",
        "calendar/work/events/abc123",
        "calendar/work/events/ABC-123",
        "calendar/work/events/ABC123/20261216",
        "calendar/work/events/ABC123/2026.x",
        "calendar/work/events/ABC123/.1",
        "calendar/work/events/ABC123/1.",
        "calendar/work/events/ABC123/1.2/3",
        "mail/work/events",
        "calendarwork/events",
    ] {
        assert_eq!(wanted(unit, "work"), None, "{unit} is read by nothing here");
    }
    let longer = "A".repeat(33);
    assert_eq!(
        wanted(&format!("calendar/work/events/{longer}"), "work"),
        None
    );
}

#[test]
fn googles_id_is_spelt_as_a_units_path_and_back_letter_for_letter() {
    assert_eq!(tail("abc123def"), Some("ABC123DEF".to_owned()));
    assert_eq!(
        tail("abc123_20261216T150000Z"),
        Some("ABC123/20261216.150000".to_owned())
    );
    assert_eq!(
        tail("abc123_20261216"),
        Some("ABC123/20261216.0".to_owned())
    );
    assert_eq!(tail(&"a".repeat(32)), Some("A".repeat(32)));
    for id in [
        "",
        &"a".repeat(33),
        "Abc123",
        "abc-123",
        "abc.123",
        "abc123_",
        "abc123_2026121",
        "abc123_2026121x",
        "abc123_20261216X150000Z",
        "abc123_20261216T150000X",
        "abc123_20261216T15000xZ",
        "abc123_2026121xT150000Z",
        "abc123_20261216T150000Z_1",
        "_20261216",
    ] {
        assert_eq!(tail(id), None, "{id} names no unit");
    }
    // Every path it makes is one a unit may hold.
    for id in ["abc123def", "abc123_20261216T150000Z", "abc123_20261216"] {
        let unit = format!("calendar/work/events/{}", tail(id).expect("a path"));
        assert!(wanted(&unit, "work").is_some(), "{unit} is a unit");
    }
}

#[test]
fn a_meeting_says_its_times_how_it_stands_its_people_and_his_answer() {
    let mut waiting = meeting("coming", 1, 2);
    waiting.answer = Some(Answer::Waiting);
    waiting.guests = 7;
    let said = fields(&read(&[waiting], &["events/COMING"], &mut Marks::default()));
    assert_eq!(
        said,
        json!({
            "starts": "2026-12-16T13:00:00Z", "ends": "2026-12-16T14:00:00Z",
            "state": "coming", "guests": 7, "answer": "waiting",
        })
    );
    let stands = |event: Event| {
        let unit = format!("events/{}", event.id.to_uppercase());
        let said = fields(&read(&[event], &[&unit], &mut Marks::default()));
        (said["state"].clone(), said["answer"].clone())
    };
    let answered = |answer| {
        let mut event = meeting("on", -1, 1);
        event.answer = answer;
        event
    };
    assert_eq!(
        stands(answered(Some(Answer::Maybe))),
        (json!("on"), json!("maybe"))
    );
    assert_eq!(
        stands(answered(Some(Answer::No))),
        (json!("on"), json!("no"))
    );
    assert_eq!(stands(answered(None)), (json!("on"), json!("none")));
    // One that starts this moment is on, and one that ends it is over.
    assert_eq!(stands(meeting("starting", 0, 1)).0, json!("on"));
    assert_eq!(stands(meeting("ending", -1, 0)).0, json!("over"));
    assert_eq!(
        stands(meeting("held", -3, -2)),
        (json!("over"), json!("yes"))
    );
}

#[test]
fn a_meeting_of_a_series_is_said_under_its_series_and_stamp() {
    let said = read(
        &[meeting("weekly_20261216T130000Z", 1, 2)],
        &["events/WEEKLY/20261216.130000", "events/WEEKLY"],
        &mut Marks::default(),
    );
    assert_eq!(said.len(), 1, "the series alone names no meeting: {said:?}");
    assert_eq!(
        said[0]["unit"],
        "calendar/work/events/WEEKLY/20261216.130000"
    );
    assert_eq!(said[0]["fields"]["state"], "coming");
}

#[test]
fn a_meeting_past_what_a_count_holds_says_the_most_one_does() {
    let mut crowded = meeting("crowded", 1, 2);
    crowded.guests = u64::MAX;
    let said = fields(&read(
        &[crowded],
        &["events/CROWDED"],
        &mut Marks::default(),
    ));
    assert_eq!(said["guests"], 999_999_999);
}

#[test]
fn the_calendar_counts_the_week_to_come_and_what_is_on() {
    let mut declined = meeting("declined", -1, 1);
    declined.answer = Some(Answer::No);
    let mut all_day = meeting("allday", -12, 12);
    all_day.all_day = true;
    // One starting ten minutes on, and one a second later than that.
    let mut near = meeting("near", 0, 1);
    near.start = NOON + 600_000;
    let mut nearly = meeting("nearly", 0, 1);
    nearly.start = NOON + 601_000;
    // One he hasn't answered, and one unanswered that is already over.
    let mut later = meeting("later", 1, 2);
    later.answer = Some(Answer::Waiting);
    let mut over = meeting("over", -3, -2);
    over.answer = Some(Answer::Waiting);
    let events = [
        near,
        nearly,
        meeting("on", -1, 1),
        meeting("starting", 0, 1),
        meeting("ending", -1, 0),
        over,
        later,
        meeting("within", 7 * 24 - 1, 7 * 24),
        meeting("beyond", 7 * 24, 7 * 24 + 1),
        declined,
        all_day,
    ];
    let said = fields(&read(&events, &["events"], &mut Marks::default()));
    assert_eq!(
        said,
        json!({"events": 6, "underway": 2, "soon": 1, "waiting": 1, "moved": NOON_SAID}),
        "near, nearly, on, starting, later and within are counted, on and starting \
         under way, near alone within ten minutes of its start, and later alone \
         still waiting on his answer"
    );
}

#[test]
fn a_first_round_says_the_calendar_moved_when_it_was_heard() {
    let mut marks = Marks::default();
    let said = lines(
        &[],
        &units(&["events"]),
        "work",
        NOON,
        NOON - 61_999,
        &mut marks,
    );
    assert_eq!(
        fields(&said),
        json!({
            "events": 0, "underway": 0, "soon": 0, "waiting": 0,
            "moved": "2026-12-16T11:58:58Z",
        }),
        "with no round before to tell a change against, it says no sort of one"
    );
    assert_eq!(marks.at, Some(NOON));
    assert_eq!(marks.moved, Some(NOON - 61_999));
    assert_eq!(marks.change, None);
}

/// Which sort of change the calendar says, read an hour after noon
/// with `now` held, the round at noon having held `before`.
fn change_after(before: &[Event], now: &[Event]) -> Value {
    let mut marks = Marks::default();
    let _ = read(before, &["events"], &mut marks);
    let later = NOON + HOUR;
    let said = lines(now, &units(&["events"]), "work", later, later, &mut marks);
    fields(&said)["change"].clone()
}

#[test]
fn the_calendar_says_which_sort_of_change_it_last_moved_by() {
    let held = [meeting("a", 2, 3), meeting("b", 30, 31)];
    assert_eq!(change_after(&held, &held), Value::Null, "nothing moved");

    let added = [held[0].clone(), held[1].clone(), meeting("c", 5, 6)];
    assert_eq!(change_after(&held, &added), "made");
    assert_eq!(change_after(&held, &held[..1]), "gone");
    let mut later = held.clone();
    later[0].start += HOUR;
    assert_eq!(change_after(&held, &later), "changed");
    let mut answered = held.clone();
    answered[1].answer = Some(Answer::Maybe);
    assert_eq!(change_after(&held, &answered), "changed", "his answer");

    // A round that finds several says what was made before what is
    // gone, and that before what only changed.
    let mut all = vec![later[0].clone(), meeting("c", 5, 6)];
    assert_eq!(change_after(&held, &all), "made");
    all.pop();
    assert_eq!(change_after(&held, &all), "gone");

    // One that only came into view, or only aged out, is no change.
    let edge = meeting("edge", 7 * 24, 7 * 24 + 1);
    let seen = [held[0].clone(), held[1].clone(), edge];
    assert_eq!(change_after(&held, &seen), Value::Null);
}

#[test]
fn the_sort_of_the_last_change_stands_until_another_is_found() {
    let mut marks = Marks::default();
    let held = [meeting("a", 2, 3)];
    let _ = read(&held, &["events"], &mut marks);
    let added = [held[0].clone(), meeting("c", 5, 6)];
    let at = |minutes: i64| NOON + minutes * 60_000;
    let unit = units(&["events"]);

    let made = fields(&lines(&added, &unit, "work", at(1), at(1), &mut marks));
    assert_eq!(made["change"], "made");
    let quiet = fields(&lines(&added, &unit, "work", at(2), at(2), &mut marks));
    assert_eq!(quiet["change"], "made", "a quiet round says it still");
    assert_eq!(quiet["moved"], made["moved"]);
    // A second meeting made moves the time though the sort is the same,
    // which is how a cell wanting what is made is told of each.
    let more = [added[0].clone(), added[1].clone(), meeting("d", 8, 9)];
    let again = fields(&lines(&more, &unit, "work", at(3), at(3), &mut marks));
    assert_eq!(again["change"], "made");
    assert_ne!(again["moved"], made["moved"]);
}

/// When the calendar says it moved, read an hour after noon with `now`
/// held, the round at noon having held `before`.
fn moved_after(before: &[Event], now: &[Event]) -> Value {
    let mut marks = Marks::default();
    let _ = read(before, &["events"], &mut marks);
    let later = NOON + HOUR;
    let said = lines(now, &units(&["events"]), "work", later, later, &mut marks);
    fields(&said)["moved"].clone()
}

#[test]
fn the_calendar_moves_only_when_a_meeting_does() {
    let then = json!(NOON_SAID);
    let later = json!("2026-12-16T13:00:00Z");
    let held = [meeting("a", 2, 3), meeting("b", 30, 31)];
    assert_eq!(moved_after(&held, &held), then, "nothing moved");

    let change = |change: fn(&mut Event)| {
        let mut changed = held.clone();
        change(&mut changed[0]);
        moved_after(&held, &changed)
    };
    assert_eq!(
        change(|event| event.start += HOUR),
        later,
        "it starts later"
    );
    assert_eq!(change(|event| event.end += HOUR), later, "it ends later");
    assert_eq!(
        change(|event| event.guests += 1),
        later,
        "it gains a person"
    );
    assert_eq!(
        change(|event| event.answer = Some(Answer::No)),
        later,
        "he declines it"
    );

    let added = [held[0].clone(), held[1].clone(), meeting("c", 5, 6)];
    assert_eq!(moved_after(&held, &added), later, "one is added");
    assert_eq!(moved_after(&held, &held[..1]), later, "one to come is gone");
}

#[test]
fn time_passing_moves_nothing() {
    let then = json!(NOON_SAID);
    // One that was over at the round before ages out of what is held.
    let aged = [meeting("old", -30 * 24, -30 * 24 + 1), meeting("a", 2, 3)];
    assert_eq!(moved_after(&aged, &aged[1..]), then);
    // One that ends between the rounds and is held no longer, as none
    // is, has still only passed.
    let ended = [meeting("brief", 0, 1), meeting("a", 2, 3)];
    assert_eq!(moved_after(&ended, &ended[1..]), then);
    // One past the seven days the round before saw comes into view.
    let edge = meeting("edge", 7 * 24, 7 * 24 + 1);
    let seen = [meeting("a", 2, 3)];
    assert_eq!(moved_after(&seen, &[seen[0].clone(), edge]), then);
    // One the round before could have seen and didn't was added.
    let inside = meeting("inside", 7 * 24 - 1, 7 * 24);
    assert_eq!(
        moved_after(&seen, &[seen[0].clone(), inside]),
        json!("2026-12-16T13:00:00Z")
    );
}

#[test]
fn a_meeting_beyond_the_week_is_kept_out_of_the_marks_until_it_comes() {
    let mut marks = Marks::default();
    let far = meeting("far", 8 * 24, 8 * 24 + 1);
    let _ = read(&[far.clone(), meeting("a", 2, 3)], &["events"], &mut marks);
    assert_eq!(
        marks.held.keys().collect::<Vec<_>>(),
        ["a"],
        "only what the week holds is kept"
    );
    assert_eq!(marks.held["a"], Kept::of(&meeting("a", 2, 3)));
    // It is still said where a cell wants it by its own unit.
    let said = fields(&read(&[far], &["events/FAR"], &mut marks));
    assert_eq!(said["state"], "coming");
}

#[test]
fn a_meeting_said_before_and_held_no_longer_is_gone_or_over() {
    let mut marks = Marks::default();
    let held = [meeting("cancelled", 2, 3), meeting("brief", 0, 1)];
    let tails = ["events/CANCELLED", "events/BRIEF", "events/NEVER"];
    let said = read(&held, &tails, &mut marks);
    assert_eq!(said.len(), 2, "one never held is left unsaid: {said:?}");
    assert_eq!(
        marks.said,
        [
            ("BRIEF".to_owned(), NOON + HOUR),
            ("CANCELLED".to_owned(), NOON + 3 * HOUR)
        ]
        .into()
    );

    // An hour on neither is held: the one whose end hadn't come is
    // gone, and the one that ended has only passed.
    let later = NOON + HOUR;
    let said = lines(&[], &units(&tails), "work", later, later, &mut marks);
    assert_eq!(
        said,
        [
            json!({"unit": "calendar/work/events/CANCELLED", "fields": {"state": "gone"}}),
            json!({"unit": "calendar/work/events/BRIEF", "fields": {"state": "over"}}),
        ]
    );
    // It is said so each round a cell still wants it, and forgotten
    // once none does.
    let again = lines(&[], &units(&tails[..1]), "work", later, later, &mut marks);
    assert_eq!(fields(&again), json!({"state": "gone"}));
    assert_eq!(marks.said.keys().collect::<Vec<_>>(), ["CANCELLED"]);
    let _ = lines(&[], &units(&["events"]), "work", later, later, &mut marks);
    assert_eq!(
        marks.said.keys().count(),
        0,
        "a mark nobody wants is dropped"
    );
    let unsaid = lines(&[], &units(&tails[..1]), "work", later, later, &mut marks);
    assert!(
        unsaid.is_empty(),
        "one forgotten was never there: {unsaid:?}"
    );
}

#[test]
fn the_calendar_is_said_once_by_its_own_unit_however_it_is_named() {
    let said = read(
        &[],
        &["", "events", "events/NEVER", "events"],
        &mut Marks::default(),
    );
    // The word alone is wanted as `calendar/work/` here, which names
    // nothing; `calendar/work` names the calendar.
    assert_eq!(said.len(), 1, "{said:?}");
    let named = lines(
        &[],
        &["calendar/work".to_owned()],
        "work",
        NOON,
        NOON,
        &mut Marks::default(),
    );
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0]["unit"], "calendar/work/events");
    assert_eq!(named[0]["fields"]["events"], 0);
}

/// A minute, in milliseconds.
const MINUTE: i64 = 60_000;

/// A meeting from `start` to `end`, both minutes after noon.
fn by_minutes(id: &str, start: i64, end: i64) -> Event {
    Event {
        start: NOON + start * MINUTE,
        end: NOON + end * MINUTE,
        ..meeting(id, 0, 0)
    }
}

/// The one unit that says whether a meeting is near.
const NEAR: &str = "calendar/work-near";

/// What that unit's line says at noon of `events`, with `marks` kept.
fn near_read(events: &[Event], marks: &mut Marks) -> Vec<Value> {
    lines(events, &[NEAR.to_owned()], "work", NOON, NOON, marks)
}

/// The fields it says at noon of `events`.
fn near_of(events: &[Event]) -> Value {
    fields(&near_read(events, &mut Marks::default()))
}

/// `minutes` after noon, as a field says a time.
fn said_at(minutes: i64) -> String {
    time(NOON + minutes * MINUTE).expect("a time")
}

#[test]
fn whether_a_meeting_is_near_is_a_unit_of_its_own() {
    assert_eq!(wanted(NEAR, "work"), Some(Wanted::Near));
    assert_eq!(wanted("calendar/home-near", "work"), None);
    assert_eq!(wanted("calendar/work-near/ABC", "work"), None);
    assert_eq!(wanted("calendar/work-nearly", "work"), None);
    assert_eq!(wanted("calendar/work/near", "work"), None);
}

#[test]
fn a_meeting_is_near_from_ten_minutes_before_it_starts_until_it_ends() {
    assert_eq!(
        near_of(&[by_minutes("a", 11, 40)]),
        json!({"near": "no"}),
        "eleven minutes off is not near, and nothing has turned yet"
    );
    assert_eq!(
        near_of(&[by_minutes("a", 10, 40)]),
        json!({"near": "yes", "since": NOON_SAID}),
        "ten minutes off it turns near"
    );
    assert_eq!(
        near_of(&[by_minutes("a", -20, 5)]),
        json!({"near": "yes", "since": said_at(-30)}),
        "one that is on has been near since ten minutes before it started"
    );
    assert_eq!(
        near_of(&[by_minutes("a", -60, 0)]),
        json!({"near": "no", "since": NOON_SAID}),
        "as it ends, none is near, since then"
    );
}

#[test]
fn meetings_that_run_together_are_near_since_the_first_of_them() {
    let together = [
        by_minutes("a", -90, -60),
        by_minutes("b", -40, -15),
        by_minutes("c", -20, -5),
        by_minutes("d", 4, 30),
    ];
    assert_eq!(
        near_of(&together),
        json!({"near": "yes", "since": said_at(-50)}),
        "the second, third and fourth touch, the fourth by its ten minutes, and the first stands apart"
    );
    assert_eq!(
        near_of(&together[..3]),
        json!({"near": "no", "since": said_at(-5)}),
        "with the fourth not there, none is near since the third ended"
    );
}

#[test]
fn a_meeting_he_declined_or_a_day_long_one_is_never_near() {
    let declined = Event {
        answer: Some(Answer::No),
        ..by_minutes("a", -5, 30)
    };
    let day = Event {
        all_day: true,
        ..by_minutes("b", -5, 30)
    };
    assert_eq!(near_of(&[declined, day]), json!({"near": "no"}));
}

#[test]
fn whether_one_is_near_says_no_count_id_or_other_time() {
    let events = [by_minutes("abc123", 5, 30), by_minutes("def456", 200, 230)];
    let said = near_read(&events, &mut Marks::default());
    assert_eq!(
        said,
        [json!({
            "unit": NEAR,
            "fields": {"near": "yes", "since": said_at(-5)},
        })],
        "the unit, whether one is near and since when, and nothing else"
    );
}

#[test]
fn a_round_asked_only_whether_one_is_near_leaves_the_marks_as_they_were() {
    let events = [meeting("a", 2, 3)];
    let mut marks = Marks::default();
    read(&events, &["events", "events/A"], &mut marks);
    let kept = marks.clone();
    assert_eq!(kept.said.len(), 1, "the meeting said is marked");
    near_read(&events, &mut marks);
    near_read(&[], &mut marks);
    assert_eq!(
        marks, kept,
        "so the round that reads the calendar still knows what it said"
    );
    let both = lines(
        &events,
        &[NEAR.to_owned(), "calendar/work/events".to_owned()],
        "work",
        NOON + HOUR,
        NOON + HOUR,
        &mut marks,
    );
    assert_eq!(both.len(), 2, "asked with the calendar, both are said");
    assert_eq!(
        marks.at,
        Some(NOON + HOUR),
        "and the marks are kept as that round read"
    );
}

// A cell holding off for a meeting is on another machine and reads
// the last word said: with Google long unheard, a meeting made since
// isn't held, and `no` would be said of a calendar nobody has read.
#[test]
fn with_google_long_unheard_whether_one_is_near_is_unknown() {
    let on = [by_minutes("a", -20, 5)];
    let heard = |ago: i64| {
        let units = [NEAR.to_owned()];
        let mut marks = Marks::default();
        fields(&lines(&on, &units, "work", NOON, NOON - ago, &mut marks))
    };
    assert_eq!(
        heard(15 * 60_000),
        json!({"near": "yes", "since": said_at(-30)}),
        "heard fifteen minutes ago, the meetings held still tell it"
    );
    assert_eq!(
        heard(15 * 60_000 + 1),
        json!({"near": "unknown"}),
        "past that it is unknown, and no time is said"
    );
    let units = ["calendar/work/events".to_owned()];
    let whole = lines(
        &on,
        &units,
        "work",
        NOON,
        NOON - HOUR,
        &mut Marks::default(),
    );
    assert_eq!(
        fields(&whole)["underway"],
        1,
        "the calendar itself is said as last heard, as before"
    );
}

#[test]
fn a_round_that_cant_read_says_unknown_only_where_nothing_else_is_asked() {
    let near = NEAR.to_owned();
    let untold = |units: &[String]| untold(units, "work", &Marks::default(), NOON);
    assert_eq!(
        untold(&[near.clone(), "slack/work/mentions/U1".to_owned()]),
        Some(vec![json!({"unit": NEAR, "fields": {"near": "unknown"}})]),
        "asked only whether one is near, of what is read here"
    );
    assert_eq!(
        untold(&[near.clone(), "calendar/work/events".to_owned()]),
        None,
        "asked the calendar too, the round fails whole"
    );
    assert_eq!(
        untold(&[near, "calendar/work/events/ABC".to_owned()]),
        None,
        "and asked a meeting too"
    );
    assert_eq!(untold(&[]), None, "asked nothing, it says nothing");
    assert_eq!(
        untold(&["calendar/home-near".to_owned()]),
        None,
        "nor of another word's"
    );
}

// A daemon that is starting can't be read for a round, at each update
// of the machine: said unknown then, every cell holding off for a
// meeting is woken to stand off, and woken again a minute later.
#[test]
fn a_round_that_cant_read_leaves_the_last_word_standing_while_it_still_tells() {
    let units = [NEAR.to_owned()];
    let mut marks = Marks::default();
    near_read(&[], &mut marks);
    assert_eq!(
        marks.heard,
        Some(NOON),
        "a round that reads marks when Google was heard"
    );
    assert_eq!(
        untold(&units, "work", &marks, NOON + 15 * MINUTE),
        None,
        "heard fifteen minutes before, what was said still stands"
    );
    assert_eq!(
        untold(&units, "work", &marks, NOON + 15 * MINUTE + 1),
        Some(vec![json!({"unit": NEAR, "fields": {"near": "unknown"}})]),
        "past that it is unknown, as a calendar long unheard is"
    );
}

#[test]
fn a_unit_nothing_here_reads_is_left_unsaid() {
    let mut marks = Marks::default();
    let said = lines(
        &[meeting("a", 2, 3)],
        &[
            "calendar/home/events".to_owned(),
            "calendar/work/events/A".to_owned(),
            "mail/work/events/A".to_owned(),
        ],
        "work",
        NOON,
        NOON,
        &mut marks,
    );
    assert_eq!(said.len(), 1);
    assert_eq!(said[0]["unit"], "calendar/work/events/A");
}

#[test]
fn the_marks_are_kept_as_they_were_read() {
    let mut marks = Marks::default();
    let _ = read(&[meeting("a", 2, 3)], &["events", "events/A"], &mut marks);
    let kept = serde_json::to_string(&marks).expect("marks are written");
    let read: Marks = serde_json::from_str(&kept).expect("marks are read");
    assert_eq!(read, marks);
    // A file from before a field was kept still reads.
    let older: Marks = serde_json::from_str("{}").expect("an empty file reads");
    assert_eq!(older, Marks::default());
}

#[test]
fn a_meeting_is_read_from_the_daemons_record_without_its_words() {
    let record = json!({
        "id": "abc123", "title": "planted title", "start": NOON, "end": NOON + HOUR,
        "allDay": true, "answer": "maybe", "guestsCounted": 3,
        "guests": [{"name": "planted guest", "email": "planted@example.com"}],
        "place": "planted place", "about": "planted words",
    });
    let event: Event = serde_json::from_value(record).expect("a meeting is read");
    assert_eq!(
        event,
        Event {
            id: "abc123".to_owned(),
            start: NOON,
            end: NOON + HOUR,
            all_day: true,
            answer: Some(Answer::Maybe),
            guests: 3,
        }
    );
    assert!(
        !format!("{event:?}").contains("planted"),
        "no word of the meeting is kept: {event:?}"
    );
    // One his own, with nobody asked, says neither an answer nor people.
    let alone: Event = serde_json::from_value(json!({"id": "x", "start": 1, "end": 2}))
        .expect("a meeting is read");
    assert_eq!(
        (alone.all_day, alone.answer, alone.guests),
        (false, None, 0)
    );
}
