//! What a record tells of the account: no path and no folder's name. A
//! folder beneath a home is named after the work in it, and a record is
//! read by whoever may open the socket and by any page a feed hands it
//! to.

use super::*;
use disk_guard::accounting::{NO_CLASS, SWAP};
use disk_guard::budgets::{Held, What};

/// What the guard holds `account()` to, each as the guard's own type
/// says one and in the order the guard says them: the disk's use
/// against its two lines, each class as the account lists them, then
/// what the classes share and what none has counted. There is one
/// for each thing the guard can hold to one, the count's own two rows
/// among the classes. The disk's use alone has days, of nine kept
/// with one day between that no guard ran: one line last within on a
/// day kept and one past on each, so neither count is the calendar's.
/// No row within its line holds half of it, and no two figures here
/// are alike but where one is the other, so what a page draws of a
/// row can't be taken for another figure of it. What a budget is on
/// is matched with no arm for the rest, so one the guard comes to
/// hold doesn't compile here until its days are said, which is where
/// to give it a row; the case that names each row holds that it has.
fn budgets() -> Vec<Value> {
    let item = What::Item {
        class: "work trees".to_owned(),
        name: "hidden-quest".to_owned(),
    };
    let held = [
        (What::Healthy, 58, 47),
        (What::Used, 58, 36),
        (What::Class(NO_CLASS.to_owned()), 3, 2),
        (What::Largest("caches".to_owned()), 5, 6),
        (item, 12, 10),
        (What::Class(SWAP.to_owned()), 8, 24),
        (What::Between, 2, 19),
        (What::Uncounted, 3, 1),
    ];
    let said = |(what, holds, may): (What, u64, u64)| {
        let (within, after, days, each, oldest) = match &what {
            What::Healthy => (Some("2026-12-07"), Some(2), None, None, Some("2026-12-01")),
            What::Used => (None, None, Some(9), Some("2026-12-01"), Some("2026-12-01")),
            What::Class(_)
            | What::Largest(_)
            | What::Item { .. }
            | What::Between
            | What::Uncounted => (None, None, None, None, None),
        };
        let mut said = Held { what, holds, may }.json();
        said["last_within"] = json!(within);
        said["days_past_since"] = json!(after);
        said["days_past"] = json!(days);
        said["past_each_day_since"] = json!(each);
        said["oldest_day_kept"] = json!(oldest);
        said["later"] = json!("/hidden/budget");
        said
    };
    held.into_iter().map(said).collect()
}

/// The classes the guard's answer holds, each with what it keeps
/// that nothing reads: none of what is in no class and of the swap
/// files, and of each declared class what its first folder keeps.
fn classes() -> Value {
    json!([{
        "name": NO_CLASS, "own_bytes": 3, "shared_bytes": 0, "kept_unread_bytes": 0,
        "roots": [], "made_by": "", "for": "", "items": [],
    }, {
        "name": "caches", "own_bytes": 9, "shared_bytes": 0, "kept_unread_bytes": 1,
        "roots": ["/hidden/caches"],
        "made_by": "go, npm and pnpm", "for": "what it fetched",
        "items": [
            {
                "name": "hidden-cache", "own_bytes": 5, "shared_bytes": 0,
                "kept_unread_bytes": 1,
            },
            {
                "name": "hidden-other", "own_bytes": 4, "shared_bytes": 0,
                "kept_unread_bytes": 0,
            },
        ],
    }, {
        "name": "work trees", "own_bytes": 20, "shared_bytes": 1, "kept_unread_bytes": 3,
        "roots": ["/hidden/trees"],
        "made_by": "agents' sessions, one for a piece of work", "for": "checkouts",
        "items": [
            {
                "name": "hidden-quest", "own_bytes": 12, "shared_bytes": 1,
                "kept_unread_bytes": 3, "later": "hidden",
            },
            {
                "name": "hidden-tree", "own_bytes": 8, "shared_bytes": 0,
                "kept_unread_bytes": 0,
            },
        ],
        "later": "/hidden/class",
    }, {
        "name": SWAP, "own_bytes": 8, "shared_bytes": 0, "kept_unread_bytes": 0,
        "roots": ["/hidden/swapfile"], "made_by": "", "for": "", "items": [],
    }])
}

