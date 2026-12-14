//! When Joel typed a thing, as the page says it over his words: the
//! day and the time of day where his machine is.
//!
//! A record is read back for what he said (Joel, 2026-12-10, as
//! the design's row has it: "can't remember what I said"), and a talk
//! of days said nothing of which day or hour a thing was said in. The
//! row is one of the plain ground's, so the window parts the page at
//! it as it parts a screen at an answer (`outline`): the keys that
//! go from part to part stop over each thing he sent, the list of
//! parts holds it, and the fold under it is said by his own first
//! words where a peer's line over them named it before.
//!
//! pi's log keeps the moment with what was typed, as milliseconds
//! since 1970 began. A log that keeps none has no such row.

use terminal_kit::local::{self, Local};

use super::notes::dated;

/// The row over what he typed at `millis` since 1970 began, as his
/// machine's zone reads the moment: none where the C library can't
/// place it.
pub(super) fn when(millis: i64) -> Option<String> {
    local::at(millis.div_euclid(1_000)).map(|at| said(&at))
}

/// A moment as the row says it: its day as a page of notes names
/// one, then its hour and minute.
fn said(at: &Local) -> String {
    format!("{} {:02}:{:02}", dated(at), at.hour, at.minute)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::talk::Entry;
    use super::super::{Kind, held};
    use super::*;

    #[test]
    fn only_what_he_typed_is_under_when_he_typed_it_and_only_where_the_log_kept_that() {
        let typed = |text: &str, at: Value| {
            json!({"type": "message", "id": "e1",
                "message": {"role": "user", "content": text, "timestamp": at}})
        };
        let kinds = |entry: &Value| -> Vec<Kind> {
            let entry = Entry::of(&entry.to_string(), None).expect("an entry");
            let lines = held(&entry).into_iter();
            lines.map(|(kind, _)| kind).collect()
        };
        let at = || json!(1_733_234_401_000_i64);
        let his = kinds(&typed("Run the gate\n\nThen read it.", at()));
        let lines = [Kind::When, Kind::Person, Kind::Person, Kind::Person];
        assert_eq!(his, lines, "once, over all he sent");
        let undated = kinds(&typed("Run the gate", Value::Null));
        assert_eq!(undated, [Kind::Person], "a log that kept no moment");
        let heard = "[Automated message, no human input: carry on]";
        assert_eq!(kinds(&typed(heard, at())), [Kind::Heard], "not his");
        assert_eq!(kinds(&typed("", at())), [], "nothing typed");
    }

    #[test]
    fn a_moment_is_said_as_its_day_and_its_hour_and_minute() {
        let at = Local {
            year: 2026,
            month: 12,
            day: 4,
            weekday: 5,
            hour: 9,
            minute: 5,
            second: 59,
        };
        assert_eq!(said(&at), "Fri 4 Dec 09:05", "no second, no year");
        // A moment the machine can place is said, whatever its zone:
        // the words themselves are held by the program's own case,
        // which sets the zone it runs in.
        let placed = when(1_733_234_401_000).expect("a moment of 2024 is placed");
        let (day, time) = placed.rsplit_once(' ').expect("a day, then a time");
        assert_eq!(day.split(' ').count(), 3, "a weekday, a number, a month");
        assert_eq!(time.len(), 5, "an hour and a minute: {time}");
    }
}
