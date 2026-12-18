//! A refusal that can pass says so, and passes by itself, each a case
//! of `super`. A sense is refused for one of two kinds of reason: the
//! sense itself is at fault, malformed or one its source can never
//! answer, which stands for as long as it is said so; or it is sound
//! and its unit is shut to its cell as things stand, which a table
//! rewritten, a fence told or the maker's word lifts. Its cell keeps
//! the second said and is told by its record, so the record says
//! which it is, and the node judges the sense again with no ask.

use super::looked_once::{looking, says};
use super::*;

/// A change no row of [`table_in`]'s table opens to any cell.
const DEPOT: &str = "changes/depot/jsama/kestrel/4";

/// How long a case waits on the node to judge a sense: it gathers
/// within a second, so only a loaded machine's slow thread makes it
/// wait.
const PATIENCE: Duration = Duration::from_secs(30);

/// Waits until the record `aaaaaa` reads of its first sense stands as
/// `state`, and answers it.
async fn stands_as(shared: &Shared<Memory>, state: &str) -> Value {
    let mut moves = shared.sensing.tray.moves();
    let stood = async {
        loop {
            let read = shared.sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
            let first = |record: &Value| record["want"] == "sense@0" && record["state"] == state;
            if let Some(record) = read.into_iter().find(first) {
                return record;
            }
            moves.changed().await.expect("the tray stands");
        }
    };
    let stood = tokio::time::timeout(PATIENCE, stood).await;
    stood.unwrap_or_else(|_| panic!("its first sense never stood as {state}"))
}

// A cell whose sense was refused for a unit its table didn't open
// was told so once and never again: nothing said whether the refusal
// could pass, so its harness lowered the sense and the cell read the
// unit itself for good.
#[tokio::test]
async fn a_sense_of_a_shut_unit_is_taken_as_a_table_rewritten_opens_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _) = looking(dir.path());
    says(&shared, Some("listening"), &[DEPOT, "changes"]);
    let gathering = tokio::spawn(shared.clone().gather_senses());
    let refused = stands_as(&shared, "refused").await;
    assert_eq!(
        refused["shut"],
        json!(true),
        "a sense of a unit no row opens says the unit is what shuts it: {refused}"
    );
    let read = shared.sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    assert_eq!(
        (&read[1]["state"], read[1].get("shut")),
        (&json!("refused"), None),
        "and one the grammar refuses says no such thing: {read:?}"
    );

    // Its presence says nothing more from here: only the table moves.
    let file = shared.sensing.file.clone().expect("its table's file");
    let beside = file.with_extension("new");
    let opening = json!({"open": [TERN, "changes/depot/jsama/kestrel"]});
    fs::write(&beside, opening.to_string()).expect("written beside");
    fs::rename(&beside, &file).expect("renamed over it");
    let taken = stands_as(&shared, "taken").await;
    assert!(
        taken["seq"].as_u64() > refused["seq"].as_u64(),
        "taken with no ask of its cell, in a record past the refusal: {taken}"
    );
    assert_eq!(taken.get("shut"), None, "which says nothing is shut");
    gathering.abort();
}

/// How the session `aaaaaa` reads each of its senses to stand once a
/// gathering judged `cells`, in the order it said them: `taken`,
/// `refused`, or `shut` for one refused that says its unit is what
/// shuts it.
fn read_as(cells: BTreeMap<String, Cell>) -> Vec<&'static str> {
    let sensing = Sensing::at(None);
    sensing.keep(cells, 1_000);
    let read = sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    let stands = |record: &Value| match (record["state"].as_str(), record.get("shut")) {
        (Some("refused"), Some(Value::Bool(true))) => "shut",
        (Some("refused"), None) => "refused",
        (Some("taken"), None) => "taken",
        _ => panic!("a record that stands no such way: {record}"),
    };
    // Its senses go by ids of their place, so their order is the ids'.
    let by_want = |record: &Value| (record["want"].to_string(), stands(record));
    let stood: BTreeMap<String, &str> = read.iter().map(by_want).collect();
    stood.into_values().collect()
}

#[test]
fn only_a_sound_sense_of_a_unit_not_open_is_refused_as_shut() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = table_in(folder.path());
    let text = json!({
        "open": [TERN, "threads/harbour"],
        "sources": {"threads": {
            "units": [[["harbour"], ["channels"], "id"]],
            "fields": {"latest": "stamp"},
        }},
    });
    fs::write(&file, text.to_string()).expect("written");
    let (open, why) = Open::read(Some(&file), &declarers());
    assert_eq!(why, None, "a table saying a source is taken");
    let said = [
        DEPOT,
        "changes",
        "threads/harbour/channels/C0123ABCD on=title",
        "cells/tern/skiff/AAAAAA/more",
    ];
    let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
    let unfenced = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
    let judged = gathered(&sessions, "skiff", &open, &unfenced, &unfenced);
    assert_eq!(
        read_as(judged),
        ["shut", "refused", "refused", "refused"],
        "a change no row opens is shut; one malformed, a field its source lacks and a \
         unit the node could never say are the sense's own fault"
    );
}

#[test]
fn a_sense_refused_where_no_unit_is_open_is_refused_as_shut() {
    let said = [TERN, "cells/tern/skiff/AAAAAA/more", "changes"];
    let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
    assert_eq!(
        read_as(shut(&sessions, "skiff")),
        ["shut", "refused", "refused"],
        "the change is shut with every unit, and the other two are their own fault"
    );
}
