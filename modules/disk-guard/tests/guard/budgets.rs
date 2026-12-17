//! What a disk's account is held to: each budget its machine declares
//! read beside what a made-up account holds, and what `disk-guard
//! account` says of them from the machine's config and the count kept.

use crate::accounting::{GIB, trees};
use disk_guard::accounting::{Account, Class, NO_CLASS, SWAP};
use disk_guard::budgets::{Held, Lines, What, held, need_a_count};
use disk_guard::config::Budgets;
use disk_guard::units::Size;
use std::path::PathBuf;

/// A 1,000 GiB disk with 700 GiB in use, counted: seven work trees
/// holding 40 GiB of their own, the largest 7 GiB and the smallest 1,
/// and 2 GiB that classes share, so 658 GiB that none has counted.
fn account() -> Account {
    Account {
        path: PathBuf::from("/"),
        size: 1_000 * GIB,
        free: 300 * GIB,
        pool: None,
        swap: Vec::new(),
        classes: vec![trees(7)],
        between: 2 * GIB,
        unread: None,
        counted_at: Some(1_796_850_000.0),
        notes: Vec::new(),
    }
}

/// Budgets on the work trees and on each of them.
fn budgets(trees: u64, each: u64) -> Budgets {
    let on = |bytes: u64| [("work trees".to_owned(), Size::Bytes(bytes))].into();
    Budgets {
        classes: on(trees),
        each: on(each),
        ..Budgets::default()
    }
}

/// The guard's budget for the disk's use alone.
fn budget(most: Size) -> Lines {
    Lines {
        budget: Some(most),
        ..NONE
    }
}

/// Neither of the guard's own lines.
const NONE: Lines = Lines {
    healthy: None,
    budget: None,
};

fn one(what: What, holds: u64, may: u64) -> Held {
    Held { what, holds, may }
}

