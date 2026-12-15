//! A switch whose pages stay silent at home, as its reader says, and what
//! net says of it (AGENTS.md, The Switch's Reader): how long, and what
//! mends it, or where eero lists it instead when it's taken another address.

use std::net::Ipv4Addr;

use terminal_kit::time::span;

use super::{NAME, Report};
use crate::model::{Concern, ConcernKind, Device, SourceState};

/// How long the switch's pages may stay silent at home before net names
/// it as worth a look: past a round's hiccup and a restart, and well short
/// of the days a silence went unseen while only the foot of the page said
/// it, from 9 to 15 Dec.
pub const SILENT_FOR: u64 = 60 * 60;

/// How the reader's reason says the switch's pages didn't answer, as
/// against a box at its address that isn't the switch, or a password held
/// back from one: only that silence is one hands at the switch mend.
pub const NO_ANSWER: &str = "didn't answer";

/// How old by the wall clock a report may be and still say the switch is
/// silent now: a few rounds and their retries. One left in /run from a lid
/// shut away is older wherever the lid opens, so a round at home before
/// the reader's first can't say a silence begun away as the switch's.
const FRESH: u64 = 5 * 60;

/// Whether the reader's `report` says the switch's pages didn't answer.
pub fn quiet(report: &Report) -> bool {
    report.state == SourceState::Unreachable
        && (report.reason.as_deref()).is_some_and(|reason| reason.contains(NO_ANSWER))
}

/// Where eero lists the hardware address the reader keeps for the switch,
/// among `devices`, at another address than the one it reads: it was given
/// another, and only the reader's address set anew reaches it. A reader
/// older than `hardware` and `address`, a box eero lists at the reader's
/// address too, or one it lists at no IPv4 address, says nothing of it.
/// Any box may take a lease by that hardware address, so the words say so,
/// and the reader is set there only once the box is seen to be the switch.
fn moved(report: &Report, devices: &[Device]) -> Option<String> {
    let (kept, address) = (report.hardware.as_deref()?, report.address.as_deref()?);
    let listed = devices
        .iter()
        .find(|device| device.macs.iter().any(|mac| mac.eq_ignore_ascii_case(kept)))?;
    let there = (listed.addresses.iter()).find(|at| at.parse::<Ipv4Addr>().is_ok())?;
    (!listed.addresses.iter().any(|at| at == address)).then(|| {
        format!(
            "eero lists its hardware address at {there}, not at {address}, the one its reader \
             is set to read, though any box may claim it"
        )
    })
}

/// What net says of the switch where its reader's `report`, one net's
/// daemon took and written within `FRESH` of `now`, says its pages haven't
/// answered for `SILENT_FOR` or more, `home` with the modem answering:
/// away, every switch at home is silent and nothing is wrong. No report,
/// or one net couldn't read or that stopped being written, says nothing
/// here, nor a stranger at its address or a password held back, since no
/// hands at the switch mend those; the source's reason says each. The
/// cure is said with it, since it's one only hands at the switch can give:
/// its pages may stop while it goes on switching, as from 9 Dec. Where eero
/// lists it at another address (`moved`), that's said instead, since its
/// reader's address set anew mends it, not its plug.
pub fn unanswered(
    report: Option<&Report>,
    home: bool,
    devices: &[Device],
    now: u64,
) -> Option<Concern> {
    let report = report.filter(|report| {
        home && quiet(report) && report.read_at <= now && now - report.read_at <= FRESH
    })?;
    let silent = now.saturating_sub(report.since?);
    let cure = moved(report, devices).unwrap_or_else(|| {
        "its pages can stop while it still switches, and turning it off and on at its plug \
         mends that"
            .to_owned()
    });
    (silent >= SILENT_FOR).then(|| Concern {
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
