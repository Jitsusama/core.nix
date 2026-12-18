//! Which units held were read on this machine, and when: a line a
//! receptor here said, the node's own account's or the lanes', or one
//! the node says of itself, marks its unit as read here as it is
//! taken ([`Tray::found_by`]). A line the machine that made this one
//! told, asked of it over the link, marks nothing: it was read there,
//! and is told only as far as the fence it was asked for
//! ([`super::fenced`]).
//!
//! So a node that asks its maker of what its own receptor doesn't
//! read can tell the two apart a unit, where a receptor's record says
//! only that its rounds are made ([`crate::node::maker_reads`]). The
//! mark is kept in memory alone and never rests: a node that starts
//! again knows no unit as read here until a line said here tells it,
//! and asks its maker of each meanwhile.
//!
//! A lane's word is no word that wakes a parked cell, so a unit whose
//! last move a lane alone said, and that a parked cell senses, is told
//! apart as well ([`Tray::lanes_alone_for`]): its maker is asked of it
//! though a line said here told it, and the maker's word of the same
//! wakes the cell.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::found::{Found, Sayer};
use super::{Tray, fenced};
use crate::declared::Kind;
use crate::sense::Unit;

impl Tray {
    /// Takes `lines` as [`Self::found`] does, what the machine that
    /// made this one read of `source` and told of it over the link:
    /// the node's own word, which may wake a parked cell, and no
    /// reading made here, so no unit is marked as read here by it.
    /// Each line is told no cell held stricter than the fence `asked`
    /// says its unit, or one above it, was asked for, those that
    /// machine said are shut left out of it ([`fenced`]).
    ///
    /// # Errors
    ///
    /// As [`Self::found_by`]'s.
    pub(in crate::node) fn told_by_maker(
        &self,
        source: &str,
        lines: &[Value],
        now: i64,
        asked: &BTreeMap<String, Kind>,
    ) -> Result<Found, String> {
        let answered = fenced::answered(asked);
        self.found_by(source, lines, now, Sayer::Maker(&answered))
    }

    /// Each unit of `source` held that a reading made on this machine
    /// said at `since` or after it, in milliseconds since the epoch,
    /// lowest first.
    pub(in crate::node) fn said_here(&self, source: &str, since: i64) -> Vec<Unit> {
        let held = self.lock();
        let read = held.units.iter().filter(|(unit, kept)| {
            unit.source() == source && kept.here.is_some_and(|here| here >= since)
        });
        read.map(|(unit, _)| unit.clone()).collect()
    }

    /// Each unit of `source` held whose last move a lane alone said
    /// ([`Sayer::Lanes`]) and that a sense of a cell of one of
    /// `sessions` takes, lowest first: a move that wakes those cells
    /// only once the node's own word or its maker's says the same.
    pub(in crate::node) fn lanes_alone_for(
        &self,
        source: &str,
        sessions: &BTreeSet<String>,
    ) -> Vec<Unit> {
        let held = self.lock();
        let theirs = |unit: &Unit| {
            (held.records.iter())
                .any(|((session, _), record)| sessions.contains(session) && record.senses(unit))
        };
        let waiting = held
            .units
            .iter()
            .filter(|(unit, kept)| unit.source() == source && kept.lanes_alone && theirs(unit));
        waiting.map(|(unit, _)| unit.clone()).collect()
    }
}
