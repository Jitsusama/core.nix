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
//! and the next stop asked no one (its round, F1). Its ask closes the
//! hour the counts are read again, the sweep running being the fix
//! itself: held to a fix shown as other lines are, a sweep back stayed
//! open, marked back, until its keeper named a fix for it or a week
//! passed. Each stop after a read is asked of anew however lately the
//! last was, up to [`ASKED_A_DAY`]: a read between two stops proves
//! them two, and held by the day as other asks are, a sweep that
//! stopped again that day was asked of by no one and left no line open.
//! A stop past the day's asks is owed all the same, its line open and
//! saying it was asked of no one, and is asked of the hour an ask of
//! the day frees, if the sweep is still stopped: left unfiled, it was
//! said nowhere (its round, F1).
//! The timer's hour is always told where the counts are kept, or that
//! they are kept nowhere ([`Source`]), so an hour sent by hand and told
//! nothing isn't read as a machine that names no file, which closed the
//! keeper's open ask while the sweep was still stopped.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{Class, Measure, count, unread};
use crate::record::{self, Got};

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

/// What opens the line behind the counts gone unread that says when
/// counts stale or ahead were written.
const WRITTEN: &str = "last written ";

/// What opens the line behind the counts gone unread that names their
/// file.
const FROM: &str = "read from ";

/// Why counts gone unread say nothing, and for counts stale or ahead,
/// when they were written: their age grows by the hour, and that
/// doesn't, so the card says it behind the line.
type Unsaid = (String, Option<String>);

/// Why the counts `read` say nothing at `now`, if they don't.
fn unsaid(read: &Value, now: i64) -> Option<Unsaid> {
    let dated = read
        .get("at")
        .and_then(Value::as_str)
        .and_then(|at| at.parse::<jiff::Timestamp>().ok());
    let Some(dated) = dated else {
        return Some(("the open-work counts aren't dated".to_owned(), None));
    };
    let written = Some(format!("{WRITTEN}{dated}"));
    let at = dated.as_second();
    if now - at > STALE_AFTER {
        let why = format!(
            "the open-work counts are {} h {:02} min old",
            (now - at) / 3600,
            (now - at) % 3600 / 60
        );
        return Some((why, written));
    }
    if at - now > AHEAD_AT_MOST {
        let why = format!(
            "the open-work counts are dated {} min ahead",
            (at - now) / 60
        );
        return Some((why, written));
    }
    None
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

/// What the line saying whether the counts were read says, before why.
const SAYS: &str = "open-work counts the hour couldn't read";

/// The line saying whether the hour read the open work's count, `why`
/// saying what kept it unread where something did, and `written` when
/// counts stale or ahead were written: judged, at one against a target
/// of nought, so its owner is asked the hour the sweep stops, and at
/// nought once the count is read again, which closes that ask. It is no
/// cell's line: a cell measure's ask is filed for each line's owner, so
/// an owner line of the machine's couldn't lay this one to the sweep's
/// keeper (its round, F19).
fn counts_read(why: Option<&str>, written: Option<String>, owner: &str) -> Measure {
    Measure {
        key: UNREAD.to_owned(),
        class: Class::Functional,
        says: why.map_or_else(|| SAYS.to_owned(), |why| format!("{SAYS} ({why})")),
        now: if why.is_some() { 1.0 } else { 0.0 },
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: written.into_iter().collect(),
    }
}

/// Why the counts went unread, as `m`, the line saying whether they
/// were read, says it; none where they were read.
#[must_use]
pub fn why(m: &Measure) -> Option<&str> {
    m.past()?;
    m.says
        .strip_prefix(SAYS)?
        .strip_prefix(" (")?
        .strip_suffix(')')
}

/// The most stops of the sweep its keeper is asked of in a day. Each
/// stop after a read is one of its own, so each is asked of though the
/// last was answered that day; a file that flaps by the hour would
/// otherwise ask twelve times a day what its first asks told. A stop
/// past these is owed and asked of no one until one of them is a day
/// old (`owing::asked_out`).
pub const ASKED_A_DAY: usize = 3;

/// The word the timer's hour is handed where its machine's settings
/// name no file: no path from the root, so it reads as none.
pub const NO_FILE: &str = "none";

/// Where the hour was told the counts are kept.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Source {
    /// Told nothing, as an hour typed by hand is: the timer's is always
    /// told, a file or that there is none.
    #[default]
    Untold,
    /// Told the machine's settings name no file.
    Unkept,
    /// The file, by its path from the root.
    File(String),
}

