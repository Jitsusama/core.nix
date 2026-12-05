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
/// Nearly full they are spaced too once the last delete freed less than
/// [`DELETE_PAYS`], `unpaid`, unless the guard's own forecast is of
/// critically full: on 4 December a laptop's system guard, 95% full, ran
/// 31 passes in two hours, each with a delete reading Nix's whole links
/// folder for 90 to 500 s, 17 of them freeing nothing and one a GiB, as
/// the disk filled about as fast as they freed. Critically full, room
/// comes first whatever the last delete freed.
pub fn spaces_deletes(measured: Band, forecast: Option<Band>, unpaid: bool) -> bool {
    let short = measured < Band::NearlyFull && forecast.is_none_or(|band| band < Band::NearlyFull);
    let unpaid = unpaid
        && measured == Band::NearlyFull
        && forecast.is_none_or(|band| band < Band::CriticallyFull);
    short || unpaid
}

/// What a pass's Nix delete must take for the next on a nearly full disk
/// to go at once, by the listing's sizes or by the room the pass measured:
/// a delete costs a read of every entry in Nix's links folder whatever it
/// frees, and less than this a pass leaves the disk no further from full
/// than a minute of the writers filling it. Either alone pays, since the
/// room measured is net of every writer on the disk, and a delete holding
/// the line under a busy build measures little.
pub const DELETE_PAYS: u64 = 1 << 30;

/// Whether a nearly full disk's deletes rest for little after a pass, the
/// `unpaid` [`spaces_deletes`] takes: from whether they did before, `was`,
/// the band the disk `measured` as the pass began, and what its deletes
/// `took` when one took garbage, as the listing sized it and the room the
/// pass freed. Only a delete made nearly full judges it, since one short
/// of nearly full frees kilobytes as a matter of course and a disk would
/// arrive at nearly full already resting; any other band ends it. A pass
/// whose deletes took nothing, failing, refused or put off, says nothing
/// of what the garbage frees, and leaves it as it was.
pub fn unpaid_after(was: bool, measured: Band, took: Option<(u64, u64)>) -> bool {
    if measured != Band::NearlyFull {
        return false;
    }
    took.map_or(was, |(listed, freed)| {
        listed < DELETE_PAYS && freed < DELETE_PAYS
    })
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
