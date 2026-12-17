//! Which idle sessions a tick asks, each itself, with a question that
//! starts its turn. Kept apart from idle.rs, which decides what each
//! lead and each asker is told, since the bounds on an ask are their own:
//! once a step, four a tick, none while the machine is too busy but one
//! idle two hours, none in a turn or in the first hour of work of its
//! own, and none while a wait it named on its strip holds.

use super::{
    ANSWER_FOR, IDLE_FOR, Quiet, Tell, Told, UNLED_AFTER, UNLED_AGAIN, WAKE_AFTER, WAKE_AT_MOST,
    Woken, Wrote, spell, words,
};

/// The sessions to wake now, the longest idle first, at most
/// `WAKE_AT_MOST` of them: an orchestrator's at `WAKE_AFTER`, and one
/// no orchestrator leads at `WAKE_AFTER` too, or at `UNLED_AFTER` where
/// a person drives it by hand. A session is asked once of each step: one that
/// answers without moving it is its orchestrator's to hear of, at two
/// hours, rather than asked again every twenty minutes all night. One
/// woken to its quest whose answer began the spell it sits in, naming
/// no step still, is left to that line as well: asked again two hours
/// after its wake, a minute before the line fell due, it answered each
/// time, each answer a spell of its own, and its orchestrator never
/// heard (see `answered`). A tick that found its machine too busy
/// (`Told::loaded`, which this takes) holds them all but the longest
/// idle, and asks that one only where it has sat idle `IDLE_FOR` or
/// longer, so one a tick is asked through a machine busy all day and
/// none stays unasked for good. One held is counted asked by nothing,
/// so each still idle is asked at the first tick that finds the machine
/// under its bound, the longest idle first.
pub(super) fn wakes(
    sessions: &[Quiet],
    told: &mut Told,
    now: i64,
    clock: &impl Fn(i64) -> String,
) -> Vec<Tell> {
    let mut idle: Vec<(&Quiet, Option<&str>, i64, &str)> = sessions
        .iter()
        .filter_map(|s| {
            let by = s.led();
            // One no orchestrator leads is its own lead, asked as a led
            // one is unless a person drives it by hand, and that one is
            // left a day. No lead's line follows either's answer.
            let after = match by {
                Some(_) => WAKE_AFTER,
                None if s.unled() && s.by_hand(now) => UNLED_AFTER,
                None if s.unled() => WAKE_AFTER,
                None => return None,
            };
            let since = spell(s, told)?;
            let next = s.step(since, now)?;
            let asked = told.woken.get(&s.session).is_some_and(|w| match by {
                // No line of a lead's follows, so it is left by the
                // clock alone, whether it names a step or none.
                None => w.asked_of(next, s.starts) && now - w.at < UNLED_AGAIN,
                Some(by) if next.is_empty() => {
                    let left = answered(w, since) && unheard(s, since, by, told, now);
                    (w.next.is_empty() && (w.since == since || left))
                        || w.to_quest.is_some_and(|at| now - at < IDLE_FOR)
                }
                Some(_) => w.asked_of(next, s.starts),
            });
            (!asked && now - since >= after).then_some((s, by, since, next))
        })
        .collect();
    idle.sort_by_key(|(s, _, since, _)| (*since, s.session.clone()));
    if let Some(busy) = told.loaded.take() {
        // The longest idle is first, so where it hasn't sat two hours
        // none has.
        let through = idle
            .first()
            .is_some_and(|(_, _, since, _)| now - since >= IDLE_FOR);
        let held = idle.len() - usize::from(through);
        idle.truncate(usize::from(through));
        if held > 0 || through {
            told.notes.push(words::held(&busy, held, through));
        }
    }
    let mut tells = Vec::new();
    for (s, by, since, next) in idle.into_iter().take(WAKE_AT_MOST) {
        let to_quest = if next.is_empty() {
            Some(now)
        } else {
            told.woken.get(&s.session).and_then(|w| w.to_quest)
        };
        told.woken.insert(
            s.session.clone(),
            Woken {
                since,
                at: now,
                next: next.to_owned(),
                to_quest,
            },
        );
        let hears = match by {
            Some(by) => words::Hears::Lead(told.promise(s, next, by, now)),
            None => s
                .asked_for()
                .map_or(words::Hears::Nobody, words::Hears::Asker),
        };
        // Its work's end would have woken it, so one still running past
        // the hour is said, in case it is what the session waits on.
        let how = if s.working() {
            format!(
                "{}, and background work of its own has run all that while, which may be \
                 what it waits on",
                s.how(since, "its", clock)
            )
        } else {
            s.how(since, "its", clock)
        };
        tells.push(Tell {
            session: s.session.clone(),
            to: s.address.clone(),
            text: words::wake_words(s, next, (now - since) / 60, &how, &hears, s.by_hand(now)),
            wakes: true,
            wrote: Wrote::Nothing,
        });
    }
    tells
}

/// Whether the spell begun at `since` is one an answer to `w`, a wake to
/// a session's quest, began: after the wake, and within `ANSWER_FOR`
/// of it. So the wake is this stretch's own, and what followed it an
/// answer: one from the day before, its session at work since, or
/// first seen two hours idle after a night's pause, counts for
/// nothing, and neither does one whose session worked on past an
/// answer's time before it stopped. Each of those is asked as ever,
/// once the wake's two hours are out. It is measured from the wake to
/// the spell's start, never from how long the spell has run: held to
/// two hours of the spell, the tick two hours after the wake, a
/// minute short of them, asked again.
fn answered(w: &Woken, since: i64) -> bool {
    (1..ANSWER_FOR).contains(&(since - w.at))
}

/// Whether `by`'s line on `s`, naming no step in the spell begun at
/// `since`, is still to come at `now`, or was said of this spell, so a
/// session left to it ends at someone. Where `by` heard already of an
/// earlier spell, and so isn't told again inside the day, the session
/// is asked again as it was before: left to a line that won't come, it
/// would be neither asked nor told of.
fn unheard(s: &Quiet, since: i64, by: &str, told: &Told, now: i64) -> bool {
    !told.has_heard(s, Some(""), by, now) || told.spells.get(&s.session) == Some(&since)
}
