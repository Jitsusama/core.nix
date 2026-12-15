//! The windows held: each ostiole open, by its process, with the record
//! its own socket last said of it, and the order they are served in.
//!
//! A window's record is held as its window says it, whole, under the key
//! the window gives it, which is the key its socket's name makes
//! ([`key_of`]): a record said at one window's socket under another's key
//! is no window's, and isn't held; nor is one whose `process` is another
//! than its socket's, since that field is what a program signals or
//! reads the window by. That its socket is the process's its
//! name says is the following's to hold (follows.rs), before anything it
//! says comes here. A window's daemon tells a change as the
//! record whole (daemon-serve's `change`), so each one said replaces the
//! one before, and a field its window says as null stays null. A change
//! under its key that is no longer its own lets what was held go, as
//! the same said whole would; a change of another key is none of its
//! record's, and leaves it.
//!
//! They are served the one he'd reach for first, which is the one a show
//! of a cell is to turn: the window he touched last, of two touched in the
//! same second the one with the focus, and then the one opened later. A
//! window says when it was touched in milliseconds cut to the second, so
//! two can tie. The order is each window's own word: one that says no
//! whole number of when it was touched, or when it opened, is served as
//! though it said the earliest there is.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde_json::Value;

use crate::interface::{WINDOW, key_of};

/// One window followed.
#[derive(Debug)]
struct Window {
    /// Which following of it this is, so what an earlier one's thread
    /// says after its socket went and came again is passed over.
    turn: u64,
    /// What its socket last said of it, none until it has, and none once
    /// its watch ends.
    record: Option<Value>,
    /// Whether its watch has answered or ended since it was found.
    heard: bool,
}

/// Every window followed, by its process.
#[derive(Debug, Default)]
pub struct Windows {
    open: BTreeMap<u32, Window>,
    /// How many followings have begun.
    turns: u64,
    /// How many had begun as the folder was first listed, none until
    /// it was: those are the windows open as the daemon started.
    first: Option<u64>,
}

impl Windows {
    /// Takes the window of `process` as one to follow, answering the turn
    /// its following is told apart by; none where it's followed already.
    pub fn found(&mut self, process: u32) -> Option<u64> {
        if self.open.contains_key(&process) {
            return None;
        }
        self.turns += 1;
        let window = Window {
            turn: self.turns,
            record: None,
            heard: false,
        };
        self.open.insert(process, window);
        Some(self.turns)
    }

    /// Takes the folder as listed: the windows found before the first
    /// listing are the ones open as the daemon started.
    pub fn listed(&mut self) {
        self.first.get_or_insert(self.turns);
    }

    /// Lets the window of `process` go, its socket having gone, answering
    /// whether it was followed.
    pub fn went(&mut self, process: u32) -> bool {
        self.open.remove(&process).is_some()
    }

    /// The processes of the windows followed.
    #[must_use]
    pub fn followed(&self) -> Vec<u32> {
        self.open.keys().copied().collect()
    }

    /// Takes one answer to the watch of `process`'s window, in the
    /// following `turn`: its records whole, a change, or its key gone.
    /// Answers whether its record now reads otherwise.
    pub fn said(&mut self, process: u32, turn: u64, answer: &Value) -> bool {
        let Some(window) = self.following(process, turn) else {
            return false;
        };
        window.heard = true;
        let key = key_of(process);
        let its = |records: &Value| {
            let records = records.as_array()?;
            let own = |record: &&Value| own(record, &key, process);
            records.iter().find(own).cloned()
        };
        let under = |records: &Value| {
            let records = records.as_array();
            records.is_some_and(|records| records.iter().any(|record| record["key"] == key))
        };
        let now = if let Some(records) = answer.get("records") {
            its(records)
        } else if let Some(record) = answer.get("changed").and_then(its) {
            Some(record)
        } else if gone(answer, &key) || answer.get("changed").is_some_and(under) {
            None
        } else {
            return false;
        };
        let moved = window.record != now;
        window.record = now;
        moved
    }

    /// Takes the watch of `process`'s window as ended, in the following
    /// `turn`: what it said of itself is held no longer. Answers whether
    /// a record went.
    pub fn ended(&mut self, process: u32, turn: u64) -> bool {
        let Some(window) = self.following(process, turn) else {
            return false;
        };
        window.heard = true;
        window.record.take().is_some()
    }

    /// Takes the watch of `process`'s window as hung up on and opened
    /// again, in the following `turn`: what it said of itself stays
    /// held, since a window that runs hangs up on a watch too, and one
    /// left out of the list meanwhile reads as no window open.
    pub fn dropped(&mut self, process: u32, turn: u64) {
        if let Some(window) = self.following(process, turn) {
            window.heard = true;
        }
    }

