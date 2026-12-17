//! The game consoles eero lists as off the network, folded into those on
//! it and into each other where one console's addresses are split
//! between eero's two lists: what a console docked on a wire, or put
//! away from both, leaves behind.

use std::cmp::Reverse;

use super::{NAME, text};
use crate::model::{Device, Offline, Role};
use crate::time;

/// The consoles `off`, each with whether eero last saw it by a wire, less
/// those that are one of `devices` or of each other.
///
/// One on the network isn't also off it. eero's reader splits one answer
/// in two, so its address can't be in both; but a console docked on a
/// wire joins by the dock's address while eero keeps its Wi-Fi one off,
/// or the other way about, and one put away from both leaves both off.
/// A console has one Wi-Fi radio but may sit in more than one dock, or on
/// an adapter, each with an address of its own. So a console of a name,
/// on or off, takes every wired address off of that name, and one Wi-Fi
/// address besides its own radio: one on Wi-Fi takes none, so two of one
/// name on Wi-Fi are two consoles. A console on takes only a Wi-Fi
/// address last on before it joined, by eero's `first_active`, give or
/// take `OVERLAP`, since one last on later was on beside it and is
/// another console's; so one docked takes the Wi-Fi address it left when
/// it docked, the latest before it joined. `first_active` is when its
/// session began, which a node's restart or a wire's drop moves on, so
/// after one the console takes the latest again. A wired address one on
/// Wi-Fi takes whenever, since its own Wi-Fi may stay joined while it's
/// docked; one on a wire takes it by the same time, as a console isn't on
/// two wires at once, so a second of its name on a wire stays off.
/// A wired address off goes with the console off whose Wi-Fi address was
/// last on latest before it, as a console leaves Wi-Fi as it docks.
/// So the rows are taken last on first, those with no time last, and a
/// console off is said by its address last on latest, with that time,
/// and listed last on first. A row of a console already taken, by its
/// id or the address its id names (`Offline::held_by`), is that console
/// listed again, so it goes: by one on before a console on may take it,
/// and by one off only after, since eero may list an address twice at
/// two times, the later past what a console on takes and the earlier
/// not. Last, one off that a console on has since taken goes too, so
/// every reader of the record says a console once, on or away, as Home
/// does.
pub(super) fn folded(devices: &mut [Device], mut off: Vec<(Offline, bool)>) -> Vec<Offline> {
    off.sort_by_key(|(off, _)| Reverse(off.since));
    let mut docked: Vec<usize> = Vec::new();
    let mut kept: Vec<Off> = Vec::new();
    for (off, wired) in off {
        if devices
            .iter()
            .any(|device| off.held_by(&device.id, &device.macs))
        {
            continue;
        }
        let on = devices
            .iter()
            .enumerate()
            .find(|(at, device)| {
                let on_wifi = !device.radios.is_empty();
                same_console(&device.roles, &device.name, &off)
                    && if wired {
                        on_wifi || joined_after(device, off.since)
                    } else {
                        !on_wifi && !docked.contains(at) && joined_after(device, off.since)
                    }
            })
            .map(|(at, _)| at);
        if let Some(at) = on {
            devices[at].macs.extend(off.macs);
            if !wired {
                docked.push(at);
            }
            continue;
        }
        if kept
            .iter()
            .any(|each| off.held_by(&each.off.id, &each.off.macs))
        {
            continue;
        }
        let twin = if wired {
            docked_by(&mut kept, &off)
        } else {
            kept.iter_mut()
                .find(|each| !each.wifi && same_console(&each.off.roles, &each.off.name, &off))
        };
        match twin {
            Some(each) => each.take(off, wired),
            None => kept.push(Off { off, wifi: !wired }),
        }
    }
    // A dock left alone is set beside the rest, so they're sorted again.
    let mut kept = parted(kept);
    kept.retain(|each| {
        !devices
            .iter()
            .any(|device| each.off.held_by(&device.id, &device.macs))
    });
    kept.sort_by_key(|each| Reverse(each.off.since));
    kept.into_iter().map(|each| each.off).collect()
}

/// The console off among `kept`, taken so far, that the dock's row `off`
/// is of: one of its name off only by docks, or whose Wi-Fi was last on
/// before the dock was, give or take `OVERLAP`. Those taken so far were
/// last on later, so where neither is, the dock stands alone until the
/// next Wi-Fi row of its name, last on before it, joins it. Without a
/// time, it's the first of its name.
fn docked_by<'a>(kept: &'a mut [Off], off: &Offline) -> Option<&'a mut Off> {
    let mut named = kept
        .iter_mut()
        .filter(|each| same_console(&each.off.roles, &each.off.name, off));
    let Some(by) = off.since.map(|since| since.saturating_add(OVERLAP)) else {
        return named.next();
    };
    named.find(|each| !each.wifi || each.off.since.is_some_and(|since| since <= by))
}

/// `kept`, with each dock left alone, last on before any Wi-Fi row of its
/// name was, given to the console off of its name whose Wi-Fi was last
/// on nearest after it: a console takes every dock's address of its name.
fn parted(kept: Vec<Off>) -> Vec<Off> {
    let (mut whole, alone): (Vec<Off>, Vec<Off>) = kept
        .into_iter()
        .partition(|each| each.wifi || each.off.since.is_none());
    for dock in alone {
        let nearest = whole
            .iter_mut()
            .filter(|each| each.wifi && same_console(&each.off.roles, &each.off.name, &dock.off))
            .min_by_key(|each| (each.off.since.is_none(), each.off.since));
        match nearest {
            Some(each) => each.take(dock.off, true),
            None => whole.push(dock),
        }
    }
    whole
}

/// A console off as `folded` gathers it, and whether it holds a Wi-Fi
/// address yet.
struct Off {
    off: Offline,
    wifi: bool,
}

impl Off {
    /// Takes `other`'s addresses as this console's, by a wire where
    /// `wired`. Rows are taken last on first, and a dock left alone is
    /// given to one last on after it, so `other` was last on no later and
    /// this console is still said by its own id, address and time.
    fn take(&mut self, other: Offline, wired: bool) {
        self.wifi |= !wired;
        self.off.macs.extend(other.macs);
    }
}

/// How long a console's address may be heard after it joined by another
/// and still be its own: a Wi-Fi radio eero heard a moment after the
/// console docked.
const OVERLAP: u64 = 600;

/// Whether `device` joined after an address of it was last on at
/// `last`, give or take `OVERLAP`: so where eero gave either no time,
/// or one that won't read as a time.
fn joined_after(device: &Device, last: Option<u64>) -> bool {
    let said = device.detail.get(NAME);
    let joined = said
        .and_then(|said| text(said, "first_active"))
        .and_then(time::parse);
    last.zip(joined)
        .is_none_or(|(last, joined)| last <= joined.saturating_add(OVERLAP))
}

/// Whether a device of `roles` and `name` is the console `off` by them:
/// the same roles, and the same name in any case.
fn same_console(roles: &[Role], name: &str, off: &Offline) -> bool {
    roles == off.roles.as_slice() && name.eq_ignore_ascii_case(&off.name)
}
