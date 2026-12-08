//! One hurt he said more than once is one miss, not as many as the times
//! he said it. On 7 December five lines within nine minutes were one hurt,
//! a review held for a second word, and each asked its owner for a test
//! of its own. `--same OTHER` says the miss at `--miss` is one hurt with
//! the miss at OTHER, which carries it: the line keeps the carrier's time
//! as `same`, and reads to every reader of a miss as one its owner said
//! was none, with that for its why, so it is shown a day and asked of no
//! one, while the carrier stays open and is asked once. The line still
//! says it was a hurt, as `same` names where that hurt is counted. Only
//! one step is kept: a miss that is itself carried carries none, and one
//! that carries others is laid on no other, so no reader follows a chain
//! to find the one that is asked. `--open` takes it back, as it does any
//! word that closed a miss.

use super::{Said, Saying, owned, stamp_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use terminal_kit::{Exit, Failure};

/// What a line can't hold beside being one hurt with another.
const RIVALS: [&str; 3] = ["test", "fixed", "fixed_at_ms"];

/// Why a miss carried by the one at `by` asks nothing of its own, as its
/// line's `none` says.
fn why(by: &str) -> String {
    format!("one hurt with the miss at {by}, which carries it")
}

/// What is `said` of a miss once `--same` is weighed with it: the miss
/// that carries it, as `given` names it, in place of a test, a reason or
/// a how, never beside one, and with no fix, which is the carrier's to
/// name when `fixing` is asked too.
pub(super) fn asked<'a>(
    given: &'a BTreeMap<&str, String>,
    said: Option<Said<'a>>,
    fixing: bool,
    at_ms: i64,
) -> Result<Option<Said<'a>>, String> {
    let Some(by) = given.get("--same") else {
        return Ok(said);
    };
    let by = by.trim();
    if said.is_some() {
        return Err("--same stands in place of a test, a reason or a how, not beside one".into());
    }
    if !owned::plain(by) {
        return Err("--same names the miss that carries it, by its time".into());
    }
    if fixing {
        return Err(
            "--same leaves the fix to the miss that carries it, so it takes no --fix".into(),
        );
    }
    Ok(Some(Said::Same { by, at_ms }))
}

/// Puts on a miss's `line` that it is one hurt with the miss at `by`,
/// said at `at_ms`, in place of a test or a how, and says whether the
/// line said so already.
pub(super) fn folded(line: &mut Value, by: &str, at_ms: i64) -> bool {
    let why = why(by);
    let already = line["same"].as_str() == Some(by)
        && line["none"].as_str() == Some(why.as_str())
        && line["none_at_ms"].is_i64()
        && RIVALS.iter().all(|rival| line.get(rival).is_none());
    if already {
        return true;
    }
    if let Some(fields) = line.as_object_mut() {
        for rival in RIVALS {
            fields.remove(rival);
        }
    }
    line["none"] = json!(why);
    line["none_at_ms"] = json!(at_ms);
    line["same"] = json!(by);
    false
}

/// How a miss reads once it is said to be one hurt with the miss at `by`.
pub(super) fn says(by: &str) -> String {
    format!("is one hurt with the miss at {by}, which carries it")
}

/// The time, as its line in `before` has it, of the miss `said` to carry
/// the one at `at`, or none where nothing of the kind is said: named by
/// its time whole or, as an ask shows it, by its clock time in the day
/// before `now_ms`.
///
/// # Errors
///
/// Not found, where no one miss in the ledger, `name`, is at that time;
/// asked wrongly, where it is the miss itself, is itself carried by
/// another, or the miss at `at` carries one.
pub(super) fn carrier(
    said: Option<Said<'_>>,
    before: &str,
    at: &str,
    now_ms: i64,
    name: &str,
) -> Result<Option<String>, Failure> {
    let Some(Said::Same { by, .. }) = said else {
        return Ok(None);
    };
    let by = stamp_of(before, by, now_ms, name)?;
    let wrongly = |what: String, instead: &str| Failure::new(Exit::Usage, what).try_this(instead);
    if by == at {
        let what = format!("the miss at {at} is the one named to carry it");
        return Err(wrongly(what, "the time of another miss of the same hurt"));
    }
    let lines: Vec<Value> = before
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let found: Vec<&Value> = lines
        .iter()
        .filter(|line| line["at"].as_str() == Some(by.as_str()))
        .collect();
    let &[carrying] = &found[..] else {
        let what = format!("{} misses in {name} are at {by}, not one", found.len());
        return Err(Failure::new(Exit::NotFound, what).try_this("its time as its line has it"));
    };
    if let Some(other) = carrying["same"].as_str() {
        let what = format!("the miss at {by} is itself one hurt with the miss at {other}");
        return Err(wrongly(
            what,
            "--same with the time of the one that carries both",
        ));
    }
    let rides = lines.iter().find(|line| line["same"].as_str() == Some(at));
    if let Some(rider) = rides.and_then(|line| line["at"].as_str()) {
        let what =
            format!("the miss at {at} carries the one at {rider}, so it is laid on no other");
        return Err(wrongly(
            what,
            "--same on the one it carries first, naming the new carrier",
        ));
    }
    Ok(Some(by))
}

