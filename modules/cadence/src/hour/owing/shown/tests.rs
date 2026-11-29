use super::super::super::measure;
use super::super::super::measures::apps;
use super::super::super::put::asks;
use super::super::{Class, Measure, file};
use super::*;
use crate::findings::hubs::put_late;
use crate::findings::shown::LIVE_WITHIN;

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

/// A change counts as a line's fix only where the answer opens with it, or
/// with `Fixed:` and it, since one named anywhere else is more often the
/// line's history than its fix.
#[test]
fn a_change_names_a_fix_only_where_the_answer_opens_with_it() {
    let change = |text: &str| {
        Some(Said::Change {
            text: text.to_owned(),
            live: Live::No,
        })
    };
    for fix in [
        "core #7196 stops it.",
        "core#7196",
        "**core #7196** stops it.",
        "Fixed: core #7196.",
        "fixed: went red after core #6865, and core #7196 stops it.",
    ] {
        let said = fix.trim_start_matches('*');
        assert_eq!(word_of(fix), change(said), "{fix:?} wasn't read as its fix");
    }
    for history in [
        "went red after core #6865 landed.",
        "landed core #7196, which stops it.",
        "#7196 stops it.",
        "core # 7196",
        "Fixed: not yet.",
        "Fixed",
    ] {
        assert_eq!(word_of(history), None, "{history:?} was read as a fix");
    }
}

/// Whether the hour, at `now`, would put `entry` to anyone as late.
fn goes_late(ledger: &mut [Entry], now: i64) -> bool {
    put_late(ledger, &[], |_| true, now);
    ledger.iter().any(|e| e.late)
}

#[test]
fn a_line_back_in_stays_open_never_late_until_its_fix_is_named() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    assert!(
        questions[0]
            .text
            .contains("`cadence owe --done 'hour:slips' 'FIX'`"),
        "the owner wasn't told how its line closes: {}",
        questions[0].text
    );
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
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
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Fixed)),
        "a line back in with its fix named didn't close as fixed"
    );
}

#[test]
fn a_fix_named_while_red_waits_for_the_figure_to_come_back() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    ledger[0].shown.word = Some(Word {
        said: Said::Fix("core #7196".to_owned()),
        at: NOW + 100,
    });
    file(&mut ledger, &[red("slips")], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].open,
        "a line still past its target closed on its owner's word alone"
    );
}

#[test]
fn a_reply_naming_a_change_closes_its_line_once_the_change_runs_here() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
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
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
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
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Fixed)),
        "a line back in whose named change runs here didn't close as fixed"
    );
}

#[test]
fn a_word_from_anyone_but_the_lines_owner_or_its_askee_is_left_out() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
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
        &[red("slips"), red("parked-days")],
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
        numbered("slips"),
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
        (word("slips"), word("parked-days")),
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
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "none: a holiday, nothing to fix.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    file(&mut ledger, &[red("slips")], "2026-11-14", NOW + 3600);
    assert!(
        ledger[0].open,
        "a line needing no fix closed while still red"
    );
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 7200);
    assert_eq!(
        tally(&ledger, NOW + 7200).as_deref(),
        Some("Lines held to a fix shown: 1 back, no fix needed, this week.\n"),
        "a line needing no fix didn't close once back, counted apart"
    );
}

#[test]
fn a_line_back_a_week_unexplained_closes_and_a_fall_reopens_its_own_line() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
    file(&mut ledger, &[back("slips")], "2026-11-20", NOW + 6 * DAY);
    assert!(ledger[0].open, "a line closed unexplained before its week");
    file(&mut ledger, &[back("slips")], "2026-11-21", NOW + 7 * DAY);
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
    file(&mut ledger, &[red("slips")], "2026-11-22", NOW + 8 * DAY);
    assert_eq!(
        (
            ledger.len(),
            ledger[0].open,
            ledger[0].reopened,
            ledger[0].shown.is_empty()
        ),
        (1, true, 1, true),
        "a fall after closing unexplained didn't reopen its own line, counted"
    );
}

