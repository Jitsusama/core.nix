//! What a record tells of the account: no path and no folder's name. A
//! folder beneath a home is named after the work in it, and a record is
//! read by whoever may open the socket and by any page a feed hands it
//! to.

use super::*;

/// An account with every field the command answers, each said. Every
/// path in it, every folder's name and every sentence that holds one
/// has the word `hidden`; a field the guard hasn't yet, `later`, is at
/// each depth.
fn account() -> Value {
    let chunks = json!({"chunks_bytes": 9, "stored_bytes": 7, "empty_bytes": 2, "later": "x"});
    json!({
        "schema": "disk-guard.account/2",
        "path": "/hidden",
        "size_bytes": 100, "free_bytes": 40, "used_bytes": 60,
        "lines": [{"name": "data stored", "bytes": 7, "later": "/hidden/line"}],
        "btrfs": {
            "devices_bytes": 100, "unallocated_bytes": 30,
            "data": chunks, "metadata": chunks, "system": chunks,
            "later": "/hidden/pool",
        },
        "divided_bytes": 7,
        "classes": [{
            "name": "work trees", "own_bytes": 5, "shared_bytes": 1,
            "roots": ["/hidden/trees"],
            "made_by": "the work broker", "for": "checkouts",
            "items": [
                {"name": "hidden-quest", "own_bytes": 3, "shared_bytes": 1, "later": "hidden"},
                {"name": "hidden-tree", "own_bytes": 2, "shared_bytes": 0},
            ],
            "later": "/hidden/class",
        }],
        "counted_at": 50.0,
        "count_notes": ["/hidden/trees/one wasn't counted", "/hidden/two neither"],
        "shared_between_classes_bytes": 1,
        "uncounted_bytes": 1,
        "swap_files": [{"path": "/hidden/swapfile", "bytes": 8, "used_bytes": 4}],
        "swap_peaks": [{
            "day": "2026-12-10", "used_bytes": 4, "on_disk_bytes": 3,
            "programs_bytes": 6, "later": "/hidden/peak",
        }],
        "written": [{
            "day": "2026-12-10", "swapped_out_bytes": 2, "later": "/hidden/day",
            "disks": [{
                "name": "nvme0n1", "written_bytes": 11, "discarded_bytes": 1,
                "used_percent": 3, "written_in_life_bytes": 99, "hours_on": 12,
                "later": "/hidden/drive",
            }],
        }],
        "store": {
            "at": 60.0, "store": "/hidden/store", "paths": 20, "bytes": 30,
            "kinds": [{
                "name": "generations", "roots": 4, "alone_bytes": 10, "shared_bytes": 5,
                "made_by": "a switch", "for": "rollbacks", "later": "/hidden/kind",
            }],
            "other_roots": [{
                "name": "/hidden/result", "roots": 1, "alone_bytes": 2, "shared_bytes": 1,
            }],
            "more_roots": 1, "more_alone_bytes": 1,
            "unrooted_paths": 2, "unrooted_bytes": 3,
            "shared_bytes": 5, "keeps_outputs": true,
        },
        "budgets": [{
            "on": "item", "class": "work trees", "item": "hidden-quest",
            "bytes": 3, "budget_bytes": 2, "over_bytes": 1,
            "last_within": "2026-12-08", "days_past_since": 2, "days_past": null,
            "past_each_day_since": null, "oldest_day_kept": "2026-12-01",
            "later": "/hidden/budget",
        }],
        "later": {"path": "/hidden/later"},
    })
}

