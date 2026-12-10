//! What a disk's account is held to: each budget its machine declares
//! read beside what a made-up account holds, and what `disk-guard
//! account` says of them from the machine's config and the count kept.

use crate::accounting::{GIB, trees};
use disk_guard::accounting::Account;
use disk_guard::budgets::{Held, What, held};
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
        counted_at: Some(1_796_850_000.0),
        notes: Vec::new(),
    }
}

/// Budgets on the disk's use, on the work trees and on each of them.
fn budgets(used: Size, trees: u64, each: u64) -> Budgets {
    let on = |bytes: u64| [("work trees".to_owned(), Size::Bytes(bytes))].into();
    Budgets {
        used: Some(used),
        classes: on(trees),
        each: on(each),
        ..Budgets::default()
    }
}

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
    let within = held(&account(), &budgets(Size::Percent(70.0), 40 * GIB, 7 * GIB));
    let all = [
        one(What::Used, 700 * GIB, 700 * GIB),
        one(What::Class(trees()), 40 * GIB, 40 * GIB),
        one(What::Largest(trees()), 7 * GIB, 7 * GIB),
    ];
    assert_eq!(within, all, "what holds all it may is within it");
    assert!(
        within.iter().all(|held| held.over() == 0),
        "none is past its budget: {within:?}"
    );
    let past = held(&account(), &budgets(Size::Percent(60.0), 30 * GIB, 5 * GIB));
    let all = [
        one(What::Used, 700 * GIB, 600 * GIB),
        one(What::Class(trees()), 40 * GIB, 30 * GIB),
        one(What::Largest(trees()), 7 * GIB, 5 * GIB),
        one(item("tree-1"), 7 * GIB, 5 * GIB),
        one(item("tree-2"), 6 * GIB, 5 * GIB),
    ];
    assert_eq!(past, all, "each folder past what one may hold is named");
    let over: Vec<u64> = past.iter().map(Held::over).collect();
    assert_eq!(over, [100 * GIB, 10 * GIB, 2 * GIB, 2 * GIB, GIB]);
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
    assert_eq!(held(&account(), &budgets), all);
    assert_eq!(
        held(&account(), &Budgets::default()),
        [],
        "with no budget, nothing is held to one"
    );
}

#[test]
fn a_disk_not_counted_or_a_class_the_count_doesnt_hold_is_held_to_nothing() {
    let mut uncounted = account();
    uncounted.counted_at = None;
    uncounted.classes.clear();
    let all = Budgets {
        uncounted: Some(Size::Bytes(GIB)),
        ..budgets(Size::Percent(10.0), GIB, GIB)
    };
    assert_eq!(
        held(&uncounted, &all),
        [],
        "all it stores would read as what no class has"
    );
    let mut since = budgets(Size::Percent(70.0), 40 * GIB, 7 * GIB);
    since.classes = [("caches".to_owned(), Size::Bytes(GIB))].into();
    since.each = [("caches".to_owned(), Size::Bytes(GIB))].into();
    let judged = held(&account(), &since);
    assert_eq!(
        judged,
        [one(What::Used, 700 * GIB, 700 * GIB)],
        "a class declared since the count is judged once it's counted"
    );
}

#[test]
fn a_class_that_counts_each_apart_and_holds_none_has_a_largest_of_nothing() {
    let mut empty = account();
    empty.classes[0].items.clear();
    let judged = held(&empty, &budgets(Size::Percent(70.0), 40 * GIB, GIB));
    let largest = one(What::Largest("work trees".to_owned()), 0, GIB);
    assert_eq!(judged[2], largest, "{judged:?}");
    assert_eq!(judged.len(), 3, "and no folder is past it: {judged:?}");
}