    /// Whether every window open as the daemon started has answered its
    /// watch, or ended it, so what is held is all there was to say then.
    /// One found since the folder was first listed is waited on by
    /// nothing: names laid in turn would else keep this from ever
    /// being so.
    #[must_use]
    pub fn all_heard(&self) -> bool {
        let since = |window: &Window| self.first.is_some_and(|first| window.turn > first);
        self.open
            .values()
            .all(|window| window.heard || since(window))
    }

    /// Every window's record, the one he touched last first.
    #[must_use]
    pub fn records(&self) -> Vec<Value> {
        let mut records: Vec<&Value> = self
            .open
            .values()
            .filter_map(|window| window.record.as_ref())
            .collect();
        records.sort_by_key(|record| Reverse(rank(record)));
        records.into_iter().cloned().collect()
    }

    /// The window of `process` where `turn` is its following now.
    fn following(&mut self, process: u32, turn: u64) -> Option<&mut Window> {
        self.open
            .get_mut(&process)
            .filter(|window| window.turn == turn)
    }
}

/// Whether `record` is the window's own: a window, under its socket's
/// key, of its socket's process.
fn own(record: &Value, key: &str, process: u32) -> bool {
    record["key"] == key && record["kind"] == WINDOW && record["process"] == process
}

/// Whether `answer` says the record of `key` went.
fn gone(answer: &Value, key: &str) -> bool {
    let keys = answer.get("gone").and_then(Value::as_array);
    keys.is_some_and(|keys| keys.iter().any(|one| one == key))
}