/// An account with every field the command answers, each said
/// somewhere but a second kind's `made_by` and `for`, which the guard
/// leaves out where a kind declares none, and why the budgets weren't
/// read, which no account that says its budgets says. Every path in
/// it, every folder's name and every sentence that holds one has the
/// word `hidden`; a field the guard hasn't yet, `later`, is at each
/// depth. Its classes are in the count's order: what is in no class,
/// those declared by name, then swap files, the count's own two with
/// the empty words the guard says for a class nobody declared. Who
/// made the two declared classes and the first kind are words a
/// machine declares (../../../../disk-guard/nixos.nix), with their
/// apostrophes, commas and backticks, so a rule on what a word may
/// hold that told one of those as nothing fails here. Three
/// of its figures are other than the guard would work out from the
/// rest, so a reader that reckons one rather than reads it reads
/// another account: what is in use isn't the size less what is free,
/// what is divided isn't the data stored, and what no chunk holds
/// isn't the devices less the chunks. Each kind of chunk has three
/// figures of its own. The rest follow as the guard has them, and
/// what the rows hold sums to what is in use, as the page's tests
/// hold of any record.
fn account() -> Value {
    json!({
        "schema": "disk-guard.account/2",
        "path": "/hidden",
        "size_bytes": 100, "free_bytes": 40, "used_bytes": 58,
        "lines": [{"name": "data stored", "bytes": 44, "later": "/hidden/line"}],
        "btrfs": {
            "devices_bytes": 100, "unallocated_bytes": 37,
            "data": {"chunks_bytes": 50, "stored_bytes": 44, "empty_bytes": 6, "later": "x"},
            "metadata": {"chunks_bytes": 9, "stored_bytes": 7, "empty_bytes": 2, "later": "x"},
            "system": {"chunks_bytes": 3, "stored_bytes": 2, "empty_bytes": 1, "later": "x"},
            "later": "/hidden/pool",
        },
        "divided_bytes": 45,
        "classes": classes(),
        "counted_at": 50.0,
        "count_notes": ["/hidden/trees/one wasn't counted", "/hidden/two neither"],
        "shared_between_classes_bytes": 2,
        "kept_unread_bytes": 4,
        "uncounted_bytes": 3,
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
                "made_by": "root's `nix profile` and `nix-env`",
                "for": "rollbacks", "later": "/hidden/kind",
            }, {
                "name": "running", "roots": 2, "alone_bytes": 1, "shared_bytes": 0,
            }],
            "other_roots": [{
                "name": "/hidden/result", "roots": 1, "alone_bytes": 2, "shared_bytes": 1,
            }],
            "more_roots": 1, "more_alone_bytes": 1,
            "owners": [{
                "shape": "quest", "name": "hidden-quest", "roots": 3,
                "alone_bytes": 2, "shared_bytes": 1, "ended": "yes",
            }, {
                "shape": "folder", "name": "/hidden/folder", "roots": 1,
                "alone_bytes": 1, "shared_bytes": 0, "ended": "not said",
            }],
            "quests_unread": [
                "A folder of this account's hyphae couldn't be listed, so no owner is \
                 said to have ended: \"/hidden/quests\": Not a directory (os error 20).",
            ],
            "trees_unread": [
                "One of the places that say who holds this account's trees couldn't be \
                 read, so no tree is said to have ended: \"/hidden/cut\": Not a \
                 directory (os error 20).",
            ],
            "unrooted_paths": 2, "unrooted_bytes": 3,
            "shared_bytes": 5, "keeps_outputs": true,
        },
        "budgets": budgets(),
        "quests_unread_long": [
            "A hypha has been unread since 2026-12-01T00:00:00Z, and until it reads no \
             tree's builds are cleared as nobody's or as idle: \
             \"/hidden/quests/AAAAAA/README.md\" has a frontmatter that never closes.",
        ],
        "holders_measured_at": 70.0,
        "holders_owed_since": 80.0,
        "chunks_short": {
            "ended_at": 90, "unallocated_bytes": 1, "floor_bytes": 2,
            "unread": "/hidden/short: expected value at line 1 column 1",
        },
        "later": {"path": "/hidden/later"},
    })
}

/// The fields of a budget that a record tells, each by the name the
/// guard gives it: all but the folder one is on.
const TOLD_OF_A_BUDGET: [&str; 10] = [
    "on",
    "class",
    "bytes",
    "budget_bytes",
    "over_bytes",
    "last_within",
    "days_past_since",
    "days_past",
    "past_each_day_since",
    "oldest_day_kept",
];

