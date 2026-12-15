//! A switch whose pages stay silent at home, and what net says of it
//! (AGENTS.md, The Switch's Reader): how long, and what mends it, or where
//! eero lists it instead when it's taken another address.

use terminal_kit::time::span;

use super::{NAME, Report};
use crate::model::{Concern, ConcernKind, Device, Source, SourceState};
use crate::sources::modem;

/// How long the switch's pages may stay silent at home before net names
/// it as worth a look: past a round's hiccup and a restart, and well short
/// of the days a silence went unseen while only the foot of the page said
/// it, from 9 to 15 Dec.
pub const SILENT_FOR: u64 = 60 * 60;

/// How a silent switch's reason begins where eero lists the box its reader
/// keeps as the switch at another address than the one it reads.
const MOVED: &str = "eero lists it at ";

/// Why the switch doesn't answer where eero lists the hardware address its
/// reader keeps for it, among `devices`, at another address than the one
/// the reader reads: it was given another, and only the reader's address
/// set anew reaches it. No report, a switch answering or signed out, a
/// reader older than `hardware` and `address`, or a box eero lists at the
/// reader's address too, says nothing of it.
pub fn moved(report: Option<&Report>, devices: &[Device]) -> Option<String> {
    let report = report.filter(|report| report.state == SourceState::Unreachable)?;
    let (kept, address) = (report.hardware.as_deref()?, report.address.as_deref()?);
    let listed = devices
        .iter()
        .find(|device| device.macs.iter().any(|mac| mac.eq_ignore_ascii_case(kept)))?;
    let there = listed.addresses.first()?;
    (!listed.addresses.iter().any(|at| at == address))
        .then(|| format!("{MOVED}{there}, not at {address}, the one its reader is set to read"))
}

/// What net says of the switch where its pages haven't answered for
/// `SILENT_FOR` or more, at `now`, with the modem answering beside it, so
/// at home: away, every switch at home is silent and nothing is wrong. A
/// switch signed out wants its password, not hands, so it's said only
/// unreachable. The cure is said with it, since it's one only hands at the
/// switch can give: its pages may stop while it goes on switching, as from
/// 9 Dec, and its eero port read at full speed all the while. Where eero
/// lists it at another address (`moved`), that's said instead, since its
/// reader's address set anew mends it, not its plug.
pub fn unanswered(sources: &[Source], now: u64) -> Option<Concern> {
    let named = |name: &str| sources.iter().find(|source| source.name == name);
    let home = named(modem::ID).is_some_and(|modem| modem.state == SourceState::Answering);
    let switch = named(NAME).filter(|switch| switch.state == SourceState::Unreachable)?;
    let silent = now.saturating_sub(switch.since?);
    let cure = switch
        .reason
        .as_deref()
        .filter(|reason| reason.starts_with(MOVED))
        .unwrap_or(
            "its pages can stop while it still switches, and turning it off and on at its plug \
             mends that",
        );
    (home && silent >= SILENT_FOR).then(|| Concern {
        kind: ConcernKind::Unanswered,
        device: NAME.into(),
        on: None,
        other: None,
        says: format!("The switch hasn't answered for {}; {cure}.", span(silent)),
    })
}

#[cfg(test)]
#[path = "switch_silent_tests.rs"]
mod tests;
