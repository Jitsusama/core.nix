//! The tests of what a machine says holds its disks: each part its
//! disk guard's counted classes declare, summed, with the rest and
//! when the oldest count ended; when a machine says nothing of it;
//! and how such a word is read when another node says it.

use serde_json::{Value, json};

use super::super::{Sources, measure};
use super::notes_what_it_reads_as_none::noted;
use super::says_what_it_was_built_from::heard_from_text;

/// What a machine whose disk guard keeps `kept`, the text of its
/// counts, says holds its disks; null where it says nothing.
fn said_of(kept: &str) -> Value {
    let home = tempfile::tempdir().expect("a folder");
    let account = home.path().join("account.json");
    std::fs::write(&account, kept).expect("the guard's counts");
    let sources = Sources {
        disk_account: Some(account),
        ..Sources::nowhere()
    };
    serde_json::to_value(measure("tern", &sources)).expect("a machine's record")["disk_uses"].take()
}

/// A class as a guard counts one: `own` bytes only it holds and 5
/// more something outside it holds too, of the part `part` where it
/// declares one.
fn class(own: u64, part: Option<&str>) -> Value {
    let mut class = json!({
        "name": "a class", "own": own, "shared": 5, "roots": ["/somewhere"],
        "made_by": "a program", "what_for": "its work", "items": [],
    });
    if let Some(part) = part {
        class["part"] = json!(part);
    }
    class
}

/// A disk as a guard counted it at `at`, in seconds since the epoch,
/// holding `classes` and `between` bytes more than one of them
/// names.
fn counted(at: f64, classes: &[Value], between: u64) -> Value {
    json!({
        "disk": 7, "at": at, "classes": classes, "between": between,
        "runs": 1, "subvolumes": 1, "read": 1, "seconds": 8.0,
        "disk_read": null, "kept_bytes": 0, "notes": [],
    })
}

/// One part as a record says it.
fn part(name: &str, bytes: u64) -> Value {
    json!({"name": name, "bytes": bytes})
}

// A machine says each part the classes its guard counted declare,
// summed over every disk counted, by name, and last the rest: the
// classes that declare no part, one that declares a part under no
// name a part has, one that declares the rest itself, and the bytes
// more than one class names, counted once. A part is the bytes only
// its classes hold, never those something outside them holds too.
// It is dated by when the oldest count ended.
#[test]
fn a_machine_says_each_part_its_guards_classes_declare_and_the_rest() {
    let system = counted(
        1_797_500_000.5,
        &[class(100, Some("store")), class(7, None)],
        3,
    );
    let work = counted(
        1_797_400_000.0,
        &[
            class(40, Some("trees")),
            class(2, Some("trees")),
            class(9, Some("logs")),
            class(1, Some("Odd Name")),
            class(4, Some("rest")),
        ],
        0,
    );
    assert_eq!(
        said_of(&json!([system, work]).to_string()),
        json!({
            "at": "2026-12-16T05:46:40Z",
            "whole": true,
            "parts": [part("logs", 9), part("store", 100), part("trees", 42), part("rest", 15)],
        }),
        "each part summed, the rest last, as of the older count"
    );
}

// A machine whose guard cut a count at its bound says its parts are
// not whole, and one whose classes declare more parts than a record
// holds says the largest of them, by name where two hold as much,
// and the others in the rest.
#[test]
fn a_machine_says_a_cut_count_is_not_whole_and_no_more_parts_than_a_record_holds() {
    let names = "abcdefghijklmnopqrst";
    let classes: Vec<Value> = names
        .chars()
        .zip(1_u64..)
        .map(|(name, bytes)| class(bytes.max(6), Some(&name.to_string())))
        .collect();
    let mut cut = counted(1_797_400_000.0, &classes, 0);
    cut["whole"] = json!(false);
    let said = said_of(&json!([cut]).to_string());
    // The first six hold six bytes each, and `a` is the one of them
    // said; the five after it are of the rest.
    let kept = "aghijklmnopqrst"
        .chars()
        .zip([6_u64, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]);
    let mut parts: Vec<Value> = kept
        .map(|(name, bytes)| part(&name.to_string(), bytes))
        .collect();
    parts.push(part("rest", 30));
    assert_eq!(
        said,
        json!({"at": "2026-12-16T05:46:40Z", "whole": false, "parts": parts}),
        "fifteen parts and the rest, of a count that was cut"
    );
}

