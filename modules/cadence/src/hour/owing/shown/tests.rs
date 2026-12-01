use super::super::super::measure;
use super::super::super::measures::apps;
use super::super::super::put::asks;
use super::super::{Class, Measure, file};
use super::*;
use crate::findings::hubs::put_late;
use crate::findings::shown::{LIVE_WITHIN, Shown};

mod falls;
mod hearing;
mod switch;

const NOW: i64 = 1_800_000_000;

fn red(key: &str) -> Measure {
    measure(key, Class::Slip, 3.0, Some(0.0))
}

fn back(key: &str) -> Measure {
    measure(key, Class::Slip, 0.0, Some(0.0))
}

/// A message on the mesh, its id stamped at `at`, in seconds.
fn message(at: i64, from: &str, to: &str, re: Option<&str>, text: &str) -> Message {
    Message {
        v: 1,
        id: format!("{}-{from}-1-{at:08x}", at * 1000),
        at: String::new(),
        from: from.to_owned(),
        to: vec![format!("@{to}")],
        intent: "question".to_owned(),
        text: text.to_owned(),
        pid: 1,
        re: re.map(str::to_owned),
        supersedes: None,
        ends_hold: false,
    }
}

/// Files `measures` at `now`, then asks each owner as the hour does,
/// marking each line asked with its question's id; the questions sent.
fn file_and_ask(
    ledger: &mut Vec<Entry>,
    measures: &[Measure],
    date: &str,
    now: i64,
) -> Vec<Message> {
    let told = file(ledger, measures, date, now);
    asks(told)
        .into_iter()
        .map(|(owner, text)| {
            let question = message(now, "CADENCE", &owner, None, &text);
            super::super::super::put::mark_asked(ledger, &owner, now, &question.id);
            question
        })
        .collect()
}

/// The start of `date` where the machine is, in seconds, as a line filed
/// that day is taken to have been.
fn start_of(date: &str) -> i64 {
    date.parse::<jiff::civil::Date>()
        .expect("a date")
        .to_zoned(jiff::tz::TimeZone::system())
        .expect("the day starts")
        .timestamp()
        .as_second()
}

/// Whether the hour, at `now`, would put `entry` to anyone as late.
fn goes_late(ledger: &mut [Entry], now: i64) -> bool {
    put_late(ledger, &[], |_| true, now);
    ledger.iter().any(|e| e.late)
}

#[test]
fn a_line_back_in_stays_open_never_late_until_its_fix_is_named() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    assert!(
        questions[0]
            .text
            .contains("`cadence owe --done 'hour:drift' 'FIX'`"),
        "the owner wasn't told how its line closes: {}",
        questions[0].text
    );
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    assert_eq!(
        (ledger[0].open, ledger[0].back.as_deref()),
        (true, Some("2026-11-14")),
        "a line back in closed on its figure alone, or wasn't marked back"
    );
    assert!(
        !goes_late(&mut ledger, NOW + 2 * DAY),
        "a line back in, waiting on its owner's word, went late"
    );
    assert_eq!(
        tally(&ledger, NOW + 3600).as_deref(),
        Some("Lines held to a fix shown: 1 back, its fix unnamed.\n"),
        "the card didn't count a line back with its fix unnamed"
    );
    ledger[0].shown.word = Some(Word {
        said: Said::Fix("core #7196".to_owned()),
        at: NOW + 4000,
    });
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Fixed)),
        "a line back in with its fix named didn't close as fixed"
    );
}

#[test]
fn a_fix_named_while_red_waits_for_the_figure_to_come_back() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    ledger[0].shown.word = Some(Word {
        said: Said::Fix("core #7196".to_owned()),
        at: NOW + 100,
    });
    file(&mut ledger, &[red("drift")], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].open,
        "a line still past its target closed on its owner's word alone"
    );
}