impl Source {
    /// What `word`, the value after `--open-work`, tells: a path from
    /// the root, or [`NO_FILE`]. None for any other word, which is
    /// neither, so a path mistyped isn't read as no file kept.
    #[must_use]
    pub fn told(word: &str) -> Option<Self> {
        if word == NO_FILE {
            return Some(Self::Unkept);
        }
        word.starts_with('/').then(|| Self::File(word.to_owned()))
    }
}

/// Why the counts went unread in an hour that sends and was told
/// nothing of their file, naming the flag that tells it.
const UNTOLD: &str =
    "this hour was handed no --open-work naming their file, which the timer's always is";

/// Whether `m` is the line of an hour that sends and was told nothing of
/// the file: made by a hand's hour alone, so it is no line gone unread
/// since the timer's hour a week back, which the red lines' fall would
/// otherwise take it for on a machine that names no file.
#[must_use]
pub fn untold(m: &Measure) -> bool {
    m.key == UNREAD && m.says.contains(UNTOLD)
}

/// The file the counts `m` says went unread were to be read from, where
/// the hour read them from one.
#[must_use]
pub fn file(m: &Measure) -> Option<&str> {
    m.behind.iter().find_map(|line| line.strip_prefix(FROM))
}

/// Whether `m` is one of the two lines gone unread, which the card says
/// in words alone: its figure of nought is the keeper's own target, and
/// beside "unjudged", which a read count ends in too, would read as
/// none dropped. So is the third of an hour told nothing of the file,
/// whose nought would read as counts read.
#[must_use]
pub fn unread_alone(m: &Measure) -> bool {
    [OPEN_WORK, ASKS, UNREAD].contains(&m.key.as_str()) && m.says.contains(" (unread: ")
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
    let torn = || -> Unsaid { ("the open-work counts aren't whole JSON".to_owned(), None) };
    let read = counts
        .map_err(|why| (why, None))
        .and_then(|text| serde_json::from_str::<Value>(text).map_err(|_| torn()))
        .and_then(|read| unsaid(&read, now).map_or(Ok(read), Err));
    let read = match read {
        Ok(read) => read,
        Err((why, written)) => {
            return vec![
                unread(line(OPEN_WORK, work.to_owned()), &why),
                unread(line(ASKS, asks.to_owned()), &why),
                counts_read(Some(&why), written, owner),
            ];
        }
    };
    let open = &read["open_work_no_live_owner"];
    let mut says = work.to_owned();
    if let Some(quests) = number(open, "quests") {
        says = format!("{says}, on {quests} hyphae");
    }
    if let Some(pressing) = number(open, "driving_or_active") {
        says = format!("{says}, {pressing} of it on apical or vegetative ones");
    }
    if let Some(skipped) = number(&read, "quests_unread").filter(|n| *n > 0) {
        says = format!("{says}, {skipped} hyphae unread");
    }
    let open = number(open, "count");
    let third = counts_read(open.is_none().then_some(COUNTLESS), None, owner);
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
/// It is read as a quest's record is ([`record::text`]): looked at,
/// opened without waiting on a writer, held to what the look found, and
/// read no further than the bound whatever its size said, where a
/// reader of its own here opened a pipe put at the path since the look
/// and waited on it (its round, F31).
fn file_text(path: &str) -> Result<String, String> {
    let at = Path::new(path);
    let cant = |why: &str| format!("the open-work counts couldn't be read: {why}");
    match record::text(at, || fs::metadata(at), READ_AT_MOST) {
        Got::Text(text, _) => Ok(text),
        Got::Absent => Err(cant("no file is there")),
        Got::Left(why) => Err(cant(&why)),
    }
}

/// The lines, read from the file `from` names, unread with the
/// system's own reason where it can't be; none where the machine's
/// settings name no file, as one with no keeper of the open work names
/// none. Counts gone unread name the file behind their line, for its
/// ask to name: only the machine's settings say where it is. An hour
/// told nothing, as one typed by hand is, shows none either, but one
/// that `sends` keeps the ledger, where a line gone closes its ask: it
/// makes the line saying whether the counts were read, unjudged, so an
/// ask open for a sweep still stopped stays open.
#[must_use]
pub fn read(from: &Source, sends: bool, now: i64, owner: &str) -> Vec<Measure> {
    let path = match from {
        Source::File(path) => path,
        Source::Untold if sends => return vec![unread(counts_read(None, None, owner), UNTOLD)],
        Source::Untold | Source::Unkept => return Vec::new(),
    };
    let read = file_text(path);
    let mut made = lines(read.as_deref().map_err(String::clone), now, owner);
    for line in made.iter_mut().filter(|m| why(m).is_some()) {
        line.behind.insert(0, format!("{FROM}{path}"));
    }
    made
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
                    "open work no live session carries, on 74 hyphae, 58 of it on apical or \
                     vegetative ones, 65 hyphae unread",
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
        assert!(
            super::read(&Source::Unkept, true, NOW, "ORCH").is_empty()
                && super::read(&Source::Untold, false, NOW, "ORCH").is_empty(),
            "a machine whose settings name no file, or a look told nothing, was given lines"
        );
    }

    /// Read as a machine that names no file, an hour sent by hand with
    /// no `--open-work` made no line, and the line gone closed the
    /// keeper's ask while its sweep was still stopped.
    #[test]
    fn an_hour_that_sends_and_is_told_nothing_of_the_file_says_so_unjudged() {
        let untold = super::read(&Source::Untold, true, NOW, "ORCH");
        assert_eq!(
            said(&untold),
            [(
                UNREAD,
                "open-work counts the hour couldn't read (unread: this hour was handed no \
                 --open-work naming their file, which the timer's always is)",
                0.0
            )],
            "an hour that sends, told nothing of the file, made no line saying so"
        );
        assert!(
            untold[0].target.is_none()
                && unread_alone(&untold[0])
                && untold[0].owner == "ORCH"
                && why(&untold[0]).is_none()
                && file(&untold[0]).is_none()
                && super::untold(&untold[0]),
            "the line of an hour told nothing was judged, or named a file: {untold:?}"
        );
        // A line of counts gone unread from a file is no such line.
        let missing = super::lines(Err("no file is there".to_owned()), NOW, "ORCH");
        assert!(
            missing.len() == 3 && !missing.iter().any(super::untold),
            "counts unread from their file read as an hour told nothing: {missing:?}"
        );
    }

    /// A path mistyped after the flag read as no file kept would close
    /// the ask of a sweep still stopped, so only `none` says none.
    #[test]
    fn the_word_after_the_flag_is_a_path_from_the_root_or_none() {
        assert_eq!(
            ["/kept/counts.json", "none", "", "kept/counts.json", "None"].map(Source::told),
            [
                Some(Source::File("/kept/counts.json".to_owned())),
                Some(Source::Unkept),
                None,
                None,
                None,
            ],
            "a word that is no path from the root read as a file, or as none kept"
        );
    }

    /// The counts' age grows by the hour, so the card says when they
    /// were written behind the line, which stays as the stop does.
    #[test]
    fn counts_stale_or_ahead_say_when_they_were_written_behind_their_line() {
        // Written at 22:00, three hours before the hour, then four.
        let stale = |now: i64| lines(Ok(&counts("2026-12-06T22:00:00Z")), now, "ORCH");
        let (first, later) = (stale(NOW), stale(NOW + 3600));
        assert!(
            first[2].says != later[2].says
                && first[2].behind == later[2].behind
                && first[2].behind == ["last written 2026-12-06T22:00:00Z"],
            "one stop said another time written as its counts aged: {first:?} then {later:?}"
        );
        assert_eq!(
            why(&later[2]),
            Some("the open-work counts are 4 h 00 min old"),
            "a stale stop's line didn't say why"
        );
        let ahead = lines(Ok(&counts("2026-12-07T01:05:00Z")), NOW, "ORCH");
        assert_eq!(
            ahead[2].behind,
            ["last written 2026-12-07T01:05:00Z"],
            "counts dated ahead didn't say when they say they were written"
        );
        let torn = lines(Ok("{"), NOW, "ORCH");
        assert_eq!(
            (why(&torn[2]), torn[2].behind.len()),
            (Some("the open-work counts aren't whole JSON"), 0),
            "counts with no date said when they were written, or not why they went unread"
        );
        let read = lines(Ok(&counts("2026-12-07T00:59:00Z")), NOW, "ORCH");
        assert!(
            read.iter()
                .chain(&torn[..2])
                .all(|m| why(m).is_none() && file(m).is_none() && m.behind.is_empty()),
            "counts read, or a line never judged, said why or named a file: {read:?}"
        );
    }

    #[test]
    fn only_a_plain_file_of_the_keepers_size_is_read() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let at = |name: &str| scratch.path().join(name).display().to_string();
        std::fs::write(at("counts.json"), counts("2026-12-07T00:59:00Z")).expect("the counts");
        std::fs::write(at("vast.json"), " ".repeat(64 * 1024 + 1)).expect("a vast file");
        // The keeper's counts padded to the bound, to the byte.
        let mut whole = counts("2026-12-07T00:59:00Z");
        whole.push_str(&" ".repeat(64 * 1024 - whole.len()));
        std::fs::write(at("bound.json"), &whole).expect("a file at the bound");
        let from = |name: &str| super::read(&Source::File(at(name)), false, NOW, "ORCH");
        let kept = from("counts.json");
        assert!(
            kept.len() == 3
                && (kept[0].now - 390.0).abs() < f64::EPSILON
                && kept[2].past().is_none()
                && kept.iter().all(|m| m.behind.is_empty()),
            "the keeper's file wasn't read from where it is kept: {kept:?}"
        );
        let bound = from("bound.json");
        assert!(
            whole.len() == 64 * 1024
                && (bound[0].now - 390.0).abs() < f64::EPSILON
                && bound[2].past().is_none(),
            "a file of the most its keeper may write, to the byte, went unread: {bound:?}"
        );
        // A pipe at the counts' path is refused at the look and never
        // opened; one put there after the look is the shared reader's case.
        let made = std::process::Command::new("mkfifo")
            .arg(at("pipe.json"))
            .status()
            .expect("mkfifo ran");
        assert!(made.success(), "the pipe wasn't made");
        let cases = [
            (
                at("none.json"),
                "the open-work counts couldn't be read: no file is there",
            ),
            (
                at(""),
                "the open-work counts couldn't be read: it isn't a plain file",
            ),
            (
                at("pipe.json"),
                "the open-work counts couldn't be read: it isn't a plain file",
            ),
            (
                at("vast.json"),
                "the open-work counts couldn't be read: it holds more than 65536 bytes",
            ),
        ];
        for (path, why) in cases {
            let read = super::read(&Source::File(path.clone()), true, NOW, "ORCH");
            assert!(
                read.len() == 3
                    && read[..2]
                        .iter()
                        .all(|m| m.says.ends_with(&format!("(unread: {why})")))
                    && read[2].key == UNREAD
                    && read[2].past().is_some(),
                "{path} gave no unread lines saying {why}: {read:?}"
            );
            // Its ask names the file, which only the settings say, and
            // the two lines never judged name nothing.
            assert!(
                file(&read[2]) == Some(path.as_str())
                    && read[2].behind == [format!("read from {path}")]
                    && read[..2].iter().all(|m| m.behind.is_empty()),
                "counts unread at {path} didn't name their file behind their line: {read:?}"
            );
        }
        // Stale counts name their file first, then when they were written.
        std::fs::write(at("stale.json"), counts("2026-12-06T22:00:00Z")).expect("stale counts");
        let stale = from("stale.json");
        assert_eq!(
            stale[2].behind,
            [
                format!("read from {}", at("stale.json")),
                "last written 2026-12-06T22:00:00Z".to_owned(),
            ],
            "stale counts didn't name their file and when they were written"
        );
    }
}
