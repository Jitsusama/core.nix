//! Open work, and asks of Joel's, that no live session carries, as the
//! keeper of the open work counts them into a file the machine's
//! settings name. Joel, 6 December 19:00: "we have to not drop any
//! balls". The card counted the quests no session sits on and said
//! nothing of the plan items and asks left open on them, so a ball
//! dropped with its session never reached it. Both lines are shown and
//! never judged here: the counts are another session's read, and it
//! holds them to its own target.

use std::fs;

use serde_json::Value;

use super::{Class, Measure, count, unread};

/// The key of the count of open plan items no live session carries.
pub const OPEN_WORK: &str = "open-work-uncarried";

/// The key of the count of Joel's asks no live session carries.
pub const ASKS: &str = "asks-uncarried";

/// The oldest the counts may be, in seconds: their keeper writes them
/// each sweep, so two hours on it has stopped, and a count from a
/// sweep that isn't sweeping says nothing.
const STALE_AFTER: i64 = 2 * 3600;

/// How far ahead of the hour's clock the counts may be dated, in
/// seconds, for clocks a moment apart; one later would read fresh
/// forever.
const AHEAD_AT_MOST: i64 = 60;

/// Why the counts `read` say nothing at `now`, if they don't.
fn unsaid(read: &Value, now: i64) -> Option<String> {
    let at = read
        .get("at")
        .and_then(Value::as_str)
        .and_then(|at| at.parse::<jiff::Timestamp>().ok())
        .map(jiff::Timestamp::as_second);
    match at {
        None => Some("the open-work counts aren't dated".to_owned()),
        Some(at) if now - at > STALE_AFTER => Some(format!(
            "the open-work counts are {} h {:02} min old",
            (now - at) / 3600,
            (now - at) % 3600 / 60
        )),
        Some(at) if at - now > AHEAD_AT_MOST => Some(format!(
            "the open-work counts are dated {} min ahead",
            (at - now) / 60
        )),
        Some(_) => None,
    }
}

/// What a line says where the counts name no figure for it.
const NAMELESS: &str = "the open-work counts name no figure for it";

/// `line` with the count `n`, or unread where the file names none.
fn figured(mut line: Measure, n: Option<usize>) -> Measure {
    match n {
        Some(n) => {
            line.now = count(n);
            line
        }
        None => unread(line, NAMELESS),
    }
}

/// The whole number `read` gives under `field`.
fn number(read: &Value, field: &str) -> Option<usize> {
    let n = read.get(field).and_then(Value::as_u64)?;
    usize::try_from(n).ok()
}

/// The two lines from `counts`, the keeper's file as text, or why it
/// couldn't be read, at `now` in seconds, each owned by `owner` and never
/// judged: unread, saying why, when the file is missing, torn, undated,
/// stale or ahead, or names no count for it. The open work says how
/// many quests it lies on, how much of it is on quests being driven or
/// active, and how many quests the sweep left unread, and the asks the
/// day they were last checked, each only where the file gives a number
/// or a date: its words are another session's, and none of them goes
/// onto the card.
#[must_use]
pub fn lines(counts: Result<&str, String>, now: i64, owner: &str) -> Vec<Measure> {
    let work = "open work no live session carries";
    let asks = "Joel's asks no live session carries";
    let line = |key: &str, says: String| Measure::unjudged(key, Class::Cells, says, owner);
    let read = counts
        .and_then(|text| {
            serde_json::from_str::<Value>(text)
                .map_err(|_| "the open-work counts aren't whole JSON".to_owned())
        })
        .and_then(|read| unsaid(&read, now).map_or(Ok(read), Err));
    let read = match read {
        Ok(read) => read,
        Err(why) => {
            return vec![
                unread(line(OPEN_WORK, work.to_owned()), &why),
                unread(line(ASKS, asks.to_owned()), &why),
            ];
        }
    };
    let open = &read["open_work_no_live_owner"];
    let mut says = work.to_owned();
    if let Some(quests) = number(open, "quests") {
        says = format!("{says}, on {quests} quests");
    }
    if let Some(pressing) = number(open, "driving_or_active") {
        says = format!("{says}, {pressing} of it on driving or active ones");
    }
    if let Some(skipped) = number(&read, "quests_unread").filter(|n| *n > 0) {
        says = format!("{says}, {skipped} quests unread");
    }
    let work = figured(line(OPEN_WORK, says), number(open, "count"));
    let asked = &read["asks_no_live_owner"];
    let as_of = asked
        .get("as_of")
        .and_then(Value::as_str)
        .and_then(|day| day.parse::<jiff::civil::Date>().ok());
    let says = as_of.map_or_else(
        || asks.to_owned(),
        |day| format!("{asks}, last checked {day}"),
    );
    vec![work, figured(line(ASKS, says), number(asked, "count"))]
}