#[test]
fn a_reply_naming_a_change_closes_its_line_once_the_change_runs_here() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "OWNER: Fixed: core #7196, which stops it.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let said = "Fixed: core #7196, which stops it.".to_owned();
    let filed = start_of("2026-11-14");
    assert_eq!(
        changes(&ledger),
        [(said.clone(), filed)],
        "the owner's reply wasn't kept as the line's word, past its address, \
         with when its line was filed"
    );
    let live = |live: Live| BTreeMap::from([((said.clone(), filed), live)]);
    judge(&mut ledger, &live(Live::Merged));
    assert!(
        !goes_late(&mut ledger, NOW + DAY + 1),
        "a line whose named fix merged but doesn't run yet went late on its owner"
    );
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].open,
        "a line closed on a change that doesn't run here yet"
    );
    assert_eq!(
        tally(&ledger, NOW + 3600).as_deref(),
        Some("Lines held to a fix shown: 1 its fix named, not yet live.\n"),
        "the card didn't count a fix named but not yet live apart"
    );
    assert_eq!(
        tally(&ledger, NOW + 600 + LIVE_WITHIN).as_deref(),
        Some("Lines held to a fix shown: 1 back, its fix unnamed.\n"),
        "a fix not live two days on still held the line as named"
    );
    judge(&mut ledger, &live(Live::Runs));
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Fixed)),
        "a line back in whose named change runs here didn't close as fixed"
    );
}

#[test]
fn a_word_from_anyone_but_the_lines_owner_or_its_askee_is_left_out() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "STRANGER",
        "CADENCE",
        Some(&questions[0].id),
        "None: it fixed itself.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    assert_eq!(
        ledger[0].shown.word, None,
        "another session's reply named the fix of a line not theirs"
    );
}

#[test]
fn a_numbered_answer_names_the_fix_only_of_the_line_its_number_asked() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(
        &mut ledger,
        &[red("drift"), red("parked-days")],
        "2026-11-14",
        NOW,
    );
    assert_eq!(
        questions.len(),
        1,
        "the owner's two lines weren't one question"
    );
    let numbered = |key: &str| {
        let needle = causes::shell_quoted(&format!("hour:{key}"));
        questions[0]
            .text
            .split("\n\n")
            .find(|p| p.contains(&needle))
            .and_then(|p| p.split_once(". "))
            .map(|(n, _)| n.to_owned())
            .expect("each line is numbered with its key")
    };
    let text = format!(
        "{}. None: the slip was a holiday.\n{}: core #7196\nstops it.",
        numbered("drift"),
        numbered("parked-days")
    );
    let reply = message(NOW + 600, "OWNER", "CADENCE", Some(&questions[0].id), &text);
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let word = |key: &str| {
        ledger
            .iter()
            .find(|e| e.key == format!("hour:{key}"))
            .and_then(|e| e.shown.word.as_ref())
            .map(|w| w.said.clone())
    };
    assert_eq!(
        (word("drift"), word("parked-days")),
        (
            Some(Said::Unneeded("the slip was a holiday.".to_owned())),
            Some(Said::Change {
                text: "core #7196 stops it.".to_owned(),
                live: Live::No
            })
        ),
        "an item's word went to another line than its number asked"
    );
}

#[test]
fn a_line_needing_no_fix_closes_once_back_counted_apart() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "none: a holiday, nothing to fix.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    file(&mut ledger, &[red("drift")], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].open,
        "a line needing no fix closed while still red"
    );
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 7200);
    assert_eq!(
        tally(&ledger, NOW + 7200).as_deref(),
        Some("Lines held to a fix shown: 1 back, no fix needed, this week.\n"),
        "a line needing no fix didn't close once back, counted apart"
    );
}

/// What a line reopened at `at` has shown of its fix: nothing, but when
/// it reopened, so a reply before isn't heard as this run's word.
fn reopened_at(at: i64) -> Shown {
    Shown {
        fell_at: Some(at),
        ..Shown::default()
    }
}

#[test]
fn a_line_back_a_week_unexplained_closes_and_a_fall_reopens_its_own_line() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    file(&mut ledger, &[back("drift")], "2026-11-20", NOW + 6 * DAY);
    assert!(ledger[0].open, "a line closed unexplained before its week");
    file(&mut ledger, &[back("drift")], "2026-11-21", NOW + 7 * DAY);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Unexplained)),
        "a line back a week with no word didn't close unexplained"
    );
    assert_eq!(
        tally(&ledger, NOW + 7 * DAY).as_deref(),
        Some("Lines held to a fix shown: 1 back unexplained this week.\n"),
        "the card didn't count the week's line back unexplained"
    );
    file(&mut ledger, &[red("drift")], "2026-11-22", NOW + 8 * DAY);
    assert_eq!(
        (
            ledger.len(),
            ledger[0].open,
            ledger[0].reopened,
            ledger[0].shown == reopened_at(NOW + 8 * DAY)
        ),
        (1, true, 1, true),
        "a fall after closing unexplained didn't reopen its own line, counted"
    );
}

