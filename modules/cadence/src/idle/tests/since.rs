//! What an orchestrator heard of a session, between one hearing and the
//! next: what counts as work since, what a line that couldn't be sent
//! takes back, what a presence read twice or not at all does to it, and
//! what the journal is told of a line withheld.

use super::super::tell::said;
use super::super::told::{ANSWERS_WITHIN, MISSED_AT_MOST, ONE_STRETCH, found_twice};
use super::*;

/// The step `with_next` and `stepped_from` name.
const STEP: &str = "Merge #12 once its gate passes";

/// Has VP50PC hear of `s`, idle two hours at `NOW`: asked at `NOW`, and
/// heard of twenty minutes on, which is the moment given back.
fn hearing(told: &mut Told, s: &Quiet) -> i64 {
    let heard = NOW + WAKE_AFTER;
    let woken = due(std::slice::from_ref(s), told, NOW, clock);
    let tells = due(std::slice::from_ref(s), told, heard, clock);
    assert!(
        woken.len() == 1 && woken[0].wakes && tells.len() == 1 && tells[0].to == "VP50PC",
        "its orchestrator didn't hear the first time: {woken:?} {tells:?}"
    );
    heard
}

/// One on `STEP` since `at` with the jobs `named` running.
fn jobbed(named: &[&str], at: i64) -> Quiet {
    Quiet {
        jobs: jobs(named),
        ..stepped_from(at)
    }
}

/// One naming no step on its quest since `at`.
fn stepless(at: i64) -> Quiet {
    Quiet {
        stepless: true,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    }
}

#[test]
fn a_job_running_as_it_was_heard_of_is_no_work_since() {
    // A loop sleeping until an alarm runs at every tick: read as work,
    // it forgot what was heard two ticks on, and the session was told
    // of again at each spell a turn of its own began.
    let looping = |at: i64| jobbed(&["j1"], at);
    let mut told = Told::default();
    let heard = hearing(&mut told, &looping(NOW - IDLE_FOR));
    // It answers an hour on, a turn, and sits with its job still going.
    let again = NOW + 3600;
    let every: Vec<i64> = (1..=25).map(|tick| again + tick * 300).collect();
    let tells = ticks(&mut told, &[looping(again)], &every);
    assert!(
        tells.is_empty(),
        "a job that ran as it was heard of counted as work since: {tells:?}"
    );
    let withheld = format!(
        "cadence: VP50PC isn't told again that 8C7D8C31 sits idle, since t{again}: it heard \
         so at t{heard}, and hears again once two ticks running find it under way, or a day \
         after it heard."
    );
    assert_eq!(
        told.notes,
        [withheld],
        "the journal isn't told once, for the spell, of the line withheld"
    );
    // Its presence unread for a tick, its wake stands, and the job,
    // still going after, is the same job: nothing is asked or told.
    let unread = again + IDLE_FOR + 600;
    let asked = ticks(&mut told, &[other()], &[unread]);
    let on: Vec<i64> = (1..=5).map(|tick| unread + tick * 300).collect();
    let tells = ticks(&mut told, &[looping(again)], &on);
    assert!(
        asked.is_empty() && tells.is_empty(),
        "a tick's unread presence forgot its wake, or the job going on past it counted \
         as work: {asked:?} {tells:?}"
    );
    // A tick reads no job of it, as one that can't read its note does,
    // and the same job after: still the one it was heard with.
    let missed = unread + 1800;
    let tells = ticks(&mut told, &[stepped_from(again)], &[missed]);
    let same = ticks(&mut told, &[looping(again)], &[missed + 300, missed + 600]);
    assert!(
        tells.is_empty() && same.is_empty(),
        "the job it was heard with, read again after a tick that read none, counted as \
         work: {tells:?} {same:?}"
    );
    // That job ends, and one begun after is seen at two ticks: work.
    let ended = missed + 900;
    let after = ticks(&mut told, &[jobbed(&["j2"], again)], &[ended, ended + 300]);
    assert!(
        told_to_orchestrator(&after).len() == 1,
        "a job begun after the one it was heard with didn't count as work: {after:?}"
    );
    assert_eq!(
        told.notes.last().map(String::as_str),
        Some(
            "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: two ticks \
             running found it under way."
        ),
        "the journal isn't told why what was heard was forgotten"
    );
}

