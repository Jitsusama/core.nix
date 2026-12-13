//! Saying a stop on everything: its record, what it pauses here written
//! down and then done, both synced once it is, and after that what it
//! asks of mycelium.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::system::Runs;
use super::words::{couldnt, named};
use super::{
    PAUSED, Plan, Took, beyond, lock_written, paused_file, standing, step, stood, units,
    write_paused,
};
use crate::placed::{self, Unsynced};
use crate::record;

/// Says the stop `id` on this machine, `host`, and on each other machine
/// it reaches, under the state folder `state`: its record, then what it
/// pauses, written down before any of it is done. Both are put in
/// place with nothing synced, so the stop and the freeze wait on no
/// sync, which a disk answers slowest when agents write hardest; a
/// power loss until they are synced may leave either unreadable, and
/// it thaws what was frozen besides. Agents' timers and work here are
/// stopped and frozen first, ahead of all it asks of
/// mycelium ([`beyond`]), whose node may answer nothing for each ask's
/// whole wait; so a systemd slow to answer holds those asks back by its
/// own waits instead. Between the two `here` is called, once, with each
/// step this machine couldn't take, so whoever said the stop can tell
/// Joel then whether his agents here are held, rather than after the
/// last node's wait. It is called holding the pause folder and with
/// nothing asked of mycelium yet, so it is to answer at once: what it
/// waits on holds back the syncs of both records, each ask after
/// them, each look of the daemon's, and a resume; and it is to ask
/// the pause for nothing that takes the
/// folder, as a resume does, which would wait on this stop for good.
/// It isn't called where the stop fails, which is before anything here
/// is stopped. Once it has answered, the stop's record, where this
/// stop kept it, and what it pauses are synced, each with its folder,
/// ahead of anything asked of mycelium, whose holds outlast a power
/// loss; a sync that fails is a step this machine couldn't take,
/// said in the answer with the rest and not to `here`, and the stop
/// holds all the same. A stop cut off before then, as by whoever
/// said it once `here` has answered, leaves both to be written back
/// whenever the kernel does that itself; and one cut off after,
/// before it answers, leaves a sync that failed said nowhere.
///
/// # Errors
///
/// Why the record or what it pauses here couldn't be written, with
/// nothing stopped or frozen yet, and what stands all the same where
/// the stop's own record was kept ([`stood`]), which is synced before
/// that is answered where this stop kept it, with what it pauses
/// where that was in place, a sync that fails then being said on
/// the error output; the steps after are taken whether or not each
/// succeeds, and each one that fails is said in the answer.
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
    let stops = state.join("stops");
    let kept = record::keep_unsynced(&stops, id, &said)?;
    // What this stop has put in place is synced only once nothing of
    // it is left to come ahead of the disk: with agents' work frozen
    // and that said, or as it fails with nothing to freeze. The stop's
    // record where this stop kept it, since one already there is
    // whoever kept it's to sync; and what it pauses, once `paused`.
    // Each way out of here once a record is in place is to ask it,
    // and to say each sync it answers as having failed.
    let sync = |paused: bool| {
        let mut unsynced = Vec::new();
        if kept {
            unsynced.extend(couldnt_sync("the stop's record", record::sync(&stops, id)));
        }
        if paused {
            let paused = placed::sync(&paused_file(state, id));
            unsynced.extend(couldnt_sync("what it pauses", paused));
        }
        unsynced
    };
    // Written at once, so a second stop finds this one standing.
    let mut paused = first(id, at);
    place_unsynced(state, id, &paused).map_err(|error| {
        warned(id, sync(false));
        stood(&error, false)
    })?;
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
    place_unsynced(state, id, &paused).map_err(|error| {
        warned(id, sync(true));
        stood(&error, true)
    })?;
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
    failed.extend(sync(true));
    let keep = |paused: &Value| write_paused(state, id, paused);
    let others = beyond::asked(plan, host, &said, &keep, &mut paused, &mut failed, runs);
    let mut took = vec![Took {
        machine: host.to_owned(),
        failed,
        recorded: true,
        reached: true,
        realm: None,
        stop: id.to_owned(),
    }];
    took.extend(others);
    Ok(took)
}

/// What the stop `id`, said at `at`, notes first of what it pauses,
/// with nothing paused yet: as having listed neither agents' work nor
/// their timers, so a stop cut off there leaves a record that doesn't
/// read as having, and as having asked agents' starts at `at`, which
/// it does once what is here is held. A look keeps the same for a
/// stop it finds with none, but for that ask, which it notes as not
/// made (src/pause/afresh.rs).
pub(super) fn first(id: &str, at: u64) -> Value {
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
    paused[standing::UNLISTED] = json!(["timers", "work"]);
    paused
}

/// Says each of `unsynced`, the syncs the stop `id` couldn't make as
/// it failed, as a warning on the error output that names the stop:
/// said there it stands alone, with no answer's line around it to say
/// whose records they are.
fn warned(id: &str, unsynced: Vec<String>) {
    for line in unsynced {
        placed::warned(&format!("{id}: {line}"));
    }
}

/// Each sync of `what` that failed, its own and then its folder's as
/// `failed` has why, as a step the stop couldn't take: `what` is in
/// place all the same, and may not last.
fn couldnt_sync(what: &str, failed: [Option<io::Error>; 2]) -> Vec<String> {
    let whose = [what.to_owned(), format!("the folder of {what}")];
    whose
        .into_iter()
        .zip(failed)
        .filter_map(|(what, why)| {
            let asked = format!("sync {what}, so it may not last");
            Some(couldnt(&asked, &why?.to_string()))
        })
        .collect()
}

/// Puts `paused` in place as the record of what the stop `id` pauses
/// with nothing synced, for [`stop_told`] to sync once agents' work
/// is frozen.
fn place_unsynced(state: &Path, id: &str, paused: &Value) -> io::Result<()> {
    fs::create_dir_all(state.join(PAUSED))?;
    placed::place(&paused_file(state, id), paused, Unsynced::Waits)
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
