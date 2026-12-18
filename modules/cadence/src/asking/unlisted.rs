//! Lets go what cadence remembers of another machine's failing update
//! once no realm it asks lists that machine, asking nobody. Until 18
//! December a machine was handed each realm it was in, and its tick asked
//! a session of its home realm about a machine of another, which no
//! session of that realm reaches. Handed its home realm alone (`home.nix`),
//! the tick reads no such machine again, but a question kept about one
//! would still be said unanswered to the orchestrator twenty minutes on,
//! with the other realm's machine and its error in its words. So on the
//! first tick that reads every realm asked, each key naming a machine
//! none of them lists is dropped from everything kept, and nothing is
//! said of it.

use crate::watch::Snapshot;

use super::State;

/// What opens the key of another machine's failing update, before the
/// machine's name (`watch.rs`, `failing_there`).
const ALARM: &str = "alarm:elsewhere:";

/// The machine a key of another machine's failing update names, the
/// question's or its silence's; none for any other key. A machine's name
/// holds no colon, and its error, which follows one, may hold any.
fn machine(key: &str) -> Option<&str> {
    let named = key.strip_prefix("silent:").unwrap_or(key);
    let rest = named.strip_prefix(ALARM)?;
    Some(rest.split_once(':').map_or(rest, |(machine, _)| machine))
}

/// Drops from `state` each key of a failing update on a machine no realm
/// asked lists this tick: its question, when it was seen and last stood,
/// and its silence told. A tick that couldn't read a realm asked lets
/// nothing go, as the machine may be one that realm lists. A machine
/// still listed keeps what is kept of it, its alarm standing or not, as
/// it always did.
pub(super) fn let_go(s: &Snapshot, state: &mut State) {
    let Some(listed) = &s.listed_elsewhere else {
        return;
    };
    let kept = |key: &String| machine(key).is_none_or(|machine| listed.contains(machine));
    state.asked.retain(|key, _| kept(key));
    state.seen.retain(|key, _| kept(key));
    state.stood.retain(|key, _| kept(key));
    state.escalated.retain(|key, _| kept(key));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::{ANSWER_WITHIN, Question, To, tick};
    use super::*;
    use crate::elsewhere::Failing;
    use crate::watch::tests::calm;

    /// The tick's start, and one past the twenty minutes an answer has.
    const ASKED: i64 = 100_000;
    const LATE: i64 = ASKED + ANSWER_WITHIN + 300;

    fn listing(machines: &[&str]) -> BTreeSet<String> {
        machines.iter().map(|&name| name.to_owned()).collect()
    }

    /// What is kept once the switcher was asked of `dory`'s failing
    /// update, a machine the realms then asked listed, and of `skiff`'s.
    fn asked_of_two() -> State {
        let mut s = calm(ASKED);
        s.switcher = Some("SWITCH".into());
        s.listed_elsewhere = Some(listing(&["dory", "skiff"]));
        s.failing_elsewhere = ["dory", "skiff"]
            .iter()
            .map(|&machine| Failing {
                machine: machine.into(),
                at: ASKED - 600,
                error: "error: a build: failed".into(),
                panicked: None,
            })
            .collect();
        let mut state = State::default();
        let asked = tick(&s, &mut state);
        assert_eq!(
            asked.len(),
            2,
            "each machine's failing asked once: {asked:?}"
        );
        for (n, question) in asked.iter().enumerate() {
            let key = question
                .key
                .as_deref()
                .expect("a question waits on an answer");
            state.asked_as(
                key,
                &format!("1-CADENCE-{n}"),
                ASKED,
                &question.text,
                Some("SWITCH"),
            );
        }
        state
    }

    /// A tick past the twenty minutes that reads no failing update, with
    /// the machines `listed` by the realms asked.
    fn late(listed: Option<BTreeSet<String>>, state: &mut State) -> Vec<Question> {
        let mut s = calm(LATE);
        s.switcher = Some("SWITCH".into());
        s.listed_elsewhere = listed;
        tick(&s, state)
    }

    /// How many keys of everything kept name `machine`.
    fn kept_of(state: &State, machine: &str) -> usize {
        let named = |key: &&String| super::machine(key) == Some(machine);
        state.asked.keys().filter(named).count()
            + state.seen.keys().filter(named).count()
            + state.stood.keys().filter(named).count()
            + state.escalated.keys().filter(named).count()
    }

    #[test]
    fn what_is_kept_of_a_machine_no_realm_asked_lists_is_let_go_unsaid() {
        let mut state = asked_of_two();
        assert_eq!(
            (kept_of(&state, "dory"), kept_of(&state, "skiff")),
            (3, 3),
            "each machine's question, its seeing and its standing weren't kept"
        );
        let said = late(Some(listing(&["skiff"])), &mut state);
        assert_eq!(
            said.len(),
            1,
            "only the machine still listed has its silence said: {said:?}"
        );
        assert!(
            said[0].to == To::Orchestrator && said[0].text.contains("skiff's newest update"),
            "the silence said wasn't of the machine still listed: {said:?}"
        );
        assert!(
            !said[0].text.contains("dory"),
            "a machine no realm asked lists was named: {said:?}"
        );
        assert_eq!(
            (kept_of(&state, "dory"), kept_of(&state, "skiff")),
            (0, 4),
            "a machine no realm lists was kept, or the listed one's keys weren't, its \
             silence among them"
        );
        assert!(
            late(Some(listing(&["skiff"])), &mut state).is_empty(),
            "something was said on the tick after"
        );
    }

    #[test]
    fn a_tick_that_read_no_list_or_lists_the_machine_keeps_it_as_before() {
        for (listed, case) in [
            (None, "a realm asked went unread"),
            (Some(listing(&["dory", "skiff"])), "both are still listed"),
        ] {
            let mut state = asked_of_two();
            let said = late(listed, &mut state);
            assert_eq!(
                said.len(),
                2,
                "each silence said once where {case}: {said:?}"
            );
            assert_eq!(
                (kept_of(&state, "dory"), kept_of(&state, "skiff")),
                (4, 4),
                "a machine's keys were let go where {case}"
            );
        }
    }

    #[test]
    fn only_a_key_of_another_machines_failing_update_names_a_machine() {
        assert_eq!(
            [
                "alarm:elsewhere:dory:error: a build: failed",
                "silent:alarm:elsewhere:dory:error",
                "alarm:elsewhere:dory",
                "alarm:failing:1795000000",
                "silent:alarm:noton:abc",
                "elsewhere:dory:error",
                "down:1795000000",
            ]
            .map(machine),
            [
                Some("dory"),
                Some("dory"),
                Some("dory"),
                None,
                None,
                None,
                None
            ],
            "a key's machine was misread, or a key of another kind named one"
        );
        let mut state = State::default();
        for key in ["alarm:failing:17", "alarm:noton:abc", "alarm:cpu:498611"] {
            state.seen.insert(key.to_owned(), ASKED);
            state.escalated.insert(format!("silent:{key}"), ASKED);
        }
        state.escalated.insert("down:17".to_owned(), ASKED);
        let mut s = calm(ASKED);
        s.listed_elsewhere = Some(listing(&[]));
        let_go(&s, &mut state);
        assert_eq!(
            (state.seen.len(), state.escalated.len()),
            (3, 4),
            "a key that names no other machine was let go with none listed"
        );
    }
}