#[test]
fn a_budget_is_said_as_what_it_is_on_what_that_holds_what_it_may_and_how_far_past() {
    let past = held(&account(), &budgets(Size::Percent(60.0), 30 * GIB, 6 * GIB));
    let said: Vec<serde_json::Value> = past.iter().map(Held::json).collect();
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
        row("largest", trees, None, 7, 6),
        row("item", trees, Some("tree-1"), 7, 6),
    ];
    assert_eq!(said, all);
    let others = Budgets {
        shared_between_classes: Some(Size::Bytes(3 * GIB)),
        uncounted: Some(Size::Bytes(GIB)),
        ..Budgets::default()
    };
    let said: Vec<serde_json::Value> = held(&account(), &others).iter().map(Held::json).collect();
    let all = [
        row("shared_between_classes", None, None, 2, 3),
        row("uncounted", None, None, 658, 1),
    ];
    assert_eq!(said, all);
}

#[cfg(target_os = "linux")]
mod said {
    use crate::accounting::{GIB, counted};
    use crate::cli::{Machine, write_file};
    use serde_json::Value;
    use std::fs;

    /// A machine whose guard counted its disk: seven work trees, the
    /// largest holding 7 GiB of its own, and whose config holds the
    /// account to `budgets`.
    fn held_to(budgets: &str) -> Machine {
        let machine = Machine::new();
        let disk = disk_guard::pool::pool(&machine.root).unwrap();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let state = &machine.env.system_state;
        disk_guard::accounting::keep(state, counted(disk, 1_796_850_000.0)).unwrap();
        let config = format!(
            r#"{{"version": 1, "scope": "system", "boot": "/boot",
                 "account": {{"budgets": {budgets}, "classes": {{
                   "work trees": {{"roots": ["/home/u/trees"], "each": true}}}}}},
                 "sources": {{"cores": {{"kind": "coredumps",
                                        "path": "/var/lib/systemd/coredump"}}}}}}"#
        );
        write_file(&machine.env.system_config, &config);
        machine
    }

    #[test]
    fn an_account_as_json_says_each_budget_and_each_folder_past_what_one_may_hold() {
        let machine =
            held_to(r#"{"classes": {"work trees": "50GiB"}, "each": {"work trees": "5GiB"}}"#);
        let (code, out, err) = machine.run(&format!("account --json {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said: Value = serde_json::from_str(&out).unwrap();
        let rows = said["budgets"].as_array().unwrap();
        let on: Vec<(&str, u64)> = rows
            .iter()
            .map(|row| {
                let over = row["over_bytes"].as_u64().unwrap();
                (row["item"].as_str().or(row["on"].as_str()).unwrap(), over)
            })
            .collect();
        let all = [
            ("class", 0),
            ("largest", 2 * GIB),
            ("tree-1", 2 * GIB),
            ("tree-2", GIB),
        ];
        assert_eq!(on, all, "{out}");
    }

    #[test]
    fn an_account_in_words_lists_what_is_held_to_a_budget_and_says_how_many_are_past() {
        let machine =
            held_to(r#"{"classes": {"work trees": "30GiB"}, "each": {"work trees": "5GiB"}}"#);
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        for said in [
            "HELD TO A BUDGET",
            "MAY HOLD",
            "OVER BY",
            "work trees: tree-1",
            "work trees: tree-2",
            "3 hold more than their machine says they may.",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
        assert!(
            !out.contains("the largest"),
            "the largest is the first folder listed: {out}"
        );
        let machine = held_to(r#"{"each": {"work trees": "1024"}}"#);
        let (_, out, _) = machine.run(&format!("account {}", machine.root.display()));
        assert!(
            out.contains("work trees: 2 more past it"),
            "those past the first five are counted: {out}"
        );
        let within = held_to(r#"{"each": {"work trees": "7GiB"}}"#);
        let (_, out, _) = within.run(&format!("account {}", within.root.display()));
        for said in [
            "work trees: the largest",
            "Each is within what its machine says it may hold.",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
    }

    #[test]
    fn a_machine_with_no_budget_or_no_config_of_its_own_has_none_said() {
        let none = held_to("{}");
        let (_, out, _) = none.run(&format!("account {}", none.root.display()));
        assert!(!out.contains("HELD TO A BUDGET"), "{out}");
        fs::remove_file(&none.env.system_config).unwrap();
        let (code, out, err) = none.run(&format!("account --json {}", none.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["budgets"], serde_json::json!([]), "{out}");
    }
}
