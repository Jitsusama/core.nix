//! Whether this machine runs on its battery, when the hour's test call
//! rests. The call's two Chromiums take about 1.4 cores for two and a
//! half minutes (src/gate.rs), and a call each hour is no work of
//! Joel's own: on a battery it spends what he carries with him. So a run
//! on battery, whatever started it, makes no call, and keeps when it
//! rested for cadence, which else counts the hours with no figures as a
//! fault once there are six (cadence's src/hour/measures/apps.rs).
//!
//! A rest mustn't hide a call broken off the battery, so on a machine
//! that has rested each run keeps, beside its last rest, how long since
//! the last hour the machine was off its battery with a run and no hour
//! ([`next`]): cadence counts that against its six, and the rests
//! between don't start it again.

use crate::gate::HOUR;
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Where the kernel lists what powers the machine, under the root.
const SUPPLIES: &str = "sys/class/power_supply";

/// The file, beside the hour, that says when a run last rested on
/// battery, when a run last read the power and the seconds unrested
/// since the last hour: `{"at": seconds, "read": seconds, "unrested":
/// seconds}`, written whole. cadence reads it by this name, and so does
/// a run, which takes one holding `at` alone, as it was first written,
/// as read at its rest with nothing unrested.
const RESTED: &str = "on-battery.json";

/// The hour's figures beside it, whose `at` says when they were written.
const FIGURES: &str = "hour.json";

/// What a supply's file under `at` says, trimmed, or nothing where it
/// can't be read: a supply need not have every file, as a charger has
/// no `status`.
fn said(at: &Path, file: &str) -> String {
    // A file that can't be read says nothing. Nothing said of a battery
    // never rests the call; nothing said of whether another supply is
    // online is taken as off, since a battery that says it's draining
    // beside it is the word that rests the call.
    fs::read_to_string(at.join(file))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The battery this machine runs on, by the kernel's name for it, with
/// `root` standing for `/`: see [`among`]. Nothing listed, or nothing
/// readable, is no battery, so a machine that can't tell makes its call
/// as before.
fn on_battery(root: &Path) -> Option<String> {
    // A folder that can't be listed names no battery, so the call runs.
    let supplies = fs::read_dir(root.join(SUPPLIES)).ok()?;
    among(supplies.flatten().map(|supply| supply.path()))
}

/// The battery the machine runs on among `supplies`, each the folder
/// the kernel keeps for one: one of the machine's own that says it's
/// discharging, while nothing else that powers the machine says it's
/// online. A battery of something plugged in, as a mouse's, whose scope
/// is `Device`, is no battery of the machine's, and what it says of
/// being online is no charger's word. A charger online beside a battery
/// still draining, as a weak one leaves it, is no rest: the machine is
/// at a desk. A USB port says it's online only while the machine takes
/// power in by it (the kernel's `ucsi_psy_get_online` and
/// `tcpm_psy_get_online`), so a port that powers a phone keeps no rest
/// from the call.
fn among(supplies: impl Iterator<Item = PathBuf>) -> Option<String> {
    let mut draining: Option<String> = None;
    for at in supplies {
        if said(&at, "type") == "Battery" {
            if said(&at, "scope") != "Device" && said(&at, "status") == "Discharging" {
                let name = at.file_name().unwrap_or_default();
                let name = name.to_string_lossy().into_owned();
                // The first by name, whatever order the folder lists
                // them in, so the line reads the same each hour.
                if draining.as_ref().is_none_or(|first| name < *first) {
                    draining = Some(name);
                }
            }
        } else if said(&at, "online").parse::<u8>().is_ok_and(|on| on > 0) {
            return None;
        }
    }
    draining
}

/// Why the hour's call rests, as its line says it of the battery named.
fn why(battery: &str) -> String {
    format!(
        "this machine runs on its battery, {battery}, and a test call each hour isn't worth \
         the charge; it runs again on mains power"
    )
}

/// What a machine that has rested keeps of its rests, each a second
/// since 1970 or a count of seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kept {
    /// When a run last rested on battery.
    at: u64,
    /// When a run last read the power, resting or not.
    read: u64,
    /// How long since the last hour the machine was off its battery
    /// with a run and no hour: see [`next`].
    unrested: u64,
}

