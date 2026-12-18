use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::findings::tests::{day, found};
use crate::findings::{tell, update};

/// When the day of 17 December was read at home, in seconds, and its
/// lines sent.
const READ: i64 = 1_797_548_403;

const OSTIOLES: &str = "unstamped:ostioles.service";

/// The line the day of 17 December sent U30BT9, as home's mesh keeps it
/// but for the machine's name, here `host-a`.
const LINE: &str = "cadence day, 2026-12-17: the day's read found one thing for you, against \
    the days before.\n- unstamped:ostioles.service: restarts with no ready line from \
    ostioles.service, new, 7 times, read on host-a over the day to 2026-12-15 18:00 -05:00, \
    found by the 2026-12-15 read, its figure back since 2026-12-17 but no fix said.\nPlease \
    tell G9XNTT the cause and the fix, or that it's expected and why, taking it in his order \
    of importance, never by a date. Each stays with its owner while their session takes \
    turns; half a day with none, or no owner, hands it to its subject's hub. Each closes \
    only once you've said what fixed it, with `cadence owe --done <its key> <the change, or \
    why it's expected>` on the machine that found it, and its figure is back two days.";

/// What U30BT9 answered it 86 seconds on, as home's mesh keeps it but
/// for the machines' names: its answer whole, which closed nothing,
/// since only the command did.
const REPLY: &str = "[said on a-room-1796417287, a worker machine] U30BT9 on \
    cadence day's row for me, `unstamped:ostioles.service` (7 restarts with no ready line, \
    read on host-a over the day to 15 Dec 18:00 -05:00; «its figure back since 2026-12-17 \
    but no fix said»). CAUSE: until core#12553 the ostioles daemon said no ready line, so \
    health timed each restart to its start alone. FIX, on main: core#12553, merge \
    643cd6360d60a3f8b7cc143ec1cb6acecd26e387 (06:06:57Z Wed 16 Dec): the daemon says \
    «ostioles: ready in N ms» once a start (modules/ostioles/src/told.rs `ready_in`). The \
    figure coming back on 17 Dec fits that merge reaching host-a. I said this to G9XNTT on \
    16 Dec (09c4148c). What is left is cadence's own line, which only a session on host-a \
    can run and I am fenced on a cloud machine: `cadence owe --done \
    unstamped:ostioles.service core#12553 643cd6360d60: the daemon says ready in N ms`. \
    CGFUHT, that line is yours or your hand's on host-a to lay; nothing else is owed by me \
    on it.";

/// A message on the mesh, its id stamped at `at`, in seconds.
fn message(at: i64, from: &str, to: &[&str], re: Option<&Message>, text: &str) -> Message {
    Message {
        v: 1,
        id: format!("{}-{from}-1-{at:08x}", at * 1000),
        at: String::new(),
        from: from.to_owned(),
        to: to.iter().map(|to| format!("@{to}")).collect(),
        intent: if re.is_some() { "fyi" } else { "finding" }.to_owned(),
        text: text.to_owned(),
        pid: 1,
        re: re.map(|line| line.id.clone()),
        supersedes: None,
        ends_hold: false,
    }
}

/// Brings `ledger` up to the day that ended `days` after [`READ`], which
/// found `keys`.
fn found_by(ledger: &mut Vec<Entry>, date: &str, days: i64, keys: &[&str]) {
    let worse: Vec<_> = keys.iter().map(|key| found(key)).collect();
    let (owners, known) = (BTreeMap::new(), BTreeSet::new());
    update(
        ledger,
        &day(date, READ + days * DAY),
        &worse,
        &owners,
        &known,
    );
}

/// The ledger as the day of 17 December left it: U30BT9's finding found
/// by the day of the 15th, and its figure back on the 17th, no fix said.
fn back_unfixed() -> Vec<Entry> {
    let mut ledger = Vec::new();
    found_by(&mut ledger, "2026-12-15", -2, &[OSTIOLES]);
    ledger[0].owner = Some("U30BT9".to_owned());
    found_by(&mut ledger, "2026-12-16", -1, &[]);
    found_by(&mut ledger, "2026-12-17", 0, &[]);
    ledger
}