fn item(name: &str) -> What {
    What::Item {
        class: "work trees".to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn each_budget_is_read_beside_what_it_is_on_holds_and_a_share_is_of_the_disk() {
    let trees = || "work trees".to_owned();
    let lines = Lines {
        healthy: Some(Size::Percent(30.0)),
        budget: Some(Size::Bytes(800 * GIB)),
    };
    let within = held(&account(), &budgets(40 * GIB, 7 * GIB), lines);
    let all = [
        one(What::Healthy, 700 * GIB, 700 * GIB),
        one(What::Used, 700 * GIB, 800 * GIB),
        one(What::Class(trees()), 40 * GIB, 40 * GIB),
        one(What::Largest(trees()), 7 * GIB, 7 * GIB),
    ];
    assert_eq!(within, all, "what holds all it may is within it");
    assert!(
        within.iter().all(|held| held.over() == 0),
        "none is past its budget: {within:?}"
    );
    let lines = Lines {
        healthy: Some(Size::Bytes(350 * GIB)),
        budget: Some(Size::Percent(60.0)),
    };
    let past = held(&account(), &budgets(30 * GIB, 5 * GIB), lines);
    let all = [
        one(What::Healthy, 700 * GIB, 650 * GIB),
        one(What::Used, 700 * GIB, 600 * GIB),
        one(What::Class(trees()), 40 * GIB, 30 * GIB),
        one(item("tree-1"), 7 * GIB, 5 * GIB),
        one(item("tree-2"), 6 * GIB, 5 * GIB),
    ];
    assert_eq!(
        past, all,
        "each folder past what one may hold is named, in place of the largest"
    );
    let over: Vec<u64> = past.iter().map(Held::over).collect();
    assert_eq!(over, [50 * GIB, 100 * GIB, 10 * GIB, 2 * GIB, GIB]);
}

#[test]
fn folders_past_what_one_may_hold_are_named_the_one_holding_most_first() {
    let mut kept_otherwise = account();
    kept_otherwise.classes[0].items.reverse();
    kept_otherwise.classes[0].items[5].own = 3 * GIB;
    let past = held(&kept_otherwise, &budgets(40 * GIB, 2 * GIB), NONE);
    let named: Vec<(What, u64)> = past[1..]
        .iter()
        .map(|held| (held.what.clone(), held.holds / GIB))
        .collect();
    let all = [
        (item("tree-1"), 7),
        (item("tree-3"), 5),
        (item("tree-4"), 4),
        (item("tree-2"), 3),
        (item("tree-5"), 3),
    ];
    assert_eq!(named, all, "by what each holds, then by name: {past:?}");
}

#[test]
fn what_classes_share_and_what_none_counted_are_held_to_budgets_of_their_own() {
    let budgets = Budgets {
        shared_between_classes: Some(Size::Bytes(GIB)),
        uncounted: Some(Size::Percent(70.0)),
        ..Budgets::default()
    };
    let all = [
        one(What::Between, 2 * GIB, GIB),
        one(What::Uncounted, 658 * GIB, 700 * GIB),
    ];
    assert_eq!(held(&account(), &budgets, NONE), all);
    assert_eq!(
        held(&account(), &Budgets::default(), NONE),
        [],
        "with no budget, nothing is held to one"
    );
    assert!(need_a_count(&budgets), "these are judged against a count");
    assert!(
        !need_a_count(&Budgets::default()),
        "the disk's use alone needs none"
    );
}

#[test]
fn the_counts_own_rows_are_held_to_a_budget_as_a_class_is() {
    let mut account = account();
    for (name, own) in [(NO_CLASS, 9 * GIB), (SWAP, 128 * GIB)] {
        account.classes.push(Class {
            name: name.to_owned(),
            own,
            ..Class::default()
        });
    }
    let on = |name: &str, bytes: u64| (name.to_owned(), Size::Bytes(bytes));
    let budgets = Budgets {
        classes: [on(NO_CLASS, 5 * GIB), on(SWAP, 128 * GIB)].into(),
        ..Budgets::default()
    };
    let all = [
        one(What::Class(NO_CLASS.to_owned()), 9 * GIB, 5 * GIB),
        one(What::Class(SWAP.to_owned()), 128 * GIB, 128 * GIB),
    ];
    assert_eq!(
        held(&account, &budgets, NONE),
        all,
        "what lies under no class's root is counted, and so no part of what none has counted"
    );
}

#[test]
fn a_disk_not_counted_is_held_to_its_use_alone_and_a_class_not_counted_to_nothing() {
    let mut uncounted = account();
    uncounted.counted_at = None;
    uncounted.classes.clear();
    let all = Budgets {
        uncounted: Some(Size::Bytes(GIB)),
        shared_between_classes: Some(Size::Bytes(GIB)),
        ..budgets(GIB, GIB)
    };
    let lines = Lines {
        healthy: Some(Size::Percent(25.0)),
        budget: Some(Size::Percent(10.0)),
    };
    assert_eq!(
        held(&uncounted, &all, lines),
        [
            one(What::Healthy, 700 * GIB, 750 * GIB),
            one(What::Used, 700 * GIB, 100 * GIB)
        ],
        "its use needs no count; all it stores would read as what no class has"
    );
    assert_eq!(held(&uncounted, &all, NONE), [], "and with none on its use");
    let mut since = budgets(40 * GIB, 7 * GIB);
    since.classes = [("caches".to_owned(), Size::Bytes(GIB))].into();
    since.each = [("caches".to_owned(), Size::Bytes(GIB))].into();
    assert_eq!(
        held(&account(), &since, NONE),
        [],
        "a class declared since the count is judged once it's counted"
    );
}

#[test]
fn a_class_that_counted_no_folder_apart_has_none_to_hold_to_what_each_may() {
    let mut whole = account();
    whole.classes[0].items.clear();
    let judged = held(&whole, &budgets(40 * GIB, GIB), NONE);
    assert_eq!(
        judged,
        [one(
            What::Class("work trees".to_owned()),
            40 * GIB,
            40 * GIB
        )],
        "no largest of nothing is said as within it"
    );
}

#[test]
fn a_budget_is_said_as_what_it_is_on_what_that_holds_what_it_may_and_how_far_past() {
    let said = |budgets: &Budgets, lines: Lines| -> Vec<serde_json::Value> {
        held(&account(), budgets, lines)
            .iter()
            .map(Held::json)
            .collect()
    };
    let row = |on: &str, class: Option<&str>, item: Option<&str>, holds: u64, may: u64| {
        serde_json::json!({
            "on": on, "class": class, "item": item, "bytes": holds * GIB,
            "budget_bytes": may * GIB, "over_bytes": holds.saturating_sub(may) * GIB,
        })
    };
    let trees = Some("work trees");
    let all = [
        row("used", None, None, 700, 600),
        row("class", trees, None, 40, 30),
        row("item", trees, Some("tree-1"), 7, 6),
    ];
    assert_eq!(
        said(&budgets(30 * GIB, 6 * GIB), budget(Size::Percent(60.0))),
        all
    );
    let healthy = Lines {
        healthy: Some(Size::Percent(40.0)),
        ..NONE
    };
    assert_eq!(
        said(&Budgets::default(), healthy),
        [row("healthy", None, None, 700, 600)],
        "what it may hold is what leaves that much free"
    );
    let all = [
        row("class", trees, None, 40, 50),
        row("largest", trees, None, 7, 8),
    ];
    assert_eq!(
        said(&budgets(50 * GIB, 8 * GIB), NONE),
        all,
        "one row for a class's folders while each is within it, so no figure is said twice"
    );
    let others = Budgets {
        shared_between_classes: Some(Size::Bytes(3 * GIB)),
        uncounted: Some(Size::Bytes(GIB)),
        ..Budgets::default()
    };
    let all = [
        row("shared_between_classes", None, None, 2, 3),
        row("uncounted", None, None, 658, 1),
    ];
    assert_eq!(said(&others, NONE), all);
}

#[cfg(target_os = "linux")]
mod said {
    use crate::accounting::{GIB, counted};
    use crate::cli::{Machine, write_file};
    use serde_json::Value;
    use std::fs;

    /// A machine whose guard counted its disk: seven work trees, the
    /// largest holding 7 GiB of its own, and three quests' scratch,
    /// the largest holding 3; and whose config holds the account to
    /// `budgets` and the disk's use to `used`, the guard's budget,
    /// beside the kibibyte free that leaves it healthy.
    fn held_to(budgets: &str, used: &str) -> Machine {
        let machine = Machine::new();
        let disk = disk_guard::pool::pool(&machine.root).unwrap();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let mut counted = counted(disk, 1_796_850_000.0);
        let mut scratch = crate::accounting::trees(3);
        "scratch".clone_into(&mut scratch.name);
        for item in &mut scratch.items {
            item.name = item.name.replace("tree", "quest");
        }
        counted.classes.push(scratch);
        disk_guard::accounting::keep(&machine.env.system_state, counted).unwrap();
        write_file(&machine.env.system_config, &config(budgets, used));
        machine
    }

    /// A machine's config holding its account to `budgets` and its
    /// disks' use to `used`, and healthy while a kibibyte is free, by
    /// the key machines set before the band was renamed: so the disk
    /// the test runs on is healthy however full it is.
    fn config(budgets: &str, used: &str) -> String {
        format!(
            r#"{{"version": 1, "scope": "system", "boot": "/boot", "budget": {used},
                 "bands": {{"pressure": "1KiB"}},
                 "account": {{"budgets": {budgets}, "classes": {{
                   "work trees": {{"roots": ["/home/u/trees"], "each": true}},
                   "scratch": {{"roots": ["/home/u/scratch"], "each": true}}}}}},
                 "sources": {{"cores": {{"kind": "coredumps",
                                        "path": "/var/lib/systemd/coredump"}}}}}}"#
        )
    }

    /// What `disk-guard account` says of the machine's disk, with
    /// `flags`, having ended well and said nothing amiss.
    fn account(machine: &Machine, flags: &str) -> String {
        let (code, out, err) = machine.run(&format!("account {flags}{}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        out
    }

    /// The rows of the table of budgets in what an account said in
    /// words, each as its cells: no row of another table among them.
    fn table(out: &str) -> Vec<Vec<String>> {
        let from = out.find("HELD TO A BUDGET").expect("the table of budgets");
        let rows = out[from..].lines().skip(1);
        rows.take_while(|line| !line.trim().is_empty())
            .map(|line| line.split("  ").filter(|cell| !cell.is_empty()))
            .map(|cells| cells.map(|cell| cell.trim().to_owned()).collect())
            .collect()
    }

    #[test]
    fn an_account_as_json_says_each_budget_and_each_folder_past_what_one_may_hold() {
        let machine = held_to(
            r#"{"classes": {"work trees": "50GiB"},
                "each": {"work trees": "5GiB", "scratch": "3GiB"}}"#,
            "null",
        );
        let out = account(&machine, "--json ");
        let said: Value = serde_json::from_str(&out).unwrap();
        let rows = said["budgets"].as_array().unwrap();
        let on: Vec<(&str, &str, u64)> = rows
            .iter()
            .map(|row| {
                let over = row["over_bytes"].as_u64().unwrap();
                let class = row["class"].as_str().unwrap_or("the disk");
                (
                    class,
                    row["item"].as_str().or(row["on"].as_str()).unwrap(),
                    over,
                )
            })
            .collect();
        let all = [
            ("the disk", "healthy", 0),
            ("work trees", "class", 0),
            ("work trees", "tree-1", 2 * GIB),
            ("work trees", "tree-2", GIB),
            ("scratch", "largest", 0),
        ];
        assert_eq!(on, all, "{out}");
        let size = said["size_bytes"].as_u64().unwrap();
        assert_eq!(
            rows[0]["budget_bytes"],
            size - 1024,
            "what leaves it healthy"
        );
        assert_eq!(rows[0]["bytes"], said["used_bytes"], "{out}");
        assert_eq!(said["budgets_unread"], Value::Null, "{out}");
    }

    #[test]
    fn an_account_in_words_lists_what_is_held_to_a_budget_and_says_how_many_are_past() {
        let machine = held_to(
            r#"{"classes": {"work trees": "30GiB"}, "shared_between_classes": "3GiB",
                "uncounted": "1KiB",
                "each": {"work trees": "5GiB", "scratch": "2GiB"}}"#,
            r#""1KiB""#,
        );
        let out = account(&machine, "");
        let rows = table(&out);
        let said: Vec<Vec<&str>> = rows
            .iter()
            .map(|row| row.iter().map(String::as_str).collect())
            .collect();
        assert_eq!(said[0][0], "the disk, to stay healthy", "{out}");
        assert_eq!(said[0].len(), 3, "which it is, with a kibibyte free: {out}");
        assert_eq!(said[1][0], "the disk, by the guard's budget", "{out}");
        assert_eq!(said[1][2], "1.0 KiB", "what it may hold: {out}");
        let rest = [
            vec!["work trees", "40.0 GiB", "30.0 GiB", "10.0 GiB"],
            vec!["work trees: tree-1", "7.0 GiB", "5.0 GiB", "2.0 GiB"],
            vec!["work trees: tree-2", "6.0 GiB", "5.0 GiB", "1.0 GiB"],
            vec!["scratch: quest-1", "3.0 GiB", "2.0 GiB", "1.0 GiB"],
            vec!["shared between classes", "2.0 GiB", "3.0 GiB"],
        ];
        assert_eq!(said[2..7], rest, "{out}");
        assert_eq!(said[7][0], "not yet counted", "{out}");
        assert_eq!(
            said.len(),
            8,
            "and no row for a largest that is listed: {out}"
        );
        assert_eq!(said[1].len(), 4, "past the guard's budget: {out}");
        // What isn't counted is the disk this case runs on less what
        // the count holds, so whether that is past its kibibyte is
        // the machine's to say; the five the case makes are past on any.
        let past = 5 + usize::from(said[7].len() == 4);
        let counted = format!("{past} hold more than their machine says they may.");
        for said in [
            "MAY HOLD",
            "OVER BY",
            counted.as_str(),
            "The classes are as last counted",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
    }

    #[test]
    fn folders_past_the_first_five_of_each_class_are_counted_class_by_class() {
        let machine = held_to(
            r#"{"each": {"work trees": "1024", "scratch": "1024"}}"#,
            "null",
        );
        let rows = table(&account(&machine, ""));
        let named: Vec<&str> = rows[1..].iter().map(|row| row[0].as_str()).collect();
        let all = [
            "work trees: tree-1",
            "work trees: tree-2",
            "work trees: tree-3",
            "work trees: tree-4",
            "work trees: tree-5",
            "work trees: 2 more past it",
            "scratch: quest-1",
            "scratch: quest-2",
            "scratch: quest-3",
        ];
        assert_eq!(named, all, "one class's count doesn't run on into the next");
    }

    #[test]
    fn folders_within_what_each_may_hold_are_said_as_the_largest_of_them() {
        let within = held_to(r#"{"each": {"work trees": "7GiB"}}"#, "null");
        let out = account(&within, "");
        let all = [vec!["work trees: the largest", "7.0 GiB", "7.0 GiB"]];
        assert_eq!(table(&out)[1..], all, "{out}");
        assert!(
            out.contains("Each is within what its machine says it may hold."),
            "{out}"
        );
        assert!(
            !out.contains("as last counted"),
            "nothing waits on a count: {out}"
        );
    }

    #[test]
    fn a_machine_with_no_budget_says_its_healthy_line_alone_and_one_with_no_config_none() {
        let none = held_to("{}", "null");
        let out = account(&none, "");
        let rows = table(&out);
        assert_eq!(rows.len(), 1, "the guard's own line alone: {out}");
        assert_eq!(rows[0][0], "the disk, to stay healthy", "{out}");
        assert!(!out.contains("judged"), "{out}");
        fs::remove_file(&none.env.system_config).unwrap();
        let out = account(&none, "--json ");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["budgets"], serde_json::json!([]), "{out}");
        let out = account(&none, "");
        assert!(!out.contains("HELD TO A BUDGET"), "nor in words: {out}");
    }

    #[test]
    fn a_config_that_wont_read_is_said_as_that_and_not_as_a_machine_within_its_means() {
        let machine = held_to(r#"{"classes": {"work trees": "1GiB"}}"#, "null");
        write_file(&machine.env.system_config, "{ not a config");
        let out = account(&machine, "");
        assert!(!out.contains("HELD TO A BUDGET"), "{out}");
        assert!(
            out.contains("couldn't be read, so nothing here is judged against it"),
            "{out}"
        );
        let out = account(&machine, "--json ");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["budgets"], Value::Null, "not an empty list: {out}");
        let why = said["budgets_unread"].as_str().unwrap();
        let config = machine.env.system_config.display().to_string();
        assert!(why.starts_with(&config), "it names the file: {why}");
        fs::remove_file(&machine.env.system_config).unwrap();
        fs::create_dir(&machine.env.system_config).unwrap();
        let out = account(&machine, "--json ");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["budgets"], Value::Null, "one that isn't a file: {out}");
    }

    /// What a guard keeps of the machine's disk at the machine's root:
    /// `days`, each a day and the least it had in use then. Beside it,
    /// days that aren't that disk's to say, each with the disk within
    /// any line: a place kept on another disk, and one kept on this
    /// disk's number that is on another disk now.
    fn least_of(machine: &Machine, days: &[(&str, u64)]) -> String {
        use disk_guard::least::{Least, Place};
        let disk = disk_guard::pool::pool(&machine.root).unwrap();
        let place = |disk: u64, days: &[(&str, u64)]| Place {
            disk,
            days: days
                .iter()
                .map(|(day, least)| ((*day).to_owned(), *least))
                .collect(),
            ..Place::default()
        };
        let own = machine.root.to_str().unwrap().to_owned();
        let elsewhere = "/dev".to_owned();
        assert_ne!(
            disk_guard::pool::pool(std::path::Path::new(&elsewhere)).unwrap(),
            disk,
            "the case needs a place on another disk"
        );
        let within = [("2026-12-05", 0)];
        let kept = Least {
            places: [
                (own, place(disk, days)),
                ("/".to_owned(), place(disk + 1, &within)),
                (elsewhere, place(disk, &within)),
            ]
            .into(),
            ..Least::default()
        };
        serde_json::to_string(&kept).unwrap()
    }

    /// Has the machine's guard have kept `days` of the machine's disk.
    fn kept_least(machine: &Machine, days: &[(&str, u64)]) {
        let file = machine.env.system_state.join(disk_guard::least::FILE);
        write_file(&file, &least_of(machine, days));
    }

    /// What a row of the account's `budgets` says of since when: the
    /// last day within its line, the oldest day kept, and how many
    /// days kept it was past it.
    type Said = (Value, Value, Value);

    /// The first two of the account's `budgets`, the disk's use against
    /// the guard's own lines, each as what it says of since when. The
    /// count of days past is under one of two names, each null where
    /// the other holds, and the name a release before gave the oldest
    /// day where no day kept was within still says it, and only then.
    fn since(machine: &Machine) -> Vec<Said> {
        let out = account(machine, "--json ");
        let said: Value = serde_json::from_str(&out).unwrap();
        let rows = said["budgets"].as_array().unwrap();
        let since = |row: &Value| {
            let field = |name: &str| row.get(name).cloned().expect(name);
            let (within, oldest) = (field("last_within"), field("oldest_day_kept"));
            let (after, each) = (field("days_past_since"), field("days_past"));
            let named = field("past_each_day_since");
            let past = if within.is_null() {
                assert_eq!(after, Value::Null, "none kept since a day it has not");
                assert_eq!(named, oldest, "the oldest, by its first name too");
                each
            } else {
                assert_eq!(each, Value::Null, "one meaning: no day kept was within");
                assert_eq!(named, Value::Null, "nor is each day kept past it");
                after
            };
            (within, oldest, past)
        };
        for row in &rows[2..] {
            let none = (Value::Null, Value::Null, Value::Null);
            assert_eq!(since(row), none, "no day is a class's");
        }
        rows[..2].iter().map(since).collect()
    }

    #[test]
    fn a_disk_past_a_line_says_the_last_day_it_was_within_it_or_how_many_days_it_wasnt() {
        let budgets = r#"{"classes": {"work trees": "1GiB"}}"#;
        let machine = held_to(budgets, r#""1KiB""#);
        let none = (Value::Null, Value::Null, Value::Null);
        assert_eq!(
            since(&machine),
            [none.clone(), none.clone()],
            "with no day kept, since when isn't said"
        );
        let out = account(&machine, "");
        assert!(!out.contains("The disk was last within"), "{out}");
        assert!(!out.contains("The disk was past"), "{out}");
        assert!(!out.contains("UTC"), "{out}");
        kept_least(&machine, &[("2026-12-01", 1024), ("2026-12-02", u64::MAX)]);
        let day = Value::from("2026-12-01");
        let within = |after: u64| (day.clone(), day.clone(), Value::from(after));
        assert_eq!(
            since(&machine),
            [none.clone(), within(1)],
            "healthy and so with no since, and past its budget since a day"
        );
        let out = account(&machine, "").replace('\n', " ");
        let last = "The disk was last within the guard's budget on 2026-12-01, and past it on \
                    the one day kept since. Days are UTC's.";
        assert!(out.contains(last), "{out}");
        assert!(!out.contains("what leaves it healthy"), "{out}");
        // A day no guard ran has no reading: the days kept since are
        // counted, so a gap among them shows. No day here is after
        // the newest the cases before it read, so the clock they need
        // is no later.
        let gap = [
            ("2026-12-01", 1024),
            ("2026-12-02", u64::MAX),
            ("2026-12-05", u64::MAX),
        ];
        kept_least(&machine, &gap);
        assert_eq!(since(&machine), [none.clone(), within(2)], "two kept since");
        let out = account(&machine, "").replace('\n', " ");
        let last = "The disk was last within the guard's budget on 2026-12-01, and past it on \
                    each of the 2 days kept since. Days are UTC's.";
        assert!(out.contains(last), "{out}");
        kept_least(&machine, &[("2026-11-20", 1025), ("2026-12-02", u64::MAX)]);
        let each = (Value::Null, Value::from("2026-11-20"), Value::from(2));
        assert_eq!(since(&machine), [none.clone(), each], "never within it");
        let out = account(&machine, "").replace('\n', " ");
        let past = "The disk was past the guard's budget on each of the 2 days its use is \
                    kept for, the oldest 2026-11-20. Days are UTC's.";
        assert!(out.contains(past), "{out}");
        kept_least(&machine, &[("2026-12-02", u64::MAX)]);
        let one = (Value::Null, Value::from("2026-12-02"), Value::from(1));
        assert_eq!(since(&machine), [none.clone(), one], "one day kept");
        let out = account(&machine, "").replace('\n', " ");
        let past = "The disk was past the guard's budget on 2026-12-02, the one day its use \
                    is kept for. Days are UTC's.";
        assert!(out.contains(past), "{out}");
        // A day after today, which a clock set ahead for a beat leaves,
        // isn't read: the day before it stands as the newest.
        kept_least(&machine, &[("2026-12-01", 1024), ("9999-01-01", 0)]);
        assert_eq!(
            since(&machine),
            [none.clone(), within(0)],
            "not the year 9999"
        );
        let out = account(&machine, "").replace('\n', " ");
        let last = "The disk was last within the guard's budget on 2026-12-01. Days are UTC's.";
        assert!(out.contains(last), "{out}");
        // Within its budget, the same days say nothing of it.
        write_file(&machine.env.system_config, &config(budgets, r#""100%""#));
        assert_eq!(since(&machine), [none.clone(), none], "within both");
        let out = account(&machine, "");
        assert!(!out.contains("The disk was"), "{out}");
    }

    #[test]
    fn a_day_the_accounts_own_guard_alone_kept_is_read_beside_the_machines() {
        let machine = held_to("{}", r#""1KiB""#);
        kept_least(&machine, &[("2026-12-02", u64::MAX)]);
        // A home on a disk of its own is watched by its account's guard
        // alone, which keeps its days in the account's state folder.
        let file = machine.env.state.join(disk_guard::least::FILE);
        write_file(&file, &least_of(&machine, &[("2026-12-01", 1024)]));
        let day = Value::from("2026-12-01");
        let within = (day.clone(), day, Value::from(1));
        assert_eq!(since(&machine)[1], within, "the day its own guard kept");
    }

    #[test]
    fn a_disk_no_longer_healthy_says_since_when_beside_its_budget() {
        let machine = held_to("{}", r#""4KiB""#);
        let healthy = r#""pressure": "1KiB""#;
        let never = r#""pressure": "100%", "target": "100%""#;
        let unhealthy = config("{}", r#""4KiB""#).replace(healthy, never);
        assert!(unhealthy.contains(never), "{unhealthy}");
        write_file(&machine.env.system_config, &unhealthy);
        kept_least(&machine, &[("2026-12-03", 0), ("2026-12-04", 4096)]);
        let oldest = Value::from("2026-12-03");
        let healthy = (oldest.clone(), oldest.clone(), Value::from(1));
        let budget = (Value::from("2026-12-04"), oldest, Value::from(0));
        assert_eq!(since(&machine), [healthy, budget], "each by its own line");
        let out = account(&machine, "").replace('\n', " ");
        let both = "The disk was last within what leaves it healthy on 2026-12-03, and past \
                    it on the one day kept since. The disk was last within the guard's budget \
                    on 2026-12-04. Days are UTC's.";
        assert!(out.contains(both), "{out}");
    }

    #[test]
    fn a_disk_not_counted_is_held_to_its_use_and_says_its_classes_wait_on_a_count() {
        let machine = held_to(r#"{"classes": {"work trees": "1GiB"}}"#, r#""1KiB""#);
        fs::remove_file(machine.env.system_state.join("account.json")).unwrap();
        let out = account(&machine, "");
        let rows = table(&out);
        let named: Vec<&str> = rows.iter().map(|row| row[0].as_str()).collect();
        let lines = [
            "the disk, to stay healthy",
            "the disk, by the guard's budget",
        ];
        assert_eq!(named, lines, "{out}");
        for said in [
            "One holds more than its machine says it may.",
            "What its classes may hold isn't judged until the machine's guard has counted",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
        assert!(
            !out.contains("as last counted"),
            "its use is as it is now: {out}"
        );
        write_file(&machine.env.system_config, &config("{}", r#""1KiB""#));
        let out = account(&machine, "");
        assert!(!out.contains("isn't judged"), "nothing of its waits: {out}");
    }
}