/// What `folder` keeps of the rests, or nothing from a machine that
/// never rested or a file torn.
fn kept(folder: &Path) -> Option<Kept> {
    // A file missing is a machine that never rested, and one torn is
    // taken the same: the next rest writes it whole again, and cadence
    // reads a rest torn as none, counting from the last hour.
    let text = fs::read_to_string(folder.join(RESTED)).ok()?;
    let kept: Value = serde_json::from_str(&text).ok()?;
    let at = kept["at"].as_u64()?;
    Some(Kept {
        at,
        read: kept["read"].as_u64().unwrap_or(at),
        unrested: kept["unrested"].as_u64().unwrap_or(0),
    })
}

/// When the hour's figures in `folder` were written, if they were.
fn written(folder: &Path) -> Option<u64> {
    // No hour, or one torn, is none: the count then runs on from what's
    // kept, and a first rest starts it at nothing.
    let text = fs::read_to_string(folder.join(FIGURES)).ok()?;
    serde_json::from_str::<Value>(&text).ok()?["at"].as_u64()
}

/// What a run that reads the power at `now` keeps, `resting` where it
/// found the machine on battery, over what was `kept` and the last
/// `hour` written. A run off the battery adds the time since the run
/// before it to the seconds unrested, and at most the hour between two
/// ticks: a longer gap had no run in it, the machine asleep, off or its
/// timer stopped, and no hour could have come of it. A run that rests
/// adds none, so a night asleep on battery, or a lid opened on it,
/// counts nothing. What was kept before the last hour, that hour ended:
/// the count starts again from it, and an hour dated after `now` is
/// none. A machine that never rested keeps nothing until it does, so
/// one with no battery never writes the file.
fn next(kept: Option<Kept>, hour: Option<u64>, now: u64, resting: bool) -> Option<Kept> {
    let hour = hour.filter(|hour| *hour <= now);
    let counted = kept.filter(|kept| hour.is_none_or(|hour| hour < kept.read));
    let from = counted.map(|kept| kept.read).or(hour);
    let gap = from.map_or(0, |from| now.saturating_sub(from).min(HOUR));
    let before = counted.map_or(0, |kept| kept.unrested);
    Some(Kept {
        at: if resting { now } else { kept?.at },
        read: now,
        unrested: if resting { before } else { before + gap },
    })
}

/// Keeps in `folder` what a run that read the power at `now` found,
/// `resting` where it was on battery, whole or not at all.
fn keep(folder: &Path, now: u64, resting: bool) -> io::Result<()> {
    let Some(kept) = next(kept(folder), written(folder), now, resting) else {
        return Ok(());
    };
    fs::create_dir_all(folder)?;
    // Named for this run, so a run by hand beside the hour's can't take
    // it, and moved in, so cadence never reads a rest half written.
    let part = folder.join(format!("{RESTED}.{}.part", std::process::id()));
    let rest = json!({"at": kept.at, "read": kept.read, "unrested": kept.unrested});
    fs::write(&part, serde_json::to_vec(&rest)?)?;
    fs::rename(&part, folder.join(RESTED))
}

/// Why a run at `now` makes no call, if one of its first two gates
/// stops it, with `root` standing for `/` and its rests kept in
/// `folder`. The battery is read first, and what it found is kept
/// before anything else is asked: a run its timer starts off its minute
/// is skipped, and a machine that slept through the night on battery
/// wakes to just such a run, so a rest read after the tick would never
/// be kept for the hours cadence most needs it for. Only a run off the
/// battery asks `off_the_tick` whether it's the hour's own.
pub fn stops(
    root: &Path,
    folder: &Path,
    now: u64,
    off_the_tick: impl FnOnce() -> Option<String>,
) -> io::Result<Option<String>> {
    let battery = on_battery(root);
    keep(folder, now, battery.is_some())?;
    Ok(match battery {
        Some(battery) => Some(why(&battery)),
        None => off_the_tick(),
    })
}

#[cfg(test)]
#[path = "power_tests.rs"]
mod tests;