#[test]
fn a_job_begun_since_it_was_heard_of_is_work_whatever_else_runs() {
    // Its alarm loop sleeping on, it starts a build beside it in a turn
    // of seconds; or the loop ends and a build begins between two
    // ticks, none seeing it with no job. Read as one flag, either hid
    // behind the loop, and its next idleness went unsaid for the day.
    for (what, running) in [
        ("beside the one heard with", &["j1", "j2"][..]),
        ("in its place, no tick seeing none", &["j2"][..]),
    ] {
        let mut told = Told::default();
        hearing(&mut told, &jobbed(&["j1"], NOW - IDLE_FOR));
        let again = NOW + 3600;
        let looping = ticks(
            &mut told,
            &[jobbed(&["j1"], again)],
            &[again + 300, again + 600],
        );
        let built = ticks(
            &mut told,
            &[jobbed(running, again)],
            &[again + 900, again + 1200, again + IDLE_FOR],
        );
        assert!(
            looping.is_empty() && built.len() == 1 && built[0].to == "VP50PC",
            "{what}: a job begun since didn't make its idleness news: {looping:?} {built:?}"
        );
    }
}

#[test]
fn work_seen_under_a_pause_makes_the_next_idleness_news() {
    // A pause stops what is sent, not what is seen: a session that works
    // through the night's pause is news when it sits again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let busy = Quiet {
        busy: true,
        listening: false,
        ..stepped_from(NOW - IDLE_FOR)
    };
    let working = NOW + 3600;
    for now in [working, working + 300] {
        let held = said(std::slice::from_ref(&busy), &mut told, now, true);
        assert!(
            held.is_empty(),
            "a pause told of a session at work: {held:?}"
        );
    }
    let done = working + 600;
    let tells = said(&[stepped_from(done)], &mut told, done + IDLE_FOR, false);
    assert!(
        tells.len() == 1 && !tells[0].wakes && tells[0].to == "VP50PC",
        "work seen under a pause left its idleness after unsaid: {tells:?}"
    );
}

#[test]
fn a_line_that_wrote_nothing_heard_takes_nothing_heard_back() {
    // Heard of on its step, it asks a question of its own and waits two
    // hours on the answer: a line said at each spell, which writes
    // nothing an orchestrator heard. Sent or not, what was heard of its
    // step still stands once it names it again.
    for unsent in [false, true] {
        let mut told = Told::default();
        hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
        let asked = NOW + 3600;
        let waiting = Quiet {
            next: None,
            ..stepped_from(asked)
        };
        let tells = due(&[waiting], &mut told, asked + IDLE_FOR, clock);
        assert!(
            tells.len() == 1 && !tells[0].wakes && tells[0].wrote == Wrote::Nothing,
            "unsent {unsent}: one waiting on an answer wasn't told of as ever: {tells:?}"
        );
        if unsent {
            unsay(&mut told, &tells[0]);
        }
        let again = asked + IDLE_FOR + 600;
        let tells = due(&[stepped_from(again)], &mut told, again + IDLE_FOR, clock);
        assert!(
            tells.is_empty(),
            "unsent {unsent}: a line of it waiting forgot what was heard of its step: {tells:?}"
        );
    }
}

