//! What the two guards keep that the account reads, as each writes it:
//! the files a case lays down to have the account say every field.
//! Two suites read this one file, the guard's (`account_kept_files.rs`)
//! and the disk-account daemon's
//! (../../../disk-account/src/serve/tests/real.rs), which holds what a
//! record tells to an answer made of them. So it names the guard as a
//! crate and nothing of either suite, and a change here builds a new
//! daemon, which each machine restarts at its next switch, where
//! another scenario's change builds none.

use disk_guard::least::{Least, Place};
use disk_guard::written::{Count, Reading, Written, note};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Midnight in UTC as 9 December 2026 began.
pub(crate) const DECEMBER_9: f64 = 1_796_774_400.0;

/// The word of a night that ended as 9 December began with a GiB in no
/// chunk, under the five it holds a disk short below, as the night's
/// balance keeps it (../../../disko/chunks-given-back.sh).
pub(crate) const SHORT: &str = "{\"ended\":1796774400,\"free\":1073741824,\"floor\":5368709120}\n";

/// The least the machine's disk held on `day`, as a guard keeps it.
pub(crate) fn least(root: &Path, day: &str) -> String {
    let disk = disk_guard::pool::pool(root).unwrap();
    let place = Place {
        disk,
        days: BTreeMap::from([(day.to_owned(), 512)]),
        ..Place::default()
    };
    let kept = Least {
        places: BTreeMap::from([(root.to_str().unwrap().to_owned(), place)]),
        ..Least::default()
    };
    serde_json::to_string(&kept).unwrap()
}

/// A day one disk was written a GiB in and told to discard as much,
/// with its wear read, as the machine's guard keeps it.
pub(crate) fn written() -> String {
    let mut kept = Written::default();
    let said = disk_guard::disks::DiskStatus {
        name: "nvme0n1".to_owned(),
        written_this_boot: 1 << 30,
        written_per_hour: None,
        used_percent: Some(2),
        written_in_life: Some(1 << 40),
        hours_on: Some(9),
        rated_wear_in: None,
    };
    for (now, bytes) in [(DECEMBER_9, 0), (DECEMBER_9 + 3600.0, 1 << 30)] {
        let count = Count {
            written: bytes,
            discarded: Some(bytes),
        };
        let counts = BTreeMap::from([("nvme0n1".to_owned(), count)]);
        let reading = Reading {
            boot: "one",
            began_today: Some(false),
            counts: &counts,
            said: std::slice::from_ref(&said),
            swapped_out: Some(0),
        };
        note(&mut kept, now, &reading);
    }
    serde_json::to_string(&kept).unwrap()
}

/// Two whole measures of what holds the disks a day apart, as the
/// account's guard keeps them in its ledger, the older first.
pub(crate) fn measured() -> String {
    let entry = |at: f64| disk_guard::ledger::Entry {
        at,
        sizes: BTreeMap::new(),
        short: BTreeMap::new(),
        rested: BTreeMap::new(),
    };
    serde_json::to_string(&[entry(DECEMBER_9 - 86_400.0), entry(DECEMBER_9)]).unwrap()
}

/// The file a store read keeps: a kind, a root of no kind and its
/// owner, a quest.
pub(crate) fn store_read() -> String {
    let holder = |name: &str, made_by: &str| disk_guard::store_kept::Said {
        name: name.to_owned(),
        roots: 1,
        made_by: made_by.to_owned(),
        what_for: made_by.to_owned(),
        ..Default::default()
    };
    let store = disk_guard::store_kept::Kept {
        at: 1.0,
        store: PathBuf::from("/nix/store"),
        kinds: vec![holder("generations", "a switch")],
        other_roots: vec![holder("/home/someone/result", "")],
        owners: vec![disk_guard::store_kept::Owned {
            shape: disk_guard::store_holders::Shape::Quest,
            name: "AAAAAA".to_owned(),
            roots: 1,
            alone_bytes: 0,
            shared_bytes: 0,
        }],
        keeps_outputs: true,
        ..Default::default()
    };
    serde_json::to_string(&store).unwrap()
}
