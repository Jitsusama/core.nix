//! What keeps a stop on everything holding while it stands, as [`tend`]
//! does at each look: agents' work and timers started since are held
//! again, and agents' starts found open are refused again.
//!
//! [`tend`]: super::tend

use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::{Plan, RETRY_MS, Runs, Unheld, names, reach, units, write_paused};

/// Freezes agents' work and stops agents' timers running again since the
/// stop `paused`, which a restart of the user's manager or a switch may
/// have started, and adds them to what it paused; answers those that are
/// new to it.
///
/// Every unit of agents' work is frozen again each time, not only those
/// systemd says run: the jobs sorter thaws a scope by writing its cgroup
/// itself, and systemd goes on saying it is frozen.
///
/// What is new is written down before it is paused, so a resume undoes
/// whatever this pauses. Where the record can't be written, the work it
/// already names is frozen again and the timers it names stopped again
/// all the same, and what is new runs on, which is answered as what
/// couldn't be held: nothing here fails the look, so agents' starts are
/// still looked at after it.
pub(super) fn hold(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    runs: &mut dyn Runs,
) -> Result<Vec<String>, Unheld> {
    let mut listed: Vec<String> = units::agents_work(plan, runs)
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
    let mut timers = units::active_timers(plan, runs).unwrap_or_default();
    let stopped = names(paused, "timers");
    let unnamed = |timer: &&String| !stopped.contains(*timer);
    let mut unheld = None;
    if !work.is_empty() || timers.iter().any(|timer| unnamed(&timer)) {
        let id = paused["id"].as_str().unwrap_or_default().to_owned();
        let mut noted = paused.clone();
        noted["froze"] = json!(froze.iter().chain(&work).collect::<Vec<_>>());
        noted["timers"] = json!(
            stopped
                .iter()
                .chain(timers.iter().filter(unnamed))
                .collect::<Vec<_>>()
        );
        match write_paused(state, &id, &noted) {
            Ok(()) => *paused = noted,
            Err(error) => {
                listed.retain(|unit| froze.contains(unit));
                timers.retain(|timer| stopped.contains(timer));
                unheld = Some(Unheld {
                    what: WORK.to_owned(),
                    why: format!(
                        "couldn't note agents' work or timers started since the stop, so \
                         they run on, as a pause nothing wrote down is one no resume \
                         undoes: {error}; the note is tried again at each look"
                    ),
                });
            }
        }
    }
    // Written down first, so a resume undoes whatever this pauses. What
    // still runs is looked at again next time.
    if !timers.is_empty() {
        let _ = runs.run(&plan.systemctl, &units::user(&["stop"], &timers));
    }
    let _ = units::settle(plan, runs, "freeze", &listed);
    unheld.map_or_else(|| Ok(work.into_iter().chain(timers).collect()), Err)
}

/// What asking agents' starts refused again, while a stop stands, came
/// to.
#[derive(Default)]
pub(super) struct Asked {
    /// Whether each realm's starts were listed, so a realm that fails
    /// nothing here no longer fails.
    pub listed: bool,
    /// The realms mycelium says are refused now.
    pub refused: Vec<String>,
    /// Each thing that couldn't be done, with what it leaves open.
    pub failed: Vec<Unheld>,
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
/// else the realms mycelium says are refused now and each thing that
/// couldn't be done, a record that couldn't be written among them, with
/// what it leaves open and when it is tried again: nothing here fails
/// the look.
pub(super) fn hold_starts(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    at: u64,
    runs: &mut dyn Runs,
) -> Option<Asked> {
    let waits = paused["starts_asked"]
        .as_u64()
        .is_some_and(|asked| asked <= at && at < asked.saturating_add(RETRY_MS));
    if plan.mycelium.is_none() || waits {
        return None;
    }
    let id = paused["id"].as_str().unwrap_or_default().to_owned();
    let mut asked = Asked::default();
    paused["starts_asked"] = json!(at);
    if let Err(error) = write_paused(state, &id, paused) {
        let again = "the note is tried again at each look";
        asked.failed.push(unasked(&error, again));
        return Some(asked);
    }
    asked.listed = true;
    let kept = names(paused, "starts");
    let mut open = Vec::new();
    for (realm, listed) in reach::open_starts(plan, runs) {
        match &listed {
            Ok(_) => open.push((realm, listed)),
            Err(why) => asked
                .failed
                .push(starts_in(&realm, reach::unlisted(&realm, why))),
        }
    }
    if open.is_empty() {
        return Some(asked);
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
        let again = "they are listed again in a minute";
        asked.failed.push(unasked(&error, again));
        return Some(asked);
    }
    let mut unrefused = Vec::new();
    let refused = reach::refuse_starts(plan, runs, &open, &mut unrefused);
    asked
        .failed
        .extend(unrefused.into_iter().map(|(realm, why)| {
            let told = format!(
                "{why}; agents may start there through the stop, and they are asked again each \
             minute"
            );
            starts_in(&realm, told)
        }));
    // A realm whose node said it refused nothing is forgotten again, as
    // at the stop, though the stop or a tend cut off had kept it.
    let held = |realm: &String| refused.iter().any(|(one, _)| one == realm);
    let still: Vec<String> = kept
        .into_iter()
        .filter(|realm| held(realm) || !open.iter().any(|(one, _)| one == realm))
        .collect();
    paused["starts"] = with(&still, &mut refused.iter().map(|(realm, _)| realm));
    if let Err(error) = write_paused(state, &id, paused) {
        asked.failed.push(Unheld {
            what: RECORD.to_owned(),
            why: format!(
                "couldn't note which agents' starts the stop refused, so its resume lets go \
                 each it asked: {error}"
            ),
        });
    }
    asked.refused = refused
        .into_iter()
        .filter_map(|(realm, stands)| stands.then_some(realm))
        .collect();
    Some(asked)
}

/// What a failure to write the stop's record is told as being of.
const RECORD: &str = "record";

/// What agents' work and timers that couldn't be held are told as being
/// of. Unlike the rest it is looked at in every look.
pub(super) const WORK: &str = "work";

/// What the starts of `realm`, mycelium's own as the empty name, are
/// told as being of where they couldn't be refused again.
pub(super) fn starts_of(realm: &str) -> String {
    if realm.is_empty() {
        "starts".to_owned()
    } else {
        format!("starts in {realm}")
    }
}

/// `why` the starts of `realm`, mycelium's own as the empty name,
/// couldn't be refused again, as what couldn't be held.
fn starts_in(realm: &str, why: String) -> Unheld {
    Unheld {
        what: starts_of(realm),
        why,
    }
}

/// What Joel is told when the stop's record can't be written before
/// agents' starts are asked refused again, so they aren't, with when it
/// is tried `again`.
fn unasked(error: &io::Error, again: &str) -> Unheld {
    Unheld {
        what: RECORD.to_owned(),
        why: format!(
            "couldn't note that agents' starts are asked refused again, so they aren't \
             asked: {error}; where they stand open agents may start through the stop, and \
             {again}"
        ),
    }
}