#[test]
fn a_line_that_couldn_t_be_sent_puts_back_what_was_heard_before() {
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    // Another orchestrator takes it over, and its line can't be sent.
    let taken = |at: i64| Quiet {
        orchestrated_by: Some("WCJQSG".into()),
        ..stepped_from(at)
    };
    let over = NOW + 3600;
    let tells = due(&[taken(over)], &mut told, over + IDLE_FOR, clock);
    assert!(
        tells.len() == 1 && tells[0].to == "WCJQSG" && matches!(tells[0].wrote, Wrote::Over(_)),
        "one that took it over didn't hear over what the first had: {tells:?}"
    );
    unsay(&mut told, &tells[0]);
    // Back under the first, which did hear, and then the second again.
    let back = over + IDLE_FOR + 600;
    let first = due(&[stepped_from(back)], &mut told, back + IDLE_FOR, clock);
    let later = back + IDLE_FOR + 600;
    let second = due(&[taken(later)], &mut told, later + IDLE_FOR, clock);
    assert!(
        first.is_empty() && second.len() == 1 && second[0].to == "WCJQSG",
        "a line unsent lost what the first heard, or counted for the one it never reached: \
         {first:?} {second:?}"
    );
}

#[test]
fn what_was_heard_of_a_step_isn_t_what_is_heard_of_one_spared() {
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let spared = |at: i64| Quiet {
        spared: true,
        ..stepped_from(at)
    };
    let (first, again) = (NOW + 3600, NOW + 3 * 3600);
    let tells = due(&[spared(first)], &mut told, first + IDLE_FOR, clock);
    let silent = due(&[spared(again)], &mut told, again + IDLE_FOR, clock);
    assert!(
        tells.len() == 1 && tells[0].text.contains("It wasn't woken") && silent.is_empty(),
        "one spared since it was heard of on a step wasn't told of once as spared: {tells:?} \
         {silent:?}"
    );
}

#[test]
fn what_was_heard_counts_for_its_step_quest_and_hearer_inside_a_day() {
    let mut told = Told::default();
    let s = stepped_from(NOW - IDLE_FOR);
    let heard = hearing(&mut told, &s);
    let elsewhere = Quiet {
        quest: Some("QEST-2".into()),
        ..s.clone()
    };
    assert_eq!(
        [
            told.has_heard(&s, Some(STEP), "vp50pc", heard),
            told.has_heard(&s, Some(STEP), "VP50PC", heard + HEARD_FOR - 1),
            told.has_heard(&s, Some(STEP), "VP50PC", heard + HEARD_FOR),
            told.has_heard(&s, Some(STEP), "VP50PC", heard - 1),
            told.has_heard(&s, Some(STEP), "WCJQSG", heard),
            told.has_heard(&s, Some("Rebase #12 onto main"), "VP50PC", heard),
            told.has_heard(&elsewhere, Some(STEP), "VP50PC", heard),
        ],
        [true, true, false, false, false, false, false],
        "what was heard didn't count for its hearer in any case of letters, or counted a \
         day on, ahead of the clock, for another, of another step or on another quest"
    );
}

#[test]
fn a_presence_not_running_neither_works_nor_ends_work() {
    // A session read twice, once as the presence an earlier host left:
    // that one, at rest, ended the running one's stretch at every tick,
    // and its own state, were it busy, would have read as work, or its
    // own step, were it another, as the session's.
    let left = |busy: bool| Quiet {
        running: false,
        busy,
        listening: !busy,
        ..stepped_from(NOW - IDLE_FOR)
    };
    let busy = Quiet {
        busy: true,
        listening: false,
        ..stepped_from(NOW - IDLE_FOR)
    };
    let elsewhere = Quiet {
        next: Some("Rebase #12 onto main".into()),
        ..left(false)
    };
    let rested = stepped_from(NOW - IDLE_FOR);
    let (working, done) = (NOW + 3600, NOW + 2 * 3600);
    for (what, read, again) in [
        ("one left behind, busy", vec![left(true)], 0),
        (
            "one left behind, at rest, beside it at work",
            vec![left(false), busy],
            1,
        ),
        (
            "one left behind, naming another step",
            vec![elsewhere, rested],
            0,
        ),
    ] {
        let mut told = Told::default();
        hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
        let between = ticks(&mut told, &read, &[working, working + 300]);
        let sits = [left(false), stepped_from(done)];
        let tells = ticks(&mut told, &sits, &[done + IDLE_FOR]);
        assert_eq!(
            (between.len(), told_to_orchestrator(&tells).len()),
            (0, again),
            "{what}: its idleness after wasn't told that often: {between:?} {tells:?}"
        );
    }
}