/// What's said, with the miss that carries it named as its line has it,
/// `by`, where one is.
pub(super) fn carried<'a>(saying: Saying<'a>, by: Option<&'a str>) -> Saying<'a> {
    match (saying.said, by) {
        (Some(Said::Same { at_ms, .. }), Some(by)) => Saying {
            said: Some(Said::Same { by, at_ms }),
            ..saying
        },
        _ => saying,
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{AT, flags, ledger};
    use super::super::{name_in, name_in_at, named};
    use super::*;
    use std::fs;
    use std::path::Path;

    const CARRIER: &str = "2026-11-14T17:15:36-05:00";

    /// Each line of the ledger at `path`, read.
    fn read(path: &Path) -> Vec<Value> {
        fs::read_to_string(path)
            .expect("the ledger")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a line"))
            .collect()
    }

    /// A ledger line of a miss at `at`, with `more` fields after its time.
    fn miss(at: &str, more: &str) -> String {
        format!("{{\"at\":\"{at}\",\"owner\":\"XL4N3E\"{more}}}\n")
    }

    #[test]
    fn a_miss_said_one_with_another_reads_as_none_and_leaves_its_carrier_open() {
        // On 7 December five lines in nine minutes were one hurt, and each
        // asked its owner for a test of its own.
        let text = [miss(CARRIER, ""), miss(AT, ",\"test\":\"core a b\"")].concat();
        let path = ledger("same", &text);
        let said = named(&flags(&path, &[("--same", CARRIER)])).expect("said");
        assert!(said.contains(CARRIER), "it didn't name its carrier: {said}");
        let kept = fs::read_to_string(&path).expect("the ledger");
        assert_eq!(
            kept.lines().next(),
            Some(miss(CARRIER, "").trim()),
            "the carrier's line changed"
        );
        let lines = read(&path);
        let why = format!("one hurt with the miss at {CARRIER}, which carries it");
        assert_eq!(
            (&lines[1]["same"], &lines[1]["none"], &lines[1]["test"]),
            (&json!(CARRIER), &json!(why), &Value::Null),
            "the miss doesn't read as none, naming its carrier: {}",
            lines[1]
        );
        assert!(
            lines[1]["none_at_ms"].is_i64(),
            "the miss has no time it was said, so cadence would hold it open: {}",
            lines[1]
        );
        let again = named(&flags(&path, &[("--same", CARRIER)])).expect("said again");
        assert!(
            again.contains("already"),
            "saying it twice said nothing of it: {again}"
        );
        assert_eq!(read(&path), lines, "saying it twice changed the ledger");
    }

    #[test]
    fn a_carrier_is_named_by_its_clock_time_as_an_ask_shows_it() {
        let now_ms = "2026-11-14T20:00:00-05:00"
            .parse::<jiff::Timestamp>()
            .expect("a time")
            .as_millisecond();
        let path = ledger("same-clock", &[miss(CARRIER, ""), miss(AT, "")].concat());
        let same = Said::Same {
            by: "17:15",
            at_ms: now_ms,
        };
        name_in_at(&path, "17:24", same, now_ms).expect("named by clock times");
        let lines = read(&path);
        assert_eq!(
            lines[1]["same"],
            json!(CARRIER),
            "the line doesn't keep its carrier's time whole: {}",
            lines[1]
        );
        assert_eq!(
            lines[0].get("same"),
            None,
            "the carrier was laid on another: {}",
            lines[0]
        );
    }

    #[test]
    fn a_miss_is_laid_only_on_one_other_miss_that_nothing_carries() {
        let third = "2026-11-14T17:30:00-05:00";
        let rides = format!(",\"same\":\"{CARRIER}\",\"none\":\"x\",\"none_at_ms\":1");
        let text = [miss(CARRIER, ""), miss(AT, ""), miss(third, &rides)].concat();
        let path = ledger("same-refused", &text);
        for (at, by, exit, what) in [
            (AT, AT, Exit::Usage, "itself"),
            (
                AT,
                "2026-11-14T09:00:00-05:00",
                Exit::NotFound,
                "a time with no miss",
            ),
            (AT, third, Exit::Usage, "a miss another carries"),
            (
                CARRIER,
                AT,
                Exit::Usage,
                "another, by one that carries a miss",
            ),
        ] {
            let same = Said::Same { by, at_ms: 1 };
            let failed = name_in(&path, at, same).expect_err("it was laid there");
            assert_eq!(
                failed.exit.code(),
                exit.code(),
                "a miss laid on {what} wasn't refused as it should be: {}",
                failed.what
            );
            assert_eq!(
                fs::read_to_string(&path).expect("the ledger"),
                text,
                "a miss laid on {what}: the ledger was changed"
            );
        }
        let failed = name_in(
            &path,
            AT,
            Said::Same {
                by: third,
                at_ms: 1,
            },
        )
        .expect_err("laid");
        assert!(
            failed.what.contains(CARRIER),
            "the refusal doesn't name the miss that carries both: {}",
            failed.what
        );
    }

    #[test]
    fn a_carrier_said_beside_another_word_or_a_fix_or_not_plainly_is_refused() {
        let path = ledger("same-beside", &[miss(CARRIER, ""), miss(AT, "")].concat());
        for (given, what) in [
            (
                &[("--same", CARRIER), ("--none", "no pain")][..],
                "a reason",
            ),
            (&[("--same", CARRIER), ("--test", "core a b")][..], "a test"),
            (&[("--same", CARRIER), ("--fixed", "x")][..], "a how"),
            (&[("--same", CARRIER), ("--open", "x")][..], "an opening"),
            (&[("--same", CARRIER), ("--fix", "core #1")][..], "a fix"),
            (&[("--same", "  ")][..], "no time"),
            (&[("--same", "a\nb")][..], "a time of two lines"),
        ] {
            let failed = named(&flags(&path, given)).expect_err("it was taken");
            assert!(
                matches!(failed.exit, Exit::Usage),
                "a carrier beside {what} wasn't refused as usage: {}",
                failed.what
            );
        }
        let written = [("--same", CARRIER), ("--owner", "XL4N3E"), ("--what", "w")];
        let mut given = flags(&path, &written);
        given.insert("--miss", "2026-11-14T18:00:00-05:00".to_owned());
        let failed = named(&given).expect_err("a miss was written as another's");
        assert!(
            matches!(failed.exit, Exit::Usage) && failed.what.contains("once it's written"),
            "a miss written as one with another wasn't refused for that: {}",
            failed.what
        );
        assert_eq!(
            read(&path).len(),
            2,
            "a miss written as one with another was written all the same"
        );
    }

    #[test]
    fn a_miss_laid_on_another_is_taken_off_by_opening_it_or_naming_its_test() {
        let path = ledger("same-off", &[miss(CARRIER, ""), miss(AT, "")].concat());
        named(&flags(&path, &[("--same", CARRIER)])).expect("said");
        named(&flags(&path, &[("--open", "another hurt after all")])).expect("opened");
        let opened = &read(&path)[1];
        assert_eq!(
            (
                opened.get("same"),
                opened.get("none"),
                opened.get("none_at_ms")
            ),
            (None, None, None),
            "an opened miss is still laid on its carrier: {opened}"
        );
        assert_eq!(
            opened["reopened_from"]["same"],
            json!(CARRIER),
            "the opening lost what it took back: {opened}"
        );
        named(&flags(&path, &[("--same", CARRIER)])).expect("said again");
        for (word, value, field) in [
            ("--test", "core a b", "test"),
            ("--none", "he was teasing", "none"),
            ("--fixed", "a page says so", "fixed"),
        ] {
            named(&flags(&path, &[("--same", CARRIER)])).expect("laid on its carrier");
            named(&flags(&path, &[(word, value)])).expect("another word said");
            let line = &read(&path)[1];
            assert_eq!(
                (line.get("same"), &line[field]),
                (None, &json!(value)),
                "{word} said after didn't take the carrier's place: {line}"
            );
        }
    }
}
