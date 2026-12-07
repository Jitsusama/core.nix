//! Open work, and asks of Joel's, that no live session carries, as the
//! keeper of the open work counts them into a file the machine's
//! settings name. Joel, 6 December 19:00: "we have to not drop any
//! balls". The card counted the quests no session sits on and said
//! nothing of the plan items and asks left open on them, so a ball
//! dropped with its session never reached it. Both lines are shown and
//! never judged here: the counts are another session's read, and it
//! holds them to its own target. Whether the open work's count was read
//! at all is cadence's own to judge, so a third line says it each hour a
//! file is named, past its target where the count went unread: a keeper
//! that stops is the drop these lines are for, and two unjudged lines
//! saying unread asked no one. It is made read or not, and asked of its
//! owner whole: made only while past its target, its ask never closed
//! once the counts were read again, since no line was left to say so,
//! and the next stop asked no one (its round, F1).

use std::fs;
use std::io::Read;

use serde_json::Value;

use super::{Class, Measure, count, unread};

/// The key of the count of open plan items no live session carries.
pub const OPEN_WORK: &str = "open-work-uncarried";

/// The key of the count of Joel's asks no live session carries.
pub const ASKS: &str = "asks-uncarried";

/// The key of the line saying whether the open work's count was read.
pub const UNREAD: &str = "open-work-unread";

/// The most the file may hold and be read, in bytes: its keeper writes
/// under one kibibyte, and a path the settings point anywhere is read
/// whole before the card is made.
const READ_AT_MOST: u64 = 64 * 1024;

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

/// Why the open work's count went unread in a file whole and fresh.
const COUNTLESS: &str = "the open-work counts name no count of open work";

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

/// The line saying whether the hour read the open work's count, `why`
/// saying what kept it unread where something did: judged, at one
/// against a target of nought, so its owner is asked the hour the sweep
/// stops, and at nought once the count is read again, which closes that
/// ask as any measure back within its target does. It is no cell's
/// line: a cell measure's ask is filed for each line's owner, so an
/// owner line of the machine's couldn't lay this one to the sweep's
/// keeper (its round, F19).
fn counts_read(why: Option<&str>, owner: &str) -> Measure {
    let says = "open-work counts the hour couldn't read";
    Measure {
        key: UNREAD.to_owned(),
        class: Class::Functional,
        says: why.map_or_else(|| says.to_owned(), |why| format!("{says} ({why})")),
        now: if why.is_some() { 1.0 } else { 0.0 },
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: Vec::new(),
    }
}

/// Whether `m` is one of the two lines gone unread, which the card says
/// in words alone: its figure of nought is the keeper's own target, and
/// beside "unjudged", which a read count ends in too, would read as
/// none dropped.
#[must_use]
pub fn unread_alone(m: &Measure) -> bool {
    (m.key == OPEN_WORK || m.key == ASKS) && m.says.contains(" (unread: ")
}

/// The whole number `read` gives under `field`.
fn number(read: &Value, field: &str) -> Option<usize> {
    let n = read.get(field).and_then(Value::as_u64)?;
    usize::try_from(n).ok()
}