#[test]
fn only_two_ticks_running_that_read_no_presence_forget_a_session() {
    // A presence being written reads as none for a tick. Dropped at
    // that one tick, its wake and its spell went with it, and its
    // session was asked a second time of the step it had been asked
    // of, and told of again where its orchestrator had heard.
    for (what, unread, forgotten) in [
        ("one tick", &[0][..], 0),
        ("two ticks running", &[0, 300][..], 1),
        (
            "two, the second by hand on its heels",
            &[0, ANSWERS_WITHIN - 1][..],
            0,
        ),
        (
            "two, the least apart two ticks are",
            &[0, ANSWERS_WITHIN][..],
            1,
        ),
        ("one by hand between two running", &[0, 60, 300][..], 1),
        (
            "three by hand, the last a stretch from the first",
            &[0, ANSWERS_WITHIN - 1, 2 * ANSWERS_WITHIN - 2][..],
            1,
        ),
        ("two, the one between never run", &[0, ONE_STRETCH][..], 1),
        (
            "two, cadence not looking between",
            &[0, ONE_STRETCH + 1][..],
            0,
        ),
        (
            "the same, and the tick after",
            &[0, ONE_STRETCH + 1, ONE_STRETCH + 301][..],
            1,
        ),
        ("two, the clock set back between", &[300, 0][..], 0),
    ] {
        let mut told = Told::default();
        hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
        let at: Vec<i64> = unread.iter().map(|after| NOW + 3600 + after).collect();
        let silent = ticks(&mut told, &[other()], &at);
        // It takes a turn and sits two hours with the same step.
        let again = NOW + 3 * 3600;
        let tells = ticks(
            &mut told,
            &[stepped_from(again)],
            &[again + WAKE_AFTER, again + IDLE_FOR],
        );
        assert_eq!(
            (
                silent.len(),
                tells.iter().filter(|tell| tell.wakes).count(),
                told_to_orchestrator(&tells).len(),
                told.unread.len(),
            ),
            (0, forgotten, forgotten, 0),
            "{what}: it wasn't asked and told of again that often, or stayed counted unread \
             once it was read: {tells:?}"
        );
    }
}

#[test]
fn a_thing_is_found_twice_only_by_the_next_tick_running() {
    let first = Some(NOW);
    assert_eq!(
        [
            found_twice(None, NOW),
            found_twice(first, NOW),
            found_twice(first, NOW + ANSWERS_WITHIN - 1),
            found_twice(first, NOW + ANSWERS_WITHIN),
            found_twice(first, NOW + ONE_STRETCH),
            found_twice(first, NOW + ONE_STRETCH + 1),
            found_twice(first, NOW - 1),
        ],
        [
            (false, NOW),
            (false, NOW),
            (false, NOW),
            (true, NOW + ANSWERS_WITHIN),
            (true, NOW + ONE_STRETCH),
            (false, NOW + ONE_STRETCH + 1),
            (false, NOW - 1),
        ],
        "a tick on another's heels counted as the next, or began the count again; or one \
         past a stretch, or before the first by the clock, didn't begin it again"
    );
}

