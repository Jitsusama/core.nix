//! The cases of what spend-watch says one cell spent over a span
//! (`cell_spend.rs`), in a file of their own, so the rules they hold
//! stay short enough to read whole.

use serde_json::json;

use super::*;
use crate::contract;

/// One cell's day, and whether the collection read one that may be
/// shown.
fn today(inputs: &Inputs) -> (Span<'_>, bool) {
    (
        span(inputs, Who::id("s-tide01"), "today"),
        read(inputs).is_some(),
    )
}

/// A session at LAMP01 under pi's `id`, with `quest` loaded.
fn cell(id: &str, quest: &str) -> Value {
    json!({"presence": {
        "addresses": ["LAMP01"], "session": id, "questInfo": {"id": quest}}})
}

// A cell was known to the books by pi's id for its session alone.
#[test]
fn a_cell_is_on_its_own_quest_where_that_quests_id_ends_in_its_address() {
    let own = |quest: &str| {
        Who::of(Session(&cell("s-lamp", quest)))
            .quest
            .map(str::to_owned)
    };
    assert_eq!(
        [
            own("QEST-20261202-LAMP01"),
            own("LAMP01"),
            own("QEST-20261202-lamp01"),
            own("QEST-20261204-REEF02"),
            own("")
        ],
        [
            Some("QEST-20261202-LAMP01".to_owned()),
            Some("LAMP01".to_owned()),
            Some("QEST-20261202-lamp01".to_owned()),
            None,
            None
        ],
        "a dated id, a bare one and one in another case are its own; another's and \
         none are not"
    );
}

// Nothing told the daemon when a cell's id began, or that another
// had held its address before it.
#[test]
fn an_id_begun_after_its_addresss_day_is_one_an_earlier_id_came_before() {
    let noon = contract::now_ms();
    let id = contract::id_begun(noon);
    let began = |id: &str, quest: &str| resumed(Session(&cell(id, quest)));
    assert_eq!(
        clock::stamped("01a27224-b416-77a4-86c2-678378b8a4b6"),
        Some(1_797_211_337_750),
        "an id of pi's opens with the instant it was made"
    );
    assert_eq!(
        [
            began(&id, "QEST-20261202-LAMP01"),
            began(&id, "QEST-20261202-lamp01"),
            began(&id, "QEST-20261214-LAMP01"),
            began(&id, "QEST-20261220-LAMP01"),
            began(&id, "LAMP01"),
            began(&id, "QEST-20261202-REEF01"),
            began(&id, ""),
            began(&id, "QEST-2026122-LAMP01"),
            began("s-lamp01", "QEST-20261202-LAMP01"),
            began(&id.replace("-7000", "-4000"), "QEST-20261202-LAMP01"),
        ],
        [
            Some(noon),
            Some(noon),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None
        ],
        "only an id begun after the day its own quest was, however the address is \
         cased: not one begun that day or before it, one on a quest named bare, on \
         another's quest, on none or on one of no day, nor an id that says no instant"
    );
}

#[test]
fn an_id_began_inside_each_span_that_began_before_it() {
    const DAY: i64 = 24 * HOUR_MS;
    // Noon on Wednesday the 16th of December 2026.
    let now = contract::now_ms() + 2 * DAY;
    let spans = |began: i64| {
        ["hour", "today", "week", "month", "year"].map(|span| inside(began, now, span))
    };
    assert_eq!(
        [
            spans(now - HOUR_MS / 2),
            spans(now - HOUR_MS),
            spans(now - HOUR_MS - 1),
            spans(now - 2 * DAY),
            spans(now - 3 * DAY),
            spans(now - 16 * DAY),
            spans(now + DAY),
        ],
        [
            [true, true, true, true, false],
            [true, true, true, true, false],
            [false, true, true, true, false],
            [false, false, true, true, false],
            [false, false, false, true, false],
            [false, false, false, false, false],
            [true, true, true, true, false],
        ],
        "half an hour ago, at eleven, just before it, Monday, Sunday, the 30th of \
         November and tomorrow, against the hour, the day, the week from Monday, the \
         month and no span"
    );
    let later = now + HOUR_MS / 3;
    assert!(
        inside(later - 75 * 60 * 1000, later, "hour"),
        "at twenty past, an id begun at five past eleven began inside the hour the \
         watch sums: the clock hour before is part of it"
    );
}

// What every row is made knowing of a session's day was read out of
// the day's book by a rule of its own, as a drawer's was.
#[test]
fn what_a_row_is_made_knowing_a_session_spent_is_the_amount_its_page_says() {
    let spent = |inputs: &Inputs, id: &str| inputs.knowing(0, |known| (known.spent)(id));
    let inputs = contract::inputs();
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!(null));
    assert_eq!(
        (
            spent(&inputs, "s-reef02"),
            spent(&inputs, "s-skif01"),
            spent(&spanless, "s-reef02"),
        ),
        (Some("$12".to_owned()), None, None),
        "the span's word where the day's book says another, none of a session the \
         watch doesn't name, and none of a day the file didn't read"
    );
}

#[test]
fn a_span_is_said_only_of_a_day_read_and_a_session_the_watch_names() {
    let inputs = contract::inputs();
    assert_eq!(
        (
            span(&inputs, Who::id("s-tide01"), "today"),
            span(&inputs, Who::id("s-tide01"), "month"),
            span(&inputs, Who::id("s-skif01"), "today"),
        ),
        (
            Span::Said("$7.88", 7.88),
            Span::Said("$1,040", 1040.0),
            Span::Unread
        ),
        "its spans as the watch words them, and nothing read of a session it doesn't name"
    );
    let days = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!({}));
    assert_eq!(
        (
            span(&days, Who::id("s-tide01"), "today"),
            span(&days, Who::id("s-tide01"), "week")
        ),
        (Span::Said("$7.88", 0.0), Span::Unread),
        "a session only the day's book names says its day, of no amount, and no other span"
    );
    let wordless = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOver"]["s-tide01"]["today"] = json!({"dollars": 9999.0});
        realm["spend"]["sessionsOver"]["s-kelp01"]["today"]["dollars"] = json!(-5.0);
    });
    assert_eq!(
        (
            today(&wordless).0,
            span(&wordless, Who::id("s-kelp01"), "today")
        ),
        (Span::Said("$7.88", 0.0), Span::Said("$3.00", 0.0)),
        "an amount orders only the words its own book said, and never from under nothing"
    );
    let mut shared = contract::inputs();
    shared.sharing = true;
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!(null));
    let mut held = contract::inputs();
    held.spend = Some(json!({"findings": [{"key": "held"}], "sessionsOver": {
        "s-tide01": {"today": {"said": "$9.00", "dollars": 9.0}}}}));
    let mut absent = contract::inputs();
    absent.spend = None;
    assert_eq!(
        [
            today(&shared),
            today(&spanless),
            today(&held),
            today(&absent)
        ],
        [
            (Span::Hidden, false),
            (Span::Unread, false),
            (Span::Unread, false),
            (Span::Unread, false)
        ],
        "shared, nothing is said; a file with no cut by session, a hold's and none at \
         all read no day, whatever else they hold"
    );
}