/// A fall while a line is marked back ends its run, as a fall after it
/// closed does: the line reopens, counted, due afresh and asked again, and
/// the word said of its fix, which didn't hold, is gone with the run. So
/// it does within the day it was filed, which holds other lines asked
/// that day from being asked again. A change named that merged but waits
/// on a switch is another matter (`falls`).
#[test]
fn a_fall_while_back_reopens_its_line_counted_and_asks_again() {
    let mut ledger = Vec::new();
    file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    ledger[0].shown.word = Some(Word {
        said: Said::Change {
            text: "core #7196".to_owned(),
            live: Live::No,
        },
        at: NOW + 5400,
    });
    let asked = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (
            ledger.len(),
            ledger[0].open,
            ledger[0].reopened,
            ledger[0].back.is_none(),
            ledger[0].shown == reopened_at(NOW + 7200),
            ledger[0].due > NOW + 7200,
            asked.len(),
        ),
        (1, true, 1, true, true, true, 1),
        "a fall while back didn't reopen its own line, counted, due afresh and asked"
    );
}

/// A pain is filed only while it leads, so one that falls while back in
/// an hour another measure leads isn't filed again: it stays open and red
/// as before it came back, rather than closed and uncounted.
#[test]
fn a_fall_the_hour_files_not_again_keeps_its_line_open() {
    let pains = |past: f64| measure("pains-open", Class::Pains, past, Some(0.0));
    let mut ledger = Vec::new();
    file_and_ask(&mut ledger, &[pains(2.0)], "2026-11-14", NOW);
    file(&mut ledger, &[pains(0.0)], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].back.is_some(),
        "the pain back in wasn't marked back"
    );
    let asked = file_and_ask(
        &mut ledger,
        &[pains(2.0), red("drift")],
        "2026-11-14",
        NOW + 7200,
    );
    let pain = ledger
        .iter()
        .find(|e| e.key.starts_with("hour:pains-open"))
        .expect("the pain's line");
    assert_eq!(
        (
            pain.open,
            pain.back.is_none(),
            pain.shown.ended,
            pain.shown.red_at,
            asked.len(),
        ),
        (true, true, None, Some(NOW + 7200), 1),
        "a pain fallen while the slip led didn't stay open and red, with only the slip asked"
    );
}

/// A fall disproves the fix named while back, so a line kept open unfiled
/// drops it, as one filed again does, though it keeps its questions: the
/// next hour back in finds no fix shown and closes nothing.
#[test]
fn a_fall_kept_unfiled_drops_the_fix_it_disproved() {
    for wait in [None, Some(false), Some(true)] {
        a_fall_kept_unfiled_drops(wait);
    }
}

/// `wait` is none for a fix said with `cadence owe --done`, which holds no
/// wait, so a word the fall failed to drop would close the line back in;
/// otherwise it says whether a merged change's wait was carried.
fn a_fall_kept_unfiled_drops(wait: Option<bool>) {
    let pains = |past: f64| measure("pains-open", Class::Pains, past, Some(0.0));
    let mut ledger = Vec::new();
    file_and_ask(&mut ledger, &[pains(2.0)], "2026-11-14", NOW);
    file(&mut ledger, &[pains(0.0)], "2026-11-14", NOW + 3600);
    let carried = wait.unwrap_or(false);
    let (said, fell, day) = match wait {
        None => (Said::Fix("core #7196".to_owned()), NOW + 7200, "2026-11-14"),
        Some(_) => {
            // Only a reply naming a merged change begins a wait, as one
            // carried from an earlier reply has.
            let said = Said::Change {
                text: "core #7196".to_owned(),
                live: Live::Merged,
            };
            (said, NOW + 5400 + LIVE_WITHIN, "2026-11-16")
        }
    };
    ledger[0].shown.word = Some(Word {
        said,
        at: NOW + 5400,
    });
    if wait.is_some() {
        // A run's wait, which a fall once its two days are out ends with
        // the run, so the owner's next merged fix waits on its switch from
        // its own reply (#7611's tenth round, F277). A firm one, seen
        // merged, shows the fall ends the wait; a carried one, that it ends
        // its being carried too.
        ledger[0].shown.merged_at = Some(NOW + 5400);
        ledger[0].shown.merged_carried = carried;
        // While the change may still be switched in, a fall says nothing
        // of it: the line is red again, not back, and keeps its word and
        // its wait, carried or not.
        let mut waiting = ledger.clone();
        file(
            &mut waiting,
            &[pains(2.0), red("drift")],
            "2026-11-14",
            NOW + 7200,
        );
        let kept = &waiting[0].shown;
        assert_eq!(
            (
                waiting[0].back.is_none(),
                kept.word.is_some(),
                kept.merged_at,
                kept.merged_carried
            ),
            (true, true, Some(NOW + 5400), carried),
            "a fall while its change awaited a switch kept the line back, or dropped its \
             word or wait, carried: {carried}"
        );
    }
    file(&mut ledger, &[pains(2.0), red("drift")], day, fell);
    let shown = &ledger[0].shown;
    assert_eq!(
        (
            shown.word.is_none(),
            shown.merged_at,
            shown.merged_carried,
            ledger[0].asked.len()
        ),
        (true, None, false, 1),
        "a fall kept unfiled kept the word it disproved or its wait, wait: {wait:?}, \
         or lost its question"
    );
    file(&mut ledger, &[pains(0.0), back("drift")], day, fell + 3600);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended),
        (true, None),
        "a pain back in closed on the fix its fall disproved, wait: {wait:?}"
    );
}

