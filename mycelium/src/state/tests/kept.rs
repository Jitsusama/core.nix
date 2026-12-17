//! Which messages a node keeps past a count: every one sent within a
//! day of the newest it holds, a quarter of a million at most.
//!
//! A node that keeps fifty thousand messages whatever the day holds
//! keeps fifteen hours of a day of seventy thousand. Each message it
//! takes lets go one sent within the day, which no fold kept can
//! hear, so every message has the whole day folded again, 35 times a
//! minute, and the ties it says of the last day are made of fifteen
//! hours.

use super::*;

/// When the newest message of a case was sent, in milliseconds since
/// the epoch: long before any clock these run by.
const NEWEST: i64 = 1_795_435_200_000;

/// A minute, in milliseconds.
const MINUTE: i64 = 60 * 1000;

/// A day, in milliseconds.
const DAY: i64 = 24 * 60 * MINUTE;

/// The most messages a node keeps, as the protocol's page says it.
const MOST: usize = 250_000;

/// What the node's log says once as it comes to its most.
const AT_ITS_MOST: &str = "holds 250000 messages, its most, and lets go of ones sent within \
    the day: the ties of talk say less than the day until fewer come";

/// The message `id`, sent at `at`, in milliseconds since the epoch.
fn sent_at(id: &str, at: i64) -> Message {
    let at = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
    message(id, &at.to_string(), "quest.x")
}

/// `many` messages named for `day`, each sent `apart` milliseconds
/// before the one after it, the last of them at `newest`.
fn sent_through(day: &str, many: usize, apart: i64, newest: i64) -> Vec<Message> {
    (0..many)
        .map(|nth| {
            let before = i64::try_from(many - 1 - nth).expect("a small count") * apart;
            sent_at(&format!("{day}-{nth}"), newest - before)
        })
        .collect()
}

/// How many messages `state` holds.
fn held(state: &State) -> usize {
    state.messages().count()
}

/// Whether `state` holds the message `id`.
fn holds(state: &State, id: &str) -> bool {
    state.messages().any(|message| message.id == id)
}

#[test]
fn a_day_of_more_messages_than_are_kept_whatever_their_age_is_held_whole() {
    let mut state = State::default();
    let many = KEPT_MESSAGES + 10;
    // A second apart, they reach back under fourteen hours.
    state.add_messages(sent_through("day", many, 1000, NEWEST));
    assert_eq!(
        held(&state),
        many,
        "every message sent within a day of the newest is held, however many they are"
    );
    assert!(holds(&state, "day-0"), "the oldest of the day among them");
    state.add_message(sent_at("one-more", NEWEST + 1000));
    assert_eq!(
        held(&state),
        many + 1,
        "and one more that comes lets none of the day go"
    );
}

// The count still bounds what is older than the day: a quiet week's
// messages are held to as many, the oldest let go first.
#[test]
fn past_as_many_as_are_kept_whatever_their_age_one_sent_days_before_the_newest_is_let_go() {
    let mut state = State::default();
    let mut messages = sent_through("late", KEPT_MESSAGES, 1, NEWEST);
    messages.extend(sent_through("old", 10, 1000, NEWEST - 2 * DAY));
    state.add_messages(messages);
    assert_eq!(
        held(&state),
        KEPT_MESSAGES,
        "as many as are kept whatever their age are held, and no more of them"
    );
    assert!(
        !state
            .messages()
            .any(|message| message.id.starts_with("old-")),
        "those sent two days before the newest are the ones let go"
    );
}

#[test]
fn a_message_is_kept_a_minute_past_its_day_and_no_longer() {
    let mut state = State::default();
    let mut messages = sent_through("late", KEPT_MESSAGES, 1, NEWEST);
    messages.push(sent_at("in-the-minute", NEWEST - DAY - MINUTE / 2));
    messages.push(sent_at("past-the-minute", NEWEST - DAY - 2 * MINUTE));
    state.add_messages(messages);
    assert!(
        holds(&state, "in-the-minute"),
        "one sent a day and half a minute before the newest is held still: whoever folds \
         the day read their clock before the newest came"
    );
    assert!(
        !holds(&state, "past-the-minute"),
        "and one sent a day and two minutes before it is let go"
    );
    assert_eq!(
        held(&state),
        KEPT_MESSAGES + 1,
        "with as many as are kept whatever their age held beside it"
    );
}

// A message may say any time: a machine's clock runs ahead, or a date
// is wrong. Were the day counted back from what the newest says, one
// such message would have every message of the real day let go.
#[test]
fn a_message_that_says_a_time_ahead_of_the_clock_has_none_of_the_day_let_go() {
    let mut state = State::default();
    let now = jiff::Timestamp::now().as_millisecond();
    let many = KEPT_MESSAGES + 10;
    state.add_messages(sent_through("day", many, 1000, now - MINUTE));
    state.add_message(sent_at("ahead", now + 30 * DAY));
    assert_eq!(
        held(&state),
        many + 1,
        "the day is counted back from the node's own clock where a message says a later \
         time, so every message of the day is held with it"
    );
}

// The most is a fail-safe a flood meets, and at it the day is no
// longer whole: the log says so once, as the node comes to it, and
// not at each message, nor again until it fell under it and came to
// it once more.
#[test]
fn at_its_most_a_node_lets_the_oldest_go_and_says_so_once_each_time_it_comes_to_it() {
    let said = || crate::lines::said_holding("its most");
    let mut state = State::default();
    // Three tenths of a second apart, they reach back under 21 hours.
    state.add_messages(sent_through("first", MOST + 1, 300, NEWEST));
    assert_eq!(
        held(&state),
        MOST,
        "a node holds no more than its most, though the day holds more"
    );
    assert!(!holds(&state, "first-0"), "the oldest is the one let go");
    assert_eq!(said(), [AT_ITS_MOST], "and the log says so, once");

    for nth in 1..=10 {
        state.add_message(sent_at(&format!("more-{nth}"), NEWEST + nth));
    }
    assert_eq!(held(&state), MOST, "each that comes then lets one more go");
    assert_eq!(said().len(), 1, "and the log says nothing more of it");

    // Two days on, all it held is past its day: it falls under.
    let later = NEWEST + 3 * DAY;
    state.add_messages(sent_through("second", MOST, 300, later - 300));
    assert_eq!(
        held(&state),
        MOST,
        "a later day's messages take the place of those past their day"
    );
    assert_eq!(
        said().len(),
        1,
        "and a node that holds its most with none of the day let go says nothing"
    );
    state.add_message(sent_at("second-over", later));
    assert_eq!(
        said().len(),
        2,
        "it says so again once it fell under its most and came to it again"
    );
}
