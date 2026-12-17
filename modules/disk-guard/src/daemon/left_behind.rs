//! The look for the writers a freeze left behind: stopped in their
//! scopes with nothing remembering them frozen, so nothing would thaw
//! them.

use super::Watched;
use super::outage::{Outage, Told, lasted};
use super::runaways::REFREEZE_AFTER;
use super::running::Running;
use super::unrecorded::taken_as_frozen;
use crate::WARNING_LEVEL;
use crate::clock::Tick;
use crate::state::Memory;
use crate::writers;
use std::collections::BTreeMap;

/// Takes as frozen each writer a freeze left behind whose unit systemd
/// calls frozen, a minute after the try: a guard stopped at a switch in
/// the middle of a freeze, or a give-up whose thaw failed, leaves one
/// stopped, writing nothing, so no look for a runaway would ever see it
/// and nothing would ever thaw it. Taken as frozen, with its pid kept
/// and not its disk, it's thawed as one found with no record is: once
/// every disk it has a file open on has room. One gone is forgotten.
/// Says whether any was due a look.
///
/// # Errors
///
/// Why who runs couldn't be read, with one due a look. None of them is
/// then taken for gone: each waits for the next look, as long on as
/// this one was due.
fn adopt_the_frozen(
    freeze: &mut dyn crate::freeze::Freeze,
    memory: &mut Memory,
    running: &Running,
    watched: &BTreeMap<u64, Watched>,
    wall: f64,
) -> Result<bool, String> {
    let due = |at: f64| wall - at >= REFREEZE_AFTER;
    if !memory.unfrozen.iter().any(|&(_, _, at)| due(at)) {
        return Ok(false);
    }
    let samples = writers::sample(&running.processes).map_err(|error| error.to_string())?;
    let mut still = Vec::new();
    for (pid, start, at) in std::mem::take(&mut memory.unfrozen) {
        let this = |seen: &&writers::Sample| (seen.pid, seen.start) == (pid, start);
        let Some(sample) = samples.iter().find(this) else {
            continue;
        };
        let unit = crate::freeze::unit_for(pid);
        if !due(at) || freeze.frozen(&unit) != Ok(true) {
            still.push((pid, start, at));
            continue;
        }
        say!("disk-guard: {unit} is frozen with no record of it, so it's taken as frozen");
        memory
            .frozen
            .push(taken_as_frozen(running, watched, unit, sample, wall));
    }
    memory.unfrozen = still;
    Ok(true)
}

/// The look at the writers a freeze left behind, as the guard's steps
/// keep it.
#[derive(Default)]
pub(super) struct LeftBehind {
    /// When it was last made, a minute apart, as each look asks systemd.
    at: Option<f64>,
    /// Who runs unread at a look, until it has read again at a look or
    /// at a step's own sample for as long as settles it. Its reason is
    /// no part of it, since with descriptors short the file that fails
    /// is another at each look.
    unread: Outage,
}

impl LeftBehind {
    /// Looks for the writers a freeze left behind where a look is due,
    /// among the processes and the disks of `by`, and says what it
    /// couldn't read as that begins, a day on and once who runs has
    /// read on for a minute. `sampled` is whether who runs read at
    /// this step's own sample, which counts to that as a look that
    /// reads does.
    pub(super) fn look(
        &mut self,
        freeze: &mut dyn crate::freeze::Freeze,
        memory: &mut Memory,
        by: (&Running, &BTreeMap<u64, Watched>),
        tick: &Tick,
        sampled: bool,
    ) {
        let mut read = sampled;
        if !self.at.is_some_and(|at| tick.wall - at < REFREEZE_AFTER) {
            match adopt_the_frozen(freeze, memory, by.0, by.1, tick.wall) {
                Ok(false) => {}
                Ok(true) => {
                    self.at = Some(tick.wall);
                    read = true;
                }
                Err(error) => {
                    self.at = Some(tick.wall);
                    read = false;
                    let waits = "what a freeze left behind waits";
                    match self.unread.failed(tick, &error) {
                        None => {}
                        Some(Told::Begins) => {
                            say!("{WARNING_LEVEL}disk-guard: reading who runs: {error}; {waits}");
                        }
                        Some(Told::Lasts { since, failed, .. }) => say!(
                            "{WARNING_LEVEL}disk-guard: reading who runs: {error}; {waits} \
                             still, {failed} looks unread since {}",
                            crate::clock::stamp(since)
                        ),
                    }
                }
            }
        }
        if read && let Some(over) = self.unread.read(tick) {
            say!(
                "disk-guard: who runs reads again, and what a freeze left behind is looked \
                 for: {}",
                lasted(&over, "look")
            );
        }
        // With none left behind no look is made, so none would say the
        // outage ended.
        if memory.unfrozen.is_empty()
            && let Some(over) = self.unread.ends()
        {
            say!(
                "disk-guard: nothing a freeze left behind is left to look for: {}",
                lasted(&over, "look")
            );
        }
    }
}
