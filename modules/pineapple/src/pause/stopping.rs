//! Saying a stop on everything: its record, what it pauses here written
//! down and then done, and after that what it asks of mycelium.

use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::system::Runs;
use super::words::{couldnt, named};
use super::{Plan, Took, beyond, lock_written, standing, step, stood, units, write_paused};
use crate::record;

/// Says the stop `id` on this machine, `host`, and on each other machine
/// it reaches, under the state folder `state`: its record, then what it
/// pauses, written down before any of it is done. Agents' timers and
/// work here are stopped and frozen first, ahead of all it asks of
/// mycelium ([`beyond`]), whose node may answer nothing for each ask's
/// whole wait; so a systemd slow to answer holds those asks back by its
/// own waits instead. Between the two `here` is called, once, with each
/// step this machine couldn't take, so whoever said the stop can tell
/// Joel then whether his agents here are held, rather than after the
/// last node's wait. It is called holding the pause folder and with
/// nothing asked of mycelium yet, so it is to answer at once: what it
/// waits on holds back each ask after it, each look of the daemon's,
/// and a resume; and it is to ask the pause for nothing that takes the
/// folder, as a resume does, which would wait on this stop for good.
/// It isn't called where the stop fails, which is before anything here
/// is stopped.
///
/// # Errors
///
/// Why the record or what it pauses here couldn't be written, with
/// nothing stopped or frozen yet, and what stands all the same where
/// the stop's own record was kept ([`stood`]); the steps after are
/// taken whether or not each succeeds, and each one that fails is said
/// in the answer.
pub fn stop_told(
    plan: &Plan,
    state: &Path,
    id: &str,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
    here: &mut dyn FnMut(&[String]),
) -> io::Result<Vec<Took>> {
    let _held = lock_written(state)?;
    let said = super::record(id, host, at);
    record::keep(&state.join("stops"), id, &said)?;
    let mut paused = json!({
        "id": id,
        "at": at,
        "timers": [],
        "froze": [],
        "machines": [],
        "starts": [],
        "starts_asked": at,
        "undone": Value::Null,
        "retry_at": Value::Null,
    });
    // Written at once, so a second stop finds this one standing, and as
    // having listed neither agents' work nor their timers yet, so a stop
    // cut off here leaves a record that doesn't read as having.
    paused[standing::UNLISTED] = json!(["timers", "work"]);
    write_paused(state, id, &paused).map_err(|error| stood(&error, false))?;
    let mut failed = Vec::new();
    let (timers, work, unlisted, parted) = listed(plan, runs, &mut failed);
    standing::note_parted(&mut paused, parted.as_deref(), false, at);
    paused["timers"] = json!(timers);
    paused["froze"] = json!(work);
    if unlisted.is_empty() {
        paused
            .as_object_mut()
            .map(|record| record.remove(standing::UNLISTED));
    } else {
        paused[standing::UNLISTED] = json!(unlisted);
    }
    // Written down, then done at once, with nothing asked of mycelium
    // between: each ask of it may wait its whole limit.
    write_paused(state, id, &paused).map_err(|error| stood(&error, true))?;
    if !timers.is_empty() {
        let asked = units::user(&["stop"], &timers);
        step(
            runs,
            &plan.systemctl,
            &asked,
            "stop agents' timers",
            &mut failed,
        );
    }
    if let Some((running, why)) = units::settle(plan, runs, "freeze", &work) {
        failed.push(couldnt(&format!("freeze {}", named(&running)), &why));
    }
    here(&failed);
    let keep = |paused: &Value| write_paused(state, id, paused);
    let others = beyond::asked(plan, host, &said, &keep, &mut paused, &mut failed, runs);
    let mut took = vec![Took {
        machine: host.to_owned(),
        failed,
        recorded: true,
        reached: true,
        realm: None,
    }];
    took.extend(others);
    Ok(took)
}

/// Says the stop as [`stop_told`] does, telling nothing as it goes.
///
/// # Errors
///
/// As [`stop_told`] fails.
pub fn stop(
    plan: &Plan,
    state: &Path,
    id: &str,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Vec<Took>> {
    stop_told(plan, state, id, host, at, runs, &mut |_| ())
}

/// Agents' timers and work as a stop lists them, and which of the two
/// it couldn't list whole, each told in `failed`. Those are kept in the
/// stop's record, so the look that lists them doesn't say that what ran
/// at the stop started since. Last, why one show of the running units
/// failed, where it did.
fn listed(
    plan: &Plan,
    runs: &mut dyn Runs,
    failed: &mut Vec<String>,
) -> (Vec<String>, Vec<String>, Vec<&'static str>, Option<String>) {
    let mut unlisted = Vec::new();
    let parted;
    let timers = units::active_timers(plan, runs).unwrap_or_else(|why| {
        failed.push(standing::unlisted_at_stop("timers", &why));
        unlisted.push("timers");
        Vec::new()
    });
    let work = match units::agents_work(plan, runs, None) {
        Ok(work) => {
            parted = work.parted.as_ref().map(|parted| parted.why.clone());
            let unshown = work.parted.and_then(|parted| parted.unshown);
            unlisted.extend(unshown.as_ref().map(|_| "work"));
            failed.extend(unshown.map(|left| standing::part_shown(&left, false, false)));
            work.shown.into_iter().map(|unit| unit.id).collect()
        }
        Err(why) => {
            parted = why.waited().map(str::to_owned);
            failed.push(standing::unlisted_at_stop("work", why.why()));
            unlisted.push("work");
            Vec::new()
        }
    };
    (timers, work, unlisted, parted)
}