/// What a record tells of `account()`, before the daemon adds what it
/// serves a record with: its key, its kind and when it was read. Of
/// each budget it is the fields named above as the guard says them
/// and no other, so one the guard's type comes to say is told here
/// only once it is named; the file says each by hand.
fn tells() -> Value {
    let told = |held: Value| {
        let named = TOLD_OF_A_BUDGET.map(|name| (name.to_owned(), held[name].clone()));
        Value::Object(named.into_iter().collect())
    };
    let budgets: Vec<Value> = budgets().into_iter().map(told).collect();
    json!({
        "size_bytes": 100, "free_bytes": 40, "used_bytes": 58,
        "lines": [{"name": "data stored", "bytes": 44}],
        "btrfs": {
            "devices_bytes": 100, "unallocated_bytes": 37,
            "data": {"chunks_bytes": 50, "stored_bytes": 44, "empty_bytes": 6},
            "metadata": {"chunks_bytes": 9, "stored_bytes": 7, "empty_bytes": 2},
            "system": {"chunks_bytes": 3, "stored_bytes": 2, "empty_bytes": 1},
        },
        "divided_bytes": 45,
        "classes": [{
            "name": NO_CLASS, "own_bytes": 3, "shared_bytes": 0, "kept_unread_bytes": 0,
            "made_by": "", "for": "", "items": [],
        }, {
            "name": "caches", "own_bytes": 9, "shared_bytes": 0, "kept_unread_bytes": 1,
            "made_by": "go, npm and pnpm", "for": "what it fetched",
            "items": [
                {"own_bytes": 5, "shared_bytes": 0, "kept_unread_bytes": 1},
                {"own_bytes": 4, "shared_bytes": 0, "kept_unread_bytes": 0},
            ],
        }, {
            "name": "work trees", "own_bytes": 20, "shared_bytes": 1, "kept_unread_bytes": 3,
            "made_by": "agents' sessions, one for a piece of work", "for": "checkouts",
            "items": [
                {"own_bytes": 12, "shared_bytes": 1, "kept_unread_bytes": 3},
                {"own_bytes": 8, "shared_bytes": 0, "kept_unread_bytes": 0},
            ],
        }, {
            "name": SWAP, "own_bytes": 8, "shared_bytes": 0, "kept_unread_bytes": 0,
            "made_by": "", "for": "", "items": [],
        }],
        "counted_at": 50.0,
        "count_notes": 2,
        "shared_between_classes_bytes": 2,
        "kept_unread_bytes": 4,
        "uncounted_bytes": 3,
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
                "made_by": "root's `nix profile` and `nix-env`", "for": "rollbacks",
            }, {
                "name": "running", "roots": 2, "alone_bytes": 1, "shared_bytes": 0,
            }],
            "other_roots": [{"roots": 1, "alone_bytes": 2, "shared_bytes": 1}],
            "more_roots": 1, "more_alone_bytes": 1,
            "owners": [{
                "shape": "quest", "roots": 3, "alone_bytes": 2, "shared_bytes": 1,
                "ended": "yes",
            }, {
                "shape": "folder", "roots": 1, "alone_bytes": 1, "shared_bytes": 0,
                "ended": "not said",
            }],
            "quests_unread": true,
            "trees_unread": true,
            "unrooted_paths": 2, "unrooted_bytes": 3,
            "shared_bytes": 5, "keeps_outputs": true,
        },
        "budgets": budgets,
        "budgets_unread": false,
        "quests_unread_long": true,
        "holders_measured_at": 70.0,
        "holders_owed_since": 80.0,
        "chunks_short": {
            "ended_at": 90, "unallocated_bytes": 1, "floor_bytes": 2, "unread": true,
        },
    })
}

/// The record the daemon serves of `account()` for the root, read at a
/// hundred seconds, kept as a file where the disk's page's own tests
/// read it: the page is drawn against a record as it is served, its
/// key, its kind and when it was read among its fields, and not
/// against one made by hand beside it.
const DRAWN: &str = include_str!("../../../../disk-guard/site/tests/daemons-record.json");

/// That file, read.
fn drawn() -> Value {
    match serde_json::from_str(DRAWN) {
        Ok(kept) => kept,
        Err(why) => panic!("the record the page's tests draw isn't JSON: {why}"),
    }
}

