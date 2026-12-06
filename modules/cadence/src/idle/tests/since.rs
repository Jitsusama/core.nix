//! What an orchestrator heard of a session, between one hearing and the
//! next: what counts as work since, what a line that couldn't be sent
//! takes back, what a presence read twice or not at all does to it, and
//! what the journal is told of a line withheld.

use super::super::tell::said;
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

/// What the ticks at each of `at` say of `sessions` as they stand.
fn ticks(told: &mut Told, sessions: &[Quiet], at: &[i64]) -> Vec<Tell> {
    at.iter()
        .flat_map(|now| due(sessions, told, *now, clock))
        .collect()
}

#[test]
fn a_job_running_as_it_was_heard_of_is_no_work_since() {
    // A loop sleeping until an alarm runs at every tick: read as work,
    // it forgot what was heard two ticks on, and the session was told
    // of again at each spell a turn of its own began.
    let jobbed = |at: i64| Quiet {
        working: true,
        ..stepped_from(at)
    };
    let mut told = Told::default();
    let heard = hearing(&mut told, &jobbed(NOW - IDLE_FOR));
    // It answers an hour on, a turn, and sits with its job still going.
    let again = NOW + 3600;
    let every: Vec<i64> = (1..=25).map(|tick| again + tick * 300).collect();
    let tells = ticks(&mut told, &[jobbed(again)], &every);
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
    // Its presence unread for a tick, which forgets its wake, it is
    // asked again; the job, still going after, is the same job.
    let unread = again + IDLE_FOR + 600;
    let asked = ticks(&mut told, &[], &[unread]);
    let on: Vec<i64> = (1..=5).map(|tick| unread + tick * 300).collect();
    let tells = ticks(&mut told, &[jobbed(again)], &on);
    assert!(
        asked.is_empty() && tells.len() == 1 && tells[0].wakes,
        "a job going on past a tick's unread presence counted as work: {asked:?} {tells:?}"
    );
    // The job ends, a tick seeing it gone, and one begun after is seen
    // at two ticks: that one is work.
    let ended = unread + 1800;
    let tells = ticks(&mut told, &[stepped_from(again)], &[ended]);
    let after = ticks(&mut told, &[jobbed(again)], &[ended + 300, ended + 600]);
    assert!(
        tells.is_empty() && told_to_orchestrator(&after).len() == 1,
        "a job begun after the one it was heard with didn't count as work: {tells:?} {after:?}"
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
    for (what, seen, again) in [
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
        let between = ticks(&mut told, &seen, &[working, working + 300]);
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
fn a_presence_unread_for_a_tick_keeps_what_was_heard() {
    let mut told = Told::default();
    hearing(&mut told, &stepped_from(NOW - IDLE_FOR));
    // Its presence is read at no tick but the next: the wake it was
    // given is forgotten with it, so it is asked again, and told what
    // its orchestrator heard already.
    let unread = due(&[], &mut told, NOW + 3600, clock);
    let again = NOW + 3900;
    let tells = ticks(
        &mut told,
        &[stepped_from(again)],
        &[again + WAKE_AFTER, again + IDLE_FOR],
    );
    assert!(
        unread.is_empty() && tells.len() == 1 && tells[0].wakes,
        "one tick's unread presence made the same idleness news: {unread:?} {tells:?}"
    );
    assert!(
        tells[0].text.ends_with(
            "VP50PC heard of it idle on this, and hears again once it has worked since, or \
             a day after it did."
        ),
        "a wake promised a line its spell won't bring: {}",
        tells[0].text
    );
}

#[test]
fn one_that_answers_its_quest_wake_is_told_of_not_asked_again() {
    // Woken to its quest, it answered a minute on that it held nothing,
    // a spell of its own: asked again just as its two hours fell due,
    // it answered again, and its orchestrator never heard.
    let stepless = |at: i64| Quiet {
        stepless: true,
        turned: Some(at),
        since: Some(at),
        ..quiet(0)
    };
    let mut told = Told::default();
    let woken = due(&[stepless(NOW - WAKE_AFTER)], &mut told, NOW, clock);
    let answered = NOW + 60;
    let tells = ticks(
        &mut told,
        &[stepless(answered)],
        &[
            answered + WAKE_AFTER,
            answered + IDLE_FOR,
            answered + IDLE_FOR + 300,
        ],
    );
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
fn what_was_kept_reads_whole_whatever_shape_its_hearings_have() {
    // A record kept before anything was heard, one whose hearings hold
    // an entry of another shape, and one whose hearings are no list.
    let read = |heard: &str| -> Told {
        let kept = format!(r#"{{"spells":{{"s-1":1}},"woken":{{}},"turns":{{"s-1":2}}{heard}}}"#);
        serde_json::from_str(&kept).expect("what was kept")
    };
    let entry = r#""s-1":{"step":"x","by":"VP50PC","at":3,"quest":"QEST-1"}"#;
    let odd = format!(r#","heard":{{{entry},"s-2":{{"step":7}}}}"#);
    for (what, heard, hearings) in [
        ("nothing heard", "", 0),
        ("one hearing of another shape", odd.as_str(), 1),
        ("hearings that are no list", r#","heard":5"#, 0),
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