/// An hour whose measure went unread, or that carried none, says nothing
/// of a fall, so a line back in keeps the day it came back and stays open;
/// only a fall read as one forgets it.
#[test]
fn a_line_back_in_keeps_its_day_back_through_an_hour_that_cant_read_it() {
    let mut ledger = Vec::new();
    file(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
    let unread = measure("slips", Class::Slip, 0.0, None);
    for (measures, what) in [(vec![unread], "unread"), (Vec::new(), "carried by none")] {
        file(&mut ledger, &measures, "2026-11-15", NOW + DAY);
        assert_eq!(
            (ledger[0].open, ledger[0].back.as_deref()),
            (true, Some("2026-11-14")),
            "an hour whose measure was {what} read as a fall, forgetting the day it came back"
        );
    }
    file(&mut ledger, &[red("slips")], "2026-11-15", NOW + DAY + 3600);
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
        file(&mut ledger, &[red("slips")], "2026-11-14", NOW);
        file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
        ledger[0].shown.word = word.map(|said| Word {
            said,
            at: NOW + 3600,
        });
        let unread = measure("slips", Class::Slip, 0.0, None);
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
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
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
    file(&mut ledger, &[back("slips")], "2026-11-14", NOW + 3600);
    assert!(
        !ledger[0].open,
        "a line needing no fix didn't close once back"
    );
    file(&mut ledger, &[red("slips")], "2026-11-16", NOW + 2 * DAY);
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
    assert!(
        held_to_a_fix("hour:slips", slip)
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
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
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
    super::super::super::hear_fixes(&mesh, &mut ledger, dir.path(), dir.path(), &[], now)
        .expect("the fixes heard");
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
/// question says only how it does close, never both.
#[test]
fn a_held_line_s_question_says_only_how_it_closes() {
    for key in ["slips", "relay:x"] {
        let mut ledger = Vec::new();
        let questions = file_and_ask(&mut ledger, &[red(key)], "2026-11-14", NOW);
        let text = &questions[0].text;
        assert!(
            !text.contains("closes by itself") && text.contains(&closes_by(&format!("hour:{key}"))),
            "the question of {key:?} told its owner it closes by itself, or not how it closes: \
             {text}"
        );
    }
}

/// A line whose fix its owner named closes fixed once a read finds no
/// measure carrying it while its source made others, rather than staying
/// open for good or closing as gone, its fix uncounted. An hour whose
/// measure came back unread tells nothing, and nor does one whose source
/// made nothing or said it couldn't read under a key of its own, as his
/// apps do while a call is on, so each leaves it open; one whose fix
/// wasn't named closes no such way.
#[test]
fn a_line_whose_fix_was_named_closes_fixed_once_no_measure_carries_it() {
    let mut ledger = Vec::new();
    let launcher = format!("{}launcher", apps::FIGURE);
    file_and_ask(
        &mut ledger,
        &[
            red("slips:a"),
            red("relay:x"),
            red("unnamed"),
            red(&launcher),
        ],
        "2026-11-14",
        NOW,
    );
    for e in ledger.iter_mut().filter(|e| e.key != "hour:unnamed") {
        e.shown.word = Some(Word {
            said: Said::Fix("core #7196".to_owned()),
            at: NOW + 100,
        });
    }
    let unread = measure("slips:a", Class::Slip, 0.0, None);
    let apps_unread = measure(apps::UNREAD, Class::Apps, 0.0, None);
    file(
        &mut ledger,
        &[unread, red("relay:y"), apps_unread],
        "2026-11-15",
        NOW + 2 * DAY,
    );
    file(&mut ledger, &[], "2026-11-16", NOW + 3 * DAY);
    for key in ["hour:slips:a".to_owned(), format!("hour:{launcher}")] {
        assert!(
            ledger.iter().any(|e| e.open && e.key == key),
            "{key}, its fix named, closed in an hour that couldn't read its source"
        );
    }
    let chrome = format!("{}chrome", apps::FIGURE);
    file(
        &mut ledger,
        &[back("slips:b"), back(&chrome)],
        "2026-11-17",
        NOW + 4 * DAY,
    );
    let how = |key: &str| {
        ledger
            .iter()
            .find(|e| e.key == key)
            .map(|e| (e.open, e.shown.ended.map(|ended| ended.how)))
    };
    for key in ["hour:slips:a", "hour:relay:x", &format!("hour:{launcher}")] {
        assert_eq!(
            how(key),
            Some((false, Some(How::Fixed))),
            "{key}, its fix named and carried no more, didn't close as fixed"
        );
    }
    assert_eq!(
        how("hour:unnamed"),
        Some((true, None)),
        "a line carried no more with its fix unnamed closed"
    );
}

/// A stranger's answer is said in the hour it came, its id rid of control
/// characters, since a stranger wrote it and it reaches the terminal; each
/// hour after hears it again, and says nothing of it.
#[test]
fn a_stranger_s_answer_is_said_once_rid_of_control_characters() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    let mut reply = message(
        NOW + 600,
        "STRANGER",
        "CADENCE",
        Some(&questions[0].id),
        "None: it fixed itself.",
    );
    reply.id.push_str("\u{1b}[2J");
    let replies = std::slice::from_ref(&reply);
    let said = hear(&mut ledger, &questions, replies, NOW + 3600);
    assert!(
        said.len() == 1 && !said[0].contains(char::is_control),
        "a stranger's answer wasn't said once, rid of control characters: {said:?}"
    );
    let said = hear(&mut ledger, &questions, replies, NOW + 2 * 3600);
    assert!(
        said.is_empty(),
        "a stranger's answer from an hour before was said again: {said:?}"
    );
}

/// A word stamped ahead of the hour, as by a sender's clock running fast,
/// is heard only once an hour reaches its stamp, so the owner's word after
/// it still stands through every hour that hears both again.
#[test]
fn a_word_stamped_ahead_of_the_hour_gives_way_to_the_word_after() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    let ahead = message(
        NOW + 10 * DAY,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "None: a holiday.",
    );
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&ahead),
        NOW + 3600,
    );
    let after = message(
        NOW + 7200,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "Fixed: core #7196.",
    );
    let replies = [ahead, after];
    for hour in [NOW + 7200, NOW + 3 * 3600, NOW + DAY] {
        let _ = hear(&mut ledger, &questions, &replies, hour);
        assert_eq!(
            ledger[0]
                .shown
                .word
                .as_ref()
                .map(|w| (w.said.clone(), w.at)),
            Some((
                Said::Change {
                    text: "Fixed: core #7196.".to_owned(),
                    live: Live::No
                },
                NOW + 7200
            )),
            "a word stamped ahead of the hour outstood the owner's word after it at {hour}"
        );
    }
}