/// The record the daemon holds of the root once a whole read at a
/// hundred seconds answers `account()`: made by the daemon's own read,
/// as every record it serves is, so what it adds to the account, and
/// under which names, is what `serve.rs` adds and nothing written here.
fn served_of_the_root() -> Value {
    let folder = tempfile::tempdir().expect("the case has a folder");
    let set = Set::of_a_disk();
    locked(&set).answer = Some(account());
    let root = vec![PathBuf::from("/")];
    let (_shared, holder, _wakes) = serving(places(folder.path()), root, reads(&set));
    holder.read();
    let records = locked(&holder.last).records.clone();
    let [record] = records.as_slice() else {
        panic!("one disk read whole is one record, not {records:?}");
    };
    record.clone()
}

/// Each place `told` and `kept` differ, by the field's path and what
/// each says there, so a failure names the field to mend.
fn differs(told: &Value, kept: &Value, at: &str, into: &mut Vec<String>) {
    match (told, kept) {
        (Value::Object(told), Value::Object(kept)) => {
            let dot = if at.is_empty() { "" } else { "." };
            for (name, said) in told {
                let at = format!("{at}{dot}{name}");
                match kept.get(name) {
                    Some(kept) => differs(said, kept, &at, into),
                    None => into.push(format!("{at} is told as {said} and isn't in the file")),
                }
            }
            for (name, said) in kept {
                if !told.contains_key(name) {
                    into.push(format!(
                        "{at}{dot}{name} is {said} in the file and isn't told"
                    ));
                }
            }
        }
        (Value::Array(told), Value::Array(kept)) if told.len() == kept.len() => {
            for (nth, (told, kept)) in told.iter().zip(kept).enumerate() {
                differs(told, kept, &format!("{at}[{nth}]"), into);
            }
        }
        _ if told == kept => {}
        _ => into.push(format!("{at} is told as {told} and is {kept} in the file")),
    }
}

// The disk's page is drawn, in its own tests, against the record this
// suite holds the daemon to: one file both read, which is the record
// as served. A field the table comes to tell, or to tell another way,
// and one the daemon comes to add as it serves, or to add under
// another name, fails here until the file says it too, and the page's
// tests then read it.
#[test]
fn the_record_the_pages_tests_draw_is_the_one_served_here() {
    let mut differing = Vec::new();
    differs(&served_of_the_root(), &drawn(), "", &mut differing);
    assert!(
        differing.is_empty(),
        "what the daemon serves isn't what the page's tests draw, in \
         modules/disk-guard/site/tests/daemons-record.json: {}",
        differing.join("; ")
    );
}

// The match in `budgets()` asks only for the days of a thing the guard
// comes to hold, and a row taken from there and from the file at once
// would fail no other case: the page's tests would then draw no budget
// of that kind with every case green. So the file's rows are held by
// name, in the guard's order.
#[test]
fn the_record_has_a_budget_on_each_thing_the_guard_holds_to_one_in_its_order() {
    let drawn = drawn();
    let budgets = drawn["budgets"].as_array().expect("the file lists budgets");
    let on: Vec<String> = budgets
        .iter()
        .map(|held| match (held["on"].as_str(), held["class"].as_str()) {
            (Some(on), Some(class)) => format!("{on}: {class}"),
            (on, _) => on.unwrap_or("nothing").to_owned(),
        })
        .collect();
    assert_eq!(
        on,
        [
            "healthy".to_owned(),
            "used".to_owned(),
            format!("class: {NO_CLASS}"),
            "largest: caches".to_owned(),
            "item: work trees".to_owned(),
            format!("class: {SWAP}"),
            "shared_between_classes".to_owned(),
            "uncounted".to_owned(),
        ],
        "the record the page's tests draw no longer has a budget on each thing the guard \
         holds to one, as the guard orders them"
    );
}

/// Each field `said` holds, beneath `at`, as the guard's list spells
/// one: a member of a list as `[]`, a field of an object after a dot.
/// One that says nothing where it stands isn't held there: a field
/// said as nothing wherever it appears is one the page's tests never
/// draw a value of.
fn fields_of(said: &Value, at: &str, into: &mut BTreeSet<String>) {
    match said {
        Value::Object(fields) => {
            let dot = if at.is_empty() { "" } else { "." };
            for (name, said) in fields {
                fields_of(said, &format!("{at}{dot}{name}"), into);
            }
        }
        Value::Array(members) => {
            for member in members {
                fields_of(member, &format!("{at}[]"), into);
            }
        }
        Value::Null => {}
        _ => {
            into.insert(at.to_owned());
        }
    }
}