/// A line whose fix was named is judged from when an hour last found it
/// red, not from when it was filed, so an hour that can't read it a day
/// after its filing but an hour after its last red closes nothing.
#[test]
fn a_named_fix_is_judged_a_day_from_the_last_red_not_the_filing() {
    let mut ledger = Vec::new();
    file_and_ask(&mut ledger, &[red("lone")], "2026-11-14", NOW);
    ledger[0].shown.word = Some(Word {
        said: Said::Fix("core #7196".to_owned()),
        at: NOW + 100,
    });
    let last_red = NOW + 2 * DAY - 3600;
    file(&mut ledger, &[red("lone")], "2026-11-15", last_red);
    file(&mut ledger, &[], "2026-11-16", NOW + 2 * DAY);
    assert!(
        ledger[0].open,
        "a line red an hour before closed fixed in an hour that couldn't read it"
    );
    file(&mut ledger, &[], "2026-11-16", last_red + DAY);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|ended| ended.how)),
        (false, Some(How::Fixed)),
        "a line its fix named, unseen a day since its last red, didn't close fixed"
    );
}

/// An hour whose measure went unread, or that carried none, says nothing
/// of a fall, so a line back in keeps the day it came back and stays open;
/// only a fall read as one forgets it.
#[test]
fn a_line_back_in_keeps_its_day_back_through_an_hour_that_cant_read_it() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    let unread = measure("drift", Class::Slip, 0.0, None);
    for (measures, what) in [(vec![unread], "unread"), (Vec::new(), "carried by none")] {
        file(&mut ledger, &measures, "2026-11-15", NOW + DAY);
        assert_eq!(
            (ledger[0].open, ledger[0].back.as_deref()),
            (true, Some("2026-11-14")),
            "an hour whose measure was {what} read as a fall, forgetting the day it came back"
        );
    }
    file(&mut ledger, &[red("drift")], "2026-11-15", NOW + DAY + 3600);
    assert_eq!(
        (ledger[0].open, ledger[0].back.as_deref()),
        (true, None),
        "a fall read as one didn't forget the day the line came back"
    );
}

/// A line back in whose figure then goes uncarried, or unread, is never
/// read falling, so its week back still runs out: it closes unexplained,
/// or by its word, rather than staying open for good, late to nobody.
#[test]
fn a_line_back_whose_figure_goes_unseen_still_closes_once_its_week_is_out() {
    for (word, how) in [
        (None, How::Unexplained),
        (Some(Said::Unneeded("a holiday".to_owned())), How::Unneeded),
    ] {
        let mut ledger = Vec::new();
        file(&mut ledger, &[red("drift")], "2026-11-14", NOW);
        file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
        ledger[0].shown.word = word.map(|said| Word {
            said,
            at: NOW + 3600,
        });
        let unread = measure("drift", Class::Slip, 0.0, None);
        file(&mut ledger, &[unread], "2026-11-17", NOW + 3 * DAY);
        file(&mut ledger, &[], "2026-11-20", NOW + 6 * DAY);
        assert!(
            ledger[0].open,
            "a line unseen closed before its week back was out"
        );
        file(&mut ledger, &[], "2026-11-21", NOW + 7 * DAY);
        assert_eq!(
            (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
            (false, Some(how)),
            "a line back a week, its figure unseen since, didn't close {how:?}"
        );
    }
}

/// A line reopened by a fall is a new run, so the reply that closed its
/// last run names no fix of this one.
#[test]
fn a_reopened_line_takes_no_word_from_its_closed_runs_reply() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "None: a holiday, nothing to fix.",
    );
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&reply),
        NOW + 3600,
    );
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    assert!(
        !ledger[0].open,
        "a line needing no fix didn't close once back"
    );
    file(&mut ledger, &[red("drift")], "2026-11-16", NOW + 2 * DAY);
    assert_eq!(
        (ledger.len(), ledger[0].open, ledger[0].reopened),
        (1, true, 1),
        "a fall after closing didn't reopen its own line"
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    assert_eq!(
        ledger[0].shown.word, None,
        "a reopened line took the reply to its closed run's question as its word"
    );
}

