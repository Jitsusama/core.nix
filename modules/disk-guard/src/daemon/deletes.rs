//! How the guard spaces Nix's deletes of the store's garbage: how a pass
//! meets the rest after the last, what its deletes took, and how the rest
//! is judged and told after it, as [`crate::band::DeleteRest`] keeps it.

use super::passes::WARNING_LEVEL;
use super::{Guard, Why};
use crate::band::{Band, DELETE_PAYS, PassDeletes};
use crate::clock::Tick;
use crate::collected::{Collected, Deletes};
use crate::garbage::Batch;
use crate::pass::End;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// How a pass spaces its Nix deletes on a watched filesystem.
pub(super) struct Spacing {
    /// Where the filesystem is mounted.
    pub path: PathBuf,
    /// Its band as the guard last measured it, which a pass on the store's
    /// disk judges its deletes' rest by.
    pub band: Band,
    /// Whether its deletes are spaced: one a pass, none while they rest
    /// or another process writes Nix's database.
    pub spaced: bool,
    /// Whether the guard's rest after the last delete still ran as the
    /// pass began, or a healthy store's routine deletes were gathered
    /// then and the pass is of the routine.
    pub resting: bool,
    /// Whether they're spaced only as the deletes before took too little
    /// on a nearly full disk.
    pub little: bool,
}

/// Whether a pass for an account's ask is answered waiting, as an ask whose
/// garbage its deletes' rest kept, and which took none, is however else
/// it ended short of room, stopped or failed included: the asker reads any
/// other end as its garbage taken. Not for a rest only for deletes that
/// took too little nearly full, which the asker goes on past to its own
/// files as this guard's reach does, since those are what the disk needs.
/// The pass goes on past what the rest keeps meanwhile, so a batch of a
/// GiB or more behind it still goes. So is one that gave way, asked in
/// the band `gave_way_in` names, and took none: what it gave way to ends as a rest
/// does, and answered stopped its asker journalled the garbage as taken
/// and went on to dearer files. Short of nearly full only, as a hold
/// keeps an ask waiting: an asker nearly full goes on to its own files.
pub(super) fn ends_waiting(
    end: &End,
    why: Why,
    (deletes, gave_way_in): (Deletes, Option<Band>),
    taken: &[String],
) -> bool {
    let gave_way = gave_way_in.is_some_and(|asked| asked < Band::NearlyFull);
    let waits = deletes.rested && !deletes.little || gave_way;
    why == Why::Collect && waits && taken.is_empty() && !matches!(end, End::Reached)
}

/// Whether a pass for `why` is of the routine, whose Nix deletes a
/// healthy store gathers for an hour after the last, as
/// [`crate::band::HEALTHY_DELETES_GATHER`] says, or wants room now and
/// waits on the rest alone. Of the passes offered Nix's garbage today,
/// upkeep and the garbage's own are the routine, and a reach and an
/// account's ask want room; the rest survey a part and are offered
/// none, and are sorted here so that one which comes to be is sorted on
/// purpose, as a reason added later is.
pub(super) fn gathered(why: Why) -> bool {
    match why {
        Why::Upkeep | Why::Garbage | Why::Producers | Why::Ended => true,
        Why::Reach | Why::Collect | Why::Clear => false,
    }
}

/// Whether a pass that ended `end` left garbage it was offered, the
/// `left` of [`PassDeletes`]: a batch kept for the rest or for another
/// process writing Nix's database, what it judged none of as it gave
/// way, or what it never came to as its length cut it. A pass that
/// reached its target was offered no more than it took.
pub(super) fn left_some(end: &End, deletes: Deletes, gave_way_in: Option<Band>) -> bool {
    deletes.again() || gave_way_in.is_some() || matches!(end, End::Unfinished)
}

