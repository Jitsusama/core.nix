//! Each file the account reads moves a field of its answer: the nine
//! `cli::account_kept_files` names, by which the disk-account daemon
//! (../../../disk-account) sees when to read a disk again, and the
//! guard's memory, which is saved every five minutes whatever it holds
//! and so is seen by the one figure read from it
//! (`cli::owed_at_a_glance`). A file the
//! account came to read that the list didn't name would leave that
//! daemon's records as they were until a tenth of a GiB moved. And each
//! field the answer then says, at every depth, is one a list beside
//! this case names (`account_fields.txt`), which that daemon's table
//! of what a record tells is held to: its records tell no path, so a
//! field added here reaches a page only once the table decides it.

use crate::accounting::counted;
use crate::cli::{Machine, write_file};
use disk_guard::cli::{account_answer, account_kept_files, owed_at_a_glance};
use disk_guard::least::{Least, Place};
use disk_guard::written::{Count, Reading, Written, note};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Each field the account answers, at every depth, one a line, with
/// those the disk-account daemon's records leave out marked `untold`.
const FIELDS: &str = include_str!("account_fields.txt");

/// Notes in `into` each field `said` holds beneath `at`, as the list
/// spells one: a member of a list of objects as `[]`, a field of an
/// object after a dot.
fn fields(said: &Value, at: &str, into: &mut BTreeSet<String>) {
    match said {
        Value::Object(inner) => {
            for (name, said) in inner {
                let dot = if at.is_empty() { "" } else { "." };
                fields(said, &format!("{at}{dot}{name}"), into);
            }
        }
        Value::Array(members) if members.iter().any(Value::is_object) => {
            for member in members {
                fields(member, &format!("{at}[]"), into);
            }
        }
        _ => {
            into.insert(at.to_owned());
        }
    }
}

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// Since when the account's guard owes a measure of what holds the
/// disks, as its memory keeps it: the afternoon after.
const OWED: f64 = DECEMBER_9 + 54_000.0;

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

/// Two whole measures of what holds the disks a day apart, as the
/// account's guard keeps them in its ledger, the older first.
fn measured() -> String {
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
fn store_read() -> String {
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

#[test]
fn each_file_the_account_reads_moves_a_field_of_its_answer() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let disk = disk_guard::pool::pool(root).unwrap();
    let machines = |file: &str| env.system_state.join(file);
    // The quest the store's owner is, over before any file comes: it
    // is the account's config that says where it is read.
    let quests = root.join("quests");
    let readme = quests.join("QEST-20261115-AAAAAA/README.md");
    write_file(&readme, "---\nstatus: concluded\n---\n# A quest\n");
    let reads_quests = format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ "workspaces": {{
             "kind": "workspaces", "path": "{}", "quests": "{}" }} }} }}"#,
        root.join("workspaces").display(),
        quests.display()
    );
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
            store_read(),
        ),
        (env.config.clone(), "store", reads_quests),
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
        (
            env.state.join(disk_guard::ledger::FILE),
            "holders_measured_at",
            measured(),
        ),
        (
            env.state.join(disk_guard::state::MEMORY),
            "holders_owed_since",
            format!(r#"{{ "holders_owed": {{ "since": {OWED} }} }}"#),
        ),
    ];
    let mut written: Vec<PathBuf> = steps.iter().map(|(file, ..)| file.clone()).collect();
    let mut named = account_kept_files(env);
    // The memory is none of those: its figure is read at a glance.
    let memory = env.state.join(disk_guard::state::MEMORY);
    assert!(
        !named.contains(&memory),
        "the memory, saved every five minutes, is watched as a file"
    );
    named.push(memory);
    written.sort();
    named.sort();
    assert_eq!(
        named, written,
        "the files the account says it reads, and its guard's memory, aren't the ten \
         this case moves"
    );
    assert_eq!(owed_at_a_glance(env), None, "a guard that never ran owes");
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
    assert_eq!(
        (&said["holders_measured_at"], &said["holders_owed_since"]),
        (&Value::from(DECEMBER_9), &Value::from(OWED)),
        "the account doesn't say when its guard last measured what holds the disks, or \
         since when it owes a measure of them"
    );
    assert_eq!(
        said["store"]["owners"][0]["ended"], "yes",
        "the account's config came and its quest doesn't say the store's owner ended"
    );
    assert_eq!(
        Value::from(owed_at_a_glance(env)),
        said["holders_owed_since"],
        "a glance doesn't say since when a measure is owed as the answer does"
    );
    names_each_field(&said);
}

// The command and the guard are different builds for the length of a
// switch: read as the guard's own type, a memory with one field this
// build didn't know said a guard that owes a measure owes none.
#[test]
fn a_memory_this_build_cant_read_whole_still_says_since_when_a_measure_is_owed() {
    let machine = Machine::new();
    let env = &machine.env;
    let memory = env.state.join(disk_guard::state::MEMORY);
    write_file(
        &memory,
        &format!(r#"{{ "frozen": "not a list", "holders_owed": {{ "since": {OWED} }} }}"#),
    );
    assert_eq!(
        owed_at_a_glance(env),
        Some(OWED),
        "a memory with a field of another shape says nothing is owed"
    );
    // One owed for a clear alone is no debt to say, as the guard's
    // own status has it.
    let for_clear = format!(r#"{{ "holders_owed": {{ "since": {OWED}, "for_clear": true }} }}"#);
    write_file(&memory, &for_clear);
    assert_eq!(
        owed_at_a_glance(env),
        None,
        "a measure owed for a clear alone is said as one a disk short of room is owed"
    );
    write_file(&memory, "not json");
    assert_eq!(owed_at_a_glance(env), None, "a memory that won't read owes");
}

/// Holds `said`, the account's answer with every file kept, to the
/// list of its fields: each it says at any depth is named there, and
/// each named is said but those the case's disk can't say.
fn names_each_field(said: &Value) {
    let named: Vec<&str> = FIELDS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split(' ').next())
        .collect();
    let mut answered = BTreeSet::new();
    fields(said, "", &mut answered);
    for field in &answered {
        // A list with no member, or an object said as nothing, is the
        // field above those the list names.
        let within = |line: &&str| {
            line.strip_prefix(field.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
        };
        assert!(
            named.iter().any(within),
            "the account answers {field}, which tests/guard/account_fields.txt doesn't name: \
             name it there, and have modules/disk-account/src/serve/told.rs tell it or \
             leave it out, or no record of that daemon's tells it"
        );
    }
    // What this case's disk can't say: a Btrfs pool's chunks and a swap
    // file, on the folder a case runs in, and budgets that went unread.
    let unsaid: Vec<&str> = named
        .iter()
        .copied()
        .filter(|line| !answered.contains(*line))
        .filter(|line| !line.starts_with("btrfs.") && !line.starts_with("swap_files[]."))
        .collect();
    assert_eq!(
        unsaid,
        ["budgets_unread"],
        "the case's account no longer says each field the list names but those"
    );
}