/// A ledger of `owner`'s findings `keys`, found by the day read at
/// [`READ`], and the line that day told them in.
fn told(owner: &str, keys: &[&str]) -> (Vec<Entry>, Message) {
    let mut ledger = Vec::new();
    found_by(&mut ledger, "2026-12-17", 0, keys);
    for entry in &mut ledger {
        entry.owner = Some(owner.to_owned());
    }
    let lines = tell(&mut ledger, "2026-12-17", Some("G9XNTT"));
    let [(to, text)] = lines.as_slice() else {
        panic!("{owner} wasn't told its findings in one line: {lines:?}");
    };
    let line = message(READ, "CADENCE", &[to.as_str()], None, text);
    (ledger, line)
}

#[test]
fn a_reply_shaped_as_u30bt9s_closes_the_finding_its_line_told() {
    let mut ledger = back_unfixed();
    assert_eq!(
        (ledger[0].open, ledger[0].back.as_deref()),
        (true, Some("2026-12-17")),
        "the finding didn't stand as the day of 17 December left it"
    );
    let line = message(READ, "CADENCE", &["U30BT9"], None, LINE);
    assert!(is_line(&line), "the day's own line wasn't known as one");
    let reply = message(
        READ + 86,
        "U30BT9",
        &["G9XNTT", "CGFUHT"],
        Some(&line),
        REPLY,
    );
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        heard,
        Heard {
            taken: vec![OSTIOLES.to_owned()],
            left: Vec::new(),
        },
        "the owner's reply to the day's line wasn't taken as its word of the fix"
    );
    let said = ledger[0].fixed.as_deref().unwrap_or_default();
    assert!(
        !ledger[0].open
            && said.starts_with("U30BT9 on cadence day's row for me")
            && said.contains("FIX, on main: core#12553, merge 643cd6360d60")
            && said.chars().count() == 600,
        "a finding whose figure was back stayed open after its owner's reply, or kept \
         other than the reply's first 600 characters as what fixed it: {:?}",
        ledger[0]
    );
}

#[test]
fn the_days_line_says_the_reply_that_closes_it_before_the_command() {
    let (_, line) = told("U30BT9", &[OSTIOLES]);
    assert!(
        is_line(&line),
        "the line the day tells an owner isn't known as one: {}",
        line.text
    );
    let reply = line
        .text
        .find("answer this line on the mesh, re set to its id, with the change or why");
    let command = line
        .text
        .find("or run `cadence owe --done <its key> <the change");
    assert!(
        matches!((reply, command), (Some(reply), Some(command)) if reply < command),
        "the line doesn't say the reply that closes it, or says the command first, which \
         an owner on another machine can't run: {}",
        line.text
    );
}

#[test]
fn a_reply_says_the_fix_and_the_finding_still_waits_for_its_figure() {
    let (mut ledger, line) = told("U30BT9", &[OSTIOLES]);
    let reply = message(
        READ + 60,
        "U30BT9",
        &["G9XNTT"],
        Some(&line),
        "U30BT9: `unstamped:ostioles.service`: core#12553, the daemon says ready.",
    );
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        (
            heard.taken.as_slice(),
            ledger[0].open,
            ledger[0].fixed.as_deref()
        ),
        (
            [OSTIOLES.to_owned()].as_slice(),
            true,
            Some("core#12553, the daemon says ready.")
        ),
        "a reply closed a finding whose figure isn't back, or kept its sender's address or \
         the key as part of what fixed it"
    );
    found_by(&mut ledger, "2026-12-18", 1, &[]);
    found_by(&mut ledger, "2026-12-19", 2, &[]);
    assert!(
        !ledger[0].open,
        "two days back after its fix was said in a reply didn't close it"
    );
}

