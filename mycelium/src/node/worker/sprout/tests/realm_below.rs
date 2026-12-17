//! What a lane a worker's session sprouts says of who chose its
//! session's realm, by what its asker's presence says of who chose
//! that session's: a lane below its asker's hold says a sprout chose
//! its own where a starter chose its asker's, in a sprout's own
//! command, and a lane on a machine beside says nothing of it.

use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::made_as::{SEED, on_tern, sprouts_own};
use super::*;

/// The word a sprout's command sets where a sprout chose its
/// session's realm.
const CHOSEN: &str = "PI_REALM_CHOSEN_BY=sprout";

/// The id one sprout below names for its lane's quest to be made
/// under.
const UNDER: &str = "QEST-20261207-K3STR1";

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

// A session begun with no realm named says nothing of who chose it,
// and what a presence says is a session's own writing, so a word out
// of the shape a starter's kind has reads as nothing said. A lane
// such a session sprouts below its hold runs a sprout's own command,
// its seed in it, which says nothing of its realm: its session may
// still be carried to the realm its quest belongs to.
#[tokio::test]
async fn a_lane_below_a_hold_whose_session_says_no_starter_chose_its_realm_says_nothing_of_it() {
    for word in [None, Some(json!("Launcher")), Some(json!(["launcher"]))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _book) = a_machine(dir.path(), "skiff");
        if let Some(word) = &word {
            chosen_by(&skiff, word);
        }

        sprouts(&skiff, json!({"words": ["tidy", "the", "rows"]}))
            .await
            .unwrap_or_else(|why| panic!("where its asker says {word:?}, it sprouts: {why}"));

        let command = sprouts_own(&given);
        assert!(
            crate::sprout::is_a_sprouts(&command)
                && command.iter().any(|said| said.starts_with(SEED)),
            "wanted a sprout's own command handed a seed where its asker says {word:?}: {command:?}"
        );
        assert!(
            !(command.iter()).any(|said| said.starts_with("PI_REALM_CHOSEN_BY")),
            "wanted no word of who chose its realm where its asker says {word:?}: {command:?}"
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

// A session the launcher started in a realm the person chose says
// so, and a lane it sprouts below its hold begins in that realm.
// With nothing said of it, a node reads the lane's session as begun
// in a realm by default and judges it free to be carried to another.
// Only a sprout's own command says a sprout chose its session's
// realm, so the lane runs one here, in the fence the bare pi began
// in, and sets the word last before pi. A session a sprout started
// says that word itself, so a lane it sprouts says it in turn.
#[tokio::test]
async fn a_lane_below_a_hold_whose_sessions_realm_a_starter_chose_says_a_sprout_chose_its_own() {
    for word in ["launcher", "sprout"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _book) = a_machine(dir.path(), "skiff");
        sprouts(&skiff, json!({"words": ["tidy", "the", "rows"]}))
            .await
            .unwrap_or_else(|why| panic!("wanted the lane of a realm by default to sprout: {why}"));
        let bare = ran_as(&given);
        let first = (bare.iter().rfind(|said| said.starts_with("The cell ")))
            .expect("wanted the bare pi told its first words");
        let fenced = fenced_by(&given);
        chosen_by(&skiff, &json!(word));

        sprouts(&skiff, json!({"words": ["tidy", "the", "rows"]}))
            .await
            .unwrap_or_else(|why| panic!("where its asker says {word}, it sprouts: {why}"));

        let ran = ran_as(&given);
        assert!(
            ran.iter().any(|said| said == "sprout"),
            "wanted a sprout's own command where its asker says {word}: {ran:?}"
        );
        let command = sprouts_own(&given);
        assert!(
            crate::sprout::is_a_sprouts(&command),
            "wanted a sprout's own command, word for word, where its asker says {word}: {ran:?}"
        );
        let [.., chosen, pi] = command.as_slice() else {
            panic!("wanted a word set before pi: {command:?}");
        };
        assert_eq!(
            [chosen.as_str(), pi.as_str()],
            [CHOSEN, "pi"],
            "wanted the word last before pi where its asker says {word}: {command:?}"
        );
        assert_eq!(
            command.iter().filter(|said| *said == CHOSEN).count(),
            1,
            "wanted the word said once: {command:?}"
        );
        assert!(
            command.iter().any(|said| said.ends_with(first.as_str())),
            "wanted it told first what the bare pi was, {first}: {command:?}"
        );
        assert!(
            !command.iter().any(|said| said.starts_with(SEED)),
            "wanted it handed no seed, as the bare pi was handed none: {command:?}"
        );
        assert_eq!(
            (fenced_by(&given), fenced),
            (Some("FENCED=fence"), Some("FENCED=fence")),
            "wanted it within the launcher of the fence the bare pi began in"
        );
    }
}

// A lane that names the id its quest is made under runs a sprout's
// own command below its hold already, its seed in it. It says who
// chose its realm as the lane naming none does.
#[tokio::test]
async fn a_lane_below_its_hold_that_names_the_id_says_a_sprout_chose_its_realm_beside_its_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    chosen_by(&skiff, &json!("launcher"));

    sprouts(
        &skiff,
        json!({"words": ["tidy", "the", "rows"], "quest_as": UNDER}),
    )
    .await
    .unwrap_or_else(|why| panic!("wanted a lane naming the id to sprout: {why}"));

    let command = sprouts_own(&given);
    let [.., chosen, pi] = command.as_slice() else {
        panic!("wanted a word set before pi: {command:?}");
    };
    assert_eq!(
        [chosen.as_str(), pi.as_str()],
        [CHOSEN, "pi"],
        "wanted the word last before pi: {command:?}"
    );
    assert!(
        command.iter().any(|said| said.starts_with(SEED)),
        "wanted its seed in the command still: {command:?}"
    );
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "wanted a sprout's own command, word for word: {command:?}"
    );
}
