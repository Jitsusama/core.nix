//! How short of space a filesystem is, and what each level allows.

use serde::{Deserialize, Serialize};

/// A level of free space, least severe first, so `Ord` compares severity.
/// Each still reads by the word it once had, since machines' configs name
/// bands by those words and old journals and status files carry them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Band {
    Healthy,
    #[serde(alias = "pressure")]
    Filling,
    #[serde(alias = "urgent")]
    NearlyFull,
    #[serde(alias = "critical")]
    CriticallyFull,
}

/// Whether Nix's deletes are spaced on a disk measured at `measured`: one
/// a pass, none while they rest or another process writes Nix's database.
/// Short of nearly full they are, unless the band the guard's own reach
/// aims for, which `forecast` names, is nearly full or past: it is then a
/// forecast of that band, which starts a pass only
/// as long before as a pass takes, which a rest would use up. An ask names
/// no forecast, so no account can end the spacing by naming a band.
/// Nearly full they are spaced too while the store's deletes there take
/// less than [`DELETE_PAYS`], `unpaid` as [`unpaid_after`] keeps it,
/// unless the guard's own forecast is of critically full: on 4 December
/// a laptop's system guard, 95% full, ran 31 passes in two hours, each
/// with a delete reading Nix's whole links folder for 90 to 500 s, 17 of
/// them freeing nothing and one a GiB, as the disk filled about as fast
/// as they freed. Critically full, room
/// comes first whatever the last delete freed.
pub fn spaces_deletes(measured: Band, forecast: Option<Band>, unpaid: bool) -> bool {
    let short = measured < Band::NearlyFull && forecast.is_none_or(|band| band < Band::NearlyFull);
    let unpaid = unpaid
        && measured == Band::NearlyFull
        && forecast.is_none_or(|band| band < Band::CriticallyFull);
    short || unpaid
}

/// What a pass's Nix deletes must take, as the listing sized what they
/// took, for the next on a nearly full disk to go at once: a delete costs
/// a read of every entry in Nix's links folder whatever it frees, and less
/// than this a pass leaves the disk no further from full than a minute of
/// the writers filling it. The listing's sizes judge it, not the room the
/// pass measured, which is net of every writer on the disk and of all else
/// the pass took: a delete holding the line under a busy build measures
/// little, and one beside a GiB of caches measures much.
pub const DELETE_PAYS: u64 = 1 << 30;

/// How many times its own length Nix's deletes rest after the last, short
/// of nearly full, or nearly full while they take too little, so deleting
/// takes at most a fifth of the store's time. Nix ends every delete
/// reading each entry of its links folder, whatever it deleted: on 21
/// November a machine's guard made 97 deletes, one pass's three finishing
/// five to eight minutes apart, and one freeing 408 bytes nine minutes
/// after the one before. Past nearly full the batches go back to back,
/// room coming first.
pub const DELETE_REST: f64 = 4.0;

/// The longest a nearly full disk's deletes rest while they take too
/// little, however long the last ran: one that ran to its half-hour limit
/// would otherwise hold the next off for two hours, on a disk 95% full.
pub const UNPAID_LONGEST_REST: f64 = 1800.0;

/// How long what a healthy store's routine passes are offered is gathered
/// after a pass there in which Nix deleted something and left nothing
/// for the rest, so what comes within the hour goes in one delete and
/// Nix reads its links folder once for it. A pass whose deletes took
/// nothing begins none, most being a delete Nix refused, which read no
/// links; nor does one that left some it was offered, for the rest or
/// a writer of Nix's database, as it gave way or as its length cut it,
/// and such a pass ends a gathering under way, since more than a batch
/// takes a delete each however they are spaced, and an hour between
/// them would only keep the disk fuller. A healthy disk wants no
/// room, and [`DELETE_REST`] alone lets a delete of seconds bring the
/// next within the minute: on 18 December a laptop's guard, its disk
/// healthy all day, made 33 such passes in 24 hours, five of them in one
/// hour and four of those within six minutes, one freeing nothing in 3 s.
/// Only the routine is held so: a pass reaching for room and an
/// account's ask go by the rest alone, and a store disk measured in any
/// other band gathers nothing.
pub const HEALTHY_DELETES_GATHER: f64 = 3600.0;

/// Whether the store's deletes on a nearly full disk rest for little after
/// a pass on the store's disk, the `unpaid` [`spaces_deletes`] takes: from
/// whether they did before, `was`, the band that disk `measured` as the
/// pass began, and what the listing sized the paths its deletes `took`
/// at, when Nix deleted any. Only a delete made nearly full judges
/// it, since one short of nearly full takes kilobytes as a matter of
/// course and a disk would arrive at nearly full already resting; any
/// other band of the store's disk ends it. A pass whose deletes took
/// nothing, failing, refused, put off, or held or come alive whole, says
/// nothing of what the garbage frees, and leaves it as it was.
pub fn unpaid_after(was: bool, measured: Band, took: Option<u64>) -> bool {
    if measured != Band::NearlyFull {
        return false;
    }
    took.map_or(was, |listed| listed < DELETE_PAYS)
}

