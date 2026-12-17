//! How long a stub told of a session stands once its machine is out
//! of reach ([`STANDS`]), and what a worker tells its maker nothing
//! of for as long ([`Unsaid`]).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tokio::time::Instant;

/// How long a link with a machine out of reach has to come back for
/// the stubs told of its sessions to stand through it: as long as
/// each session then has to say its presence.
pub(super) const LINKS_WITHIN: Duration = super::super::PRESENTS_WITHIN;

/// How long a stub told of a session stands once its machine is out
/// of reach: [`LINKS_WITHIN`] for a link with the machine to come
/// back, the [`super::super::PRESENTS_WITHIN`] a home node then holds each
/// session that link's `Have` leaves unnamed, and two looks, since
/// that node lets go at the look after of one that hasn't said its
/// presence again: a look comes a second after the last ended, so a
/// longer one lets go that much later. A stub of a session whose
/// machine is back in time, by a link that then stands, ends with
/// the record and never before it, and one that says its presence
/// again stands wherever its stub was told, as it does at home. One
/// back later, or back in time by a link that drops and is made
/// again past it, has its sessions held at home from the later
/// link's Have: they end where their stubs were told, and begin
/// again as each says its presence. It is counted from the mark alone, which
/// stays however often the link drops and returns: no end told a
/// stub hears of a link's return, so no stub stands past this though
/// its machine links again and again and never says its sessions.
/// A session whose node never answers, or whose link never returns,
/// reads as living this long where its stub was told, and what is
/// sent to it there waits that much longer for its refusal.
pub(in crate::link) const STANDS: Duration = LINKS_WITHIN
    .saturating_add(super::super::PRESENTS_WITHIN)
    .saturating_add(super::super::LOOK_EVERY.saturating_mul(2));

/// When a stub told of a session out of reach since `since` stops
/// standing, both in milliseconds since the epoch: [`STANDS`] after.
pub(super) fn lapses_at(since: i64) -> i64 {
    since.saturating_add(i64::try_from(STANDS.as_millis()).unwrap_or(i64::MAX))
}

/// The machines a worker's maker said its own links reach, and says
/// so no longer, each with when it stopped: of those the worker
/// tells its maker nothing for [`STANDS`] ([`super::beside`]).
///
/// A maker says a machine back while the worker says it links that
/// machine and the maker's own links reach it, and stops as the
/// worker's link with it drops. Where the machine's node went, the
/// maker's link with it dropped too, and the maker holds each of
/// its sessions itself, out of reach, for as long as a stub of one
/// stands. A worker whose link with that machine came back first
/// told its maker those sessions, each refused there as one the
/// maker holds: with one machine gone, 29 workers told home 64
/// sessions each, and home refused 1,757 in four seconds. So what
/// the maker stopped saying back is left untold for as long as the
/// maker may hold it, and is told then as any machine the maker's
/// links don't reach. One the maker says back again meanwhile was
/// never told of at all.
///
/// What that costs: a maker whose links truly reach a machine no
/// longer, the worker's link with it standing, lists that machine's
/// sessions by the worker's word that much later, and holds them
/// by its own until then. A machine the maker never said back is
/// told of at once, as ever. It is kept with the link, so a link
/// made again holds none.
#[derive(Debug, Default)]
pub struct Unsaid(BTreeMap<String, Instant>);

impl Unsaid {
    /// Keeps that the maker, which `said` its links reach some
    /// machines, now `says` they reach these: each it names no
    /// longer is held from now, and each it names is held no more.
    /// An end that tells no maker, `tells` false, keeps none.
    pub fn keep(&mut self, tells: bool, said: &BTreeSet<String>, says: &BTreeSet<String>) {
        self.0.retain(|machine, _| !says.contains(machine));
        if tells {
            let now = Instant::now();
            let left = said.difference(says).cloned();
            self.0.extend(left.map(|machine| (machine, now)));
        }
    }

    /// The machines the maker is told nothing of: `theirs`, those it
    /// says its own links reach, and each held.
    pub fn with(&self, theirs: &BTreeSet<String>) -> BTreeSet<String> {
        (theirs.iter().chain(self.0.keys())).cloned().collect()
    }

    /// Lets go each machine held for [`STANDS`], and answers whether
    /// any went, its sessions told now: nothing moves in presence
    /// then, so a look asks.
    pub fn due(&mut self) -> bool {
        let (held, now) = (self.0.len(), Instant::now());
        self.0
            .retain(|_, since| now.duration_since(*since) < STANDS);
        self.0.len() < held
    }
}
