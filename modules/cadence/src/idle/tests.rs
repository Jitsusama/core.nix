//! The idle checks' cases. Long because each way a spell is read wrong
//! (a restart, midnight, a start dated ahead, a router, a parked quest)
//! is a case of its own, replayed from the session it misled.

use super::told::HEARD_FOR;
use super::words::{UNLED_HEARS, asks, read_by};
use super::*;

mod asker;
mod bounds;
mod gone;
mod hand;
mod since;
mod torn;
mod waits;

const NOW: i64 = 100_000;

/// What `Quiet::from` is given of one neither parked nor running
/// background work of its own.
const AT_REST: (bool, BTreeSet<String>) = (false, BTreeSet::new());

/// Background work of a session's own, by each job's name.
fn jobs(named: &[&str]) -> BTreeSet<String> {
    named.iter().map(|job| (*job).to_owned()).collect()
}

/// Reads `told` back from what a tick would have written of it, as
/// the next tick does, by the reader it uses: cadence starts anew at
/// each, holding only what its file kept, and never counts what it
/// wrote itself as something it couldn't read. The notes, which a tick
/// prints and never keeps, are carried over to be asked of.
fn reread(told: &mut Told) {
    let notes = std::mem::take(&mut told.notes);
    let kept = serde_json::to_string(told).expect("what was kept, written");
    *told = Told::kept(kept.as_bytes());
    assert!(
        told.notes.is_empty() && !told.lost,
        "cadence couldn't read back what it kept itself: {:?}",
        told.notes
    );
    told.notes = notes;
}

/// Another session, at work and led by nobody, for a tick that reads
/// no presence of the one a case is about, as the ticks of a machine
/// of several sessions do. It names no turn, so nothing is kept of
/// it.
fn other() -> Quiet {
    Quiet {
        address: "0THER0".into(),
        session: "s-0".into(),
        quest: None,
        orchestrated_by: None,
        listening: false,
        turned: None,
        busy: true,
        since: None,
        ..quiet(0)
    }
}

/// What the ticks at each of `at` say of `sessions` as they stand,
/// each reading back what the last kept (see `reread`).
fn ticks(told: &mut Told, sessions: &[Quiet], at: &[i64]) -> Vec<Tell> {
    let mut tells = Vec::new();
    for now in at {
        reread(told);
        tells.extend(due(sessions, told, *now, clock));
    }
    tells
}

/// What a tick at `now` keeps of `sessions`, saying nothing, having
/// read back what the last kept.
fn seen(told: &mut Told, sessions: &[Quiet], now: i64) {
    reread(told);
    watch(sessions, told, now);
}

/// One naming no step it can be woken to, as one waiting on an answer
/// or holding no quest is.
fn quiet(idle: i64) -> Quiet {
    Quiet {
        address: "8C7D8C31".into(),
        session: "s-1".into(),
        quest: Some("QEST-1".into()),
        orchestrated_by: Some("VP50PC".into()),
        orchestrates: false,
        listening: true,
        running: true,
        turned: Some(NOW - idle),
        busy: false,
        since: Some(NOW - idle),
        started: None,
        unstarted: false,
        next: None,
        stepless: false,
        jobs: BTreeSet::new(),
        alone: false,
        spared: false,
        handed: None,
        starts: None,
        waits: None,
        driven: None,
        spoke: None,
        asker: None,
    }
}

/// SEYNT2 on 18 November, in seconds: its last turn ended at 20:25, its
/// pi started again at 22:10, and it named no step while two alarm loops
/// of its own ran, one since 12:51.
fn seynt2() -> Quiet {
    Quiet {
        address: "SEYNT2".into(),
        session: "01a1d752".into(),
        quest: Some("QEST-20261113-SEYNT2".into()),
        orchestrated_by: Some("WCJQSG".into()),
        turned: Some(1_795_051_546),
        since: Some(1_795_051_546),
        started: Some(1_795_057_800),
        unstarted: true,
        stepless: true,
        jobs: jobs(&["j1", "j2"]),
        ..quiet(0)
    }
}