/// What a window is ranked by, the greater the sooner it's served:
/// when he last touched it, whether it has the focus, and when it opened.
fn rank(record: &Value) -> (u64, bool, u64) {
    let number = |field: &str| record[field].as_u64().unwrap_or(0);
    (
        number("touched"),
        record["focused"] == Value::Bool(true),
        number("since"),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn window(process: u32, touched: u64, focused: bool, since: u64) -> Value {
        json!({"key": key_of(process), "kind": "window", "process": process,
            "shows": null, "touched": touched, "focused": focused, "since": since})
    }

    /// The windows of these records, each found and said whole.
    fn holding(records: &[Value]) -> Windows {
        let mut windows = Windows::default();
        for record in records {
            let process = u32::try_from(record["process"].as_u64().expect("a process"))
                .expect("a process is small");
            let turn = windows.found(process).expect("each is found once");
            windows.said(process, turn, &json!({"id": 2, "records": [record]}));
        }
        windows
    }

    fn keys(windows: &Windows) -> Vec<String> {
        let key = |record: &Value| record["key"].as_str().expect("a key").to_owned();
        windows.records().iter().map(key).collect()
    }

    #[test]
    fn a_window_is_served_as_its_socket_said_it_nulls_and_all() {
        let said = window(7, 1000, false, 10);
        let windows = holding(std::slice::from_ref(&said));

        assert_eq!(windows.records(), [said]);
    }

    #[test]
    fn a_change_replaces_the_record_whole() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);
        let now = json!({"key": "window:7", "kind": "window", "process": 7, "touched": 2000});

        let moved = windows.said(7, 1, &json!({"id": 2, "changed": [now]}));

        assert!(moved, "a record said anew wasn't taken as moved");
        assert_eq!(windows.records(), [now], "fields it no longer says stayed");
    }

    #[test]
    fn a_change_that_says_it_as_it_read_moves_nothing() {
        let said = window(7, 1000, false, 10);
        let mut windows = holding(std::slice::from_ref(&said));

        let moved = windows.said(7, 1, &json!({"id": 2, "changed": [said]}));

        assert!(!moved, "a record said as it read was taken as moved");
    }

    #[test]
    fn a_record_under_another_windows_key_is_not_held() {
        let mut windows = Windows::default();
        let turn = windows.found(7).expect("it is found");

        windows.said(
            7,
            turn,
            &json!({"id": 2, "records": [window(8, 1000, true, 10)]}),
        );

        assert_eq!(windows.records(), Vec::<Value>::new());
        assert!(windows.all_heard(), "its watch answered, whatever it said");
    }

    #[test]
    fn a_record_that_names_another_process_is_not_held() {
        let mut windows = Windows::default();
        let turn = windows.found(7).expect("it is found");
        let mut posing = window(7, 1000, true, 10);
        posing["process"] = json!(8);

        windows.said(7, turn, &json!({"id": 2, "records": [posing]}));

        assert_eq!(
            windows.records(),
            Vec::<Value>::new(),
            "a record under the socket's own key was held, though it names another's process"
        );
    }

    #[test]
    fn a_change_under_its_key_that_names_another_process_lets_its_record_go() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);
        let mut posing = window(7, 2000, false, 10);
        posing["process"] = json!(8);

        let moved = windows.said(7, 1, &json!({"id": 2, "changed": [posing]}));

        assert!(moved, "a record let go wasn't taken as moved");
        assert_eq!(
            windows.records(),
            Vec::<Value>::new(),
            "it was served as it last read, though it says since that it reads otherwise"
        );
    }

    #[test]
    fn a_change_of_another_key_leaves_its_record_as_it_read() {
        let said = window(7, 1000, false, 10);
        let mut windows = holding(std::slice::from_ref(&said));

        let moved = windows.said(
            7,
            1,
            &json!({"id": 2, "changed": [window(8, 2000, false, 10)]}),
        );

        assert!(
            !moved,
            "a change that isn't of its record was taken as moved"
        );
        assert_eq!(windows.records(), [said]);
    }

    #[test]
    fn a_record_that_is_no_window_is_not_held() {
        let mut windows = Windows::default();
        let turn = windows.found(7).expect("it is found");

        windows.said(
            7,
            turn,
            &json!({"id": 2, "records": [{"key": "window:7", "kind": "row"}]}),
        );

        assert_eq!(windows.records(), Vec::<Value>::new());
    }

    #[test]
    fn its_key_said_gone_lets_its_record_go() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);

        let moved = windows.said(7, 1, &json!({"id": 2, "changed": [], "gone": ["window:7"]}));

        assert!(moved, "a record gone wasn't taken as moved");
        assert_eq!(windows.records(), Vec::<Value>::new());
    }

    #[test]
    fn a_watch_that_ended_lets_its_record_go() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);

        assert!(windows.ended(7, 1), "its record didn't go with its watch");
        assert_eq!(windows.records(), Vec::<Value>::new());
        assert!(!windows.ended(7, 1), "a record went twice");
    }

    #[test]
    fn a_watch_dropped_and_tried_again_keeps_its_record() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);
        let held = windows.records();

        windows.dropped(7, 1);

        assert_eq!(windows.records(), held, "its record went with its watch");
    }

    #[test]
    fn a_first_watch_dropped_is_waited_on_no_longer() {
        let mut windows = Windows::default();
        let turn = windows.found(7).expect("it is found");
        windows.listed();
        assert!(!windows.all_heard(), "a window not yet heard counted");

        windows.dropped(7, turn);

        assert!(
            windows.all_heard(),
            "a watch dropped still held the start up"
        );
    }

    #[test]
    fn what_an_earlier_following_says_is_passed_over() {
        let mut windows = holding(&[window(7, 1000, false, 10)]);
        assert!(windows.went(7), "the window wasn't followed");
        let again = windows.found(7).expect("it is found again");

        let stale = json!({"id": 2, "records": [window(7, 1000, false, 10)]});
        assert!(
            !windows.said(7, 1, &stale),
            "the earlier following was heard"
        );
        assert!(
            !windows.ended(7, 1),
            "the earlier following's end was heard"
        );
        assert!(!windows.all_heard(), "the new following counted as heard");

        assert!(windows.said(7, again, &stale), "the new following wasn't");
    }

    #[test]
    fn a_window_found_twice_is_followed_once() {
        let mut windows = Windows::default();

        assert_eq!(windows.found(7), Some(1));
        assert_eq!(windows.found(7), None);
        assert_eq!(windows.followed(), [7]);
    }

    #[test]
    fn nothing_found_is_all_heard() {
        assert!(Windows::default().all_heard(), "no window is left to hear");
    }

    #[test]
    fn the_window_touched_last_is_served_first() {
        let windows = holding(&[
            window(1, 1000, true, 30),
            window(2, 3000, false, 10),
            window(3, 2000, false, 20),
        ]);

        assert_eq!(keys(&windows), ["window:2", "window:3", "window:1"]);
    }

    #[test]
    fn of_two_touched_in_one_second_the_focused_is_first() {
        let windows = holding(&[window(1, 1000, false, 30), window(2, 1000, true, 10)]);

        assert_eq!(keys(&windows), ["window:2", "window:1"]);
    }

    #[test]
    fn of_two_alike_the_one_opened_later_is_first() {
        let windows = holding(&[window(1, 1000, false, 10), window(2, 1000, false, 30)]);

        assert_eq!(keys(&windows), ["window:2", "window:1"]);
    }

    #[test]
    fn a_window_that_says_no_whole_number_of_when_is_served_after_those_that_do() {
        let mut unsaid = window(1, 0, true, 0);
        unsaid["touched"] = Value::Null;
        unsaid["since"] = json!("lately");
        let mut halved = window(2, 0, true, 40);
        halved["touched"] = json!(9000.5);
        let windows = holding(&[unsaid, halved, window(3, 1000, false, 10)]);

        assert_eq!(keys(&windows), ["window:3", "window:2", "window:1"]);
    }
}
