//! What the unit watch says of each failed unit, and how long one a timer
//! starts is held first. A unit nothing starts again stays down once it
//! has failed, so it's told at once. One a timer starts is run again
//! whatever its last run did: on 13 December merge-asks.service failed
//! once at 11:23, on a connection its host reset, and was told as failed
//! and staying down four minutes on, six before its timer ran it clean;
//! at 02:23 that day a Wi-Fi drop of 76 seconds had done the same. So
//! such a unit is told only once it has failed again, or has read failed
//! for `MENDS` with no later failure, as one whose timer runs it each
//! hour or each day does. A unit mended between two looks ends its
//! spell, as every spell ends, so one failing at every other run is never
//! told: the watch reads what a unit is at each look, not each run's end.

use std::collections::BTreeMap;

use super::{Broken, Failed, Spell};
use crate::holders::a_run;

/// How long a failed unit a timer starts may read failed, with no later
/// failure, before it's told: past the ten minutes between two of
/// merge-asks' runs, with a look's five beside them.
pub const MENDS: i64 = 15 * 60;

/// Each failed unit of `failed` but a run its starter reads the end of,
/// as something broken at `now`, minding the `spells` under way: a unit
/// a timer starts is held until it has failed again since its spell
/// began, by the later time systemd says of it, or for `MENDS`.
pub fn broken(
    failed: &[Failed],
    spells: &BTreeMap<String, Spell>,
    now: i64,
    clock: &impl Fn(i64) -> String,
) -> Vec<Broken> {
    failed
        .iter()
        .filter(|f| !a_run(&f.unit))
        .map(|f| {
            let key = format!("failed:{}", f.unit);
            let began = spells.get(&key).map(|spell| spell.since);
            let (hold, what) = said(f, began, clock);
            Broken {
                key,
                unit: f.unit.clone(),
                since: f.since.unwrap_or(now),
                hold,
                what,
                reason: None,
            }
        })
        .collect()
}

/// How long `f` is held before it's told, and what is told of it, given
/// when its spell `began`, when one is under way.
fn said(f: &Failed, began: Option<i64>, clock: &impl Fn(i64) -> String) -> (i64, String) {
    let Some(timer) = &f.timer else {
        return (0, format!("{} has failed and stays down", f.unit));
    };
    match (f.since, began) {
        (Some(last), Some(began)) if last > began => (
            0,
            format!(
                "{} keeps failing as {timer} starts it, the last time at {}",
                f.unit,
                clock(last)
            ),
        ),
        _ => (
            MENDS,
            format!(
                "{} has failed and no start of {timer}'s has mended it in {} minutes",
                f.unit,
                MENDS / 60
            ),
        ),
    }
}

#[cfg(test)]
mod tests;
