//! What keeps a stop on everything holding while it stands, as [`tend`]
//! does at each look: agents' work and timers started since are held
//! again, and agents' starts found open are refused again.
//!
//! [`tend`]: super::tend

use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::{Plan, RETRY_MS, Runs, names, reach, units, write_paused};

/// Freezes agents' work and stops agents' timers running again since the
/// stop `paused`, which a restart of the user's manager or a switch may
/// have started, and adds them to what it paused; answers those that are
/// new to it.
///
/// Every unit of agents' work is frozen again each time, not only those
/// systemd says run: the jobs sorter thaws a scope by writing its cgroup
/// itself, and systemd goes on saying it is frozen.
pub(super) fn hold(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    runs: &mut dyn Runs,
) -> io::Result<Vec<String>> {
    let listed: Vec<String> = units::agents_work(plan, runs)
        .unwrap_or_default()
        .into_iter()
        .map(|unit| unit.id)
        .collect();
    let froze = names(paused, "froze");
    let work: Vec<String> = listed
        .iter()
        .filter(|unit| !froze.contains(unit))
        .cloned()
        .collect();
    let timers = units::active_timers(plan, runs).unwrap_or_default();
    if work.is_empty() && timers.is_empty() {
        // What still runs is looked at again next time.
        let _ = units::settle(plan, runs, "freeze", &listed);
        return Ok(Vec::new());
    }
    let id = paused["id"].as_str().unwrap_or_default().to_owned();
    for (key, more) in [("froze", &work), ("timers", &timers)] {
        let mut all = names(paused, key);
        all.extend(
            more.iter()
                .filter(|one| !all.contains(one))
                .cloned()
                .collect::<Vec<_>>(),
        );
        paused[key] = json!(all);
    }
    write_paused(state, &id, paused)?;
    if !timers.is_empty() {
        let _ = runs.run(&plan.systemctl, &units::user(&["stop"], &timers));
    }
    // Written down first, so a resume thaws whatever this freezes.
    let _ = units::settle(plan, runs, "freeze", &listed);
    Ok(work.into_iter().chain(timers).collect())
}

/// Refuses agents' starts again in each realm where mycelium lists them
/// open while the stop `paused` stands: a realm whose node refused the
/// hold at the stop, which nothing else asks again, or one let go since.
/// A realm whose list doesn't say is told and left, since asked all the
/// same a hold Joel placed before the stop would become the stop's to
/// let go, and it is listed again in a minute.
///
/// Each realm is written into what the stop paused before it is asked,
/// so a tend cut off part way still has each let go that it may have
/// refused; one whose node then says it refused nothing is taken out
/// again, whenever it was written, so a stop or a tend cut off leaves a
/// refusing realm kept only until the next ask. A resume that comes
/// first asks that node each minute, which Joel is told.
///
/// The realms are asked a minute after the stop and each minute after,
/// as a resume is tried again, rather than at each look; a stop kept
/// before it noted when, or noted ahead of a clock since stepped back,
/// is asked at once. When is noted before anything is asked, so where
/// the record can't be written nothing is asked, each look, of starts
/// it couldn't keep. Answers none while the ask waits its minute, or
/// else the realms mycelium says are refused now and why each other
/// couldn't be, a record that couldn't be written among them: nothing
/// here fails the look, which freezes agents' work whatever starts do.
pub(super) fn hold_starts(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    at: u64,
    runs: &mut dyn Runs,
) -> Option<(Vec<String>, Vec<String>)> {
    let waits = paused["starts_asked"]
        .as_u64()
        .is_some_and(|asked| asked <= at && at < asked.saturating_add(RETRY_MS));
    if plan.mycelium.is_none() || waits {
        return None;
    }
    let id = paused["id"].as_str().unwrap_or_default().to_owned();
    paused["starts_asked"] = json!(at);
    if let Err(error) = write_paused(state, &id, paused) {
        return Some((Vec::new(), vec![unasked(&error)]));
    }
    let kept = names(paused, "starts");
    let (open, unsaid): (Vec<_>, Vec<_>) = reach::open_starts(plan, runs)
        .into_iter()
        .partition(|(_, listed)| listed.is_some());
    let mut failed: Vec<String> = unsaid
        .iter()
        .map(|(realm, _)| reach::unlisted(realm))
        .collect();
    if open.is_empty() {
        return Some((Vec::new(), failed));
    }
    let with = |kept: &[String], more: &mut dyn Iterator<Item = &String>| {
        let mut all = kept.to_vec();
        for realm in more {
            if !all.contains(realm) {
                all.push(realm.clone());
            }
        }
        json!(all)
    };
    paused["starts"] = with(&kept, &mut open.iter().map(|(realm, _)| realm));
    if let Err(error) = write_paused(state, &id, paused) {
        failed.push(unasked(&error));
        return Some((Vec::new(), failed));
    }
    let refused = reach::refuse_starts(plan, runs, &open, &mut failed);
    // A realm whose node said it refused nothing is forgotten again, as
    // at the stop, though the stop or a tend cut off had kept it.
    let held = |realm: &String| refused.iter().any(|(one, _)| one == realm);
    let still: Vec<String> = kept
        .into_iter()
        .filter(|realm| held(realm) || !open.iter().any(|(one, _)| one == realm))
        .collect();
    paused["starts"] = with(&still, &mut refused.iter().map(|(realm, _)| realm));
    if let Err(error) = write_paused(state, &id, paused) {
        failed.push(format!(
            "couldn't note which agents' starts the stop refused, so its resume lets go each \
             it asked: {error}"
        ));
    }
    let stand = refused
        .into_iter()
        .filter_map(|(realm, stands)| stands.then_some(realm))
        .collect();
    Some((stand, failed))
}

/// What Joel is told when the stop's record can't be written before
/// agents' starts are asked refused again, so they aren't.
fn unasked(error: &io::Error) -> String {
    format!(
        "couldn't note that agents' starts are asked refused again, so they aren't asked: \
         {error}"
    )
}