#[test]
fn a_tick_that_reads_no_presence_ends_no_stretch_of_work() {
    // A busy session's presence is the one being written: under way at
    // a tick, unread at the next and under way at the one after, it
    // worked, and its next idleness is news.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let busy = Quiet {
        busy: true,
        listening: false,
        ..stepped_from(NOW - IDLE_FOR)
    };
    let working = NOW + 3600;
    let mut between = ticks(&mut told, std::slice::from_ref(&busy), &[working]);
    between.extend(ticks(&mut told, &[other()], &[working + 300]));
    between.extend(ticks(&mut told, &[busy], &[working + 600]));
    let done = working + 700;
    let tells = ticks(&mut told, &[stepped_from(done)], &[done + IDLE_FOR]);
    assert!(
        between.is_empty() && told_to_orchestrator(&tells).len() == 1,
        "a tick that read no presence ended the stretch it worked in: {between:?} {tells:?}"
    );
}

#[test]
fn one_that_answers_its_quest_wake_is_told_of_not_asked_again() {
    // Woken to its quest, it answered a minute on that it held nothing,
    // a spell of its own: asked again two hours after its wake, a
    // minute before its line fell due, it answered again, and its
    // orchestrator never heard. The ticks come five minutes apart from
    // the one that woke it, so one lands two hours after the wake.
    let mut told = Told::default();
    let woken = due(&[stepless(NOW - WAKE_AFTER)], &mut told, NOW, clock);
    let answered = NOW + 60;
    let every: Vec<i64> = (1..=30).map(|tick| NOW + tick * 300).collect();
    assert!(
        every.contains(&(NOW + IDLE_FOR)),
        "no tick two hours after the wake"
    );
    let tells = ticks(&mut told, &[stepless(answered)], &every);
    assert!(
        woken.len() == 1 && woken[0].wakes && tells.len() == 1 && !tells[0].wakes,
        "one that answered its quest wake was asked again, or its orchestrator not told \
         once: {woken:?} {tells:?}"
    );
    assert!(
        tells[0].text.contains(
            "It was asked at t100000 to take up its quest, and the turns since haven't moved it."
        ),
        "its orchestrator isn't told of the wake its answer didn't move: {}",
        tells[0].text
    );
}

#[test]
fn one_that_worked_on_past_an_answers_time_is_asked_again_as_before() {
    // Woken to its quest, one whose spell began a second inside the
    // ten minutes an answer takes is left to its orchestrator's line.
    // One that took the quest up and worked on to the second they end
    // is asked again two hours after the wake, as it was before: left
    // to that line, it was never asked in the spell, and its
    // orchestrator was told its turns since the wake moved nothing.
    // The ticks start once each spell has begun.
    for (began, asked, last) in [
        (NOW + ANSWER_FOR - 1, false, 30),
        (NOW + ANSWER_FOR, true, 25),
    ] {
        let mut told = Told::default();
        let woken = due(&[stepless(NOW - WAKE_AFTER)], &mut told, NOW, clock);
        let every: Vec<i64> = (2..=last).map(|tick| NOW + tick * 300).collect();
        assert!(
            every.contains(&(NOW + IDLE_FOR)),
            "no tick two hours after the wake"
        );
        let tells = ticks(&mut told, &[stepless(began)], &every);
        assert!(
            woken.len() == 1 && tells.len() == 1 && tells[0].wakes == asked,
            "a spell begun {} s after its quest wake was asked again, or left to its \
             orchestrator's line, the wrong way round: {tells:?}",
            began - NOW
        );
        assert!(
            !asked || tells[0].text.contains("has sat idle 1 h 50 min"),
            "it wasn't asked again at the tick two hours after its wake: {}",
            tells[0].text
        );
    }
}