/// A line routed to each cell's owner closes as its cell goes, and the
/// cell idle again within the week reopens its owner's own line, counted,
/// so it reads as a recurrence rather than a fresh line (1JQPPC's rider
/// of 27 November).
#[test]
fn a_routed_line_closes_as_its_cell_goes_and_reopens_counted_when_it_comes_back() {
    let idle = |behind: &[&str]| {
        let mut m = measure("cells-idle", Class::Cells, 0.0, Some(0.0));
        m.behind = behind.iter().map(|&line| line.to_owned()).collect();
        m.now = f64::from(u8::try_from(behind.len()).expect("a few cells"));
        m
    };
    let cell = "AAAAAA idle 30 min: write it · ORCH";
    let mut ledger = Vec::new();
    file(&mut ledger, &[idle(&[cell])], "2026-11-14", NOW);
    file(&mut ledger, &[idle(&[])], "2026-11-14", NOW + 3600);
    assert_eq!(
        (ledger.len(), ledger[0].open, ledger[0].shown.is_empty()),
        (1, false, true),
        "a routed line didn't close as its cell went, or waited on a fix shown"
    );
    let told = file(&mut ledger, &[idle(&[cell])], "2026-11-17", NOW + 3 * DAY);
    assert_eq!(
        (
            ledger.len(),
            ledger[0].open,
            ledger[0].reopened,
            told.iter().filter(|(to, _)| to == "ORCH").count()
        ),
        (1, true, 1, 1),
        "a cell idle again within the week didn't reopen its owner's line, counted"
    );
}

#[test]
fn a_line_with_a_rule_of_its_own_or_routed_to_each_owner_still_closes_by_it() {
    let slip = Class::Slip.name();
    for key in ["hour:queue:x", "hour:miss:x", "hour:causes-recurring:x"] {
        assert!(
            !held_to_a_fix(key, slip),
            "{key}, which closes by a rule of its own, was held to a fix shown"
        );
    }
    for class in [Class::Cells, Class::Clean] {
        assert!(
            !held_to_a_fix("hour:cells-idle:ABC123", class.name()),
            "a line routed to each owner on {} was held to a fix shown",
            class.name()
        );
    }
    for key in [
        "hour:slips",
        "hour:slips-carried:ABC123",
        "hour:holds-undated:ABC123",
    ] {
        assert!(
            !held_to_a_fix(key, slip),
            "{key}, a date or hold routed to each owner, was held to a fix shown"
        );
    }
    assert!(
        held_to_a_fix("hour:drift", slip)
            && held_to_a_fix("hour:relay-x", Class::Functional.name()),
        "a drag or red line wasn't held to a fix shown"
    );
}

/// A line held open is asked nothing more, so its owner's answer may come
/// days after its question, past the two days a question is kept for
/// asking; the hour still hears it, from as far back as two weeks.
#[test]
fn an_answer_days_after_its_question_still_names_the_fix() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let dir = tempfile::tempdir().expect("a folder for the test");
    let mesh = crate::mesh::Mesh {
        root: dir.path().to_owned(),
    };
    std::fs::create_dir_all(dir.path().join("mesh-workflow/messages")).expect("the messages");
    let reply = message(
        NOW + 4 * DAY,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "None: a holiday.",
    );
    for sent in [&questions[0], &reply] {
        mesh.send(sent).expect("a message sent");
    }
    let now = NOW + 5 * DAY;
    super::super::super::hear_fixes(&mesh, &mut ledger, dir.path(), dir.path(), &[], now);
    assert_eq!(
        ledger[0].shown.word.as_ref().map(|w| w.said.clone()),
        Some(Said::Unneeded("a holiday.".to_owned())),
        "an answer five days after its question went unheard"
    );
    assert_eq!(
        heard_from(&ledger, NOW + 20 * DAY),
        (NOW + 6 * DAY) * 1000,
        "the mesh was read from further back than two weeks"
    );
}