/// What a record tells of `account()`: the fixture a page is drawn
/// against.
fn tells() -> Value {
    let chunks = json!({"chunks_bytes": 9, "stored_bytes": 7, "empty_bytes": 2});
    json!({
        "schema": "disk-guard.account/2",
        "size_bytes": 100, "free_bytes": 40, "used_bytes": 60,
        "lines": [{"name": "data stored", "bytes": 7}],
        "btrfs": {
            "devices_bytes": 100, "unallocated_bytes": 30,
            "data": chunks, "metadata": chunks, "system": chunks,
        },
        "divided_bytes": 7,
        "classes": [{
            "name": "work trees", "own_bytes": 5, "shared_bytes": 1,
            "made_by": "the work broker", "for": "checkouts",
            "items": [
                {"own_bytes": 3, "shared_bytes": 1},
                {"own_bytes": 2, "shared_bytes": 0},
            ],
        }],
        "counted_at": 50.0,
        "count_notes": 2,
        "shared_between_classes_bytes": 1,
        "uncounted_bytes": 1,
        "swap_files": [{"bytes": 8, "used_bytes": 4}],
        "swap_peaks": [{
            "day": "2026-12-10", "used_bytes": 4, "on_disk_bytes": 3, "programs_bytes": 6,
        }],
        "written": [{
            "day": "2026-12-10", "swapped_out_bytes": 2,
            "disks": [{
                "name": "nvme0n1", "written_bytes": 11, "discarded_bytes": 1,
                "used_percent": 3, "written_in_life_bytes": 99, "hours_on": 12,
            }],
        }],
        "store": {
            "at": 60.0, "paths": 20, "bytes": 30,
            "kinds": [{
                "name": "generations", "roots": 4, "alone_bytes": 10, "shared_bytes": 5,
                "made_by": "a switch", "for": "rollbacks",
            }],
            "other_roots": [{"roots": 1, "alone_bytes": 2, "shared_bytes": 1}],
            "more_roots": 1, "more_alone_bytes": 1,
            "unrooted_paths": 2, "unrooted_bytes": 3,
            "shared_bytes": 5, "keeps_outputs": true,
        },
        "budgets": [{
            "on": "item", "class": "work trees",
            "bytes": 3, "budget_bytes": 2, "over_bytes": 1,
            "last_within": "2026-12-08", "days_past_since": 2, "days_past": null,
            "past_each_day_since": null, "oldest_day_kept": "2026-12-01",
        }],
        "budgets_unread": false,
    })
}

// Asked over the socket, as a page asks: the record of a disk whose
// account says every field holds each size, day and declared word, and
// neither a path, a folder's name nor a field nothing here names.
#[test]
fn a_record_tells_no_path_and_no_folders_name() {
    let served = Served::saying(&[], &account());
    let records = served.listed();
    let [record] = records.as_slice() else {
        panic!("one disk served is one record, not {records:?}");
    };
    let mut wanted = tells();
    wanted["key"] = json!(served.key());
    wanted["kind"] = json!("disk-account");
    wanted["read_at"] = json!(100.0);
    assert_eq!(
        record, &wanted,
        "the record isn't the account less what names a place"
    );
    let mut unkeyed = record.clone();
    unkeyed["key"] = Value::Null;
    let said = unkeyed.to_string();
    assert!(
        !said.contains("hidden"),
        "a path or a folder's name reached the record: {said}"
    );
}

// The config's path opens the sentence that says why budgets weren't
// read, and the sentence is the command's to say: a record says only
// that they weren't.
#[test]
fn budgets_that_werent_read_are_told_as_that_and_not_as_why() {
    let mut account = account();
    account["budgets"] = Value::Null;
    account["budgets_unread"] = json!("/hidden/config.json: expected a value");
    let record = told::told(&account, &told::ACCOUNT);
    assert_eq!(
        (&record["budgets"], &record["budgets_unread"]),
        (&Value::Null, &json!(true)),
        "budgets that weren't read aren't told as none and that they weren't"
    );
}

// A field named as a number or a word that came to hold a list or an
// object would carry whatever that holds; one named as a list or an
// object that holds another shape has nothing to tell by.
#[test]
fn what_the_account_says_in_another_shape_than_is_named_is_told_as_nothing() {
    let mut account = account();
    account["size_bytes"] = json!({"path": "/hidden"});
    account["schema"] = json!(["/hidden"]);
    account["count_notes"] = json!("/hidden wasn't counted");
    account["classes"] = json!({"name": "/hidden"});
    account["store"] = Value::Null;
    account["swap_files"] = json!(["/hidden/swapfile"]);
    let record = told::told(&account, &told::ACCOUNT);
    for name in ["size_bytes", "schema", "count_notes", "classes", "store"] {
        assert_eq!(
            record[name],
            Value::Null,
            "{name} in a shape nothing names was told"
        );
    }
    assert_eq!(
        record["swap_files"],
        json!([null]),
        "a swap file said as a path was told"
    );
    assert!(
        !record.to_string().contains("hidden"),
        "a path reached the record through a shape nothing names: {record}"
    );
    let nothing = told::told(&json!(["/hidden"]), &told::ACCOUNT);
    assert_eq!(
        nothing,
        Value::Null,
        "an account that is no object was told"
    );
}