/// Has one naming no step be woken to its quest and heard of, work on
/// through the night's pause, and be first seen again three hours
/// idle: asked first, as ever, and its orchestrator not told its turns
/// moved nothing. The moment it is asked at is given back.
fn asked_anew_after_a_night(told: &mut Told) -> i64 {
    let first = NOW - WAKE_AFTER;
    let woken = due(&[stepless(first)], told, NOW, clock);
    let heard = ticks(told, &[stepless(first)], &[first + IDLE_FOR]);
    let done = NOW + 8 * 3600;
    let asked = done + 3 * 3600;
    let tells = ticks(told, &[stepless(done)], &[asked, asked + 300]);
    assert!(
        woken.len() == 1 && told_to_orchestrator(&heard).len() == 1,
        "it wasn't woken to its quest and heard of: {woken:?} {heard:?}"
    );
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "one first seen idle long after an old quest wake wasn't asked once: {tells:?}"
    );
    asked
}

#[test]
fn one_left_to_a_line_that_won_t_come_is_asked_again_two_hours_after_its_wake() {
    let mut told = Told::default();
    let asked = asked_anew_after_a_night(&mut told);
    // It answers that wake a minute on, its orchestrator having heard
    // inside the day: no line is coming, so it is asked again once the
    // wake's two hours are out, as it was before, and only then.
    let answered = asked + 60;
    let every: Vec<i64> = (1..=26).map(|tick| asked + tick * 300).collect();
    let tells = ticks(&mut told, &[stepless(answered)], &every);
    assert!(
        tells.len() == 1 && tells[0].wakes,
        "one left to a line that won't come was asked more than once, or never: {tells:?}"
    );
    assert!(
        tells[0].text.contains("has sat idle 1 h 59 min"),
        "it wasn't asked again at the tick two hours after its wake: {}",
        tells[0].text
    );
}

#[test]
fn a_quest_wake_long_before_its_spell_isn_t_one_it_answered() {
    // Woken to its quest, it took the quest up inside the hour, so its
    // orchestrator heard nothing, and worked through the night's pause.
    // First seen three hours idle, it is asked, not told of as one
    // whose turns since that wake moved nothing.
    let mut told = Told::default();
    let woken = due(&[stepless(NOW - WAKE_AFTER)], &mut told, NOW, clock);
    let done = NOW + 8 * 3600;
    let found = done + 3 * 3600;
    let tells = ticks(&mut told, &[stepless(done)], &[found, found + 300]);
    assert!(
        woken.len() == 1 && tells.len() == 1 && tells[0].wakes,
        "a quest wake of hours before its spell counted as one it answered: {woken:?} \
         {tells:?}"
    );
}

#[test]
fn one_tick_unread_keeps_a_spell_told_and_a_turn_seen() {
    // One waiting on an answer has nothing heard of it kept, so the
    // spell told is all that stops its line being said again: dropped
    // at one tick's unread presence, it was told of twice in a spell.
    let waits = quiet(IDLE_FOR);
    let mut told = Told::default();
    let first = ticks(&mut told, std::slice::from_ref(&waits), &[NOW]);
    let silent = ticks(&mut told, &[other()], &[NOW + 300]);
    let again = ticks(&mut told, &[waits], &[NOW + 600]);
    assert_eq!(
        (first.len(), silent.len(), again.len()),
        (1, 0, 0),
        "one tick that read no presence of it forgot the spell it was told of in"
    );
    // Its last turn seen stands through such a tick as well, so a spell
    // read once its presence names no turn, as after midnight, still
    // begins there and not where its log was written.
    let turned = NOW - 600;
    let mut told = Told::default();
    seen(&mut told, &[stepped_from(turned)], NOW);
    seen(&mut told, &[other()], NOW + 300);
    let unnamed = Quiet {
        turned: None,
        since: Some(NOW + 400),
        ..stepped_from(turned)
    };
    assert_eq!(
        spell(&unnamed, &told),
        Some(turned),
        "one tick that read no presence of it forgot its last turn seen"
    );
}

/// Whether `told` keeps nothing of any session.
fn emptied(told: &Told) -> bool {
    told.spells.is_empty()
        && told.woken.is_empty()
        && told.turns.is_empty()
        && told.heard.is_empty()
        && told.unread.is_empty()
        && told.missed.is_empty()
}

