//! The tests of what a machine says waited: the runs its node turned
//! away for want of cores or memory, and how such a word is read
//! when another node says it.

use serde_json::{Value, json};

use super::super::{Machine, Sources, measure};
use super::hears_a_word_of_any_shape::{kept_alone, said_alone};
use super::hears_each_key_in_any_shape::kept_by_each;

/// Two runs of sixteen cores between them, the one that has waited
/// longest turned away first at a second of 2026, one of them for
/// memory.
const TWO_RUNS: &str = "{\"runs\":2,\"cores\":16,\"since\":1797454000,\"for_memory\":1}";

// A record keeps the runs another node says waited, their cores,
// since when and how many of them for memory, through each reader a
// record is read by, and says them again as they were said.
#[test]
fn a_record_keeps_the_runs_another_node_says_waited() {
    let said: Value = serde_json::from_str(TWO_RUNS).expect("a word");
    for (reader, kept) in kept_by_each("waited", TWO_RUNS) {
        assert_eq!(kept, said, "read from {reader}");
    }
    let machine: Machine = serde_json::from_str(&said_alone("waited", TWO_RUNS)).expect("a record");
    let waited = machine.waited.expect("it says runs waited");
    assert_eq!(
        (waited.runs, waited.cores, waited.since, waited.for_memory),
        (2, 16, 1_797_454_000, 1),
        "each part as it was said"
    );
}

// None turned away for memory is left out of what a record says, and
// a word that leaves it out is read as none of them.
#[test]
fn runs_that_waited_for_cores_alone_say_nothing_of_memory() {
    let for_cores = "{\"runs\":1,\"cores\":7,\"since\":1797454000}";
    assert_eq!(
        kept_alone("waited", for_cores),
        json!({"runs": 1, "cores": 7, "since": 1_797_454_000}),
        "said again with no word of memory"
    );
    let none = "{\"runs\":1,\"cores\":7,\"since\":1797454000,\"for_memory\":0}";
    assert_eq!(
        kept_alone("waited", none),
        kept_alone("waited", for_cores),
        "none for memory is said as nothing of it"
    );
}

// A word that counts no run says nothing, as a machine none waits at
// says nothing; so does a word in no shape this build reads, which
// costs the record only itself and is noted as said. Only a node
// counts the runs it turned away, so a measure by any other program
// says none and leaves the key out.
#[test]
fn a_word_of_no_run_or_in_no_shape_known_reads_as_none_waiting() {
    let no_run = "{\"runs\":0,\"cores\":0,\"since\":1797454000}";
    assert_eq!(kept_alone("waited", no_run), Value::Null, "no run waits");
    for word in [
        "7",
        "[2,16,1797454000]",
        "{\"runs\":\"two\"}",
        "{\"runs\":2}",
    ] {
        let machine: Machine = serde_json::from_str(&said_alone("waited", word))
            .unwrap_or_else(|why| panic!("{word} costs the record: {why}"));
        assert_eq!(machine.waited, None, "{word} is read as none said");
        assert_eq!(machine.misread, ["waited"], "{word} is noted as said");
    }
    // A key a newer node says beside the four is passed over.
    let more = "{\"runs\":2,\"cores\":16,\"since\":1797454000,\"longest\":\"wren\"}";
    assert_eq!(
        kept_alone("waited", more),
        json!({"runs": 2, "cores": 16, "since": 1_797_454_000}),
        "the four parts are read past a key this build doesn't know"
    );
    let machine = measure("tern", &Sources::nowhere());
    assert_eq!(machine.waited, None, "a measure counts none");
    let record = serde_json::to_value(machine).expect("a record");
    assert!(
        record.get("waited").is_none(),
        "the key is left out where none waits: {record}"
    );
}
