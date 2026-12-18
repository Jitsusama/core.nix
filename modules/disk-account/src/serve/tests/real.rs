//! The one case that has the guard's own code read a real disk: what a
//! record says of it against what the command answers of it. Every
//! case of this binary makes and drops its folder on the one
//! filesystem, so what that disk holds moves between any two reads,
//! and a page written and a page dropped cancel out around a read
//! between them: on 11 December `divided_bytes` did. So the case holds
//! to the command's answer only what no other case moves, and what
//! follows the disk's use it holds to the record's own other sizes,
//! which one read took together.

use super::*;
use disk_guard::accounting::{Account, Chunks, Class, Counted, Item, Pool};
use std::io::Write as _;

// The files the guards keep, as the guard's own suite lays them down:
// the file says why two suites read it.
#[path = "../../../../disk-guard/tests/guard/account_kept.rs"]
mod account_kept;

/// The fields at an account's top that follow what its disk holds, so
/// two reads of a disk other cases write to say them differently.
const FOLLOWS_USE: [&str; 7] = [
    "free_bytes",
    "used_bytes",
    "divided_bytes",
    "uncounted_bytes",
    "lines",
    "btrfs",
    "budgets",
];

/// A machine's config holding its disk's use to a kibibyte, and
/// healthy only while it holds nothing: the account then says two
/// budgets, each with the disk's use, so not every field that follows
/// it is a size at the top. It names the word a night's balance keeps
/// of the case's disk, in the folder `ROOT` stands for.
const HELD: &str = r#"{"version": 1, "scope": "system", "boot": "/boot", "budget": "1KiB",
    "bands": {"pressure": "100%", "target": "100%"},
    "account": {"chunks_short": {"file": "ROOT/short", "of": "ROOT"}},
    "sources": {"cores": {"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}"#;

/// A folder's name in the count the case keeps. It holds no `/`, so
/// no rule on places keeps it from a record: only the table does, by
/// naming no field that says it.
const FOLDER: &str = "BBBBBB";

/// What the case writes to its disk before it reads again: more than
/// the suite's other cases, a few pages each, drop between two reads,
/// so the disk's use can't come to read as it did.
const WRITTEN: usize = 8 << 20;

/// `said` with each number in it said only as being one: what's left
/// is which fields there are, each name and word, and what is nothing.
fn shape(said: &Value) -> Value {
    match said {
        Value::Number(_) => json!("a number"),
        Value::Array(members) => members.iter().map(shape).collect(),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, said)| (name.clone(), shape(said)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Notes in `into` each place `told` says nothing where `raw`, the
/// answer it was told from, says something: a field the table names in
/// a way that refuses what the guard's own code says there.
fn refused(raw: &Value, told: &Value, at: &str, into: &mut Vec<String>) {
    match (told, raw) {
        (Value::Object(fields), _) => {
            for (name, told) in fields {
                refused(&raw[name], told, &format!("{at}/{name}"), into);
            }
        }
        (Value::Array(members), Value::Array(said)) => {
            for (nth, (told, raw)) in members.iter().zip(said).enumerate() {
                refused(raw, told, &format!("{at}/{nth}"), into);
            }
        }
        (Value::Null, said) if !said.is_null() => into.push(at.to_owned()),
        _ => {}
    }
}

/// The size `said` says at `pointer`.
fn bytes(said: &Value, pointer: &str) -> u64 {
    said.pointer(pointer)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("no size is said at {pointer}: {said}"))
}

/// The members of the list `said` says under `field`.
fn each<'said>(said: &'said Value, field: &str) -> &'said [Value] {
    said[field]
        .as_array()
        .unwrap_or_else(|| panic!("no list is said under {field}: {said}"))
}

/// Holds the sizes `record` says that follow its disk's use to each
/// other. One read took them together, so no other case's write comes
/// between them: what is used and free is the size, what the classes
/// and no class counted is what's divided, each of the disk's lines is
/// the size the record says elsewhere, and a budget on the disk's use
/// holds what is used.
fn sizes_hold_together(record: &Value) {
    let size = |pointer: &str| bytes(record, pointer);
    assert_eq!(
        size("/used_bytes") + size("/free_bytes"),
        size("/size_bytes"),
        "what the record says is used and free isn't the disk's size: {record}"
    );
    let classes: u64 = each(record, "classes")
        .iter()
        .map(|class| bytes(class, "/own_bytes"))
        .sum();
    assert_eq!(
        size("/uncounted_bytes") + classes + size("/shared_between_classes_bytes"),
        size("/divided_bytes"),
        "what the classes counted and what none did isn't what's divided: {record}"
    );
    let lines: Vec<(&str, u64)> = each(record, "lines")
        .iter()
        .map(|line| (line["name"].as_str().unwrap_or(""), bytes(line, "/bytes")))
        .collect();
    let (divided, wanted) = if record["btrfs"].is_null() {
        let lines = vec![
            ("used", size("/used_bytes")),
            ("free for files", size("/free_bytes")),
        ];
        (size("/used_bytes"), lines)
    } else {
        let lines = vec![
            ("data stored", size("/btrfs/data/stored_bytes")),
            ("data chunks' empty room", size("/btrfs/data/empty_bytes")),
            ("metadata stored", size("/btrfs/metadata/stored_bytes")),
            (
                "metadata chunks' empty room",
                size("/btrfs/metadata/empty_bytes"),
            ),
            ("system chunks", size("/btrfs/system/chunks_bytes")),
            ("unallocated", size("/btrfs/unallocated_bytes")),
        ];
        (size("/btrfs/data/stored_bytes"), lines)
    };
    assert_eq!(
        (size("/divided_bytes"), lines),
        (divided, wanted),
        "what's divided, or a line of the disk, isn't the size the record says of it \
         elsewhere: {record}"
    );
    for budget in each(record, "budgets") {
        let of_use = budget["on"] == "healthy" || budget["on"] == "used";
        assert!(
            !of_use || bytes(budget, "/bytes") == size("/used_bytes"),
            "a budget on the disk's use doesn't hold what the record says is used: {record}"
        );
        assert_eq!(
            bytes(budget, "/over_bytes"),
            bytes(budget, "/bytes").saturating_sub(bytes(budget, "/budget_bytes")),
            "a budget isn't past its line by what it holds over it: {record}"
        );
    }
}

// No run's folder is on Btrfs where the suite is proven, so what the
// real case holds a pool's record to would be run nowhere: here it is
// held to what the guard says of a pool, each size another.
#[test]
fn what_a_record_tells_of_a_pool_holds_together_as_the_real_disks_is_held_to() {
    let chunks = |cut, stored| Chunks { cut, stored };
    let account = Account {
        path: PathBuf::from("/"),
        size: 100 << 20,
        free: 55 << 20,
        pool: Some(Pool {
            devices: 100 << 20,
            data: chunks(40 << 20, 29 << 20),
            metadata: chunks(8 << 20, 3 << 20),
            system: chunks(2 << 20, 1 << 20),
        }),
        swap: Vec::new(),
        classes: Vec::new(),
        between: 0,
        unread: None,
        counted_at: None,
        notes: Vec::new(),
    };
    // The budgets are the command's to add, and a pool's are as any
    // disk's, which the real case holds.
    let mut record = told::told(&account.json(), &told::ACCOUNT);
    record["budgets"] = json!([]);
    assert!(
        !record["btrfs"].is_null(),
        "the record of a pool says nothing of it"
    );
    sizes_hold_together(&record);
}

/// Lays down seven files the guards keep, so not every field the
/// command is held to is empty, and a field that follows the disk's
/// use is said deeper than the top.
fn keeps(served: &Served) {
    let disk = served.root.path();
    let (machines, accounts) = (&served.env.system_state, &served.env.state);
    let kept = [
        (accounts.join("swap.json"), PEAKS.to_owned()),
        (
            served.env.system_config.clone(),
            HELD.replace("ROOT", disk.to_str().expect("the case's folder is text")),
        ),
        (disk.join("short"), account_kept::SHORT.to_owned()),
        (
            machines.join(disk_guard::written::FILE),
            account_kept::written(),
        ),
        (
            machines.join(disk_guard::store_kept::FILE),
            account_kept::store_read(),
        ),
        (
            machines.join(disk_guard::least::FILE),
            account_kept::least(disk, "0001-01-01"),
        ),
        (
            accounts.join(disk_guard::ledger::FILE),
            account_kept::measured(),
        ),
    ];
    for (file, text) in kept {
        std::fs::write(&file, text).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
    }
    // A count of the disk, kept as the machine's guard keeps one: a
    // class with one folder counted apart, each holding nothing, so
    // the record's sizes hold together whatever the disk holds.
    let class = Class {
        name: "work trees".to_owned(),
        roots: vec![PathBuf::from("/home/someone/trees")],
        items: vec![Item {
            name: FOLDER.to_owned(),
            own: 0,
            shared: 0,
            unread: Some(0),
        }],
        unread: Some(0),
        ..Class::default()
    };
    let counted = Counted {
        disk: disk_guard::pool::pool(disk).expect("the case's folder is on a disk"),
        at: account_kept::DECEMBER_9,
        classes: vec![class],
        between: 0,
        unread: Some(0),
        runs: 1,
        subvolumes: 1,
        read: 1,
        seconds: 1.0,
        disk_read: None,
        kept_bytes: 0,
        notes: vec!["/home/someone/unread wasn't counted".to_owned()],
        walked_of: None,
        whole: true,
        ended: false,
    };
    disk_guard::accounting::keep(machines, counted).expect("the case keeps a count");
}

/// Holds what the table allows each mark to what the guard's own code
/// says, not to a copy of the rule: a figure that came to refuse a yes
/// or no, or a day held to another shape than the guard writes, would
/// tell as nothing a field of `answered`, which `command` is told from.
fn tells_what_the_guard_says(answered: &Value, command: &Value) {
    let mut unsaid = Vec::new();
    refused(answered, command, "", &mut unsaid);
    assert_eq!(
        unsaid, [""; 0],
        "the table tells as nothing what the guard's own answer says there"
    );
    // The walk passes over what the answer says as nothing, so what
    // each kept file gives it is held here: a file laid where nothing
    // reads it fails.
    for (pointer, said) in [
        ("/written/0/day", json!("2026-12-09")),
        ("/store/kinds/0/name", json!("generations")),
        ("/store/keeps_outputs", json!(true)),
        ("/holders_measured_at", json!(account_kept::DECEMBER_9)),
        ("/classes/0/name", json!("work trees")),
        ("/classes/0/items/0/own_bytes", json!(0)),
        ("/classes/0/items/0/kept_unread_bytes", json!(0)),
        ("/classes/0/kept_unread_bytes", json!(0)),
        ("/kept_unread_bytes", json!(0)),
        ("/counted_at", json!(account_kept::DECEMBER_9)),
        ("/count_notes", json!(1)),
        ("/chunks_short/floor_bytes", json!(5_u64 << 30)),
        ("/chunks_short/unread", json!(false)),
    ] {
        assert_eq!(
            command.pointer(pointer),
            Some(&said),
            "the answer the table is held to doesn't say {pointer} as its kept file does: \
             {command}"
        );
    }
    // The budgets' three days are of the least file. A budget says its
    // days only while its disk is past its line, as the case's config
    // has the disk be past both, so each is found by what it is held
    // to: a budget missing is said as that, and not as its file's.
    let day = json!("0001-01-01");
    for (on, field) in [
        ("healthy", "past_each_day_since"),
        ("healthy", "oldest_day_kept"),
        ("used", "last_within"),
    ] {
        let budget = each(command, "budgets")
            .iter()
            .find(|budget| budget["on"] == on)
            .unwrap_or_else(|| panic!("the answer says no budget on {on}: {command}"));
        assert_eq!(
            budget[field], day,
            "the budget on {on} doesn't say its {field} as the least file does: {command}"
        );
    }
}

/// Holds that `record`, its key apart, says no place, no owner's
/// name and no folder's that `answered`, the guard's own answer, says.
/// The kept files put a root's path, the store's, a quest's id and a
/// counted folder's name in that answer. The record is held to the
/// answer and not to what the table tells of it: a table that told
/// one of them would tell it there too, and the two would agree.
fn tells_no_place_the_guard_says(answered: &Value, record: &Value) {
    let mut record = record.clone();
    record["key"] = Value::Null;
    let (answered, record) = (answered.to_string(), record.to_string());
    for place in [
        "/home/someone/result",
        "AAAAAA",
        "/nix/store",
        "/home/someone/trees",
        "/home/someone/unread",
        FOLDER,
    ] {
        assert!(
            answered.contains(place),
            "the guard's answer no longer says {place}, so nothing shows a record leaves \
             it out: {answered}"
        );
    }
    for place in ["/", "AAAAAA", FOLDER] {
        assert!(
            !record.contains(place),
            "a record says {place:?} of the guard's answer, a place, an owner's name or a \
             folder's: {record}"
        );
    }
}

#[test]
fn a_record_is_what_the_command_answers_less_its_path_with_its_key_and_when_it_was_read() {
    let served = Served::disks(&[]);
    served.set(|set| set.used = None);
    keeps(&served);
    let disk = served.root.path();
    let command = cli::account_answer(&served.env, disk).expect("the command answers");
    let records = served.listed();
    let [record] = records.as_slice() else {
        panic!("one disk served is one record, not {records:?}");
    };
    let fields = |said: &Value| -> BTreeSet<String> {
        said.as_object()
            .expect("an account is an object")
            .keys()
            .cloned()
            .collect()
    };
    // The command names one place, the disk's own path, which the
    // record's key says, and its schema, which a record of another
    // shape doesn't claim. A field the command comes to answer fails
    // here until `told` names how it's told, or this case names it as
    // left out. The schema is the one the table was written against:
    // under another, a field may mean something else by the same name,
    // which no list of names shows.
    assert_eq!(
        command["schema"], "disk-guard.account/2",
        "the command's schema moved: read src/serve/told.rs against what each field \
         means now, then name the new schema here"
    );
    let mut wanted = fields(&command);
    for untold in ["path", "schema"] {
        assert!(
            wanted.remove(untold),
            "the command no longer says its {untold}"
        );
    }
    wanted.extend(["key", "kind", "read_at", "budgets_unread"].map(str::to_owned));
    assert_eq!(
        fields(record),
        wanted,
        "the record's fields aren't the command's less its path and schema, whether its \
         budgets were read and the daemon's three"
    );
    // What no other case moves is held to the command's by value. What
    // follows the disk's use is held to the command's by shape: a size
    // told as nothing, a line dropped or a line's name moved fails.
    let answered = command;
    let command = told::told(&answered, &told::ACCOUNT);
    tells_what_the_guard_says(&answered, &command);
    tells_no_place_the_guard_says(&answered, record);
    for (name, said) in command.as_object().expect("an account is an object") {
        if FOLLOWS_USE.contains(&name.as_str()) {
            assert_eq!(
                shape(&record[name]),
                shape(said),
                "{name} isn't shaped as the command says it"
            );
        } else {
            assert_eq!(&record[name], said, "{name} isn't as the command says it");
        }
    }
    let held_to: Vec<&Value> = each(record, "budgets")
        .iter()
        .map(|budget| &budget["on"])
        .collect();
    assert_eq!(
        (&record["swap_peaks"][0]["day"], held_to),
        (
            &json!("2026-12-10"),
            vec![&json!("healthy"), &json!("used")]
        ),
        "the record doesn't say the day of the peaks its guard kept, or the two budgets \
         its machine holds the disk's use to"
    );
    sizes_hold_together(record);
    assert_eq!(
        (&record["key"], &record["kind"], &record["read_at"]),
        (&json!(served.key()), &json!("disk-account"), &json!(100.0)),
        "the record's own fields aren't its key, its kind and when it was read"
    );
    assert!(
        DOMAIN
            .kinds
            .contains(&record["kind"].as_str().unwrap_or("")),
        "the record's kind is none the domain declares"
    );
    follows_use_as_named(&served, &command, record["btrfs"].is_null());
}

/// Holds that no field at the top of `command`, the account of
/// `served`'s disk as a record tells it, follows the disk's use
/// unnamed. Such a field would be held by value, and fail only on the
/// run where another case's write fell between the two reads. So the
/// case writes to the disk itself and reads the command again:
/// whatever moved is named in the list, or fails here. It reaches
/// what this case's account says as something: at the top, in its
/// budgets, of a day of writing, of what keeps the store and of a
/// class that holds nothing.
fn follows_use_as_named(served: &Served, command: &Value, shows_a_write_at_once: bool) {
    let disk = served.root.path();
    // Synced, since a disk that puts off allocating says its use as it
    // was till then.
    let held = std::fs::File::create(disk.join("held")).expect("the case makes a file");
    (&held)
        .write_all(&vec![1; WRITTEN])
        .and_then(|()| held.sync_all())
        .expect("the case writes to its disk");
    let again = cli::account_answer(&served.env, disk).expect("the command answers again");
    let again = told::told(&again, &told::ACCOUNT);
    // Btrfs frees extents only as its transaction commits, and no run
    // of this case was on one to show that it says a write sooner: a
    // case doesn't ask a commit of a disk it shares. There the disk
    // may read as it did, and this proves nothing.
    assert!(
        !shows_a_write_at_once || again["used_bytes"] != command["used_bytes"],
        "the disk says its use as it did, {}, with {WRITTEN} bytes more written to it: \
         nothing here shows which fields follow it",
        again["used_bytes"]
    );
    for (name, said) in command.as_object().expect("an account is an object") {
        assert!(
            again[name] == *said || FOLLOWS_USE.contains(&name.as_str()),
            "{name} moved as the disk came to hold more, {said} to {}: name it among \
             those that follow the disk's use, and hold it to the record's own sizes",
            again[name]
        );
    }
}