/// A line held to a fix shown doesn't close by itself once back in, so its
/// question says only how it does close, never both, nor that a reply
/// moves nothing where a reply naming its fix closes it.
#[test]
fn a_held_line_s_question_says_only_how_it_closes() {
    for key in ["drift", "relay:x"] {
        let mut ledger = Vec::new();
        let questions = file_and_ask(&mut ledger, &[red(key)], "2026-11-14", NOW);
        let text = &questions[0].text;
        // Whatever the words, a reply that moves nothing defers to the
        // line's own, which say a reply naming its fix closes it (#7611's
        // tenth round, F286).
        let deferred = text
            .match_indices("moves nothing")
            .all(|(at, said)| text[at + said.len()..].starts_with(", unless its line says"));
        assert!(
            !text.contains("closes by itself")
                && deferred
                && text.contains(&closes_by(&format!("hour:{key}"))),
            "the question of {key:?} told its owner it closes by itself, that a reply moves \
             nothing without deferring to its line's words, or not how it closes: {text}"
        );
    }
}

/// A line whose fix its owner named closes fixed once a read finds no
/// measure carrying it while its source made others, rather than staying
/// open for good or closing as gone, its fix uncounted. An hour whose
/// measure came back unread tells nothing, and nor does one whose source
/// made nothing or said it couldn't read under a key of its own, as his
/// apps do while a call is on, so each leaves it open, until a day has
/// passed since it was last found red, as for a measure no longer made.
/// So does one whose reply named a change that runs here; one whose word
/// names no fix is left to close as gone, uncounted.
#[test]
fn a_line_whose_fix_was_named_closes_fixed_once_no_measure_carries_it() {
    let mut ledger = Vec::new();
    let launcher = format!("{}launcher", apps::FIGURE);
    file_and_ask(
        &mut ledger,
        &[
            red("drift:a"),
            red("relay:x"),
            red("drift:c"),
            red("drift:d"),
            red(&launcher),
            red("lone"),
        ],
        "2026-11-14",
        NOW,
    );
    for e in &mut ledger {
        let change = |live| Said::Change {
            text: "core #7196".to_owned(),
            live,
        };
        let said = match e.key.as_str() {
            "hour:drift:c" => change(Live::No),
            "hour:drift:d" => change(Live::Runs),
            _ => Said::Fix("core #7196".to_owned()),
        };
        e.shown.word = Some(Word {
            said,
            at: NOW + 100,
        });
    }
    let unread = measure("drift:a", Class::Slip, 0.0, None);
    let apps_unread = measure(apps::UNREAD, Class::Apps, 0.0, None);
    file(
        &mut ledger,
        &[unread, red("relay:y"), apps_unread],
        "2026-11-14",
        NOW + 3600,
    );
    file(&mut ledger, &[], "2026-11-14", NOW + 7200);
    let open = |ledger: &[Entry], key: &str| ledger.iter().any(|e| e.open && e.key == key);
    for key in ["hour:drift:a", &format!("hour:{launcher}"), "hour:lone"] {
        assert!(
            open(&ledger, key),
            "{key}, its fix named, closed in an hour that couldn't read its source"
        );
    }
    let chrome = format!("{}chrome", apps::FIGURE);
    file(
        &mut ledger,
        &[back("drift:b"), back(&chrome)],
        "2026-11-14",
        NOW + 3 * 3600,
    );
    assert!(
        open(&ledger, "hour:lone"),
        "a line whose source can't be told read closed before a day had passed"
    );
    file(&mut ledger, &[back("drift:b")], "2026-11-15", NOW + DAY);
    let how = |key: &str| {
        ledger
            .iter()
            .find(|e| e.key == key)
            .map(|e| (e.open, e.shown.ended.map(|ended| ended.how)))
    };
    for key in [
        "hour:drift:a",
        "hour:relay:x",
        "hour:drift:d",
        &format!("hour:{launcher}"),
        "hour:lone",
    ] {
        assert_eq!(
            how(key),
            Some((false, Some(How::Fixed))),
            "{key}, its fix named and carried no more, didn't close as fixed"
        );
    }
    assert_eq!(
        how("hour:drift:c"),
        Some((false, None)),
        "a line gone whose word named no fix wasn't closed uncounted"
    );
}