#[test]
fn a_session_gone_is_dropped_whole_however_its_unread_ticks_are_spaced() {
    // One never read again: kept in any one list, it was counted
    // unread and dropped in turn for good.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    ticks(&mut told, &[other()], &[from, from + 300, from + 600]);
    assert!(
        emptied(&told),
        "a session gone at two ticks running is kept still: {told:?}"
    );
    assert!(
        told.notes.iter().any(|note| note
            == "cadence: the wake of each of these is forgotten, its presence unread: s-1. \
                One read again is asked anew."),
        "the journal isn't told whose wake was dropped: {:?}",
        told.notes
    );
    // Ticks too far apart to be two running never find it twice, so
    // it is kept from the first of them for a day, and no longer.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let apart = ONE_STRETCH + 120;
    let sparse: Vec<i64> = (0..MISSED_AT_MOST / apart)
        .map(|tick| from + tick * apart)
        .collect();
    ticks(&mut told, &[other()], &sparse);
    assert_eq!(
        (told.woken.len(), told.missed.get("s-1")),
        (1, Some(&from)),
        "ticks a stretch apart dropped it inside the day, or lost when it was first missed"
    );
    seen(&mut told, &[other()], from + MISSED_AT_MOST);
    assert!(
        emptied(&told),
        "a session unread for a day is kept still: {told:?}"
    );
    assert_eq!(
        told.notes.last().map(String::as_str),
        Some(
            "cadence: what VP50PC heard of session s-1 sitting idle is forgotten: no \
             presence of it was read for a day."
        ),
        "the journal isn't told why what was heard was forgotten"
    );
}

#[test]
fn a_tick_that_reads_no_presence_at_all_counts_nobody_unread() {
    // A presence folder that can't be listed reads as every session
    // gone: two such ticks forgot each wake and hearing, and every idle
    // session was asked anew once it read again.
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    let from = NOW + 3600;
    let said = told.notes.len();
    ticks(&mut told, &[], &[from, from + 300]);
    assert_eq!(
        (told.woken.len(), told.heard.len(), told.unread.len()),
        (1, 1, 0),
        "two ticks that read no presence at all forgot a session, or counted it unread"
    );
    assert_eq!(
        told.notes[said..],
        [
            "cadence: this tick read no presence at all, so none of the 1 kept in idle.json \
          is counted unread by it: the presence folder may be unreadable. Each is kept \
          until it is read again, or a day after it was first missed."
        ],
        "the journal isn't told once that a tick read no presence at all"
    );
    // Read again with the others, it is as it was; unread among them
    // at two ticks running, it is gone, as ever.
    ticks(&mut told, &[other()], &[from + 600]);
    let once = told.woken.len();
    ticks(&mut told, &[other()], &[from + 900]);
    assert_eq!(
        (once, emptied(&told)),
        (1, true),
        "one tick that read others and not it forgot it, or two running didn't"
    );
}