/// How long Nix's deletes rest after one that ran `took` seconds, while
/// they take too little nearly full as `unpaid` says or otherwise.
pub fn delete_rest(took: f64, unpaid: bool) -> f64 {
    let rest = DELETE_REST * took;
    if unpaid {
        rest.min(UNPAID_LONGEST_REST)
    } else {
        rest
    }
}

/// Whether a pass begins a rest for little, which the guard says once as
/// it does: its deletes did not take too little before, `was`, and do now,
/// `unpaid`. Said after each, the line would come every pass of a rest.
pub fn rest_begins(was: bool, unpaid: bool) -> bool {
    unpaid && !was
}

/// How the store's Nix deletes rest, as the guard keeps it across passes:
/// until when the rest after the last delete runs, whether that
/// rest is for deletes that take too little nearly full, and until when
/// a healthy store's routine deletes are gathered. Kept apart from
/// the guard so whose pass judges it, and when it's said, have tests of
/// their own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeleteRest {
    until: Option<f64>,
    unpaid: bool,
    gathers: Option<f64>,
}

/// What one pass's Nix deletes came to, as [`DeleteRest::after`] judges
/// them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassDeletes {
    /// The filesystem holding the store, if the guard knows it.
    pub store: Option<u64>,
    /// The filesystem the pass ran on, and the band it measured as it
    /// began.
    pub device: u64,
    pub band: Band,
    /// How long the last delete Nix ran took, in seconds, if one ran.
    pub last: Option<f64>,
    /// What the listing sized the paths Nix deleted at, if it deleted any.
    pub listed: Option<u64>,
    /// Whether the pass left garbage it was offered: kept for the rest
    /// after its last delete or for another process writing Nix's
    /// database, unjudged as it gave way, or not come to as its length
    /// cut it.
    pub left: bool,
    /// When the pass ended, in wall seconds.
    pub ended: f64,
}

/// A rest for deletes that take too little, as it begins: what the
/// pass's deletes took by the listing, how long the last ran, and how
/// long the next waits at least, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestBegun {
    pub listed: u64,
    pub took: f64,
    pub rest: f64,
}

impl DeleteRest {
    /// Whether the store's deletes take too little nearly full, the
    /// `unpaid` [`spaces_deletes`] takes.
    pub fn unpaid(&self) -> bool {
        self.unpaid
    }

    /// Whether the deletes still rest after the last at `now`.
    pub fn resting(&self, now: f64) -> bool {
        self.until.is_some_and(|until| now < until)
    }

    /// Whether what a healthy store's routine passes are offered is still
    /// gathered at `now`, [`HEALTHY_DELETES_GATHER`] from the end of the
    /// last pass there that began a gathering. It is kept by the wall
    /// clock as the rest is, which the same pass began, so a clock set
    /// back holds both as far as it moved.
    pub fn gathering(&self, now: f64) -> bool {
        self.gathers.is_some_and(|until| now < until)
    }

    /// The disk `device` measured `band`, between passes too: on the
    /// store's disk, `store`, any band but nearly full ends a rest for
    /// little, so a disk that dips and fills again with no pass meanwhile
    /// doesn't arrive at nearly full already resting, and any band but
    /// healthy ends the gathering, so a store that is filling has its
    /// next delete by the rest alone. Another disk's band says nothing of
    /// the store's garbage.
    pub fn measured(&mut self, store: Option<u64>, device: u64, band: Band) {
        if store != Some(device) {
            return;
        }
        if band != Band::NearlyFull {
            self.unpaid = false;
        }
        if band != Band::Healthy {
            self.gathers = None;
        }
    }

    /// After a pass: only one on the store's own disk judges whether its
    /// deletes took too little, as [`unpaid_after`] does, since a pass on
    /// another disk says nothing of the store's garbage, and its band would
    /// end the rest within minutes on a machine whose store is a volume of
    /// its own. The rest after its last delete runs from its end as
    /// [`delete_rest`] says, but deletes that took nothing only ever
    /// lengthen it: Nix refusing a batch whole as come alive takes moments,
    /// and a rest timed from that would let the small garbage go back to
    /// back again. Gives the rest for little as it begins, which the guard
    /// says once, as [`rest_begins`] has it. A pass in which Nix ran no
    /// delete judges nothing, whatever went meanwhile, so no rest for little
    /// begins unsaid; the store's band between passes still ends one. A
    /// pass on the store's disk, healthy as it began, gathers what the
    /// routine is offered from its end where Nix deleted something, which
    /// is when it reads its links, and the pass left nothing it was
    /// offered; one that deleted and left some ends a gathering, so what
    /// it left goes by the rest alone, and one whose deletes took
    /// nothing leaves a gathering as it was. In any other band it ends
    /// the gathering.
    pub fn after(&mut self, pass: PassDeletes) -> Option<RestBegun> {
        let took = pass.last?;
        let was = self.unpaid;
        if pass.store == Some(pass.device) {
            self.unpaid = unpaid_after(was, pass.band, pass.listed);
            if pass.band != Band::Healthy {
                self.gathers = None;
            } else if pass.listed.is_some() {
                let until = pass.ended + HEALTHY_DELETES_GATHER;
                self.gathers = (!pass.left).then_some(until);
            }
        }
        let rest = delete_rest(took, self.unpaid);
        let until = pass.ended + rest;
        self.until = match (pass.listed, self.until) {
            (None, Some(running)) => Some(running.max(until)),
            _ => Some(until),
        };
        // Only a listed size turns the flag on, so a rest begun has one.
        let listed = pass.listed.filter(|_| rest_begins(was, self.unpaid))?;
        Some(RestBegun { listed, took, rest })
    }
}