// A budget's days are said as nothing on every budget but the disk's
// use, and were on every budget the file had: counted as said, a field
// no record ever gave a value of passed the case below.
#[test]
fn a_field_said_only_as_nothing_is_none_the_file_says() {
    let mut held = BTreeSet::new();
    let said = json!({
        "never": null,
        "each": [{"once": null, "never": null, "always": 1}, {"once": "a day"}],
    });
    fields_of(&said, "", &mut held);
    let held: Vec<&str> = held.iter().map(String::as_str).collect();
    assert_eq!(
        held,
        ["each[].always", "each[].once"],
        "a field said as nothing wherever it stands is held as said, or one said once isn't"
    );
}

// The file is of an account that says every field, at every depth:
// the page's tests draw no field the file lacks. `account()` is made
// by hand and a field it leaves out is told of no record, so the
// table's own case can pass while the file falls behind the guard's
// list. Here each line of that list not marked as left out is a field
// of the file, however a record tells it: a word, a count and a
// whether are fields a page draws as a figure is. That the file has no
// other field wants no case here:
// it is the record served, which the case above holds, and the table
// tells only what the list names, which
// `each_field_the_command_answers_is_told_or_named_as_left_out` holds.
#[test]
fn the_record_the_pages_tests_draw_says_each_field_the_guards_list_names_as_told() {
    let mut kept = BTreeSet::new();
    fields_of(&drawn(), "", &mut kept);
    let missing: Vec<&str> = marked()
        .filter(|(field, mark)| *mark != "untold" && !kept.contains(*field))
        .map(|(field, _)| field)
        .collect();
    assert!(
        missing.is_empty(),
        "the guard's list names {missing:?} as told, which the record the page's tests draw \
         doesn't say: say each in `account()` and in the file"
    );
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
    // A guard that came to say the field of budgets it did read, as no,
    // as no words or as a list of none, says nothing went unread.
    for read in [Value::Null, json!(false), json!(""), json!([])] {
        account["budgets_unread"] = read.clone();
        let record = told::told(&account, &told::ACCOUNT);
        assert_eq!(
            record["budgets_unread"],
            json!(false),
            "budgets said as {read} are told as unread"
        );
    }
}

// A whole read that fails says why in the guard's words, which may name
// a kept file or a folder. Health goes to whoever asks it, with nothing
// trimmed, so it says the kind of failure and none of those words.
#[test]
fn a_read_that_failed_is_told_by_its_kind_and_not_in_the_guards_words() {
    let served = Served::saying(&[], &account());
    served.set(|set| set.fails = true);
    assert!(
        served.listed().is_empty(),
        "a read that failed left a record"
    );
    let here = served.root.path().display().to_string();
    let health = served.health();
    assert_eq!(
        health["sources"][&here],
        json!({"state": "not answering", "reason": "couldn't be read"}),
        "health doesn't say the disk's read failed, by the failure's kind alone"
    );
    assert!(
        !health.to_string().contains("hidden"),
        "the guard's words for a failed read reached health: {health}"
    );
}

/// The guard's own list of each field its account answers, at every
/// depth, which its suite holds to what the command says.
const ANSWERED: &str = include_str!("../../../../disk-guard/tests/guard/account_fields.txt");

/// Each field the guard's list names, with the mark that says how a
/// record tells it: none for a figure. Every case that reads the list
/// reads it here, so a change to how a line is written moves them all.
fn marked() -> impl Iterator<Item = (&'static str, &'static str)> {
    ANSWERED
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split_once(' ').unwrap_or((line, "")))
}