/// An owner often quotes a change as code, and may number the one answer
/// to a question of one line; neither hides the word it says.
#[test]
fn a_quoted_or_numbered_answer_still_names_its_fix() {
    let change = |text: &str| {
        Some(Said::Change {
            text: text.to_owned(),
            live: Live::No,
        })
    };
    for (fix, said) in [
        ("`core #7196` stops it.", "core #7196 stops it."),
        ("Fixed: `core #7196`.", "Fixed: core #7196."),
    ] {
        assert_eq!(word_of(fix), change(said), "{fix:?} wasn't read as its fix");
    }
    assert_eq!(
        word_of("`None:` a holiday."),
        Some(Said::Unneeded("a holiday.".to_owned())),
        "a quoted None: wasn't read as needing no fix"
    );
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    for (n, numbered) in [
        "1. None: a holiday.",
        "1) None: a holiday.",
        "1: None: a holiday.",
    ]
    .into_iter()
    .enumerate()
    {
        let at = NOW + 600 * (i64::try_from(n).expect("a few") + 1);
        let reply = message(at, "OWNER", "CADENCE", Some(&questions[0].id), numbered);
        let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
        assert_eq!(
            ledger[0]
                .shown
                .word
                .as_ref()
                .map(|w| (w.said.clone(), w.at)),
            Some((Said::Unneeded("a holiday.".to_owned()), at)),
            "{numbered:?}, the answer to a question of one line, wasn't heard"
        );
    }
}

/// Whoever a line was put to may name its fix, and so may whoever its
/// question went to beside its owner; a stranger to both may not.
#[test]
fn a_word_counts_from_whoever_the_line_was_put_to_or_its_question_went_to() {
    for (sender, put, went) in [
        ("HELPER", true, false),
        ("DELEGATE", false, true),
        ("STRANGER", false, false),
    ] {
        let mut ledger = Vec::new();
        let mut questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
        ledger[0].put_to.push("HELPER".to_owned());
        questions[0].to.push("@DELEGATE".to_owned());
        let reply = message(
            NOW + 600,
            sender,
            "CADENCE",
            Some(&questions[0].id),
            "None: a holiday.",
        );
        let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
        assert_eq!(
            ledger[0].shown.word.is_some(),
            put || went,
            "{sender}'s word counted where it shouldn't, or not where it should (put to it: \
             {put}, its question went to it: {went})"
        );
    }
}