/// A filesystem's space as the guard reads it: `free` is what an
/// unprivileged writer may still use (`f_bavail`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    pub total: u64,
    pub free: u64,
    pub btrfs: Option<BtrfsSpace>,
}

/// What Btrfs has left to allocate, which `f_bavail` doesn't show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BtrfsSpace {
    /// Device space no chunk holds yet.
    pub unallocated: u64,
    /// The device space one more metadata chunk takes, with every copy its
    /// profile keeps (two for dup).
    pub metadata_chunk: u64,
    /// Metadata chunks' room not yet used, reserved, pinned or read-only.
    pub metadata_free: u64,
    pub global_reserve: u64,
}

/// The configured bands in bytes on one filesystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thresholds {
    pub filling: u64,
    pub nearly_full: u64,
    pub critically_full: u64,
    pub target: u64,
    pub margin: u64,
}

impl Thresholds {
    /// A band is left only once free space passes its threshold by this
    /// share of the filesystem, so a pass that stops at the line doesn't
    /// flap in and out of it with every write.
    const MARGIN_PERCENT: f64 = 1.0;

    /// The bands in bytes on a filesystem of `total` bytes. A config can
    /// mix bytes and shares, whose order shows only here, so bands out of
    /// order fold into the one before, and the target lies at least where
    /// the filling band ends: a pass that reached a target under it would
    /// leave the disk filling, and run again every step.
    pub fn new(bands: &crate::config::Bands, total: u64) -> Thresholds {
        let margin = crate::units::Size::Percent(Self::MARGIN_PERCENT).of(total);
        let filling = bands.filling.of(total);
        let nearly_full = bands.nearly_full.of(total).min(filling);
        Thresholds {
            filling,
            nearly_full,
            critically_full: bands.critically_full.of(total).min(nearly_full),
            target: bands.target.of(total).max(filling.saturating_add(margin)),
            margin,
        }
    }

    /// The share of a disk free under which nobody should leave it
    /// unanswered, and the share from which a disk no band answers there
    /// is upkept on a battery, in percent.
    const UNANSWERED_PERCENT: f64 = 30.0;
    const BATTERY_UPKEEP_PERCENT: f64 = 32.0;

    /// Whether the upkeep of a disk holding `space` can't wait for the
    /// charger: its healthy band lets it past 70% used, where no band
    /// answers yet, and it's at 68% used or more, so a long day off the
    /// charger would carry it over that line with nothing done. Under
    /// the bands a guard has unless told, healthy to 75% used, that is
    /// every disk from 68% to 75% used. One whose healthy band ends at
    /// 70% used or before is answered there by its band, on a battery
    /// as on the charger.
    #[must_use]
    pub fn upkeep_cant_wait(&self, space: &Space) -> bool {
        let share = |percent: f64| crate::units::Size::Percent(percent).of(space.total);
        self.filling < share(Self::UNANSWERED_PERCENT)
            && space.free <= share(Self::BATTERY_UPKEEP_PERCENT)
    }

    /// Where each band starts, deepest first.
    fn starts(&self) -> [(Band, u64); 3] {
        [
            (Band::CriticallyFull, self.critically_full),
            (Band::NearlyFull, self.nearly_full),
            (Band::Filling, self.filling),
        ]
    }

    /// The band `space` is in, given the band it was in. A deeper band is
    /// entered at once; a band is left only past its threshold and the
    /// margin.
    pub fn band(&self, space: &Space, previous: Band) -> Band {
        if space
            .btrfs
            .is_some_and(|btrfs| btrfs.short_of_metadata_room())
        {
            return Band::CriticallyFull;
        }
        let free = space.free;
        let raw = self
            .starts()
            .iter()
            .find(|(_, start)| free < *start)
            .map_or(Band::Healthy, |(band, _)| *band);
        if raw >= previous {
            return raw;
        }
        self.starts()
            .iter()
            .find(|(band, start)| *band > raw && *band <= previous && free < start + self.margin)
            .map_or(raw, |(band, _)| *band)
    }
}

impl BtrfsSpace {
    /// Btrfs reserves metadata room of its own, and once it can allocate
    /// no new metadata chunk, metadata can run out and fail every write
    /// with ENOSPC while data space still shows free.
    pub fn short_of_metadata_room(&self) -> bool {
        self.unallocated < self.metadata_chunk && self.metadata_free < 2 * self.global_reserve
    }
}