/// Each field `how` tells, beneath `at`, as the guard's list spells
/// one, with the mark the list gives how it's told.
fn named(how: &told::Told, at: &str, into: &mut Vec<(String, &'static str)>) {
    let mark = match how {
        told::Told::Fields(fields) => {
            for (name, how) in *fields {
                let dot = if at.is_empty() { "" } else { "." };
                named(how, &format!("{at}{dot}{name}"), into);
            }
            return;
        }
        told::Told::Each(how) => return named(how, &format!("{at}[]"), into),
        told::Told::Figure => "",
        told::Told::Word => "word",
        told::Told::Day => "day",
        told::Told::Count => "count",
        told::Told::Whether => "whether",
    };
    into.push((at.to_owned(), mark));
}

// The table follows the guard's answer through one list both suites
// read: the guard's fails when its command answers a field the list
// doesn't name, at any depth, or says one in another shape than its
// mark there allows, and this one until the table tells each field the
// list names as the list marks it, and none it marks as left out.
#[test]
fn each_field_the_command_answers_is_told_or_named_as_left_out() {
    let mut tells = Vec::new();
    named(&told::ACCOUNT, "", &mut tells);
    tells.sort();
    // A mark the list misspells, or a word after one, is a mark the
    // table gives no field, so the line fails here as one not told.
    let mut listed: Vec<(String, &str)> = marked()
        .filter(|(_, mark)| *mark != "untold")
        .map(|(field, mark)| (field.to_owned(), mark))
        .collect();
    listed.sort_unstable();
    assert_eq!(
        tells, listed,
        "what the table tells, and how, isn't each field the guard's list names as told \
         with its mark"
    );
    let untold: Vec<&str> = marked()
        .filter(|(_, mark)| *mark == "untold")
        .map(|(field, _)| field)
        .collect();
    assert_eq!(
        untold,
        [
            "schema",
            "path",
            "classes[].roots",
            "classes[].items[].name",
            "swap_files[].path",
            "store.store",
            "store.other_roots[].name",
            "store.owners[].name",
            "budgets[].item",
        ],
        "what a record leaves out isn't the nine fields the guide names"
    );
}

// A field named as a number or a word that came to hold a list or an
// object would carry whatever that holds, as a size's name would carry
// a sentence said under it and a word's a path; one named as a list or
// an object that holds another shape has nothing to tell by.
#[test]
fn what_the_account_says_in_another_shape_than_is_named_is_told_as_nothing() {
    let mut account = account();
    account["size_bytes"] = json!({"path": "/hidden"});
    account["counted_at"] = json!("/hidden wasn't counted");
    account["lines"] = json!([
        {"name": "/hidden/line", "bytes": "/hidden"},
        {"name": 7, "bytes": true},
    ]);
    account["count_notes"] = json!("/hidden wasn't counted");
    account["classes"] = json!({"name": "/hidden"});
    account["store"] = Value::Null;
    account["swap_files"] = json!(["/hidden/swapfile"]);
    // The account's guard keeps its peaks where any of its programs
    // may write, each under a key the command says as the day.
    account["swap_peaks"] = json!([
        {"day": "<b>hidden</b>", "used_bytes": 1},
        {"day": "2026-12-1O", "used_bytes": 2},
        {"day": 20_261_210, "used_bytes": 3},
        {"day": "2026-12-09/hidden", "used_bytes": 4},
        {"day": "2026/12/09", "used_bytes": 5},
        // No place in it, so told as a word would be.
        {"day": "hidden day", "used_bytes": 6},
    ]);
    // The account's other days, each a key of a kept file too: one
    // marked a word again, in the guard's list and the table at once,
    // would tell this.
    account["written"][0]["day"] = json!("hidden day");
    account["budgets"][0]["last_within"] = json!("hidden day");
    account["budgets"][0]["oldest_day_kept"] = json!("hidden day");
    account["budgets"][1]["past_each_day_since"] = json!("hidden day");
    let record = told::told(&account, &told::ACCOUNT);
    for name in [
        "size_bytes",
        "counted_at",
        "count_notes",
        "classes",
        "store",
    ] {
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
    assert_eq!(
        record["swap_peaks"],
        json!([
            {"day": null, "used_bytes": 1},
            {"day": null, "used_bytes": 2},
            {"day": null, "used_bytes": 3},
            {"day": null, "used_bytes": 4},
            {"day": null, "used_bytes": 5},
            {"day": null, "used_bytes": 6},
        ]),
        "text that is no day was told under a day's name"
    );
    let days = [
        &record["written"][0]["day"],
        &record["budgets"][0]["last_within"],
        &record["budgets"][0]["oldest_day_kept"],
        &record["budgets"][1]["past_each_day_since"],
    ];
    assert_eq!(
        days,
        [&Value::Null; 4],
        "text that is no day was told as a day of writing or a day of a budget's"
    );
    assert_eq!(
        record["lines"],
        json!([{"name": null, "bytes": null}, {"name": null, "bytes": true}]),
        "a word that is a path or a number, or text under a size's name, was told"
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