#[test]
fn a_reply_from_anyone_but_who_was_asked_closes_nothing_and_is_said() {
    let mut ledger = back_unfixed();
    let line = message(READ, "CADENCE", &["U30BT9"], None, LINE);
    let reply = message(READ + 86, "A9AIGA", &["G9XNTT"], Some(&line), REPLY);
    let short = format!("{:08x}", READ + 86);
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        heard,
        Heard {
            taken: Vec::new(),
            left: vec![format!(
                "A9AIGA's reply {short} to the day's line answers \
                 unstamped:ostioles.service, whose owner it isn't, so it closes nothing"
            )],
        },
        "another session's reply was taken, or the day's note isn't told it closed nothing"
    );
    assert_eq!(
        (ledger[0].open, ledger[0].fixed.as_deref()),
        (true, None),
        "another session's reply said the fix of a finding"
    );
}

#[test]
fn whoever_the_line_went_to_may_answer_a_finding_with_no_owner() {
    let (mut ledger, line) = told("U30BT9", &[OSTIOLES]);
    ledger[0].owner = None;
    let watcher = message(READ, "CADENCE", &["G9XNTT"], None, &line.text);
    let reply = message(
        READ + 60,
        "G9XNTT",
        &["CGFUHT"],
        Some(&watcher),
        "expected: the daemon said no ready line until core#12553",
    );
    let senders = senders(&ledger, std::slice::from_ref(&watcher));
    assert!(
        senders.contains("G9XNTT"),
        "the watcher a line went to isn't among those whose replies are read: {senders:?}"
    );
    let heard = hear(&mut ledger, &[watcher], &[reply], READ + DAY);
    assert_eq!(
        (
            heard.taken.len(),
            heard.left.len(),
            ledger[0].fixed.as_deref()
        ),
        (
            1,
            0,
            Some("expected: the daemon said no ready line until core#12553")
        ),
        "the reply of the watcher the line went to wasn't taken whole"
    );
}

#[test]
fn a_line_of_several_is_answered_key_by_key() {
    let keys = [
        "failed:a.service",
        "failed:a.service.d",
        "crashes:biome",
        "unstamped:b.service",
    ];
    let (mut ledger, line) = told("PUR3W9", &keys);
    let reply = message(
        READ + 60,
        "PUR3W9",
        &["G9XNTT"],
        Some(&line),
        "PUR3W9:\n- failed:a.service.d: core #1 restarts it.\n- `crashes:biome`: expected, \
         a probe that had to end; crashes:biome is no program of ours.\n- unstamped:b.service",
    );
    let short = format!("{:08x}", READ + 60);
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        heard,
        Heard {
            taken: vec!["failed:a.service.d".to_owned(), "crashes:biome".to_owned()],
            left: vec![format!(
                "PUR3W9's reply {short} to the day's line names unstamped:b.service and \
                 nothing that fixed it, so it closes nothing"
            )],
        },
        "each key named wasn't answered by the words after it, a key named with no word \
         wasn't said, or a key was read inside a longer one"
    );
    let said: Vec<Option<&str>> = ledger.iter().map(|e| e.fixed.as_deref()).collect();
    assert_eq!(
        said,
        [
            None,
            Some("core #1 restarts it."),
            Some("expected, a probe that had to end; crashes:biome is no program of ours."),
            None,
        ],
        "a key's word ran past the next key, stopped at its own key named again or kept \
         the next key's list mark or quote, or a finding the reply didn't name took a word"
    );
}