// A machine whose guard keeps no count says nothing of what holds
// its disks, never nought: one with no file, one whose file is in
// no shape read here, counts no disk, dates a count by no time or
// goes on past what is read, and one whose classes declare no part.
#[test]
fn a_machine_whose_guard_keeps_no_count_or_declares_no_part_says_nothing() {
    let whole = json!([counted(1_797_400_000.0, &[class(40, Some("trees"))], 0)]);
    assert_eq!(
        said_of(&whole.to_string())["parts"],
        json!([part("trees", 40), part("rest", 0)]),
        "a count whose class declares a part"
    );
    let mut undated = whole.clone();
    undated[0]["at"] = json!("lately");
    let long = format!("{}{whole}", " ".repeat(4 << 20));
    for (why, kept) in [
        ("no text of counts", "counts".to_owned()),
        ("no list of counts", json!({"at": 1}).to_string()),
        ("no disk counted", "[]".to_owned()),
        ("a count dated by no time", undated.to_string()),
        ("a file past what is read", long),
        (
            "no class that declares a part",
            json!([counted(1_797_400_000.0, &[class(40, None)], 3)]).to_string(),
        ),
    ] {
        assert_eq!(said_of(&kept), Value::Null, "{why}");
    }
    let nowhere = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        nowhere["disk_uses"],
        Value::Null,
        "no file of counts at all"
    );
}

// What another node says holds a machine's disks is kept and said
// again as it was heard. A word in no shape known here, with no part
// or more than a record holds, or with a part under no name a part
// has, is read as none said, costs the record nothing else and is
// noted for the log; one known, and null, are not noted.
#[test]
fn what_holds_a_disk_heard_is_said_again_and_one_in_no_shape_known_is_noted_as_none_said() {
    let key = "disk_uses";
    let at = "2026-12-16T05:46:40Z";
    let whole = json!({"at": at, "whole": false, "parts": [part("trees", 42), part("rest", 15)]});
    assert_eq!(
        heard_from_text(key, &whole.to_string()),
        whole,
        "a word in the shape known here is kept as it was said"
    );
    for known in [whole.to_string(), "null".to_owned()] {
        let read = noted(key, &known);
        assert!(
            read.is_empty(),
            "{known} is read whole, and was noted: {read:?}"
        );
    }
    let many: Vec<Value> = "abcdefghijklmnopq"
        .chars()
        .map(|name| part(&name.to_string(), 1))
        .collect();
    for unknown in [
        json!(7).to_string(),
        json!([at, true, []]).to_string(),
        json!({"at": at, "parts": [part("trees", 42)]}).to_string(),
        json!({"at": at, "whole": true, "parts": []}).to_string(),
        json!({"at": at, "whole": true, "parts": many}).to_string(),
        json!({"at": at, "whole": true, "parts": [part("Odd Name", 1)]}).to_string(),
        json!({"at": at, "whole": true, "parts": [part("", 1)]}).to_string(),
        json!({"at": at, "whole": true, "parts": [{"name": "trees", "bytes": -1}]}).to_string(),
        "1e999".to_owned(),
    ] {
        assert_eq!(
            heard_from_text(key, &unknown),
            Value::Null,
            "{unknown} is no word known here, and the machine is read all the same"
        );
        assert_eq!(
            noted(key, &unknown),
            [key],
            "{unknown} is noted as none said"
        );
    }
}
