//! Each file the account reads moves a field of its answer: the seven
//! `cli::account_kept_files` names, by which the disk-account daemon
//! (../../../disk-account) sees when to read a disk again. A file the
//! account came to read that the list didn't name would leave that
//! daemon's records as they were until a tenth of a GiB moved.

use crate::accounting::counted;
use crate::cli::{Machine, write_file};
use disk_guard::cli::{account_answer, account_kept_files};
use disk_guard::least::{Least, Place};
use disk_guard::written::{Count, Reading, Written, note};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// A machine's config holding its disks' use to a kibibyte, so the
/// account says a budget of the disk the case runs on.
const CONFIG: &str = r#"{"version": 1, "scope": "system", "boot": "/boot", "budget": "1KiB",
    "bands": {"pressure": "1KiB"},
    "sources": {"cores": {"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}"#;

/// A day's most swap, as the account's guard keeps it.
const PEAKS: &str = r#"{"2026-12-09":{"used":1,"on_disk":1}}"#;

/// The least the machine's disk held on `day`, as a guard keeps it.
fn least(machine: &Machine, day: &str) -> String {
    let disk = disk_guard::pool::pool(&machine.root).unwrap();
    let place = Place {
        disk,
        days: BTreeMap::from([(day.to_owned(), 0)]),
        ..Place::default()
    };
    let kept = Least {
        places: BTreeMap::from([(machine.root.to_str().unwrap().to_owned(), place)]),
        ..Least::default()
    };
    serde_json::to_string(&kept).unwrap()
}

/// A day one disk was written a GiB in, as the machine's guard keeps it.
fn written() -> String {
    let mut kept = Written::default();
    for (now, bytes) in [(DECEMBER_9, 0), (DECEMBER_9 + 3600.0, 1 << 30)] {
        let count = Count {
            written: bytes,
            discarded: None,
        };
        let counts = BTreeMap::from([("nvme0n1".to_owned(), count)]);
        let reading = Reading {
            boot: "one",
            began_today: Some(false),
            counts: &counts,
            said: &[],
            swapped_out: Some(0),
        };
        note(&mut kept, now, &reading);
    }
    serde_json::to_string(&kept).unwrap()
}

#[test]
fn each_file_the_account_reads_moves_a_field_of_its_answer() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let disk = disk_guard::pool::pool(root).unwrap();
    let store = disk_guard::store_kept::Kept {
        at: 1.0,
        store: PathBuf::from("/nix/store"),
        ..Default::default()
    };
    let machines = |file: &str| env.system_state.join(file);
    // The config comes first: the days a guard kept are said beside a
    // budget, and a machine that declares none says none.
    let steps = [
        (env.system_config.clone(), "budgets", CONFIG.to_owned()),
        (
            machines(disk_guard::accounting::KEPT),
            "classes",
            serde_json::to_string(&[counted(disk, DECEMBER_9)]).unwrap(),
        ),
        (machines(disk_guard::written::FILE), "written", written()),
        (
            machines(disk_guard::store_kept::FILE),
            "store",
            serde_json::to_string(&store).unwrap(),
        ),
        (
            machines(disk_guard::least::FILE),
            "budgets",
            least(&machine, "2026-12-02"),
        ),
        (
            env.state.join(disk_guard::swap::FILE),
            "swap_peaks",
            PEAKS.to_owned(),
        ),
        (
            env.state.join(disk_guard::least::FILE),
            "budgets",
            least(&machine, "2026-12-01"),
        ),
    ];
    let mut written: Vec<PathBuf> = steps.iter().map(|(file, ..)| file.clone()).collect();
    let mut named = account_kept_files(env);
    written.sort();
    named.sort();
    assert_eq!(
        named, written,
        "the files the account says it reads aren't the seven this case moves"
    );
    let mut said = account_answer(env, root).unwrap();
    for (file, field, text) in steps {
        write_file(&file, &text);
        let now = account_answer(env, root).unwrap();
        assert_ne!(
            now[field],
            said[field],
            "{} came and the account's {field} says as it did",
            file.display()
        );
        said = now;
    }
}
