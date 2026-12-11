//! Joel's stop on everything asked later of a machine its press didn't
//! reach and that takes the stop by a run: one of his own, asleep or
//! out of reach as he pressed, which can't be given it as a machine
//! made for agents is, by its node alone (src/pause/carry/every.rs).
//! The carrier, finding such a machine lacking a stop that stands, has
//! it asked here by the press's own road (src/pause/beyond.rs) and
//! under the pause folder's lock, as the press asked the others: the
//! pause's record names the machine as asked before it is, so the
//! stop's resume undoes it there as on any machine the press reached
//! (src/pause/undoing.rs), a resume typed meanwhile included, which
//! waits for the lock and then finds the machine named. Once the
//! machine answers that it holds the stop the record names it so
//! (`held`), which is what ends the asking: until then each look a
//! minute after the last asks again, an ask the stop's run answers as
//! standing already where an earlier one landed unheard.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::beyond::HELD;
use super::carry::stands;
use super::reach::{self, Reached};
use super::{PAUSED, Plan, Runs, Took, beyond, try_lock, write_paused};

/// Asks `machine` to take the stop on everything kept under `name`
/// beneath `state`, as its press would have, and answers how it took
/// it. None where nothing was asked: the pause's folder is held by
/// another, as by a stop or a resume being typed, which the next look
/// finds done; or the stop stands no longer, was pressed on another
/// machine, or has its pause undone.
///
/// # Errors
///
/// Why the pause folder's lock couldn't be opened or taken.
pub(super) fn asked(
    plan: &Plan,
    state: &Path,
    name: &str,
    machine: &Reached,
    runs: &mut dyn Runs,
) -> io::Result<Option<Took>> {
    let Some(_held) = try_lock(state)? else {
        return Ok(None);
    };
    let read = |folder: &str| -> Option<Value> {
        // A record that isn't there or can't be read is no stop to
        // ask of anyone: the look that reads it asks then.
        let kept = fs::read_to_string(state.join(folder).join(format!("{name}.json"))).ok()?;
        serde_json::from_str(&kept).ok()
    };
    let (Some(said), Some(mut paused)) = (read("stops"), read(PAUSED)) else {
        return Ok(None);
    };
    if !stands(&said) || !paused["undone"].is_null() {
        return Ok(None);
    }
    let id = said["id"].as_str().unwrap_or(name).to_owned();
    // Sent as the clock reads, no sooner than the stop's own moment
    // and no sooner than the latest copy the press noted, and noted
    // with the machine before it is asked, so the resume is sent later
    // whatever the clock reads by then.
    let since = paused["at"].as_u64().unwrap_or_default();
    let sent = reach::now_from(runs, since).max(paused["sent"].as_u64().unwrap_or_default());
    paused["sent"] = json!(sent);
    note(&mut paused, machine, true);
    if let Err(why) = write_paused(state, &id, &paused) {
        return Ok(Some(Took {
            machine: machine.machine.clone(),
            failed: vec![format!(
                "couldn't note that it is asked, so it wasn't asked to stop: {why}"
            )],
            recorded: false,
            reached: false,
            realm: machine.realm.clone(),
            stop: id,
        }));
    }
    let mut one = beyond::elsewhere(plan, runs, machine, &said, "stop", since, sent);
    // A machine the stop can't have landed on is kept as not asked, as
    // the press keeps it. One that answered that it holds the stop is
    // named so, beside whichever the press named: no press is under
    // way while this holds the folder, so a record with no such note
    // is a press cut off, or one that couldn't write it, and what is
    // noted here is the whole of what is known.
    note(&mut paused, machine, one.reached);
    if one.recorded {
        hold(&mut paused, &machine.machine);
    }
    if let Err(why) = write_paused(state, &id, &paused) {
        one.failed.push(format!(
            "couldn't note how it took the stop, so it is resumed until it can be, and \
             asked again a minute on: {why}"
        ));
    }
    Ok(Some(one))
}

/// Notes in `paused` whether `machine` was `asked`, in place of
/// whatever it said of that machine in that realm.
fn note(paused: &mut Value, machine: &Reached, asked: bool) {
    let same = |kept: &Value| {
        Reached::from_kept(kept)
            .is_some_and(|one| one.machine == machine.machine && one.realm == machine.realm)
    };
    let mut machines = paused["machines"].as_array().cloned().unwrap_or_default();
    machines.retain(|kept| !same(kept));
    machines.push(
        Reached {
            asked,
            ..machine.clone()
        }
        .kept(),
    );
    paused["machines"] = json!(machines);
}

/// Names `machine` in `paused` as holding the stop, once.
fn hold(paused: &mut Value, machine: &str) {
    let mut held = paused[HELD].as_array().cloned().unwrap_or_default();
    if !held.iter().any(|one| one.as_str() == Some(machine)) {
        held.push(json!(machine));
    }
    paused[HELD] = json!(held);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{hold, note};
    use crate::pause::reach::Reached;

    #[test]
    fn a_machine_is_named_once_as_holding_the_stop_beside_those_named_before() {
        let mut paused = json!({"held": ["mac"]});

        hold(&mut paused, "mini");
        hold(&mut paused, "mini");
        hold(&mut paused, "mac");

        assert_eq!(
            paused["held"],
            json!(["mac", "mini"]),
            "a machine named again is named once, after those the press named"
        );

        let mut cut_off = json!({"machines": []});

        hold(&mut cut_off, "mini");

        assert_eq!(
            cut_off["held"],
            json!(["mini"]),
            "and a record whose press noted no such list gains one"
        );
    }

    #[test]
    fn a_machine_is_noted_once_in_each_realm_it_is_asked_in() {
        let mut paused = json!({"machines": [
            {"machine": "mac", "realm": "work", "asked": true},
            {"machine": "mini", "realm": "work", "asked": false},
        ]});
        let listed = |realm: &str| {
            Reached::from_kept(&json!({"machine": "mac", "realm": realm, "asked": false}))
                .expect("a machine as the press keeps one")
        };

        note(&mut paused, &listed("personal"), true);
        note(&mut paused, &listed("work"), false);

        let noted: Vec<(&str, &str, bool)> = paused["machines"]
            .as_array()
            .expect("the machines kept")
            .iter()
            .filter_map(|one| {
                Some((
                    one["machine"].as_str()?,
                    one["realm"].as_str()?,
                    one["asked"].as_bool()?,
                ))
            })
            .collect();
        assert_eq!(
            noted,
            vec![
                ("mini", "work", false),
                ("mac", "personal", true),
                ("mac", "work", false)
            ],
            "what is noted of a machine in one realm takes the place of what was \
             noted of it there, and leaves what is noted of it in another, and of \
             every other machine"
        );
    }
}
