//! Why a line reached nobody at an address, as the presences and the
//! far ends that have it say, or that this node can't know.

mod ahead;
mod asked;

use std::collections::{BTreeSet, HashSet};

use serde_json::Value;

use super::{ENDED_SINCE, NAME_MOST};
use crate::link;
use crate::link::usable::UNREACHED_STILL_COUNTS;
use crate::store::{FarEnds, Presence};

/// The machines in reach that the sessions of `presences` are on.
pub(super) fn in_reach<'a>(presences: impl IntoIterator<Item = &'a Presence>) -> BTreeSet<&'a str> {
    (presences.into_iter())
        .filter(|one| one.unreachable_since.is_none())
        .filter_map(|one| one.elsewhere.as_deref())
        .collect()
}

/// Whether `presence` answers to `address`, as a link reads it: one
/// of the addresses it lists, or its session's own id.
fn answers(presence: &Presence, address: &str) -> bool {
    let listed = presence.body.get("addresses").and_then(Value::as_array);
    (listed.into_iter().flatten())
        .filter_map(Value::as_str)
        .chain([presence.session.as_str()])
        .any(|one| one.eq_ignore_ascii_case(address))
}

/// The machines the sessions of `presences` that answer to `address`
/// are on, where they are on another than this one.
pub(super) fn machines_of<'a>(
    address: &'a str,
    presences: &'a [Presence],
) -> impl Iterator<Item = &'a str> {
    (presences.iter())
        .filter(move |one| answers(one, address))
        .filter_map(|one| one.elsewhere.as_deref())
}

/// How a telling names `machine`, the one a session is on: by its
/// name where that is a plain one, a `.` allowed, and no longer than
/// a telling quotes, and otherwise as its session's machine alone,
/// since the name is as a presence file wrote it.
fn on_machine(machine: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    if !machine.is_empty() && machine.len() <= NAME_MOST && machine.bytes().all(plain) {
        format!("its session's machine, {machine},")
    } else {
        "its session's machine".to_owned()
    }
}

/// Each name, upper case, that a session standing here answers to,
/// as a link reads one ([`link::stands`]): the addresses its
/// presence lists, and its own id.
pub(super) fn standing_here(presences: &[Presence]) -> HashSet<String> {
    let here = (presences.iter()).filter(|one| one.elsewhere.is_none() && link::stands(one));
    here.flat_map(|one| {
        let listed = one.body.get("addresses").and_then(Value::as_array);
        (listed.into_iter().flatten())
            .filter_map(Value::as_str)
            .chain([one.session.as_str()])
            .map(str::to_ascii_uppercase)
    })
    .collect()
}

/// Why a line for `address`, upper case, reached nobody, as
/// `presences`, the names of those `standing` here among them and
/// the `far` ends that have it say; none where it reached somebody,
/// or where this node, which runs the links with the machines of
/// `own` and no other, can't know. Where a session here `stood` for
/// the address at a look since the line came, and none does now, it
/// may have read the line ([`ENDED_SINCE`]); where no look can say
/// whether one stood, a session known here may have.
///
/// It reached somebody where a session standing here answers to the
/// address, as a link reads one ([`link::stands`]), so one parked for
/// its holder to start again does, or where the far end of a link to
/// a machine its session is on holds the line already, as one that
/// came from there does, in reach or not.
///
/// Nor can the node say which it is where a session here stood for
/// the address, or may have, and one known by it is on a machine in
/// reach: the one here may have read the line, and a link may yet
/// send it to the other.
///
/// The node can't know where the line is bound past its store over a
/// link it doesn't run: to its session's machine, in reach by such a
/// link; or, where no session here ever went by the address, to any
/// machine such a link reaches, since a link not a worker's sends on
/// a line for an address it finds named nowhere. Such a link reaches
/// one where a machine is in reach that is none of `own`, or where
/// one stood `apart` from the node since the line was sent.
pub(super) fn why(
    address: &str,
    presences: &[Presence],
    standing: &HashSet<String>,
    far: &FarEnds,
    own: &BTreeSet<String>,
    apart: bool,
    stood: Option<bool>,
) -> Option<String> {
    if standing.contains(address) {
        return None;
    }
    let known: Vec<&Presence> = (presences.iter())
        .filter(|one| answers(one, address))
        .collect();
    let mut on = known.iter().filter_map(|one| one.elsewhere.as_deref());
    if on.any(|one| far.iter().any(|(has, _)| has == one)) {
        return None;
    }
    let ours = |machines: &BTreeSet<&str>| machines.iter().all(|one| own.contains(*one));
    let there = in_reach(known.iter().copied());
    let was_here = known.iter().any(|one| one.elsewhere.is_none());
    if let Some(machine) = there.first() {
        return (ours(&there) && !stood.unwrap_or(was_here)).then(|| {
            let machine = on_machine(machine);
            format!("{machine} is in reach and no link has sent it there")
        });
    }
    if !was_here && (apart || !ours(&in_reach(presences))) {
        return None;
    }
    match stood {
        Some(true) => return Some(ENDED_SINCE.to_owned()),
        None if was_here => return None,
        _ => {}
    }
    let away = (known.iter())
        .filter_map(|one| one.elsewhere.as_deref())
        .min();
    Some(match away {
        Some(machine) => format!("{} is out of reach", on_machine(machine)),
        None if known.is_empty() => "no session is known by that address".to_owned(),
        None => "the session known by that address here has ended".to_owned(),
    })
}

/// Whether a line for `address`, sent at `sent`, went past this
/// store over a link its node doesn't run: it is kept as said on a
/// worker machine ([`link::said_on`]) that last said it links
/// `linked` itself, and a session known by the address is on one of
/// them, in reach of this node or out of it for less than
/// [`UNREACHED_STILL_COUNTS`] as the line was sent. That worker's
/// link sends it what its sessions can use, and nothing here notes
/// what it sent. A worker that says it links none, as one too old
/// to say, is judged as any machine's line is; so is a line due
/// after the worker said it links that machine no longer, once its
/// record says so, which is as it next says more of itself, as each
/// keep does ([`link`]'s end writes a record gaining a link as it
/// hears it, and one losing a link then).
pub(super) fn past_its_worker(
    linked: &[String],
    address: &str,
    presences: &[Presence],
    sent: i64,
) -> bool {
    (presences.iter()).any(|one| {
        let since = one.unreachable_since.unwrap_or(sent);
        (one.elsewhere.as_ref()).is_some_and(|on| linked.contains(on))
            && sent.saturating_sub(since) < UNREACHED_STILL_COUNTS
            && answers(one, address)
    })
}

/// Whether a line told of for each reason of `whys` may have been
/// read by a session that has ended since.
pub(super) fn maybe_read(whys: &[String]) -> bool {
    whys.iter().any(|why| why == ENDED_SINCE)
}
