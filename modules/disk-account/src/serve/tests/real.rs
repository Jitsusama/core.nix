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
use std::io::Write as _;

/// The fields of an account that follow what its disk holds, so two
/// reads of a disk other cases write to say them differently.
const FOLLOWS_USE: [&str; 6] = [
    "free_bytes",
    "used_bytes",
    "divided_bytes",
    "uncounted_bytes",
    "lines",
    "btrfs",
];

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

#[test]
fn a_record_is_what_the_command_answers_less_its_path_with_its_key_and_when_it_was_read() {
    let served = Served::disks(&[]);
    served.set(|set| set.used = None);
    // A kept file, so not every field the command is held to is empty.
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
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
    let command = told::told(&command, &told::ACCOUNT);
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
    assert_eq!(
        record["swap_peaks"][0]["day"], "2026-12-10",
        "the record says no day of the peaks the guard kept"
    );
    // The sizes that follow the disk's use were taken by one read, so
    // they are held to each other, which no other case can move: what
    // is used and free is the size, what no class counted where none
    // is counted is what's divided, and that is the disk's first line.
    let bytes = |name: &str| {
        record[name]
            .as_u64()
            .unwrap_or_else(|| panic!("the record says no {name}: {record}"))
    };
    assert_eq!(
        bytes("used_bytes") + bytes("free_bytes"),
        bytes("size_bytes"),
        "what the record says is used and free isn't the disk's size: {record}"
    );
    assert_eq!(
        (bytes("uncounted_bytes"), &record["lines"][0]["bytes"]),
        (bytes("divided_bytes"), &json!(bytes("divided_bytes"))),
        "what no class counted, or the disk's first line, isn't what's divided: {record}"
    );
    // Off Btrfs what's divided is what's used, and the second line is
    // what's free. On Btrfs both come of the pool, and the shapes above
    // are what holds them.
    if record["btrfs"].is_null() {
        assert_eq!(
            (bytes("divided_bytes"), &record["lines"][1]["bytes"]),
            (bytes("used_bytes"), &json!(bytes("free_bytes"))),
            "what's divided isn't what's used, or the second line what's free: {record}"
        );
    }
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
    // A field that follows the disk's use and isn't named above would
    // be held by value, and fail only on the run where another case's
    // write fell between the two reads. So the case writes to the disk
    // itself and reads the command again: whatever that moved is named
    // above, or fails here on every run. The write is synced, since
    // a disk that puts off allocating says its use as it was till then.
    let held = std::fs::File::create(disk.join("held")).expect("the case makes a file");
    (&held)
        .write_all(&vec![1; 1 << 20])
        .and_then(|()| held.sync_all())
        .expect("the case writes to its disk");
    let again = cli::account_answer(&served.env, disk).expect("the command answers again");
    let again = told::told(&again, &told::ACCOUNT);
    for (name, said) in command.as_object().expect("an account is an object") {
        assert!(
            again[name] == *said || FOLLOWS_USE.contains(&name.as_str()),
            "{name} moved as the disk came to hold more, {said} to {}: name it among \
             those that follow the disk's use, and hold it to the record's own sizes",
            again[name]
        );
    }
}
