//! What the fake machine's systemctl does with the names it is given and
//! says of them, as the real one read and tried, systemd 262's, would:
//! which timers a list was asked of, how it shows units, and what a
//! stop, a start, a freeze or a thaw makes of a name it doesn't know.

use std::path::Path;

use super::Machine;

/// Whether a list of timers asked with `words` after its options was
/// asked of `timer`: whether it is one of the patterns after the word
/// that ends them, each `*` in one standing for any run. A list sent no
/// such word, or no pattern, lists nothing here, where the real one
/// would list every timer running.
pub(super) fn asked_of(words: &[&str], timer: &str) -> bool {
    let patterns = words.iter().skip_while(|word| **word != "--").skip(1);
    patterns
        .into_iter()
        .any(|pattern| match pattern.split_once('*') {
            Some((starts, ends)) => timer.starts_with(starts) && timer.ends_with(ends),
            None => *pattern == timer,
        })
}

/// Each unit as `systemctl show` says it: the keys `asked` names, as
/// `--property=` and a list, in an order other than the one asked,
/// which nothing promises, and none it wasn't asked. A timer the machine says
/// is gone isn't active though a list just named it, and systemd knows
/// no such unit, as it knows none of work that ended; one it says is
/// unloaded systemd knows and says so of, as the real one says `masked`
/// of a masked unit; a unit is frozen as systemd says, whatever its
/// cgroup is. One the machine leaves unshown is left out, which the
/// real one was never seen to do, and one it shows as something is
/// shown so, as the real one shows `deactivating` of work that is
/// stopping, whether it is among the machine's units or not.
pub(super) fn show(here: &Machine, asked: &str, names: &[&str]) -> String {
    let keys: Vec<&str> = asked
        .strip_prefix("--property=")
        .map(|keys| keys.split(',').collect())
        .unwrap_or_default();
    names
        .iter()
        .filter(|name| !here.unshown.contains(name))
        .map(|name| {
            let unit = here.units.iter().find(|unit| unit.id == *name);
            let gone = here.gone.contains(name);
            let unloaded = here.unloaded.iter().find(|(timer, _)| timer == name);
            let timed = here.timers.iter().any(|timer| timer == name) && !gone;
            let is_timer = Path::new(name)
                .extension()
                .is_some_and(|kind| kind == "timer");
            let known = unit.is_some() || (is_timer && !gone);
            let load = match (unloaded, known) {
                (Some((_, state)), _) => state,
                (None, true) => "loaded",
                (None, false) => "not-found",
            };
            let shown_as = here.shown_as.iter().find(|(unit, _)| unit == name);
            let active = match shown_as {
                Some((_, state)) => state,
                None if unit.is_some() || (timed && unloaded.is_none()) => "active",
                None => "inactive",
            };
            let freezer = if unit.is_some_and(|unit| unit.says_frozen) {
                "frozen"
            } else {
                "running"
            };
            [
                ("Slice", unit.map_or("", |unit| unit.slice)),
                ("LoadState", load),
                ("Id", *name),
                ("ActiveState", active),
                ("FreezerState", freezer),
            ]
            .iter()
            .filter(|(key, _)| keys.contains(key))
            .map(|(key, value)| format!("{key}={value}\n"))
            .collect::<Vec<_>>()
            .concat()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Stops the timers named in `words`, after the word that ends its
/// options, as one job, as systemd does several: one the machine says
/// is gone, as one a switch took away, fails the stop of them all, and
/// none is stopped. A stop that names none fails, as systemctl's does.
pub(super) fn stop(here: &mut Machine, words: &[&str]) -> Result<String, String> {
    let [_, names @ ..] = words else {
        return Err("Too few arguments. (exit status: 1)".to_owned());
    };
    if let Some(name) = names.iter().find(|name| here.gone.contains(name)) {
        return Err(format!(
            "Failed to enqueue jobs: Unit {name} not loaded. (exit status: 5)"
        ));
    }
    here.timers.retain(|timer| !names.contains(&timer.as_str()));
    Ok(String::new())
}

/// Starts the timers `names` as one job, as systemd does several: one
/// the machine says is gone, as one a switch took away, fails the start
/// of them all, and none is started. One the machine says is unloaded,
/// as one masked since, fails it so too, which the one transaction
/// systemctl 262 was read to make of several would, though that wasn't
/// tried on the real one; where both are named it is the gone one that
/// is said.
pub(super) fn start(here: &mut Machine, names: &[&str]) -> Result<String, String> {
    if let Some(name) = names.iter().find(|name| here.gone.contains(name)) {
        return Err(format!(
            "Failed to enqueue jobs: Unit {name} not found. (exit status: 5)"
        ));
    }
    let unloaded = |name: &&str| here.unloaded.iter().find(|(timer, _)| timer == name);
    if let Some((name, state)) = names.iter().find_map(unloaded) {
        return Err(format!(
            "Failed to enqueue jobs: Unit {name} is {state}. (exit status: 1)"
        ));
    }
    for name in names {
        if !here.timers.iter().any(|timer| timer == name) {
            here.timers.push((*name).to_owned());
        }
    }
    Ok(String::new())
}

/// Freezes or thaws the units `names` one by one, `verb` as systemd
/// says it, going on past each it can't and saying it by name, as
/// systemctl does: a unit that no longer runs, as a scope that ended,
/// and one the machine says is stuck. The call fails where any did.
pub(super) fn settle(here: &mut Machine, verb: &str, names: &[&str]) -> Result<String, String> {
    let mut said = Vec::new();
    for name in names {
        if here.stuck.contains(name) {
            said.push(format!(
                "Failed to {verb} unit {name}: Device or resource busy"
            ));
        } else if let Some(unit) = here.unit(name) {
            unit.frozen = verb == "freeze";
            unit.says_frozen = unit.frozen;
        } else {
            said.push(format!(
                "Failed to add reference to unit {name}: Unit {name} not found."
            ));
        }
    }
    if said.is_empty() {
        Ok(String::new())
    } else {
        Err(format!("{} (exit status: 1)", said.join("\n")))
    }
}
