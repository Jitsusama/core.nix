//! Which units of a source this machine's own receptor reads, so its
//! maker is asked of the rest alone.
//!
//! A receptor that stands as reading or quiet says its rounds are
//! made, not that they read each unit cells here sense: a reader
//! reads the hosts its sign-in reaches and refuses every unit of any
//! other on a line of its own journal, which no node hears, and a
//! round that read some is a round made. A node that asked its maker
//! of none of such a source left the units its reader refused told
//! by nobody (IFMKPP's finding b6260067, 16 December 2026).
//!
//! So what is read here is judged a unit, by what the tray holds
//! ([`Tray::said_here`]): a unit cells here sense is read here where
//! a line said on this machine told it, or a unit beneath it, no
//! longer before the receptor last said it read than three of its
//! rounds, as late as a receptor itself may be before it reads as
//! failing. Any other is asked of the maker as though no receptor
//! stood: one its reader refused or never told; one it told once and
//! tells no more, as where its sign-in lost a host; and every one as
//! the node starts, until a round here tells it. A unit wider than
//! what its reader reads whole is read here by the first line
//! beneath it, whatever else beneath it the reader refuses: a
//! repository's changes are one sign-in's to read or to refuse, and a
//! sense wider than that is no reader's to read.

use std::collections::BTreeMap;

use super::super::sensed::Tray;
use super::ToMaker;
use crate::receptor::{LATE_AFTER_ROUNDS, Record, State};
use crate::sense::Unit;

/// How far back a line said here still tells that the receptor
/// standing as `record` reads its unit, in milliseconds since the
/// epoch: three of its rounds before it last said it read. None where
/// it stands as neither reading nor quiet, so reads nothing.
fn read_since(record: &Record) -> Option<i64> {
    if !matches!(record.state, State::Reading | State::Quiet) {
        return None;
    }
    let late = i64::from(record.every) * i64::from(LATE_AFTER_ROUNDS) * 1000;
    Some(record.read_at.as_millisecond().saturating_sub(late))
}

/// Whether one of `read` is `unit` or a unit beneath it.
fn reads(read: &[Unit], unit: &str) -> bool {
    Unit::parse(unit).is_ok_and(|unit| read.iter().any(|told| unit.holds(told)))
}

/// Leaves in `asked`, what the maker would be asked of by source,
/// only the units no receptor here reads: every unit of a source
/// none of `standing` reads, and of one that some does, each that
/// `tray` holds no line said here of, or beneath, since
/// [`read_since`].
pub(super) fn left_to_maker(
    asked: &mut BTreeMap<String, ToMaker>,
    standing: &[Record],
    tray: &Tray,
) {
    for record in standing {
        let source = record.source.name();
        let (Some(to), Some(since)) = (asked.get_mut(source), read_since(record)) else {
            continue;
        };
        let read = tray.said_here(source, since);
        to.units.retain(|unit| !reads(&read, unit));
        to.fences.retain(|unit, _| !reads(&read, unit));
    }
    asked.retain(|_, to| !to.units.is_empty());
}
