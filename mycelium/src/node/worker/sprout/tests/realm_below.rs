//! What a lane a worker's session sprouts says of who chose its
//! session's realm, by what its asker's presence says of who chose
//! that session's: a lane below its asker's hold says a sprout chose
//! its own where a starter chose its asker's, in a sprout's own
//! command, and a lane on a machine beside says nothing of it.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::made_as::{SEED, on_tern};
use super::*;

/// Has the presence of `01a1`, the session that asks on `machine`,
/// say `word` of who chose its realm, all else of it as it was.
fn chosen_by(machine: &Shared<Memory>, word: &Value) {
    let reading = machine.store.reading();
    let its = reading.presences.iter().find(|one| one.session == "01a1");
    let mut said = Value::clone(&its.expect("wanted 01a1 present").body);
    said["realmChosenBy"] = word.clone();
    machine.store.start_here("01a1", said, true);
}

/// The words the stand-in holder that keeps `given` was told to run.
fn ran_as(given: &Path) -> Vec<String> {
    let told = fs::read_to_string(given).expect("what its holder was given");
    told.lines().map(ToOwned::to_owned).collect()
}

// A session begun with no realm named says nothing of who chose it,
// and what a presence says is a session's own writing, so a word out
// of the shape a starter's kind has reads as nothing said. A lane
// such a session sprouts below its hold is the bare pi it ever was,
// which says nothing of its realm: its session may still be carried
// to the realm its quest belongs to.
#[tokio::test]
async fn a_lane_below_a_hold_whose_session_says_no_starter_chose_its_realm_is_a_bare_pi() {
    for word in [None, Some(json!("Launcher")), Some(json!(["launcher"]))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _book) = a_machine(dir.path(), "skiff");
        if let Some(word) = &word {
            chosen_by(&skiff, word);
        }

        sprouts(&skiff, json!({"words": ["tidy", "the", "rows"]}))
            .await
            .unwrap_or_else(|why| panic!("where its asker says {word:?}, it sprouts: {why}"));

        let ran = ran_as(&given);
        assert!(
            !ran.iter()
                .any(|said| said.starts_with("PI_REALM_CHOSEN_BY")),
            "wanted no word of who chose its realm where its asker says {word:?}: {ran:?}"
        );
        assert!(
            !ran.iter()
                .any(|said| said == "sprout" || said.starts_with(SEED)),
            "wanted a bare pi handed no seed where its asker says {word:?}: {ran:?}"
        );
    }
}

// The word crosses to a machine only once that machine's node is
// known to read it: one from before reads a command that holds it as
// no sprout's own. So a lane on a machine beside says nothing of who
// chose its realm, whatever its asker's presence says.
#[tokio::test]
async fn a_lane_on_a_machine_beside_says_nothing_of_who_chose_its_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    chosen_by(&skiff, &json!("launcher"));
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");

    sprouts(&skiff, on_tern(&["tidy", "the", "rows"], &json!({})))
        .await
        .unwrap_or_else(|why| panic!("wanted it to sprout on tern: {why}"));

    let starts = tern.lock().expect("what tern was asked").clone();
    let [start] = starts.as_slice() else {
        panic!("wanted tern asked one start: {starts:?}");
    };
    assert!(
        crate::sprout::is_a_sprouts(&start.command),
        "wanted a sprout's own command, as a machine beside is ever asked: {start:?}"
    );
    assert!(
        !(start.command.iter()).any(|said| said.starts_with("PI_REALM_CHOSEN_BY")),
        "wanted no word of who chose its realm in what tern is asked: {start:?}"
    );
    assert!(!given.exists(), "wanted nothing started on skiff");
}