#[test]
fn a_session_naming_no_step_on_its_quest_is_woken_to_it() {
    let mut told = Told::default();
    let s = Quiet {
        stepless: true,
        ..quiet(WAKE_AFTER - 60)
    };
    assert_eq!(
        due(std::slice::from_ref(&s), &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "not before twenty minutes"
    );
    let tells = due(std::slice::from_ref(&s), &mut told, NOW + 60, clock);
    assert_eq!(tells.len(), 1, "woken at twenty minutes: {tells:?}");
    assert!(tells[0].wakes, "it is woken itself");
    assert_eq!(tells[0].to, "8C7D8C31", "to its own address");
    assert!(
        tells[0].text.starts_with(
            "8C7D8C31: this session has sat idle 0 h 20 min on QEST-1, naming no next step"
        ),
        "{}",
        tells[0].text
    );
    assert!(
        tells[0].text.contains(
            "Answer this with re, saying which. Send it to CGFUHT, cadence's keeper, with re \
             set: cadence reads it by its re, whoever it goes to."
        ),
        "its answer doesn't go to cadence's keeper: {}",
        tells[0].text
    );
    assert!(
        tells[0].text.contains(
            "naming no next step: its last turn ended at t98860. Take up its next piece now, \
             and focus a plan whose next item says it, so it can be woken to it; or, if nothing \
             is its to do, say so in its answer and stop with nothing left running. No act of a \
             session's own parks it: the harness parks one left so, where its machine's park \
             switch is on. If it waits on someone, ask them with a question"
        ),
        "one an orchestrator leads isn't told to take its work up, how to be woken to a \
         step, or what to do with nothing to take up: {}",
        tells[0].text
    );
    assert!(
        tells[0].text.contains(&format!(
            "If it waits on someone, ask them with a question, or run `hypha starve` with \
             `priority: sclerotial` and a note saying on whom or on what, which rests the hypha \
             for every session on it; if its work is done, `hypha autolyse` it, or rest it so with \
             a note if closing it is another's; if its work moved to another session, `hypha \
             session-detach` this one. {}",
            read_by(true)
        )),
        "it isn't told the acts cadence reads, so it parks in words alone: {}",
        tells[0].text
    );
    assert_eq!(
        due(std::slice::from_ref(&s), &mut told, NOW + 1800, clock),
        Vec::<Tell>::new(),
        "asked once"
    );
    let later = NOW - (WAKE_AFTER - 60) + IDLE_FOR;
    let tells = due(&[s], &mut told, later, clock);
    assert_eq!(
        tells.len(),
        1,
        "its orchestrator hears at two hours: {tells:?}"
    );
    assert!(!tells[0].wakes, "{tells:?}");
    assert!(
        tells[0]
            .text
            .contains("asked at t100060 to take up its hypha"),
        "{}",
        tells[0].text
    );
}

#[test]
fn background_work_holds_back_a_wake_an_hour_at_most() {
    let mut told = Told::default();
    let s = Quiet {
        jobs: jobs(&["j1"]),
        ..with_next(WORKS_AT_MOST - 60)
    };
    assert_eq!(
        due(std::slice::from_ref(&s), &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "its work's end will wake it within the hour"
    );
    let tells = due(&[s], &mut told, NOW + 60, clock);
    assert_eq!(tells.len(), 1, "woken past the hour: {tells:?}");
    assert!(tells[0].wakes, "{tells:?}");
    assert!(
        tells[0]
            .text
            .contains("background work of its own has run all that while"),
        "it isn't told its work still runs: {}",
        tells[0].text
    );
}

#[test]
fn one_woken_to_its_quest_is_asked_again_only_after_two_hours() {
    let mut told = Told::default();
    // Idle from `at`, its last turn's end.
    let from = |at| Quiet {
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    let stepless = |at| Quiet {
        stepless: true,
        ..from(at)
    };
    assert_eq!(
        due(&[stepless(NOW - WAKE_AFTER)], &mut told, NOW, clock).len(),
        1,
        "woken to its hypha"
    );
    // It answers, naming a step, and is woken to that step.
    let stepped = Quiet {
        next: Some("Merge #12".into()),
        ..from(NOW + 600)
    };
    assert_eq!(
        due(&[stepped], &mut told, NOW + 600 + WAKE_AFTER, clock).len(),
        1,
        "woken to a real step"
    );
    // It answers again, naming none, in a spell of its own.
    let again = NOW + 900 + WAKE_AFTER;
    assert_eq!(
        due(&[stepless(again)], &mut told, again + WAKE_AFTER, clock),
        Vec::<Tell>::new(),
        "going back and forth between a step and none woke it to its hypha again"
    );
    let tells = due(&[stepless(again)], &mut told, NOW + IDLE_FOR, clock);
    assert_eq!(tells.len(), 1, "two hours on, it is asked again: {tells:?}");
    assert!(tells[0].wakes, "{tells:?}");
}

#[test]
fn seynt2_resumed_with_alarms_running_is_woken() {
    let mut told = Told::default();
    // 22:15, five minutes after its pi started again.
    let tells = due(&[seynt2()], &mut told, 1_795_058_100, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert!(tells[0].wakes, "woken itself, not told of: {tells:?}");
    assert!(
        tells[0]
            .text
            .starts_with("SEYNT2: this session has sat idle 1 h 49 min on QEST-20261113-SEYNT2"),
        "{}",
        tells[0].text
    );
    let mut told = Told::default();
    let soon = Quiet {
        turned: Some(1_795_058_100 - 40 * 60),
        since: Some(1_795_058_100 - 40 * 60),
        ..seynt2()
    };
    assert_eq!(
        due(&[soon], &mut told, 1_795_058_100, clock),
        Vec::<Tell>::new(),
        "forty minutes into its alarms, their end still wakes it"
    );
}

fn with_next(idle: i64) -> Quiet {
    Quiet {
        next: Some("Merge #12 once its gate passes".into()),
        ..quiet(idle)
    }
}

fn clock(at: i64) -> String {
    format!("t{at}")
}

/// One no orchestrator leads, as a session started by hand is, its last
/// turn ended at `at`.
fn unled(at: i64) -> Quiet {
    Quiet {
        orchestrated_by: None,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    }
}

#[test]
fn one_no_orchestrator_leads_is_asked_itself_a_day_on_and_no_one_is_told() {
    let stepped = |at| Quiet {
        next: Some("Merge #12".into()),
        ..unled(at)
    };
    let mut told = Told::default();
    let inside = due(&[stepped(NOW - UNLED_AFTER + 1)], &mut told, NOW, clock);
    assert!(
        inside.is_empty(),
        "one no orchestrator leads was asked or told of inside a day: {inside:?}"
    );
    let tells = due(&[stepped(NOW - UNLED_AFTER)], &mut told, NOW, clock);
    assert!(
        tells.len() == 1
            && tells[0].wakes
            && tells[0].to == "8C7D8C31"
            && tells[0].text.ends_with(UNLED_HEARS),
        "a day idle with a step, it wasn't asked itself, or was promised a line no one \
         sends: {tells:?}"
    );
    let later = due(
        &[stepped(NOW - UNLED_AFTER)],
        &mut told,
        NOW + IDLE_FOR + WAKE_AFTER,
        clock,
    );
    assert!(
        later.is_empty(),
        "it was asked of its step twice, or someone was told of it: {later:?}"
    );
    // Asked once for good, one whose work sat on was never asked again:
    // it is left a week from the wake, to the second, then asked anew.
    let mut week = |at| due(&[stepped(NOW - UNLED_AFTER)], &mut told, at, clock);
    assert!(
        week(NOW + UNLED_AGAIN - 1).is_empty(),
        "it was asked of its step again inside a week"
    );
    let anew = week(NOW + UNLED_AGAIN);
    assert!(
        anew.len() == 1 && anew[0].wakes,
        "a week on, still idle on its step, it wasn't asked again: {anew:?}"
    );
    // Naming no step, it is woken to its quest, and again only a week
    // on, whatever its answer said: nothing reads an answer's words.
    let stepless = |at| Quiet {
        stepless: true,
        ..unled(at)
    };
    let mut told = Told::default();
    let first = due(&[stepless(NOW - UNLED_AFTER)], &mut told, NOW, clock);
    assert!(
        first.len() == 1 && first[0].wakes && first[0].text.contains("naming no next step"),
        "a day idle naming no step, it wasn't woken to its quest: {first:?}"
    );
    let answered = NOW + 300;
    let before = answered + UNLED_AFTER - 1;
    let early = due(&[stepless(answered)], &mut told, before, clock);
    assert!(
        early.is_empty(),
        "its answer's spell was asked of, or told to someone, inside a day: {early:?}"
    );
    // A day after each answer it was asked the same again, a turn a day
    // for one waiting on the person who drives it.
    let daily = due(&[stepless(answered)], &mut told, before + 1, clock);
    assert!(
        daily.is_empty(),
        "a day after its answer it was asked the same again: {daily:?}"
    );
    let inside = due(
        &[stepless(answered)],
        &mut told,
        NOW + UNLED_AGAIN - 1,
        clock,
    );
    assert!(inside.is_empty(), "asked again inside a week: {inside:?}");
    let again = due(&[stepless(answered)], &mut told, NOW + UNLED_AGAIN, clock);
    assert!(
        again.len() == 1 && again[0].wakes,
        "a week after it was asked, still naming no step, it wasn't asked again: {again:?}"
    );
    // A step named since is another matter: asked of none, it is asked
    // of the step once a day idle on it.
    let mut told = Told::default();
    let _ = due(&[stepless(NOW - UNLED_AFTER)], &mut told, NOW, clock);
    let stepped_since = due(
        &[stepped(answered)],
        &mut told,
        answered + UNLED_AFTER,
        clock,
    );
    assert!(
        stepped_since.len() == 1 && stepped_since[0].text.contains("\"Merge #12\""),
        "a step named since it was asked of none went unasked: {stepped_since:?}"
    );
}

/// What a case changes of the session it starts from.
type Change = fn(&mut Quiet);

#[test]
fn an_orchestrator_or_one_no_line_reaches_is_not_asked_as_one_no_one_leads() {
    let day = |change: Change| {
        let mut s = Quiet {
            next: Some("Merge #12".into()),
            ..unled(NOW - UNLED_AFTER)
        };
        change(&mut s);
        due(&[s], &mut Told::default(), NOW, clock)
    };
    assert_eq!(day(|_| ()).len(), 1, "the session these cases change");
    // An orchestrator names itself, or names none and hears its own
    // orchestration, as R2QYXJ, 8VBQXO and LWKYKQ did on 6 December.
    let cases: [(&str, Change); 5] = [
        ("an orchestrator naming itself", |s| {
            s.orchestrated_by = Some("8c7d8c31".into());
        }),
        ("an orchestrator naming none", |s| s.orchestrates = true),
        ("one whose hypha routes or rests", |s| s.alone = true),
        ("one not listening", |s| s.listening = false),
        ("one whose pi doesn't run", |s| s.running = false),
    ];
    for (which, change) in cases {
        let none = day(change);
        assert!(none.is_empty(), "{which} was asked or told of: {none:?}");
    }
}

#[test]
fn one_no_orchestrator_leads_is_asked_to_step_or_stop_and_promised_no_line() {
    let stepped = Quiet {
        next: Some("Merge #12".into()),
        ..unled(NOW - UNLED_AFTER)
    };
    let tells = due(&[stepped], &mut Told::default(), NOW, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert_eq!(
        tells[0].text,
        "8C7D8C31: this session has sat idle 24 h 00 min with a next step of its own, \"Merge \
         #12\": its last turn ended at t13600. No orchestrator is named for this session, so \
         cadence asks it itself, a day idle: take its next step now; or, if nothing is its to do, \
         say so in its answer and stop with nothing left running. No act of a session's own \
         parks it: the harness parks one left so, where its machine's park switch is on. If it \
         waits on the person who drives this session, say so and leave it to them: cadence asks \
         again a week on. If it waits on someone else, ask them with a question, or run `hypha \
         starve` with `priority: sclerotial` and a note saying on whom, which rests the hypha for \
         every session on it; if it waits on work it runs in the background, say when it ends and \
         leave the hypha moving; if it is another's, hand it to them by name. Cadence rests a \
         session by its hypha's growth or by the session's own park, which the harness makes once \
         it is idle. A question it asked holds its wake while unanswered, a wait it names on its \
         strip holds it two hours from that line, and one its session listing marks detached, or \
         whose hypha a live session on another machine carries on an anastomosis beneath it, is \
         spared a wake. An answer's words change none of these, so a \
         park said only in words rests nothing. Answer this with re, saying which. Send it to \
         CGFUHT, cadence's keeper, with re set: cadence reads it by its re, whoever it goes to. No \
         one else hears of this session idle: what it does with this is all that moves it."
    );
    let stepless = Quiet {
        stepless: true,
        ..unled(NOW - UNLED_AFTER)
    };
    let tells = due(&[stepless], &mut Told::default(), NOW, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    let text = &tells[0].text;
    assert!(
        text.contains(&format!(
            "naming no next step: its last turn ended at t13600. {} If it waits on someone \
             else, ask them",
            asks(false, true, true)
        )) && text.ends_with(UNLED_HEARS),
        "naming no step, it wasn't asked to take up its next piece or stop: {text}"
    );
    assert!(
        text.contains(
            "cadence asks it itself, a day idle: take up its next piece now, and focus a plan \
             whose next item says it, so it can be woken to it; or, if nothing is its to do, say \
             so in its answer and stop with nothing left running."
        ) && !text.contains("its orchestrator"),
        "its two ends aren't the ones kept for it, or it was told of an orchestrator it \
         hasn't: {text}"
    );
}

fn told_to_orchestrator(tells: &[Tell]) -> Vec<&Tell> {
    tells.iter().filter(|t| !t.wakes).collect()
}

#[test]
fn a_cell_of_a_quest_that_routes_is_never_woken_or_told_of() {
    let mut told = Told::default();
    // As 8GYNJ6, the void, on 19 November: idle by design on its quest.
    let void = |idle| Quiet {
        alone: true,
        stepless: true,
        ..quiet(idle)
    };
    assert_eq!(
        due(&[void(WAKE_AFTER)], &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "woken at twenty minutes"
    );
    assert_eq!(
        due(&[void(IDLE_FOR + 3600)], &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "told of at two hours"
    );
    let readme = |front: &str| format!("---\nid: QEST-1\n{front}status: active\n---\n# Q\n");
    assert!(
        routes(&readme("hears: addressed\n")),
        "the harness's mark unread"
    );
    assert!(
        routes(&readme("hears: \"addressed\"\n")),
        "the mark quoted unread"
    );
    assert!(!routes(&readme("")), "a hypha with no mark read as routing");
    assert!(
        !routes("# Q\n\nhears: addressed\n"),
        "a body's line read as its frontmatter"
    );
}

/// A quest its cell parked or put off rests, by its priority alone; one
/// moving, naming none, or only ended, paused or blocked by its status,
/// doesn't, so its cell is still woken to park with a note.
#[test]
fn a_quest_parked_or_put_off_rests_and_one_moving_or_ended_does_not() {
    let readme = |front: &str| format!("---\nid: QEST-1\n{front}---\n# Q\n");
    for front in [
        "status: active\npriority: bench\n",
        "status: active\npriority: someday\n",
        "status: active\npriority: queued\n",
        "status: active\npriority: \"bench\"\n",
        "status: active\npriority: 'someday'\n",
        "status: paused\npriority: bench\n",
        "status: blocked\npriority: queued\n",
        "priority: someday\n",
    ] {
        assert!(rests(&readme(front)), "{front:?} read as moving");
    }
    for front in [
        "status: active\npriority: driving\n",
        "status: active\n",
        "status: paused\npriority: active\n",
        "status: blocked\npriority: driving\n",
        "status: concluded\npriority: active\n",
        "status: concluded\npriority: queued\n",
        "status: retired\npriority: someday\n",
        "status: \"concluded\"\npriority: bench\n",
        "status: retired\n",
        "",
    ] {
        assert!(!rests(&readme(front)), "{front:?} read as resting");
    }
    assert!(
        !rests(&format!("{}priority: bench\n", readme("status: active\n"))),
        "a body's line after its frontmatter read as part of it"
    );
}

/// A cell on a quest parked on the bench, its last turn `idle` before
/// `NOW`, its next step starting at `start`, as the wake reads it at `now`
/// given what `told` holds (see `tell::placed`).
fn parked_at(start: i64, idle: i64, told: &Told, now: i64) -> Quiet {
    let parked = std::collections::BTreeMap::from([("QEST-1".to_owned(), false)]);
    let q = Quiet {
        starts: Some(start),
        ..with_next(idle)
    };
    let next = q.next.clone().unwrap_or_default();
    let asked = told
        .woken
        .get(&q.session)
        .is_some_and(|w| w.asked_of(&next, Some(start)));
    Quiet {
        alone: tell::left_alone_on(&parked, Some("QEST-1"), Some(start), asked, now),
        ..q
    }
}

#[test]
fn a_parked_cells_dated_step_wakes_it_once_and_its_orchestrator_never_hears() {
    // Its step started half an hour ago, three hours after its last turn;
    // or three hours ago, the machine asleep through all of it.
    for start in [NOW - 1800, NOW - 3 * 3600] {
        let mut told = Told::default();
        let tells = due(
            &[parked_at(start, 4 * 3600, &told, NOW)],
            &mut told,
            NOW,
            clock,
        );
        assert!(
            tells.len() == 1 && tells[0].wakes,
            "not woken to its step {} s after it started: {tells:?}",
            NOW - start
        );
        for later in [NOW + 600, NOW + 3 * 3600, NOW + 2 * 86_400] {
            assert_eq!(
                due(
                    &[parked_at(start, 4 * 3600, &told, later)],
                    &mut told,
                    later,
                    clock
                ),
                Vec::<Tell>::new(),
                "woken again, or its orchestrator told, {} s after its step started",
                later - start
            );
        }
    }
}

#[test]
fn a_parked_cell_working_late_into_its_step_or_whose_wake_failed_is_woken_still() {
    // Its last turn ended 105 minutes after its step's start: its wake
    // comes 20 minutes later, past two hours from the start.
    let start = NOW - 125 * 60;
    let mut told = Told::default();
    let tells = due(
        &[parked_at(start, WAKE_AFTER, &told, NOW)],
        &mut told,
        NOW,
        clock,
    );
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "not woken twenty minutes after a turn late in its step: {tells:?}"
    );
    // Its wake's send failed and was taken back: the next tick tries again.
    unsay(&mut told, &tells[0]);
    let later = NOW + 600;
    let again = due(
        &[parked_at(start, WAKE_AFTER, &told, later)],
        &mut told,
        later,
        clock,
    );
    assert!(
        again.len() == 1 && again[0].wakes,
        "a wake whose send failed not tried again: {again:?}"
    );
}

#[test]
fn a_parked_cell_is_placed_by_the_start_its_step_names() {
    // 03:00 UTC on Friday 15 January 2027.
    let now = 1_799_982_000;
    let parked = std::collections::BTreeMap::from([("QEST-1".to_owned(), false)]);
    let place = |next: &str| {
        let q = Quiet {
            next: Some(next.to_owned()),
            ..quiet(3 * 3600)
        };
        let q = tell::placed(q, &parked, &Told::default(), now, &jiff::tz::TimeZone::UTC);
        (q.starts, q.alone)
    };
    assert_eq!(
        place("Judge it at Fri 15 02:30"),
        (Some(now - 1800), false),
        "a step due half an hour ago left a parked cell alone, or its start unread"
    );
    assert_eq!(
        place("Judge it at Thu 14 09:00"),
        (Some(now - 18 * 3600), false),
        "a step started yesterday, never woken to, left a parked cell alone"
    );
    assert_eq!(
        place("Merge it"),
        (None, true),
        "a parked cell with an undated step not left alone"
    );
    // Woken to yesterday's step this morning, and to an older one before.
    let woken = |next: &str, at: i64| Told {
        woken: std::collections::BTreeMap::from([(
            "s-1".to_owned(),
            Woken {
                since: at - WAKE_AFTER,
                at,
                next: next.to_owned(),
                to_quest: None,
            },
        )]),
        ..Told::default()
    };
    let step = "Judge it at Thu 14 09:00";
    let place_told = |told: &Told| {
        let q = Quiet {
            next: Some(step.to_owned()),
            ..quiet(3 * 3600)
        };
        tell::placed(q, &parked, told, now, &jiff::tz::TimeZone::UTC).alone
    };
    assert!(
        place_told(&woken(step, now - 3600)),
        "a parked cell woken to its step not left alone again"
    );
    assert!(
        !place_told(&woken(step, now - 20 * 3600)) && !place_told(&woken("Merge it", now - 3600)),
        "a wake before its step's start, or to another step, read as asking it of this one"
    );
}

#[test]
fn a_wake_before_a_steps_start_still_leaves_it_woken_once_it_starts() {
    // As F8TT8O on 19 November: woken at 05:15 to a step starting 09:00,
    // before its start was read.
    let mut told = Told::default();
    let s = Quiet {
        starts: Some(NOW + 3600),
        ..with_next(3 * 3600)
    };
    told.woken.insert(
        "s-1".into(),
        Woken {
            since: NOW - 3 * 3600,
            at: NOW - 600,
            next: "Merge #12 once its gate passes".into(),
            to_quest: None,
        },
    );
    let tells = due(
        std::slice::from_ref(&s),
        &mut told,
        NOW + 3600 + WAKE_AFTER,
        clock,
    );
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "not woken past its start for an earlier wake: {tells:?}"
    );
}

#[test]
fn a_wake_before_a_steps_start_tells_no_orchestrator_while_its_own_is_held_back() {
    // Its step started two hours ago, and it was woken to it the day
    // before; four idler are woken first, so its own wake waits a tick.
    let start = NOW - IDLE_FOR;
    let mut told = Told::default();
    told.woken.insert(
        "s-1".into(),
        Woken {
            since: start - 86_400,
            at: start - 86_400 + WAKE_AFTER,
            next: "Merge #12 once its gate passes".into(),
            to_quest: None,
        },
    );
    let mut sessions: Vec<Quiet> = (0..WAKE_AT_MOST)
        .map(|n| Quiet {
            session: format!("idler-{n}"),
            address: format!("IDLER{n}"),
            ..with_next(4 * 3600)
        })
        .collect();
    sessions.push(Quiet {
        starts: Some(start),
        ..with_next(3 * 3600)
    });
    let tells = due(&sessions, &mut told, NOW, clock);
    assert!(
        tells.iter().all(|t| t.session != "s-1"),
        "its orchestrator told of a step it was never woken to since its start: {tells:?}"
    );
}

#[test]
fn a_resting_step_counts_as_due_in_the_two_hours_from_its_start() {
    assert!(
        !step_due(None, NOW) && !step_due(Some(NOW + 1), NOW),
        "an undated step, or one not yet started, counted due"
    );
    assert!(
        step_due(Some(NOW), NOW) && step_due(Some(NOW - IDLE_FOR + 60), NOW),
        "a step at its start or a minute short of two hours on not counted due"
    );
    assert!(
        !step_due(Some(NOW - IDLE_FOR), NOW),
        "a step two hours past its start still counted due"
    );
}

#[test]
fn a_step_dated_ahead_counts_no_idle_time_until_it_starts() {
    let mut told = Told::default();
    // Idle three hours, its step starting an hour from now.
    let s = Quiet {
        starts: Some(NOW + 3600),
        ..with_next(3 * 3600)
    };
    let sessions = std::slice::from_ref(&s);
    assert_eq!(
        due(sessions, &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "woken, or told of, before its step starts"
    );
    assert_eq!(
        due(sessions, &mut told, NOW + 3600 + WAKE_AFTER - 60, clock),
        Vec::<Tell>::new(),
        "woken under twenty minutes past its start"
    );
    let tells = due(sessions, &mut told, NOW + 3600 + WAKE_AFTER, clock);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "woken twenty minutes past its start: {tells:?}"
    );
    assert!(
        tells[0].text.contains(&format!(
            "has sat idle 0 h 20 min with a next step of its own, \
             \"Merge #12 once its gate passes\": its next step said it starts at t{}.",
            NOW + 3600
        )),
        "its spell said as a turn's end: {}",
        tells[0].text
    );
    assert!(
        told_to_orchestrator(&due(sessions, &mut told, NOW + 3600 + IDLE_FOR - 60, clock))
            .is_empty(),
        "its orchestrator told under two hours past its start"
    );
    assert_eq!(
        told_to_orchestrator(&due(sessions, &mut told, NOW + 3600 + IDLE_FOR, clock)).len(),
        1,
        "its orchestrator told two hours past its start"
    );
}

#[test]
fn a_session_idle_two_hours_is_told_to_its_orchestrator_once() {
    let mut told = Told::default();
    let sessions = [quiet(IDLE_FOR + 5 * 60)];
    let tells = due(&sessions, &mut told, NOW, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert_eq!(tells[0].to, "VP50PC", "told to its orchestrator");
    assert!(!tells[0].wakes, "one with no next step isn't woken");
    assert!(
        tells[0]
            .text
            .starts_with("8C7D8C31 on QEST-1 has sat idle 2 h 05 min: its last turn ended at"),
        "{}",
        tells[0].text
    );
    assert!(tells[0].text.contains("(session s-1)"), "{}", tells[0].text);
    assert_eq!(
        due(&sessions, &mut told, NOW + 3600, clock),
        Vec::<Tell>::new(),
        "a spell is told once"
    );
}

#[test]
fn a_new_turn_starts_a_new_spell() {
    let mut told = Told::default();
    assert_eq!(
        due(&[quiet(IDLE_FOR)], &mut told, NOW, clock).len(),
        1,
        "the first spell is told"
    );
    let again = quiet(IDLE_FOR - 60);
    assert_eq!(
        due(std::slice::from_ref(&again), &mut told, NOW, clock),
        Vec::<Tell>::new(),
        "a spell under two hours isn't"
    );
    assert_eq!(
        due(&[again], &mut told, NOW + 60, clock).len(),
        1,
        "the new spell is told at two hours"
    );
}

#[test]
fn one_that_never_turned_since_its_start_says_so() {
    let mut told = Told::default();
    // As `Quiet::from` reads one that never turned: its spell from its
    // pi's start.
    let s = Quiet {
        turned: None,
        started: Some(NOW - IDLE_FOR),
        unstarted: true,
        ..quiet(IDLE_FOR)
    };
    let tells = due(&[s], &mut told, NOW, clock);
    assert!(
        tells[0]
            .text
            .contains("its pi started at t92800 and has taken no turn since"),
        "{}",
        tells[0].text
    );
}

#[test]
fn one_resumed_by_a_restart_is_idle_from_its_last_turn() {
    let mut told = Told::default();
    let s = Quiet {
        started: Some(NOW - 600),
        unstarted: true,
        ..quiet(IDLE_FOR)
    };
    let tells = due(&[s], &mut told, NOW, clock);
    assert_eq!(tells.len(), 1, "told though its pi started ten minutes ago");
    assert!(
        tells[0].text.contains(
            "its last turn ended at t92800, before its pi started again at t99400, with none since"
        ),
        "{}",
        tells[0].text
    );
}

#[test]
fn busy_parked_dead_unled_and_recent_sessions_are_not_told() {
    let long = IDLE_FOR * 3;
    let cases = [
        quiet(IDLE_FOR - 1),
        Quiet {
            listening: false,
            ..with_next(long)
        },
        Quiet {
            running: false,
            ..with_next(long)
        },
        Quiet {
            orchestrated_by: None,
            ..with_next(long)
        },
        Quiet {
            orchestrated_by: Some("8c7d8c31".into()),
            ..with_next(long)
        },
        Quiet {
            since: None,
            ..with_next(long)
        },
    ];
    for case in cases {
        let mut told = Told::default();
        assert!(
            due(std::slice::from_ref(&case), &mut told, NOW, clock).is_empty(),
            "{case:?}"
        );
    }
}

#[test]
fn one_with_a_next_step_is_woken_itself_at_twenty_minutes_once() {
    let mut told = Told::default();
    assert!(
        due(&[with_next(WAKE_AFTER - 1)], &mut told, NOW, clock).is_empty(),
        "not before twenty minutes"
    );
    let tells = due(&[with_next(WAKE_AFTER)], &mut told, NOW, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert!(tells[0].wakes, "a wake, not a line for its orchestrator");
    assert_eq!(tells[0].to, "8C7D8C31", "sent to the session itself");
    assert_eq!(
        tells[0].text,
        "8C7D8C31: this session has sat idle 0 h 20 min with a next step of its own, \"Merge #12 \
         once its gate passes\": its last turn ended at t98800. Take it up now; or, if nothing is \
         its to do, say so in its answer and stop with nothing left running. No act of a \
         session's own parks it: the harness parks one left so, where its machine's park switch \
         is on. If it waits on \
         someone, ask them with a question, or run `hypha starve` with `priority: sclerotial` and \
         a note saying on whom, which rests the hypha for every session on it; if it waits on work \
         it runs in the background, say when it ends and leave the hypha moving; if it is \
         another's, hand it to them by name. Cadence rests a session by its hypha's growth or by \
         the session's own park, which the harness makes once it is idle. A question it asked \
         holds its wake while unanswered, a wait it names on its strip holds it two hours from \
         that line, and one its session listing marks detached, or whose \
         hypha a live session on another machine carries on an anastomosis beneath it, is spared a \
         wake, though its orchestrator still hears of each at two hours. An answer's words change \
         none of these, so a park said only in words rests nothing. Answer this with re, saying \
         which. Send it to CGFUHT, cadence's keeper, with re set: cadence reads it by its re, \
         whoever it goes to. VP50PC hears of it at two hours idle."
    );
    assert!(
        due(&[with_next(WAKE_AFTER)], &mut told, NOW + 600, clock).is_empty(),
        "a spell is woken once"
    );
}

#[test]
fn a_step_is_asked_of_once_and_its_orchestrator_hears_when_turns_dont_move_it() {
    let mut told = Told::default();
    assert_eq!(
        due(&[with_next(WAKE_AFTER)], &mut told, NOW, clock).len(),
        1,
        "asked first"
    );
    // It answers, a turn of its own, and sits with the same step.
    let answered = NOW + 60;
    let later = || Quiet {
        turned: Some(answered),
        since: Some(answered),
        ..with_next(0)
    };
    assert!(
        due(&[later()], &mut told, answered + WAKE_AFTER + 60, clock).is_empty(),
        "the same step asked of again"
    );
    let tells = due(&[later()], &mut told, answered + IDLE_FOR, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert!(!tells[0].wakes, "woken again rather than told of");
    assert!(
        tells[0].text.contains(
            " It was asked at t100000 to take up its next step, and the turns since \
             haven't moved it."
        ),
        "{}",
        tells[0].text
    );
    let moved = Quiet {
        next: Some("Rebase #12 onto main".into()),
        ..later()
    };
    let tells = due(&[moved], &mut told, answered + IDLE_FOR + 300, clock);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "a new step wasn't asked of: {tells:?}"
    );
}

/// Idle from `at`, its last turn's end, with the step `with_next` names.
fn stepped_from(at: i64) -> Quiet {
    Quiet {
        turned: Some(at),
        since: Some(at),
        ..with_next(0)
    }
}

#[test]
fn an_orchestrator_hears_once_of_a_step_that_turns_dont_move() {
    // F0BKO3 on 6 December: asked at 16:12 of a step others held, it
    // answered at 23:18 that it held none, and its orchestrator was told
    // at 01:22 that it had sat idle two hours, the old ask cited again.
    let mut told = Told::default();
    assert_eq!(
        due(&[with_next(WAKE_AFTER)], &mut told, NOW, clock).len(),
        1,
        "asked first"
    );
    let answered = NOW + 60;
    let tells = due(
        &[stepped_from(answered)],
        &mut told,
        answered + IDLE_FOR,
        clock,
    );
    assert!(
        tells.len() == 1 && !tells[0].wakes,
        "its orchestrator didn't hear the first time: {tells:?}"
    );
    unsay(&mut told, &tells[0]);
    let resent = due(
        &[stepped_from(answered)],
        &mut told,
        answered + IDLE_FOR + 60,
        clock,
    );
    assert!(
        resent.len() == 1 && !resent[0].wakes,
        "a line that couldn't be sent counted as heard: {resent:?}"
    );
    // A question of its own, waited on and answered, names no other step.
    let waiting = Quiet {
        next: None,
        ..stepped_from(answered + IDLE_FOR + 300)
    };
    watch(&[waiting], &mut told, answered + IDLE_FOR + 300);
    // It answers its orchestrator, a turn, and sits with the same step.
    let again = answered + IDLE_FOR + 600;
    let tells = due(&[stepped_from(again)], &mut told, again + IDLE_FOR, clock);
    assert!(
        tells.is_empty(),
        "the same ask was cited again a spell on: {tells:?}"
    );
    // A new step is asked of, and heard of when it sits unanswered.
    let moved = Quiet {
        next: Some("Rebase #12 onto main".into()),
        ..stepped_from(again)
    };
    let asked = again + IDLE_FOR + 300;
    let tells = due(std::slice::from_ref(&moved), &mut told, asked, clock);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "a new step wasn't asked of: {tells:?}"
    );
    let tells = due(&[moved], &mut told, asked + WAKE_AFTER, clock);
    assert!(
        tells.len() == 1 && !tells[0].wakes && tells[0].text.contains("has taken no turn since"),
        "a new step left unanswered wasn't heard of: {tells:?}"
    );
    // A presence unread at one tick may be one being written: only the
    // second tick running that reads none forgets what was heard.
    seen(&mut told, &[other()], asked + WAKE_AFTER);
    let flickered = told.heard.len();
    seen(&mut told, &[other()], asked + WAKE_AFTER + 300);
    assert_eq!(
        (flickered, told.heard.len()),
        (1, 0),
        "what was heard was forgotten at one tick's unread presence, or kept past two: {:?}",
        told.heard
    );
    assert_eq!(
        told.notes.last().map(String::as_str),
        Some(
            "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: its \
             presence was read at neither of two ticks."
        ),
        "the journal isn't told why what was heard was forgotten"
    );
}

#[test]
fn one_naming_no_step_is_heard_of_once_though_woken_to_its_quest_again() {
    let mut told = Told::default();
    let stepless = |at: i64| Quiet {
        stepless: true,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    let first = NOW - WAKE_AFTER;
    assert_eq!(
        due(&[stepless(first)], &mut told, NOW, clock).len(),
        1,
        "woken to its hypha"
    );
    let tells = due(&[stepless(first)], &mut told, first + IDLE_FOR, clock);
    assert!(
        tells.len() == 1 && !tells[0].wakes,
        "its orchestrator didn't hear the first time: {tells:?}"
    );
    // Three hours on it answers that it holds nothing, a turn.
    let again = NOW + 3 * 3600;
    let tells = due(&[stepless(again)], &mut told, again + WAKE_AFTER, clock);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "not woken to its hypha in its new spell: {tells:?}"
    );
    assert!(
        tells[0].text.ends_with(
            "VP50PC heard of it idle on this, and hears again once it has worked since, \
                 or a day after it did."
        ),
        "a wake promised a line its spell won't bring: {}",
        tells[0].text
    );
    let tells = due(&[stepless(again)], &mut told, again + IDLE_FOR, clock);
    assert!(
        tells.is_empty(),
        "its orchestrator heard again of one it knows names no step: {tells:?}"
    );
    // Woken to its quest spell after spell, it still ends at someone.
    let heard = first + IDLE_FOR;
    let early = due(&[stepless(again)], &mut told, heard + HEARD_FOR - 1, clock);
    let tells = due(&[stepless(again)], &mut told, heard + HEARD_FOR, clock);
    assert!(
        early.is_empty() && tells.len() == 1 && !tells[0].wakes,
        "what was heard didn't stand a day, or stood longer: {early:?} {tells:?}"
    );
}

#[test]
fn a_step_taken_up_between_makes_the_next_idleness_news() {
    // Heard of naming no step, it is given a piece, names it, finishes
    // inside two hours and names none again: a second idleness, the one
    // this module opens with, where F0BKO3's answer moved nothing. The
    // same of a step heard of, another taken up and done, and the first
    // again.
    let at = |from: i64, next: Option<&str>| Quiet {
        next: next.map(str::to_owned),
        stepless: next.is_none(),
        turned: Some(from),
        since: Some(from),
        ..quiet(0)
    };
    let (first, working, done) = (NOW - IDLE_FOR, NOW + 3600, NOW + 3 * 3600);
    for heard in [None, Some("Merge #12 once its gate passes")] {
        let mut told = Told::default();
        let woken = due(&[at(first, heard)], &mut told, NOW, clock);
        let tells = due(&[at(first, heard)], &mut told, NOW + WAKE_AFTER, clock);
        assert!(
            woken.len() == 1 && tells.len() == 1 && !tells[0].wakes,
            "{heard:?}: its orchestrator didn't hear the first time: {woken:?} {tells:?}"
        );
        let other = at(working, Some("Rebase #12 onto main"));
        let busy = due(&[other], &mut told, working + 60, clock);
        assert!(
            busy.is_empty(),
            "{heard:?}: a minute into another step it was asked or told of: {busy:?}"
        );
        let tells: Vec<Tell> = [done + WAKE_AFTER, done + IDLE_FOR]
            .into_iter()
            .flat_map(|now| due(&[at(done, heard)], &mut told, now, clock))
            .collect();
        assert_eq!(
            told_to_orchestrator(&tells).len(),
            1,
            "{heard:?}: idle again after work on another step, it reached nobody: {tells:?}"
        );
    }
}

#[test]
fn what_was_heard_stands_only_for_the_one_that_heard_and_a_day() {
    let mut told = Told::default();
    let first = NOW - IDLE_FOR;
    due(&[stepped_from(first)], &mut told, NOW, clock);
    let tells = due(&[stepped_from(first)], &mut told, NOW + WAKE_AFTER, clock);
    assert!(
        tells.len() == 1 && tells[0].to == "VP50PC",
        "its orchestrator didn't hear the first time: {tells:?}"
    );
    // Another orchestrator takes it over: it has heard nothing.
    let again = NOW + 3600;
    let taken = |at: i64| Quiet {
        orchestrated_by: Some("WCJQSG".into()),
        ..stepped_from(at)
    };
    let tells = due(&[taken(again)], &mut told, again + IDLE_FOR, clock);
    assert!(
        tells.len() == 1 && tells[0].to == "WCJQSG",
        "one that took it over was counted as having heard: {tells:?}"
    );
    // An answer hours on, a turn too short to be work, and the step sits.
    let (heard, stalled) = (again + IDLE_FOR, again + 3 * 3600);
    let early = due(&[taken(stalled)], &mut told, heard + HEARD_FOR - 1, clock);
    let tells = due(&[taken(stalled)], &mut told, heard + HEARD_FOR, clock);
    assert!(
        early.is_empty() && tells.len() == 1 && tells[0].to == "WCJQSG",
        "what was heard didn't stand a day, or stood longer: {early:?} {tells:?}"
    );
}

/// What a tick sees of a session since it was heard of: when the tick
/// ran, then its last turn's end, whether a run of it is under way and
/// whether a job of its own runs.
type Tick = (i64, (i64, bool, bool));

fn rest(now: i64, turned: i64) -> Tick {
    (now, (turned, false, false))
}

fn run(now: i64) -> Tick {
    (now, (now - 10, true, false))
}

fn job(now: i64, turned: i64) -> Tick {
    (now, (turned, false, true))
}

/// Ticks from `b` on by what they see, each with how often the idleness
/// after them is told again: only work a tick finds still under way at
/// the next is work. The timer's ticks are five minutes apart, each
/// late by what its start took, so the bounds are held a second either
/// side, off the timer's own period.
fn seen_since(b: i64) -> Vec<(&'static str, Vec<Tick>, usize)> {
    let apart = vec![run(b), rest(b + 300, b + 100), run(b + 600)];
    let runs = |at: &[i64]| at.iter().map(|after| run(b + after)).collect::<Vec<Tick>>();
    vec![
        ("an answer seen ended", vec![rest(b + 60, b)], 0),
        ("a run ended by the next tick", runs(&[0]), 0),
        ("two runs, at rest the tick between", apart, 0),
        ("runs two hours apart, no tick between", runs(&[0, 7200]), 0),
        ("a run at two ticks", runs(&[0, 300]), 1),
        (
            "a run at two ticks, the second a second early",
            runs(&[0, 299]),
            1,
        ),
        (
            "a run at two ticks, the first three minutes late",
            runs(&[0, 120]),
            1,
        ),
        (
            "a run at a tick and one by hand on its heels",
            runs(&[0, 119]),
            0,
        ),
        (
            "a run at two ticks, the one between never run",
            runs(&[0, 600]),
            1,
        ),
        (
            "the same, the second three minutes late",
            runs(&[0, 780]),
            1,
        ),
        ("the same, a second later than that", runs(&[0, 781]), 0),
        (
            "a run at two ticks after the clock was set back",
            runs(&[300, 0, 150]),
            1,
        ),
        (
            "a job at two ticks",
            vec![job(b, b - 60), job(b + 300, b - 60)],
            1,
        ),
        (
            "a run that leaves a job",
            vec![run(b), job(b + 300, b + 100)],
            1,
        ),
    ]
}

#[test]
fn work_since_it_was_heard_of_makes_the_next_idleness_news() {
    // What a step's name can't show: hours on the step it was heard of,
    // one naming no step given a piece, and a spared helper that took
    // its next piece naming none. Each sat unsaid for the rest of the
    // day while only another step's name forgot what was heard.
    let shaped = |shape: usize, (turned, busy, working): (i64, bool, bool)| Quiet {
        next: (shape == 0).then(|| "Merge #12 once its gate passes".to_owned()),
        stepless: shape == 1,
        spared: shape == 2,
        turned: Some(turned),
        since: Some(turned),
        listening: !busy,
        busy,
        jobs: if working { jobs(&["j1"]) } else { jobs(&[]) },
        ..quiet(0)
    };
    let first = NOW - IDLE_FOR;
    for shape in 0..3 {
        for (what, ticks, again) in seen_since(NOW + 3 * 3600) {
            let mut told = Told::default();
            let tells: Vec<Tell> = [NOW, NOW + WAKE_AFTER, NOW + WAKE_AFTER + 300]
                .into_iter()
                .flat_map(|now| due(&[shaped(shape, rest(now, first).1)], &mut told, now, clock))
                .collect();
            assert_eq!(
                told_to_orchestrator(&tells).len(),
                1,
                "shape {shape}: its orchestrator didn't hear once the first time: {tells:?}"
            );
            // Its work ends in a turn a tick finds ended, and it sits.
            // Cadence starts anew at each tick, holding only what its
            // file kept.
            let done = ticks.last().map_or(first, |(now, _)| now + 290);
            let sits = [done + 10, done + WAKE_AFTER, done + IDLE_FOR].map(|now| rest(now, done));
            let mut tells = Vec::new();
            for (now, tick) in ticks.iter().chain(&sits) {
                let kept = serde_json::to_string(&told).expect("what was told, written");
                told = serde_json::from_str(&kept).expect("what was told, read");
                tells.extend(due(&[shaped(shape, *tick)], &mut told, *now, clock));
            }
            assert_eq!(
                told_to_orchestrator(&tells).len(),
                again,
                "shape {shape}, {what}: its idleness after wasn't told that often: {tells:?}"
            );
        }
    }
}

#[test]
fn what_was_heard_is_forgotten_by_its_own_session_and_quest_alone() {
    // Another session waiting on an answer names no step, and so would
    // keep anyone's record standing were it asked of it.
    let other = |now: i64| Quiet {
        address: "B0B0B0B0".into(),
        session: "s-2".into(),
        turned: Some(now),
        since: Some(now),
        ..quiet(0)
    };
    let mut told = Told::default();
    let (first, heard) = (NOW - IDLE_FOR, NOW + WAKE_AFTER);
    due(&[stepped_from(first), other(NOW)], &mut told, NOW, clock);
    let tells = due(
        &[stepped_from(first), other(heard)],
        &mut told,
        heard,
        clock,
    );
    assert!(
        tells.len() == 1 && tells[0].session == "s-1" && !tells[0].wakes,
        "its orchestrator didn't hear the first time: {tells:?}"
    );
    // Seen on another step for a tick, then idle on the first again.
    let working = NOW + 3600;
    let moved = Quiet {
        next: Some("Rebase #12 onto main".into()),
        ..stepped_from(working)
    };
    due(
        &[moved, other(working + 60)],
        &mut told,
        working + 60,
        clock,
    );
    let forgotten = |told: &Told, why: &str| {
        let note =
            format!("cadence: what VP50PC heard of session s-1 sitting idle is forgotten: {why}.");
        told.notes.contains(&note)
    };
    assert!(
        forgotten(&told, "it names another step"),
        "the journal isn't told it was seen on another step: {:?}",
        told.notes
    );
    let done = NOW + 3 * 3600;
    let sits = done + IDLE_FOR;
    let tells = due(&[stepped_from(done), other(sits)], &mut told, sits, clock);
    let said = told_to_orchestrator(&tells);
    assert!(
        said.len() == 1 && said[0].session == "s-1",
        "another session naming no step kept what was heard of this one: {tells:?}"
    );
    // The same step's words on another quest are other work.
    let again = sits + 600;
    let elsewhere = Quiet {
        quest: Some("QEST-2".into()),
        ..stepped_from(again)
    };
    let tells = due(&[elsewhere], &mut told, again + IDLE_FOR, clock);
    assert_eq!(
        told_to_orchestrator(&tells).len(),
        1,
        "idle on another hypha, it reached nobody: {tells:?}"
    );
    assert!(
        forgotten(&told, "it is on another hypha"),
        "the journal isn't told it was seen on another quest: {:?}",
        told.notes
    );
}

#[test]
fn a_spared_session_is_heard_of_once_while_it_stays_spared() {
    // 85PKB2 on 6 December: detached and holding nothing, it was told of
    // at each spell a turn of its own began.
    let mut told = Told::default();
    let spared = |at: i64| Quiet {
        spared: true,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    let tells = due(&[spared(NOW - IDLE_FOR)], &mut told, NOW, clock);
    assert!(
        tells.len() == 1 && tells[0].text.contains("It wasn't woken"),
        "its orchestrator didn't hear the first time: {tells:?}"
    );
    unsay(&mut told, &tells[0]);
    let resent = due(&[spared(NOW - IDLE_FOR)], &mut told, NOW + 60, clock);
    assert_eq!(
        resent.len(),
        1,
        "a line that couldn't be sent counted as heard: {resent:?}"
    );
    let again = NOW + 600;
    let tells = due(&[spared(again)], &mut told, again + IDLE_FOR, clock);
    assert!(
        tells.is_empty(),
        "one still spared was told of again a spell on: {tells:?}"
    );
    // Unspared for one tick, as a helper is while its quest's holder is
    // between two steps, and for another with a spared one between, it
    // is the same spared session a spell on.
    let attached = |at: i64| Quiet {
        spared: false,
        ..spared(at)
    };
    seen(&mut told, &[attached(again)], again + IDLE_FOR + 300);
    seen(&mut told, &[spared(again)], again + IDLE_FOR + 600);
    seen(&mut told, &[attached(again)], again + IDLE_FOR + 900);
    seen(&mut told, &[spared(again)], again + IDLE_FOR + 1200);
    // Its presence unread for a tick and it unspared at the next are
    // two flickers, each one tick's, and no one thing found twice.
    seen(&mut told, &[other()], again + IDLE_FOR + 1500);
    seen(&mut told, &[attached(again)], again + IDLE_FOR + 1800);
    let back = again + IDLE_FOR + 2100;
    let tells = ticks(&mut told, &[spared(back)], &[back + IDLE_FOR]);
    assert!(
        tells.is_empty(),
        "one tick unspared made the same spared session news: {tells:?}"
    );
    // Spared no longer at two ticks running, as when it attaches again,
    // and then spared anew.
    for tick in [300, 600] {
        seen(&mut told, &[attached(back)], back + IDLE_FOR + tick);
    }
    let later = back + IDLE_FOR + 900;
    let tells = due(&[spared(later)], &mut told, later + IDLE_FOR, clock);
    assert!(
        tells.len() == 1 && !tells[0].wakes,
        "one spared anew wasn't told of: {tells:?}"
    );
    assert!(
        told.notes.iter().any(|note| note
            == "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: two \
                ticks running found it spared no longer."),
        "the journal isn't told why what was heard was forgotten: {:?}",
        told.notes
    );
}

#[test]
fn one_first_seen_past_two_hours_is_asked_before_its_orchestrator_hears() {
    let mut told = Told::default();
    let s = with_next(IDLE_FOR * 2);
    let tells = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "not asked alone first: {tells:?}"
    );
    assert!(
        due(
            std::slice::from_ref(&s),
            &mut told,
            NOW + WAKE_AFTER - 1,
            clock
        )
        .is_empty(),
        "its orchestrator heard before the question had time to take"
    );
    let s = Quiet {
        since: Some(NOW - IDLE_FOR * 2),
        ..s
    };
    let tells = due(&[s], &mut told, NOW + WAKE_AFTER, clock);
    assert!(
        tells.len() == 1 && !tells[0].wakes && tells[0].text.contains("has taken no turn since"),
        "its orchestrator didn't hear once the question went unanswered: {tells:?}"
    );
}

#[test]
fn a_spell_across_midnight_or_a_resumed_log_is_asked_and_told_once() {
    let mut told = Told::default();
    let s = with_next(IDLE_FOR);
    let first = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert_eq!(first.len(), 1, "asked: {first:?}");
    let after = NOW + WAKE_AFTER;
    assert_eq!(
        due(std::slice::from_ref(&s), &mut told, after, clock).len(),
        1,
        "told of"
    );
    // Past midnight its presence names no turn, and its log was written
    // later, at the turn's end or by a host resuming it.
    let day_began = Quiet {
        turned: None,
        since: Some(NOW - IDLE_FOR + 5),
        ..s
    };
    assert!(
        due(&[day_began], &mut told, after + 300, clock).is_empty(),
        "the same spell was asked or told of again"
    );
}

#[test]
fn one_that_turned_since_it_was_woken_is_idle_from_its_turn_after_a_restart() {
    // On 19 November 04TNWT, woken at 15:10 the day before to a spell
    // begun at 14:46, worked all morning; once the 07:12 host restart left
    // its presence naming no turn, it was said to have sat idle 16 h 28 min.
    let mut told = Told::default();
    let s = with_next(WAKE_AFTER);
    let woken = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert_eq!(woken.len(), 1, "woken: {woken:?}");
    let later = NOW + 10 * 3600;
    let moving = Quiet {
        turned: Some(later - 600),
        since: Some(later - 600),
        ..s
    };
    let tells = due(std::slice::from_ref(&moving), &mut told, later, clock);
    assert!(tells.is_empty(), "one that moved was said idle: {tells:?}");
    let restarted = Quiet {
        turned: None,
        since: Some(later + 120),
        started: Some(later + 60),
        ..moving
    };
    let tells = due(&[restarted], &mut told, later + 300, clock);
    assert!(tells.is_empty(), "idle from before its turns: {tells:?}");
}

#[test]
fn a_line_that_could_not_be_sent_is_said_again() {
    let mut told = Told::default();
    let tells = due(&[with_next(IDLE_FOR)], &mut told, NOW, clock);
    unsay(&mut told, &tells[0]);
    assert_eq!(
        due(&[with_next(IDLE_FOR)], &mut told, NOW + 300, clock).len(),
        1,
        "a wake not sent wasn't sent again"
    );
    let tells = due(&[quiet(IDLE_FOR)], &mut told, NOW, clock);
    assert!(!tells[0].wakes, "{tells:?}");
    unsay(&mut told, &tells[0]);
    assert_eq!(
        due(&[quiet(IDLE_FOR)], &mut told, NOW + 300, clock).len(),
        1,
        "a line for an orchestrator not sent wasn't sent again"
    );
}

#[test]
fn one_woken_and_still_idle_at_two_hours_is_told_so() {
    let mut told = Told::default();
    assert_eq!(
        due(&[with_next(WAKE_AFTER)], &mut told, NOW, clock).len(),
        1,
        "woken first"
    );
    let later = NOW + IDLE_FOR;
    let s = Quiet {
        since: Some(NOW - WAKE_AFTER),
        ..with_next(0)
    };
    let tells = due(&[s], &mut told, later, clock);
    assert_eq!(tells.len(), 1, "asked again, or not told of: {tells:?}");
    let told_of = told_to_orchestrator(&tells);
    assert_eq!(told_of.len(), 1, "{tells:?}");
    assert!(
        told_of[0].text.contains(
            " It was asked at t100000 to take up its next step, and has taken no turn since."
        ),
        "{}",
        told_of[0].text
    );
}

#[test]
fn one_cut_by_a_host_stop_is_woken_once_its_host_is_back() {
    // 5HJZ8Z on 18 November: its turn cut at 07:40 by the host's stop, its
    // host back at 09:12, and nothing said to it until 10:50.
    let cut = NOW - 100 * 60;
    let resumed = NOW - 8 * 60;
    let s = Quiet {
        turned: Some(cut),
        since: Some(cut),
        started: Some(resumed),
        unstarted: true,
        ..with_next(0)
    };
    let mut told = Told::default();
    let tells = due(&[s], &mut told, NOW, clock);
    assert_eq!(tells.len(), 1, "{tells:?}");
    assert!(tells[0].wakes, "woken itself, not only told of");
    assert!(
        tells[0].text.contains("idle 1 h 40 min")
            && tells[0]
                .text
                .contains("before its pi started again at t99520"),
        "{}",
        tells[0].text
    );
}

#[test]
fn a_restart_full_of_idle_sessions_wakes_the_longest_idle_first() {
    let sessions: Vec<Quiet> = (0..6_i64)
        .map(|i| Quiet {
            address: format!("A{i}"),
            session: format!("s-{i}"),
            ..with_next(WAKE_AFTER + i * 60)
        })
        .collect();
    let mut told = Told::default();
    let woken: Vec<String> = due(&sessions, &mut told, NOW, clock)
        .into_iter()
        .map(|t| t.to)
        .collect();
    assert_eq!(
        woken,
        ["A5", "A4", "A3", "A2"],
        "at most four, longest idle first"
    );
    let rest: Vec<String> = due(&sessions, &mut told, NOW + 300, clock)
        .into_iter()
        .map(|t| t.to)
        .collect();
    assert_eq!(rest, ["A1", "A0"], "the rest a tick later");
}

fn presence(turned: Option<&str>, started_ms: i64) -> Presence {
    let usage = turned.map_or_else(
        || serde_json::json!({"day": "1970-01-13", "turns": {"today": 0}}),
        |at| serde_json::json!({"turns": {"last": {"at": at, "duration_ms": 60_000}}}),
    );
    serde_json::from_value(serde_json::json!({
        "session": "s-1",
        "addresses": ["8C7D8C31"],
        "state": "listening",
        "orchestratedBy": "VP50PC",
        "owner": {"pid": 7, "startedAt": started_ms, "bootId": "b"},
        "usage": usage,
        "doing": {"next": "  Merge #12  "},
    }))
    .expect("a presence")
}

#[test]
fn a_presence_counts_from_its_last_turn_across_a_restart() {
    // 1_000_000 s is 1970-01-12T13:46:40Z.
    let turned_later = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    let seven = |p: &Presence| p.owner.as_ref().and_then(|o| o.pid) == Some(7);
    let q = Quiet::from(&turned_later, None, Some("b"), AT_REST, seven).expect("one");
    assert_eq!(q.since, Some(1_000_060), "from its last turn's end");
    let mut in_a_run = turned_later.clone();
    in_a_run.state = "busy".into();
    let ran = Quiet::from(&in_a_run, None, Some("b"), AT_REST, seven).expect("one");
    assert_eq!(
        (q.busy, ran.busy, ran.listening),
        (false, true, false),
        "a run under way wasn't read from its presence's state alone"
    );
    assert!(!q.unstarted, "it turned after its start");
    assert!(q.running && q.listening, "{q:?}");
    assert_eq!(
        q.next.as_deref(),
        Some("Merge #12"),
        "its next step, trimmed"
    );

    let started_later = presence(Some("1970-01-12T13:46:40Z"), 1_100_000_000);
    // A host writes the log of each conversation it resumes.
    let q = Quiet::from(
        &started_later,
        Some(1_100_005),
        Some("b"),
        (false, jobs(&["j1"])),
        |_| true,
    )
    .expect("one");
    assert_eq!(q.since, Some(1_000_060), "a restart begins no spell");
    assert_eq!(q.started, Some(1_100_000), "its start is kept to say");
    assert!(q.unstarted, "no turn since its start");
    assert!(
        q.working(),
        "its background work is kept, to hold back a wake"
    );
    assert_eq!(
        q.next.as_deref(),
        Some("Merge #12"),
        "its step is kept while it works"
    );
    assert!(!q.stepless, "it names a step");

    let other_boot = Quiet::from(&started_later, None, Some("c"), AT_REST, |_| true).expect("one");
    assert!(!other_boot.running, "another boot's pi doesn't run");
    let parked =
        Quiet::from(&started_later, None, Some("b"), (true, jobs(&[])), |_| true).expect("one");
    assert!(!parked.listening, "a parked one isn't listening");
}

#[test]
fn a_step_waiting_on_joel_or_on_an_answer_is_none_to_wake_to() {
    let mut joel = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    joel.doing = serde_json::json!({"next": "Drill with Joel at his work MacBook"});
    let q = Quiet::from(&joel, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(q.next, None, "a step only Joel can move");
    let mut asked = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    asked.wanting = serde_json::json!({"id": "2f95756a"});
    let q = Quiet::from(&asked, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(q.next, None, "a step waiting on the answer it asked for");
    asked.doing = serde_json::Value::Null;
    asked.quest = Some("QEST-1".into());
    let q = Quiet::from(&asked, None, Some("b"), AT_REST, |_| true).expect("one");
    assert!(
        !q.stepless,
        "one waiting on an answer isn't woken to its hypha"
    );
}

#[test]
fn one_naming_no_step_is_stepless_only_on_a_quest() {
    let mut none = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    none.doing = serde_json::Value::Null;
    none.quest = Some("QEST-1".into());
    let q = Quiet::from(&none, None, Some("b"), AT_REST, |_| true).expect("one");
    assert!(
        q.stepless && q.next.is_none(),
        "on a hypha, naming no step: {q:?}"
    );
    for quest in [None, Some(String::new())] {
        none.quest = quest;
        let q = Quiet::from(&none, None, Some("b"), AT_REST, |_| true).expect("one");
        assert!(!q.stepless, "with no hypha there's nothing to wake it to");
    }
    let mut joel = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    joel.quest = Some("QEST-1".into());
    joel.doing = serde_json::json!({"next": "Drill with Joel at his work MacBook"});
    let q = Quiet::from(&joel, None, Some("b"), AT_REST, |_| true).expect("one");
    assert!(!q.stepless, "a step only Joel can move isn't no step");
}

#[test]
fn one_hearing_an_orchestration_and_naming_no_orchestrator_is_that_ones() {
    let mut heard = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    heard.orchestrated_by = None;
    heard.groups = vec!["#repo/core-nix".into(), "#orchestration/ikq63g".into()];
    let q = Quiet::from(&heard, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(
        q.orchestrated_by.as_deref(),
        Some("IKQ63G"),
        "one hearing an orchestrator's group wasn't read as that orchestrator's"
    );
    assert!(!q.orchestrates, "hearing another's group, it reads as one");
    heard.groups = vec!["#orchestration/8c7d8c31".into()];
    let q = Quiet::from(&heard, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(
        q.orchestrated_by, None,
        "an orchestrator hearing its own group was read as led by itself"
    );
    assert!(
        q.orchestrates,
        "hearing its own group, it reads as no orchestrator"
    );
}

#[test]
fn an_orchestrator_idle_a_day_is_left_and_the_same_session_hearing_no_group_is_asked() {
    // As R2QYXJ on 6 December: it names no orchestrator and hears only
    // its own orchestration, so by its name alone it is no one's.
    let mut p = presence(Some("1970-01-01T03:45:40Z"), 900_000);
    p.orchestrated_by = None;
    let asked = |p: &Presence| {
        let q = Quiet::from(p, None, Some("b"), AT_REST, |_| true).expect("one");
        assert_eq!(q.since, Some(NOW - UNLED_AFTER), "idle a day to the second");
        due(&[q], &mut Told::default(), NOW, clock)
    };
    let alone = asked(&p);
    assert!(
        alone.len() == 1 && alone[0].wakes && alone[0].to == "8C7D8C31",
        "hearing no orchestration, a day idle with a step, it wasn't asked: {alone:?}"
    );
    p.groups = vec!["#repo/core-nix".into(), "#orchestration/8c7d8c31".into()];
    let own = asked(&p);
    assert!(own.is_empty(), "an orchestrator was asked: {own:?}");
    // Its quest's short id names its orchestration though it goes by
    // another address.
    p.quest = Some("QEST-20261128-CGFUHT".into());
    p.groups = vec!["#orchestration/CGFUHT".into()];
    let quests = asked(&p);
    assert!(
        quests.is_empty(),
        "one hearing its hypha's orchestration was asked: {quests:?}"
    );
    // The same presence may be a helper on CGFUHT's quest: where a
    // session of that name still runs it is that one's, woken at twenty
    // minutes and told of at two hours, and silent only where none does.
    assert_eq!(p.helps().as_deref(), Some("CGFUHT"), "whose it may help");
    let q = Quiet::from(&p, None, Some("b"), AT_REST, |_| true).expect("one");
    let helper = q.clone().helping(p.helps());
    assert!(
        !helper.orchestrates && helper.orchestrated_by.as_deref() == Some("CGFUHT"),
        "a helper on its lead's hypha, the lead running, still read as an orchestrator"
    );
    let woken = due(&[helper], &mut Told::default(), NOW, clock);
    assert!(
        woken.len() == 1
            && woken[0].wakes
            && woken[0].to == "8C7D8C31"
            && woken[0]
                .text
                .ends_with("CGFUHT hears of it at two hours idle."),
        "a helper idle with a step wasn't woken as its lead's, its lead to hear: {woken:?}"
    );
    assert_eq!(
        q.clone().helping(None),
        q,
        "with no session of its hypha's name running, a successor stopped being one"
    );
    // It helps no one where it goes by the quest's name itself, hears a
    // group of its own address, or is another orchestrator's already.
    let mut keeps = p.clone();
    keeps.addresses.push("cgfuht".into());
    let mut own = p.clone();
    own.groups.push("#orchestration/8C7D8C31".into());
    let mut led = p.clone();
    led.groups.push("#orchestration/ikq63g".into());
    for (which, p) in [
        ("keeps the name", keeps),
        ("hears its own", own),
        ("led", led),
    ] {
        assert_eq!(p.helps(), None, "one that {which} was read as a helper");
    }
    let named = Quiet {
        orchestrated_by: Some("VP50PC".into()),
        ..q.clone()
    };
    assert_eq!(
        named.clone().helping(Some("CGFUHT".into())),
        named,
        "one naming its orchestrator was handed to its hypha's cell"
    );
    // A quest naming nothing gives it an empty name of its own, which a
    // group naming no one would match were the empty name not refused.
    p.quest = Some(String::new());
    p.groups = vec!["#orchestration/".into()];
    assert_eq!(asked(&p).len(), 1, "a group naming no one made it one");
    assert_eq!(p.helps(), None, "a hypha naming nothing named a lead");
}

/// An orchestrator another leads is still that one's: `orchestrates` is
/// read only for one that names no orchestrator.
#[test]
fn an_orchestrator_another_leads_is_woken_and_its_lead_told() {
    let sub = |at| Quiet {
        orchestrates: true,
        next: Some("Merge #12".into()),
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    assert_eq!(
        sub(0).orchestrated_by.as_deref(),
        Some("VP50PC"),
        "its lead"
    );
    let woken = due(&[sub(NOW - WAKE_AFTER)], &mut Told::default(), NOW, clock);
    assert!(
        woken.len() == 1
            && woken[0].wakes
            && woken[0]
                .text
                .ends_with("VP50PC hears of it at two hours idle."),
        "an orchestrator another leads wasn't woken at twenty minutes, its lead to hear: \
         {woken:?}"
    );
}

#[test]
fn a_presence_whose_day_began_again_counts_from_its_log() {
    // Past midnight a presence's usage holds no last turn.
    let p = presence(None, 1_000_000_000);
    let q = Quiet::from(&p, Some(1_005_100), Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(q.since, Some(1_005_100), "from its log");
    assert!(!q.unstarted, "it took turns after its start");
    let q = Quiet::from(&p, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(q.since, Some(1_000_000), "from its start, with no log");
    assert!(q.unstarted, "no turn since its start");
}