/// The two lines from `counts`, the keeper's file as text, or why it
/// couldn't be read, at `now` in seconds, each owned by `owner` and never
/// judged: unread, saying why, when the file is missing, torn, undated,
/// stale or ahead, or names no count for it. A third, judged, says
/// whether the open work's count was read (`UNREAD`): past its target
/// where the file says nothing or, whole and fresh, names no such count,
/// as a sweep whose counting failed and whose writing still runs leaves
/// it. The asks' count unread alone asks no one: it is checked by hand,
/// and its keeper says so. The open work says how
/// many quests it lies on, how much of it is on quests being driven or
/// active, and how many quests the sweep left unread, and the asks the
/// day they were last checked, or that they name none, each only where
/// the file gives a number or a date: its words are another session's,
/// and none of them goes onto the card.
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
                counts_read(Some(&why), owner),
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
    let open = number(open, "count");
    let third = counts_read(open.is_none().then_some(COUNTLESS), owner);
    let work = figured(line(OPEN_WORK, says), open);
    let asked = &read["asks_no_live_owner"];
    let Some(n) = number(asked, "count") else {
        return vec![work, unread(line(ASKS, asks.to_owned()), NAMELESS), third];
    };
    // A count with no day it was checked looked the freshest of all.
    let as_of = asked
        .get("as_of")
        .and_then(Value::as_str)
        .and_then(|day| day.parse::<jiff::civil::Date>().ok());
    let says = as_of.map_or_else(
        || format!("{asks}, last checked on no day they name"),
        |day| format!("{asks}, last checked {day}"),
    );
    vec![work, figured(line(ASKS, says), Some(n)), third]
}

/// The text of the file at `path`, or why it couldn't be read: one that
/// is no plain file, as a pipe with no writer is, or is far past what
/// its keeper writes, would hold the whole hour's card while it read.
/// The path is asked first, since opening a pipe waits on its writer;
/// then what was opened is asked again, which the path may name no
/// more, and read no further than the bound whatever its size said.
fn file_text(path: &str) -> Result<String, String> {
    let cant =
        |err: std::io::Error| format!("the open-work counts couldn't be read: {}", err.kind());
    let past = || format!("the open-work counts are past {} KiB", READ_AT_MOST / 1024);
    let plain = |about: &fs::Metadata| -> Result<(), String> {
        if !about.is_file() {
            return Err("the open-work counts aren't a plain file".to_owned());
        }
        if about.len() > READ_AT_MOST {
            return Err(past());
        }
        Ok(())
    };
    plain(&fs::metadata(path).map_err(cant)?)?;
    let file = fs::File::open(path).map_err(cant)?;
    plain(&file.metadata().map_err(cant)?)?;
    let mut text = String::new();
    file.take(READ_AT_MOST + 1)
        .read_to_string(&mut text)
        .map_err(cant)?;
    if u64::try_from(text.len()).is_ok_and(|read| read > READ_AT_MOST) {
        return Err(past());
    }
    Ok(text)
}