#[test]
fn a_reply_naming_no_key_of_several_or_one_the_line_didnt_hold_closes_nothing() {
    let (mut ledger, line) = told("PUR3W9", &["failed:a.service", "failed:b.service"]);
    let (mut others, other) = told("XUBK2E", &["failed:xubk2e-big-node.service"]);
    ledger.append(&mut others);
    // The same read's second line, so an id of its own.
    let other = Message {
        id: format!("{}-CADENCE-2-{READ:08x}", READ * 1000),
        ..other
    };
    let unnamed = message(
        READ + 60,
        "PUR3W9",
        &["G9XNTT"],
        Some(&line),
        "all of these are one-off runs that ended as they should",
    );
    let stranger = message(
        READ + 120,
        "XUBK2E",
        &["G9XNTT"],
        Some(&other),
        "failed:a.service was mine too: core #2 fixed it",
    );
    let shorts = [READ + 60, READ + 120].map(|at| format!("{at:08x}"));
    let heard = hear(
        &mut ledger,
        &[line, other],
        &[stranger, unnamed],
        READ + DAY,
    );
    assert_eq!(
        heard,
        Heard {
            taken: Vec::new(),
            left: vec![
                format!(
                    "PUR3W9's reply {} to the day's line names none of the 2 keys that line \
                     held, so it closes nothing",
                    shorts[0]
                ),
                format!(
                    "XUBK2E's reply {} to the day's line names failed:a.service, which that \
                     line didn't hold, so it closes nothing of it",
                    shorts[1]
                ),
            ],
        },
        "a reply naming none of its line's keys, or only a key of another's line, was \
         taken, or the day's note isn't told each closed nothing, the older first"
    );
    assert!(
        ledger.iter().all(|e| e.open && e.fixed.is_none()),
        "a reply that named no key of its line said a fix: {ledger:?}"
    );
}

#[test]
fn a_reply_sent_before_the_finding_was_found_again_is_forgotten() {
    let (mut ledger, line) = told("U30BT9", &[OSTIOLES]);
    let reply = message(READ + 60, "U30BT9", &["G9XNTT"], Some(&line), "core#12553");
    found_by(&mut ledger, "2026-12-18", 1, &[OSTIOLES]);
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        (heard, ledger[0].fixed.as_deref()),
        (Heard::default(), None),
        "a fix said before the day found its finding again was taken, or said as left"
    );
}

#[test]
fn a_reply_of_an_earlier_day_or_ahead_of_the_clock_takes_nothing_over_a_fix_said_since() {
    let (mut ledger, line) = told("U30BT9", &[OSTIOLES]);
    let early = message(READ + 60, "U30BT9", &["G9XNTT"], Some(&line), "core#12553");
    let ahead = message(
        READ + 3 * DAY,
        "U30BT9",
        &["G9XNTT"],
        Some(&line),
        "core#99999",
    );
    let replies = [early, ahead];
    let lines = [line];
    hear(&mut ledger, &lines, &replies, READ + DAY);
    crate::findings::fixed(&mut ledger, OSTIOLES, "core#12553 and core#12600");
    let heard = hear(&mut ledger, &lines, &replies, READ + 2 * DAY);
    assert_eq!(
        (heard, ledger[0].fixed.as_deref()),
        (Heard::default(), Some("core#12553 and core#12600")),
        "a reply the day before's read took was taken again over the fix said since by \
         command, or one stamped after the read was heard before its time"
    );
    ledger[0].fixed = None;
    let heard = hear(&mut ledger, &lines, &replies, READ + 2 * DAY);
    assert_eq!(
        (heard.taken.len(), ledger[0].fixed.as_deref()),
        (1, Some("core#12553")),
        "a reply of an earlier day wasn't taken for a finding with no fix said, as one \
         sent before this cadence read replies is"
    );
}

#[test]
fn only_an_open_finding_of_the_days_own_is_answered_and_only_its_line_is_a_line() {
    let (mut ledger, line) = told("U30BT9", &[OSTIOLES]);
    let reply = message(READ + 60, "U30BT9", &["G9XNTT"], Some(&line), "core#12553");
    let other = Message {
        intent: "question".to_owned(),
        ..line.clone()
    };
    let note = Message {
        text: "cadence day 2026-12-17, yours to act on".to_owned(),
        ..line.clone()
    };
    assert!(
        !is_line(&other) && !is_line(&note),
        "a question of cadence's, or the orchestrator's lines, was read as a day's line"
    );
    assert!(any_await(&ledger), "an open finding awaited no reply");
    ledger[0].kind = Some("hole".to_owned());
    assert!(!any_await(&ledger), "a must awaited a reply");
    let heard = hear(&mut ledger, &[line], &[reply], READ + DAY);
    assert_eq!(
        (heard, ledger[0].fixed.as_deref()),
        (Heard::default(), None),
        "a reply said the fix of a must, which only its owner's --done closes"
    );
}