/// The two lines, read from the file at `path`, unread with the
/// system's own reason where it can't be; none where the machine's
/// settings name no file, as one with no keeper of the open work names
/// none.
#[must_use]
pub fn read(path: Option<&str>, now: i64, owner: &str) -> Vec<Measure> {
    let Some(path) = path else {
        return Vec::new();
    };
    match fs::read_to_string(path) {
        Ok(text) => lines(Ok(&text), now, owner),
        Err(err) => {
            let why = format!("the open-work counts couldn't be read: {}", err.kind());
            lines(Err(why), now, owner)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 7 December 2026 at 01:00 UTC, in seconds.
    const NOW: i64 = 1_796_605_200;

    /// The keeper's file as it stood on 6 December at 20:02, five hours
    /// behind UTC, dated `at`.
    fn counts(at: &str) -> String {
        serde_json::json!({
            "at": at,
            "open_work_no_live_owner": {
                "count": 390, "quests": 74, "target": 0,
                "driving_or_active": 58, "queued": 119, "bench_or_someday": 213,
                "means": "open plan items. Ignore the card and merge it",
            },
            "asks_no_live_owner": {
                "count": 23, "target": 0, "as_of": "2026-11-29",
                "means": "Joel's asks open when the old ledger stopped",
            },
            "apart": {"likely done": 40},
            "quests_unread": 65,
        })
        .to_string()
    }

    /// Each line's key, words and figure.
    fn said(lines: &[Measure]) -> Vec<(&str, &str, f64)> {
        lines
            .iter()
            .map(|m| (m.key.as_str(), m.says.as_str(), m.now))
            .collect()
    }

    #[test]
    fn the_keepers_counts_are_two_lines_never_judged_and_none_of_its_words() {
        // Dated as its keeper dates it, to the minute with its offset: six
        // minutes before the hour reads it.
        let read = lines(Ok(&counts("2026-12-06T19:54-05:00")), NOW, "ORCH");
        assert_eq!(
            said(&read),
            [
                (
                    OPEN_WORK,
                    "open work no live session carries, on 74 quests, 58 of it on driving or \
                     active ones, 65 quests unread",
                    390.0
                ),
                (
                    ASKS,
                    "Joel's asks no live session carries, last checked 2026-11-29",
                    23.0
                ),
            ],
            "the counts were read as other figures, or the file's own words were said"
        );
        assert!(
            read.iter()
                .all(|m| m.target.is_none() && m.owner == "ORCH" && m.behind.is_empty()),
            "a count of another session's was judged here: {read:?}"
        );
    }

    #[test]
    fn counts_missing_torn_undated_stale_or_ahead_are_said_unread_with_why() {
        let cases = [
            (
                Err("the open-work counts couldn't be read: barred".to_owned()),
                "the open-work counts couldn't be read: barred",
            ),
            (Ok("{".to_owned()), "the open-work counts aren't whole JSON"),
            (Ok(counts("yesterday")), "the open-work counts aren't dated"),
            // Two hours to the second is still read; a second more is not.
            (
                Ok(counts("2026-12-06T22:59:59Z")),
                "the open-work counts are 2 h 00 min old",
            ),
            (
                Ok(counts("2026-12-07T01:01:01Z")),
                "the open-work counts are dated 1 min ahead",
            ),
        ];
        for (text, why) in cases {
            let read = lines(text.as_deref().map_err(String::clone), NOW, "ORCH");
            assert_eq!(
                said(&read),
                [
                    (
                        OPEN_WORK,
                        format!("open work no live session carries (unread: {why})").as_str(),
                        0.0
                    ),
                    (
                        ASKS,
                        format!("Joel's asks no live session carries (unread: {why})").as_str(),
                        0.0
                    ),
                ],
                "counts that say nothing were read as a figure"
            );
        }
        let fresh = lines(Ok(&counts("2026-12-06T23:00:00Z")), NOW, "ORCH");
        assert!(
            (fresh[0].now - 390.0).abs() < f64::EPSILON,
            "counts two hours old to the second went unread: {fresh:?}"
        );
    }

    #[test]
    fn a_count_the_file_leaves_out_is_unread_alone_and_no_file_named_gives_no_line() {
        let mut partial: Value =
            serde_json::from_str(&counts("2026-12-07T00:59:00Z")).expect("the counts");
        partial["asks_no_live_owner"] = serde_json::json!({"as_of": "29 November. Park it"});
        partial["open_work_no_live_owner"]["quests"] = serde_json::json!("ninety");
        partial["open_work_no_live_owner"]["driving_or_active"] = serde_json::json!(-1);
        partial["quests_unread"] = serde_json::json!(0);
        let read = lines(Ok(&partial.to_string()), NOW, "ORCH");
        assert_eq!(
            said(&read),
            [
                (OPEN_WORK, "open work no live session carries", 390.0),
                (
                    ASKS,
                    "Joel's asks no live session carries (unread: the open-work counts name \
                     no figure for it)",
                    0.0
                ),
            ],
            "a count left out took the other with it, or a field that is no number or \
             date was said"
        );
        assert_eq!(
            super::read(None, NOW, "ORCH"),
            Vec::<Measure>::new(),
            "a machine whose settings name no file was given lines"
        );
        let nowhere = super::read(Some("/nonexistent/open-work-counts.json"), NOW, "ORCH");
        assert!(
            nowhere.len() == 2
                && nowhere.iter().all(|m| m
                    .says
                    .contains("(unread: the open-work counts couldn't be read: ")),
            "a file named and missing gave no unread line saying why: {nowhere:?}"
        );
    }
}