/// The lines, read from the file at `path`, unread with the
/// system's own reason where it can't be; none where the machine's
/// settings name no file, as one with no keeper of the open work names
/// none.
#[must_use]
pub fn read(path: Option<&str>, now: i64, owner: &str) -> Vec<Measure> {
    let Some(path) = path else {
        return Vec::new();
    };
    let read = file_text(path);
    lines(read.as_deref().map_err(String::clone), now, owner)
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
    fn the_keepers_counts_are_two_lines_never_judged_and_one_saying_they_were_read() {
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
                (UNREAD, "open-work counts the hour couldn't read", 0.0),
            ],
            "the counts were read as other figures, or the file's own words were said"
        );
        assert!(
            read[..2]
                .iter()
                .all(|m| m.target.is_none() && m.owner == "ORCH" && m.behind.is_empty()),
            "a count of another session's was judged here: {read:?}"
        );
        // Made though read, within its target, and asked whole of its
        // owner: a line gone the hour the counts came back closed no ask.
        assert!(
            read[2].target == Some(0.0)
                && read[2].past().is_none()
                && read[2].owner == "ORCH"
                && crate::hour::owing::asked_whole(&read[2]),
            "counts read made no line within its target, or one no owner line can lay: {read:?}"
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
                    (
                        UNREAD,
                        format!("open-work counts the hour couldn't read ({why})").as_str(),
                        1.0
                    ),
                ],
                "counts that say nothing were read as a figure, or made no line of their own"
            );
            assert!(
                read[..2].iter().all(unread_alone)
                    && !unread_alone(&read[2])
                    && read[2].past().is_some()
                    && read[2].owner == "ORCH"
                    && crate::hour::owing::asked_whole(&read[2]),
                "an hour the counts said nothing asked no one: {read:?}"
            );
        }
        // Two hours old, or a minute ahead, each to the second, is read.
        for at in ["2026-12-06T23:00:00Z", "2026-12-07T01:01:00Z"] {
            let fresh = lines(Ok(&counts(at)), NOW, "ORCH");
            assert!(
                fresh.len() == 3
                    && (fresh[0].now - 390.0).abs() < f64::EPSILON
                    && !fresh.iter().any(unread_alone)
                    && fresh[2].past().is_none(),
                "counts dated {at} went unread, or made a line past its target: {fresh:?}"
            );
        }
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
                // The asks' count alone unread asks no one.
                (UNREAD, "open-work counts the hour couldn't read", 0.0),
            ],
            "a count left out took the other with it, or a field that is no number or \
             date was said"
        );
        assert!(
            unread_alone(&read[1]) && !unread_alone(&read[0]),
            "a count the file leaves out wasn't told from one it gives"
        );
        // A file whole and fresh that names no count of open work, or one
        // that is no whole number, is a sweep whose counting stopped.
        for count in [Value::Null, serde_json::json!("390"), serde_json::json!(-1)] {
            let mut countless = partial.clone();
            countless["open_work_no_live_owner"]["count"] = count.clone();
            let read = lines(Ok(&countless.to_string()), NOW, "ORCH");
            assert!(
                read.len() == 3
                    && read[..2].iter().all(unread_alone)
                    && read[2].past().is_some()
                    && read[2].says
                        == "open-work counts the hour couldn't read (the open-work counts \
                            name no count of open work)",
                "a fresh file whose count of open work is {count} asked no one: {read:?}"
            );
        }
        // A count with no day it was checked says so, where it said nothing.
        partial["asks_no_live_owner"]["count"] = serde_json::json!(23);
        let undated = lines(Ok(&partial.to_string()), NOW, "ORCH");
        assert_eq!(
            said(&undated[1..2]),
            [(
                ASKS,
                "Joel's asks no live session carries, last checked on no day they name",
                23.0
            )],
            "asks dated by words read as dated, or as freshly checked"
        );
        assert_eq!(
            super::read(None, NOW, "ORCH"),
            Vec::<Measure>::new(),
            "a machine whose settings name no file was given lines"
        );
    }

    #[test]
    fn only_a_plain_file_of_the_keepers_size_is_read() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let at = |name: &str| scratch.path().join(name).display().to_string();
        std::fs::write(at("counts.json"), counts("2026-12-07T00:59:00Z")).expect("the counts");
        std::fs::write(at("vast.json"), " ".repeat(64 * 1024 + 1)).expect("a vast file");
        let kept = super::read(Some(&at("counts.json")), NOW, "ORCH");
        assert!(
            kept.len() == 3
                && (kept[0].now - 390.0).abs() < f64::EPSILON
                && kept[2].past().is_none(),
            "the keeper's file wasn't read from where it is kept: {kept:?}"
        );
        // A pipe at the counts' path: opened, it would wait for a writer.
        let made = std::process::Command::new("mkfifo")
            .arg(at("pipe.json"))
            .status()
            .expect("mkfifo ran");
        assert!(made.success(), "the pipe wasn't made");
        let cases = [
            (at("none.json"), "the open-work counts couldn't be read: "),
            (at(""), "the open-work counts aren't a plain file"),
            (at("pipe.json"), "the open-work counts aren't a plain file"),
            (at("vast.json"), "the open-work counts are past 64 KiB"),
        ];
        for (path, why) in cases {
            let read = super::read(Some(&path), NOW, "ORCH");
            assert!(
                read.len() == 3
                    && read[..2]
                        .iter()
                        .all(|m| m.says.contains(&format!("(unread: {why}")))
                    && read[2].key == UNREAD
                    && read[2].past().is_some(),
                "{path} gave no unread lines saying {why}: {read:?}"
            );
        }
    }
}
