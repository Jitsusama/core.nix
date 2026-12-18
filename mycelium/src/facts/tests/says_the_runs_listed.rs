//! The tests of what a machine says its placer lists: the machines
//! the placer places runs on and the one of them it lets go, as the
//! file the placer keeps beside the queue's record its node is told
//! of says them, when that file says nothing, and how such a word
//! is read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::runs_listed::{AHEAD_MOST, FILE, MOST_LISTED, SAID_WITHIN};
use super::super::{Machine, Sources, measure};

/// What is measured of a machine whose node is told of a queue's
/// record in `folder`.
fn told_a_queue(folder: &Path) -> Sources {
    Sources {
        told_queue: Some(folder.join("queue.json")),
        ..Sources::nowhere()
    }
}

/// Lays `said` as the file a placer keeps in `folder`.
fn laid(folder: &Path, said: &str) {
    std::fs::write(folder.join(FILE), said).expect("the placer's file");
}

/// What a machine measured from `sources` says its placer lists, as
/// its record holds it; null where it says nothing.
fn runs_listed(sources: &Sources) -> Value {
    let machine = serde_json::to_value(measure("tern", sources)).expect("a machine's record");
    machine["runs_listed"].clone()
}

/// This moment less `behind` seconds, in whole epoch seconds.
fn ago(behind: i64) -> i64 {
    jiff::Timestamp::now().as_second() - behind
}

// A machine whose placer keeps the file says the machines it lists,
// in the order the file names them, and the one it lets go where it
// lets one go; whatever else the placer keeps there is passed over.
// The second the placer said it is read to judge the file by and is
// no part of the word: a placer lays the file each minute, and the
// same list laid afresh is the same word, so a machine's record
// moves by its list only when the list does. A placer that lists
// none says so, which is another word than none said.
#[test]
fn a_machine_says_the_machines_its_placer_lists_and_the_one_it_lets_go() {
    let folder = tempfile::tempdir().expect("a folder");
    let sources = told_a_queue(folder.path());
    let at = ago(30);
    laid(
        folder.path(),
        &format!("{{\"at\":{at},\"machines\":[\"osprey\",\"heron\"]}}"),
    );
    let two = json!({"machines": ["osprey", "heron"]});
    assert_eq!(
        runs_listed(&sources),
        two,
        "the two it lists, and none let go, with no time"
    );
    laid(
        folder.path(),
        &format!("{{\"at\":{},\"machines\":[\"osprey\",\"heron\"]}}", at + 25),
    );
    assert_eq!(
        runs_listed(&sources),
        two,
        "the same list laid afresh, later, is the same word"
    );
    laid(
        folder.path(),
        &format!(
            "{{\"at\": {at}, \"machines\": [\"osprey\", \"heron\"], \"lets_go\": \"heron\"}}\n"
        ),
    );
    let lets_go = json!({"machines": ["osprey", "heron"], "lets_go": "heron"});
    assert_eq!(
        runs_listed(&sources),
        lets_go,
        "the one of the two it lets go is said beside them"
    );
    laid(
        folder.path(),
        &format!(
            "{{\"listed\":2,\"at\":{at},\"need\":1,\"lets_go\":\"heron\",\
             \"machines\":[\"osprey\",\"heron\"],\"why\":{{\"heron\":\"empty\"}}}}"
        ),
    );
    assert_eq!(
        runs_listed(&sources),
        lets_go,
        "a key this node doesn't read costs the word nothing"
    );
    laid(folder.path(), &format!("{{\"at\":{at},\"machines\":[]}}"));
    assert_eq!(
        runs_listed(&sources),
        json!({"machines": []}),
        "a placer that lists none says so"
    );
}

// The file is read only beside the queue's record a node is told
// of: a machine whose node is told of none says nothing of a list,
// one that finds a queue's record in its data home among them, and
// so does one with no such file.
#[test]
fn a_machine_told_of_no_queues_record_or_with_no_file_says_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let sources = told_a_queue(folder.path());
    assert_eq!(runs_listed(&sources), Value::Null, "no file is laid there");
    let at = ago(5);
    laid(
        folder.path(),
        &format!("{{\"at\":{at},\"machines\":[\"osprey\"]}}"),
    );
    assert_eq!(
        runs_listed(&sources),
        json!({"machines": ["osprey"]}),
        "the file is there now, so it is said"
    );
    let found = Sources {
        found_queue: Some(folder.path().join("queue.json")),
        ..Sources::nowhere()
    };
    assert_eq!(
        runs_listed(&found),
        Value::Null,
        "a record found is none the node was told of"
    );
    assert_eq!(
        runs_listed(&Sources::nowhere()),
        Value::Null,
        "no queue's record is told of, so no file beside one"
    );
}