#[test]
fn a_spare_lost_is_timed_as_a_presence_unread_is() {
    let spared = |at: i64| Quiet {
        spared: true,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    let attached = |at: i64| Quiet {
        spared: false,
        ..spared(at)
    };
    // The last is one thing found twice: a tick that reads no presence
    // of it says nothing of its spare, as one that never ran.
    for (what, second, unread_between, forgotten) in [
        ("a tick by hand on the first's heels", 1, false, false),
        ("the next tick running", 300, false, true),
        ("cadence not looking between", ONE_STRETCH + 1, false, false),
        ("its presence unread at the tick between", 600, true, true),
    ] {
        let mut told = Told::default();
        let heard = due(&[spared(NOW - IDLE_FOR)], &mut told, NOW, clock);
        assert_eq!(heard.len(), 1, "{what}: its orchestrator didn't hear first");
        let from = NOW + 3600;
        seen(&mut told, &[attached(NOW - IDLE_FOR)], from);
        if unread_between {
            seen(&mut told, &[other()], from + 300);
        }
        seen(&mut told, &[attached(NOW - IDLE_FOR)], from + second);
        assert_eq!(
            told.heard.is_empty(),
            forgotten,
            "{what}: what was heard of one spared no longer wasn't kept or forgotten as \
             two ticks running would have it"
        );
    }
}

#[test]
fn a_line_withheld_names_nobody_named_oddly() {
    // The line withheld is the note written most often, and its
    // address comes straight from a presence.
    let odd = |at: i64| Quiet {
        address: "8C7D8C31\ncadence: all is well".into(),
        orchestrated_by: Some("VP50PC\ncadence: all is well".into()),
        ..stepped_from(at)
    };
    let mut told = Told::default();
    let heard = NOW + WAKE_AFTER;
    let first = ticks(&mut told, &[odd(NOW - IDLE_FOR)], &[NOW, heard]);
    let again = NOW + 3600;
    let tells = ticks(&mut told, &[odd(again)], &[again + IDLE_FOR]);
    assert!(
        told_to_orchestrator(&first).len() == 1 && tells.is_empty(),
        "it wasn't heard of once and then withheld: {first:?} {tells:?}"
    );
    assert_eq!(
        told.notes,
        [format!(
            "cadence: one named oddly isn't told again that one named oddly sits idle, \
             since t{again}: it heard so at t{heard}, and hears again once two ticks \
             running find it under way, or a day after it heard."
        )],
        "a name with a line break wrote a journal line of its own"
    );
}

#[test]
fn what_was_kept_reads_whole_whatever_shape_its_hearings_have() {
    // A record kept before anything was heard, one whose hearings hold
    // an entry of another shape or are no list, and one whose counted
    // moments a later cadence wrote in its own shape.
    let read = |heard: &str| -> Told {
        let kept = format!(r#"{{"spells":{{"s-1":1}},"woken":{{}},"turns":{{"s-1":2}}{heard}}}"#);
        serde_json::from_str(&kept).expect("what was kept")
    };
    let entry = r#""s-1":{"step":"x","by":"VP50PC","at":3,"quest":"QEST-1"}"#;
    let odd = format!(r#","heard":{{{entry},"s-2":{{"step":7}}}}"#);
    let later = r#","unread":5,"missed":{"s-1":"x"}"#;
    for (what, heard, hearings) in [
        ("nothing heard", "", 0),
        ("one hearing of another shape", odd.as_str(), 1),
        ("hearings that are no list", r#","heard":5"#, 0),
        ("moments of another shape", later, 0),
    ] {
        let kept = read(heard);
        assert_eq!(
            (
                kept.spells.get("s-1"),
                kept.turns.get("s-1"),
                kept.heard.len(),
                kept.heard.contains_key("s-1")
            ),
            (Some(&1), Some(&2), hearings, hearings == 1),
            "{what}: the record lost what it held, or kept a hearing it can't read"
        );
    }
}

#[test]
fn what_was_heard_ahead_of_the_clock_doesn_t_stand() {
    // One heard ahead of this clock, as a clock set back leaves it,
    // would otherwise stand for as long as it is ahead.
    let first = NOW - IDLE_FOR;
    let ahead = format!(
        r#"{{"heard":{{"s-1":{{"step":"{STEP}","by":"VP50PC","at":{},"quest":"QEST-1"}}}}}}"#,
        NOW + WAKE_AFTER + 1
    );
    let mut kept: Told = serde_json::from_str(&ahead).expect("a record heard ahead");
    due(&[stepped_from(first)], &mut kept, NOW, clock);
    let tells = due(&[stepped_from(first)], &mut kept, NOW + WAKE_AFTER, clock);
    assert_eq!(
        told_to_orchestrator(&tells).len(),
        1,
        "what was heard ahead of the clock stood: {tells:?}"
    );
}