impl Guard {
    /// How a pass on the watched filesystem `device`, made `band` for
    /// `why` and starting at `tick`, spaces its Nix deletes, or none for a
    /// filesystem not watched. A pass of the routine rests too while a
    /// healthy store's deletes are gathered, as [`gathered`] has it,
    /// unless the store is near Nix's own `min-free`, under which Nix
    /// collects by itself and holds every build behind it.
    pub(super) fn deletes_on(
        &self,
        tick: &Tick,
        device: u64,
        band: Band,
        why: Why,
    ) -> Option<Spacing> {
        let unpaid = self.delete_rest.unpaid();
        let now = tick.wall + self.stepped.elapsed().as_secs_f64();
        let gathers = gathered(why) && self.delete_rest.gathering(now) && !self.near_min_free();
        let rests = self.delete_rest.resting(now);
        self.watched.get(&device).map(|watched| {
            // Only a disk healthy now gathers. Each step's measure ends
            // a gathering in any other band already, so this is a second
            // guard, for a band that moved with no measure read.
            let resting = rests || (gathers && watched.band == Band::Healthy);
            let forecast = matches!(why, Why::Reach).then_some(band);
            let spacing = |little| crate::band::spaces_deletes(watched.band, forecast, little);
            let spaced = spacing(unpaid);
            Spacing {
                path: watched.path.clone(),
                band: watched.band,
                spaced,
                resting,
                little: spaced && !spacing(false),
            }
        })
    }

    /// Whether a rest only for deletes that took too little, on the
    /// store's disk in `band`, holds a batch the listing sizes at
    /// [`DELETE_PAYS`] or more, which goes whatever that rest, as it would
    /// in any pass. No batch can reach that size unless the whole listing
    /// does, which needs no read of the machine, so a rest over kilobytes
    /// of garbage costs a step no look at every process's roots.
    pub(super) fn pays_through_rest(&self, band: Band, now: f64) -> bool {
        let little = !crate::band::spaces_deletes(band, None, false);
        little
            && self.listing.as_ref().is_some_and(|listing| {
                let sizes = listing.dead.iter().map(|dead| dead.size);
                let pays = |batch: &Batch| !batch.kept && batch.size >= DELETE_PAYS;
                sizes.fold(0, u64::saturating_add) >= DELETE_PAYS
                    && self.batches(listing, now).iter().any(pays)
            })
    }

    /// Keeps what a pass for `why` on the disk `device`, measured in `band`
    /// as it began, had its Nix deletes come to; `gave_way_in` is the band
    /// it was aimed in, where it gave way, which is no band the disk
    /// measured where an account asked in another: the paths the system
    /// refused, and those come alive, which are held out a while from the
    /// pass's end and pay nothing in a batch until a listing. Answers what
    /// an ask is told in place of the pass's `end`
    /// when the asker would misread it, as [`ends_waiting`] has it, leaving
    /// the end itself for the journal and the status: a failure's reason is
    /// said nowhere else. Then rests the deletes as [`crate::band::DeleteRest::after`]
    /// judges what they took, the paths as the listing sizes them. Has the
    /// garbage looked at again once a pass kept some for that rest or for
    /// another writer, as the garbage's own rest allows, whatever kind of
    /// pass it was. The guard says at a warning when a rest for little
    /// begins, since a guard that holds off nearly full owes the person the
    /// reason.
    pub(super) fn after_deletes(
        &mut self,
        tick: &Tick,
        (device, band, why): (u64, Band, Why),
        collected: Collected,
        (end, gave_way_in): (&End, Option<Band>),
    ) -> Option<End> {
        let Collected {
            deletes,
            taken,
            refused,
            revived,
            given_up,
        } = collected;
        let ended = tick.wall + self.stepped.elapsed().as_secs_f64();
        self.refused.extend(refused);
        self.held_alive(revived.into_iter().chain(given_up), ended);
        let kept = (deletes, gave_way_in);
        let answer = ends_waiting(end, why, kept, &taken).then_some(End::Waiting);
        let pass = PassDeletes {
            store: self.store().map(|(_, store)| store),
            device,
            band,
            last: deletes.last,
            listed: self.listed_size(&taken),
            left: left_some(end, deletes, gave_way_in),
            ended,
        };
        if let Some(begun) = self.delete_rest.after(pass) {
            let when = crate::clock::stamp(ended);
            let line = crate::pass::unpaid_line(begun.listed, begun.took, begun.rest, &when);
            say!("{WARNING_LEVEL}{line}");
        }
        self.collect |= deletes.again();
        answer
    }

    /// What the listing sized the `taken` paths at, or none when there are
    /// none. A path it doesn't hold counts as nothing, as no listing sized
    /// it.
    fn listed_size(&self, taken: &[String]) -> Option<u64> {
        if taken.is_empty() {
            return None;
        }
        let taken: BTreeSet<&str> = taken.iter().map(String::as_str).collect();
        let listed = self.listing.as_ref().map_or(0, |listing| {
            listing
                .dead
                .iter()
                .filter(|dead| taken.contains(dead.path.as_str()))
                .map(|dead| dead.size)
                .fold(0, u64::saturating_add)
        });
        Some(listed)
    }
}