// A file that can't be read as a list says nothing, where the
// list it took the place of was said: the machine is measured all
// the same, and never on a guess. One that names what could be no
// machine, lets go a machine it doesn't list, or lists more than
// the most a list holds is no list.
#[test]
fn a_list_past_reading_says_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let sources = told_a_queue(folder.path());
    let at = ago(5);
    let whole = format!("\"at\":{at},\"machines\":[\"osprey\"]");
    let long = format!("{{{whole},\"more\":\"{}\"}}", "x".repeat(70_000));
    let many: Vec<String> = (0..=MOST_LISTED)
        .map(|n| format!("\"osprey-{n}\""))
        .collect();
    for said in [
        "not a record".to_owned(),
        format!("[{at},[\"osprey\"]]"),
        "{\"machines\":[\"osprey\"]}".to_owned(),
        format!("{{\"at\":{at}}}"),
        format!("{{\"at\":\"{at}\",\"machines\":[\"osprey\"]}}"),
        format!("{{\"at\":{at}.5,\"machines\":[\"osprey\"]}}"),
        format!("{{\"at\":{at},\"machines\":\"osprey\"}}"),
        format!("{{\"at\":{at},\"machines\":[\"osprey\",7]}}"),
        format!("{{\"at\":{at},\"machines\":[\"osprey\",\"no machine's name\"]}}"),
        format!("{{\"at\":{at},\"machines\":[\"osprey\",\"\"]}}"),
        format!("{{{whole},\"lets_go\":\"heron\"}}"),
        format!("{{{whole},\"lets_go\":7}}"),
        format!("{{{whole},\"lets_go\":[\"osprey\"]}}"),
        format!("{{{whole},\"at\":{at}}}"),
        format!("{{\"at\":{at},\"machines\":[{}]}}", many.join(",")),
        long,
    ] {
        laid(folder.path(), &format!("{{{whole}}}"));
        assert_eq!(
            runs_listed(&sources),
            json!({"machines": ["osprey"]}),
            "a list of one machine is said, ahead of {said:.70}"
        );
        laid(folder.path(), &said);
        assert_eq!(
            runs_listed(&sources),
            Value::Null,
            "{said:.70} is no word of the machines listed"
        );
    }
    let file = folder.path().join(FILE);
    std::fs::remove_file(&file).expect("the file goes");
    std::fs::create_dir(&file).expect("a folder in its place");
    assert_eq!(runs_listed(&sources), Value::Null, "a folder is no file");
}

// A file its placer stopped keeping says nothing once it is five
// minutes old, so a placer that stopped holds no machine up and
// lets none go by what it left; nor does one dated further ahead
// than two clocks drift, which would read as fresh for as long.
#[test]
fn a_list_its_placer_left_behind_or_dated_ahead_says_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let sources = told_a_queue(folder.path());
    for (behind, said) in [
        (SAID_WITHIN - 60, true),
        (SAID_WITHIN + 60, false),
        (86_400, false),
        (-(AHEAD_MOST - 60), true),
        (-(AHEAD_MOST + 60), false),
    ] {
        let at = ago(behind);
        laid(
            folder.path(),
            &format!("{{\"at\":{at},\"machines\":[\"osprey\"]}}"),
        );
        let says = json!({"machines": ["osprey"]});
        assert_eq!(
            runs_listed(&sources),
            if said { says } else { Value::Null },
            "a file laid {behind} seconds ago"
        );
    }
}

// What another node says its machine's placer lists is kept and
// said again as it was heard. It holds no time: the node that read
// the file judged how old it was, and a time a node says beside
// the rest is passed over as any key unknown. A word in no shape
// known here, one that names what could be no machine or lets go
// a machine it doesn't list among them, is read as none said and
// costs the record nothing else.
#[test]
fn a_list_heard_is_said_again_and_a_word_in_no_shape_known_costs_only_itself() {
    let heard = |word: Value| {
        let mut said =
            serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a machine's record");
        said["runs_listed"] = word;
        let machine: Machine = serde_json::from_value(said).expect("a record that is read");
        let again = serde_json::to_value(&machine).expect("the record said again");
        (machine.name, again["runs_listed"].clone())
    };
    let whole = json!({"machines": ["osprey", "heron"]});
    assert_eq!(
        heard(whole.clone()),
        ("tern".to_owned(), whole.clone()),
        "a word in the shape known here is kept as it was said"
    );
    let mut newer = whole.clone();
    newer["listed"] = json!(2);
    newer["at"] = json!(1_797_564_243);
    assert_eq!(
        heard(newer),
        ("tern".to_owned(), whole.clone()),
        "a key another node says beside them, a time among them, is passed over"
    );
    let mut lets_go = whole.clone();
    lets_go["lets_go"] = json!("heron");
    assert_eq!(
        heard(lets_go.clone()),
        ("tern".to_owned(), lets_go.clone()),
        "the one it lets go is kept with the rest"
    );
    lets_go["lets_go"] = json!(null);
    assert_eq!(
        heard(lets_go),
        ("tern".to_owned(), whole),
        "said as null none is let go, and it is left out when said again"
    );
    let many: Vec<String> = (0..=MOST_LISTED).map(|n| format!("osprey-{n}")).collect();
    for unknown in [
        json!("osprey"),
        json!(7),
        json!([["osprey"]]),
        json!({"lets_go": "osprey"}),
        json!({"machines": "osprey"}),
        json!({"machines": ["a name / that is none"]}),
        json!({"machines": ["osprey"], "lets_go": "heron"}),
        json!({"machines": ["osprey"], "lets_go": 7}),
        json!({"machines": many}),
    ] {
        assert_eq!(
            heard(unknown.clone()),
            ("tern".to_owned(), Value::Null),
            "{unknown} is none said, and the machine is read all the same"
        );
    }
}
