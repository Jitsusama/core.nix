//! What a made machine's node owes the machine that made it of the
//! carries it made to a worker beside it, past the day it tells
//! every link of ([`owed_home`]): which it reads as heard, and
//! those it lays apart for the end that tells that machine.
//!
//! The node of a machine nothing made owes none, reads no record a
//! second time and lays nothing. A made machine's reads its record
//! of carries whole once more a look, and for each carry owed, the
//! newest so many, the handover its session left by, and once a
//! look its own timings, for what each carry took (`timed.rs`).

use std::collections::HashSet;

use serde_json::Value;

use super::super::Shared;
use super::timed;
use crate::carry::kept::owed_home::{self, Beside};
use crate::carry::{kept, ordered};
use crate::share::exchange::Places;
use crate::store::Store;
use crate::timings::Carry;

/// How the log's line opens, said once until they read, where what
/// is owed the machine that made this one can't be worked out.
const UNOWED: &str = "the carries owed the machine that made this one can't be";

impl<S: Store> Shared<S> {
    /// This node's own carries shown at `since`, each as it tells
    /// its links of it ([`kept::told`]) with when it was ordered,
    /// newest first, and with what it took where this machine was
    /// made by another and its timings say ([`timed::timed`]).
    /// Before it answers it lays apart those it owes the machine
    /// that made it ([`Self::lay_owed_home`]), which are none of
    /// these.
    pub(in crate::node) fn own_carries_told(
        &self,
        since: jiff::Timestamp,
    ) -> Vec<(jiff::Timestamp, Value)> {
        let here = self.carries_here(since);
        let took = self.carries_timed(since);
        if let Some(shares) = self.shares.as_deref() {
            self.lay_owed_home(shares, (&here, &took), since);
        }
        here.iter()
            .map(|carry| (carry.at, self.told_as_seen(carry, &took)))
            .collect()
    }

    /// `carry` as this node tells of it: with whether its session
    /// refused, saying why, whether it left, by its handover, and
    /// what it took, where a line of `took` is its own.
    fn told_as_seen(&self, carry: &kept::Kept, took: &[Carry]) -> Value {
        let seen = self.handed(carry);
        let mut told = kept::told(carry, seen.refused.as_deref(), seen.left);
        if let (Some(took), Some(told)) = (timed::timed(took, carry), told.as_object_mut()) {
            told.insert(timed::TIMED.to_owned(), took);
        }
        told
    }

    /// Lays, for the end that tells the machine that made this one,
    /// the carries this node owes it at `since` ([`Beside::owed`]):
    /// of those it made to a worker beside it that are none of
    /// `shown`, which every link is told, the newest
    /// [`owed_home::MOST_OWED`], and of them each whose session
    /// left and refused nothing, as the node of that machine gives
    /// by no other. First it keeps which that machine heard
    /// ([`Self::heard_home`]). A machine that keeps no record of
    /// one that made it owes nothing. Where the record of which
    /// made it, the carries or what was laid can't be read, or what
    /// is owed can't be laid, the log says so once and what was
    /// laid stands. Each is told as one shown is, by the same lines
    /// of `took`, so one that left its day between two looks is the
    /// same line in both.
    fn lay_owed_home(
        &self,
        shares: &Places,
        (shown, took): (&[kept::Kept], &[Carry]),
        since: jiff::Timestamp,
    ) {
        let unread = |error: &std::io::Error| {
            let line = format!("{UNOWED} told it at this look: {error}");
            if self.unreadable.first_of(UNOWED, &line) {
                said!("{line}");
            }
        };
        let maker = match shares.maker() {
            Ok(Some(maker)) => maker,
            Ok(None) => return,
            Err(error) => return unread(&error),
        };
        let beside = match owed_home::beside(&self.carries, (&self.machine, &maker)) {
            Ok(beside) => self.heard_home(shares, &maker, beside),
            Err(error) => return unread(&error),
        };
        let shown: HashSet<&str> = shown.iter().map(|carry| carry.id.as_str()).collect();
        let owed = |one: &&Beside| !shown.contains(one.carry.id.as_str()) && one.owed(since);
        let owed = beside.iter().filter(owed).take(owed_home::MOST_OWED);
        let owed = owed.map(|one| self.told_as_seen(&one.carry, took));
        let owed: Vec<Value> = owed.collect();
        let left: Vec<Value> = owed.into_iter().filter(owed_home::left).collect();
        match owed_home::keep_owed(&shares.state, &left) {
            Ok(()) => self.unreadable.read_again(UNOWED),
            Err(error) => unread(&error),
        }
    }

    /// `beside`, each carry among them that `maker`, the machine that
    /// made this one, heard of since the look before kept as heard
    /// now: a line of the node's own beside the carry's
    /// ([`owed_home::heard_home`]). It heard of one that this
    /// machine's end told it as left, over the link with it that
    /// the store marks as let in last, once that link is marked as
    /// standing [`owed_home::HEARD_AFTER`] past the telling
    /// ([`owed_home::stood_past`]). What that end kept of its
    /// tellings is read only while a carry stands unheard. A line
    /// that can't be kept is said once, and its carry reads unheard
    /// at the next look.
    fn heard_home(&self, shares: &Places, maker: &str, mut beside: Vec<Beside>) -> Vec<Beside> {
        let unheard = |one: &&mut Beside| one.heard.is_none();
        if !beside.iter().any(|one| one.heard.is_none()) {
            return beside;
        }
        let Some(link) = self.store.admitted_at(maker) else {
            return beside;
        };
        let told = owed_home::told_over(&shares.state, link).unwrap_or_default();
        let until = self.store.linked_until(maker);
        let now = jiff::Timestamp::now();
        for one in beside.iter_mut().filter(unheard) {
            let stood = |told: &i64| owed_home::stood_past(*told, until);
            if !told.get(&one.carry.id).is_some_and(stood) {
                continue;
            }
            let heard = owed_home::heard_home(&one.carry.id, now);
            if let Err(error) = ordered::keep(&self.carries, &heard) {
                let id = one.carry.id.escape_debug();
                let unkept = format!(
                    "that {maker} heard of the carry {id} couldn't be kept, so it is told \
                     of it still: {error}"
                );
                if self.unreadable.first(&unkept) {
                    said!("{unkept}");
                }
                continue;
            }
            one.heard = Some(now);
        }
        beside
    }
}
