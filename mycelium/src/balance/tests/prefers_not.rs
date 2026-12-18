//! A machine's row names each taint it declares that only prefers
//! not, by its key, and the sentences under the table say each:
//! placement weighs such a taint whatever its key, so a row that said
//! one only by the cordon's key showed a machine kept off new work as
//! one that should be taking it.

use serde_json::{Value, json};

use super::{machine, now, read};
use crate::declared::{Effect, Taint};
use crate::facts::Machine;
use crate::placement;

/// A taint by `key` that says `why`.
fn taint(key: &str, effect: Effect, why: &str) -> Taint {
    Taint {
        key: key.to_owned(),
        effect,
        why: why.to_owned(),
    }
}

/// A machine with room that declares `taints`.
fn declaring(name: &str, taints: Vec<Taint>) -> Machine {
    let mut one = machine(name, 16, 64, 40, 4.6, 20);
    one.declared.get_or_insert_with(Default::default).taints = taints;
    one
}

/// What the row of `name` says under `prefers_not` in a reading of
/// `realm`, as `-o json` prints it.
fn prefers_not(realm: &[Machine], name: &str) -> Option<Value> {
    let said = serde_json::to_value(read(realm, &[], now())).expect("a reading");
    let rows = said["machines"].as_array().expect("its rows");
    let row = rows.iter().find(|row| row["machine"] == name);
    row.expect("the machine").get("prefers_not").cloned()
}

const UNFED: &str = "holds no cache credential since 2026-11-15T10:00:00Z";

#[test]
fn a_row_names_each_taint_its_machine_declares_that_prefers_not_by_its_key() {
    let realm = [
        machine("kestrel", 16, 64, 40, 4.6, 20),
        declaring(
            "tern",
            vec![
                taint("no-cache", Effect::PreferNot, UNFED),
                taint(
                    placement::CORDONED,
                    Effect::PreferNot,
                    "it is being emptied",
                ),
                taint("fleets", Effect::PreferNot, "no fleets here"),
            ],
        ),
        // One that refuses says what it would rather not all the same:
        // lifting the refusal leaves the machine weighed down still.
        declaring(
            "wren",
            vec![
                taint("stepping", Effect::Never, "not yet ready"),
                taint("no-cache", Effect::PreferNot, UNFED),
            ],
        ),
        // Past its processors, which placement weighs as a taint the
        // node lays itself: the row's own figures say that.
        machine("osprey", 16, 64, 40, 86.0, 20),
    ];
    assert_eq!(
        prefers_not(&realm, "tern"),
        Some(json!([
            {"key": "no-cache", "why": UNFED},
            {"key": "fleets", "why": "no fleets here"},
        ])),
        "each by its key and why, as declared, the cordon's under its own name"
    );
    assert_eq!(
        prefers_not(&realm, "wren"),
        Some(json!([{"key": "no-cache", "why": UNFED}])),
        "said beside what it refuses by"
    );
    for other in ["kestrel", "osprey"] {
        assert_eq!(
            prefers_not(&realm, other),
            None,
            "{other} declares none, so its row says nothing of one"
        );
    }
}

// A key and a why are the machine's own free text, and it may declare
// any number, so the row keeps a bounded part of each and of them all.
#[test]
fn a_row_keeps_a_bounded_part_of_what_its_machine_prefers_not() {
    let long = declaring(
        "tern",
        vec![taint(
            "no-\u{1b}[31mcache",
            Effect::PreferNot,
            &"x".repeat(121),
        )],
    );
    assert_eq!(
        prefers_not(&[long], "tern"),
        Some(json!([{"key": "no- [31mcache", "why": format!("{}\u{2026}", "x".repeat(120))}])),
        "a key is cleaned, its escape drawn as a space, and a why cut as a cordon's is"
    );
    let many = (0..9).map(|nth| taint(&format!("key-{nth}"), Effect::PreferNot, ""));
    let said = prefers_not(&[declaring("tern", many.collect())], "tern").expect("some");
    let keys: Vec<&str> = said.as_array().expect("a list").iter().map(key).collect();
    let first: Vec<String> = (0..8).map(|nth| format!("key-{nth}")).collect();
    assert_eq!(keys, first, "the first eight, in the order declared");
}

/// The key of one said under `prefers_not`.
fn key(one: &Value) -> &str {
    one["key"].as_str().expect("a key")
}

#[test]
fn the_sentences_say_each_taint_a_machine_prefers_not_by_and_why() {
    let realm = [
        machine("kestrel", 16, 64, 40, 4.6, 20),
        declaring(
            "tern",
            vec![
                taint("no-cache", Effect::PreferNot, UNFED),
                taint("fleets", Effect::PreferNot, " "),
            ],
        ),
    ];
    let reading = read(&realm, &[], now());
    let shown = crate::balance::said(&reading, "work", crate::swarm::WHOLE, false);
    let unfed = format!(
        "prefers not: new work that doesn't tolerate no-cache is kept off tern while another \
         machine fits as well, since {UNFED}\n"
    );
    assert!(
        shown.contains(&unfed),
        "the key, the machine and why:\n{shown}"
    );
    let bare = "prefers not: new work that doesn't tolerate fleets is kept off tern while \
                another machine fits as well\n";
    assert!(
        shown.contains(bare),
        "a why that draws nothing is no reason, so none is said:\n{shown}"
    );
    assert_eq!(
        shown.matches("prefers not: ").count(),
        2,
        "and of no machine that declares none:\n{shown}"
    );
}
