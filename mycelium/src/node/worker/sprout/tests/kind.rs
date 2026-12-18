//! A worker's session's sprout that says the kind of work it hands
//! over: its lane's session is handed the word in its seed, below
//! its asker's hold as beside it, and nowhere else of its start; a
//! model named stands in its place; what the log says where the
//! lane is handed no seed to hold it; and that a kind of any other
//! shape is no sprout.
//!
//! Most sessions are started by cells on worker machines, and the
//! machine a lane begins on knows which model does each kind of work
//! there, where the cell that asks knows only the kind.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::made_as::{SEED, on_tern, seed_of, sprouts_own};
use super::models::times;
use super::*;

/// The key a sprout says the kind under, and its seed hands it to
/// its session under.
const KIND: &str = "kind";

/// The hypha one sprout below names as the one its lane works, and
/// another as the id its lane's hypha is made under.
const HYPHA: &str = "QEST-20261207-K3STR1";

/// What the node's log says, after naming the asker, of the kind a
/// lane that names the hypha it works is handed none of.
const UNSEEDED: &str = "sprouts a lane and says the kind of work it hands over: its lane \
                        works a hypha the sprout names, and a session started so is handed \
                        no seed to hold it, so its session is handed none";

/// What the node's log says, after naming the asker, of the kind a
/// lane that names a model is handed none of.
const MODEL_STANDS: &str = "sprouts a lane handed a seed: the kind of work it hands over is \
                            left out of its seed, since it names the model its session runs \
                            on, and that model stands";

// A lane begun on a machine beside its asker's is started by that
// machine from a start this node hands it. The kind rides in the
// seed of that start's command, of the first shape, and the start
// itself has no such key, so a node from before the kind reads the
// start as it reads any; and the command names no model, which that
// machine might not have.
#[tokio::test]
async fn a_lane_beside_is_handed_the_kind_of_work_in_its_seed_and_nowhere_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let words = ["tidy", "the", "rows"];
    for more in [
        json!({}),
        json!({KIND: "build"}),
        json!({KIND: "chore", "quest_as": HYPHA}),
    ] {
        sprouts(&skiff, on_tern(&words, &more))
            .await
            .unwrap_or_else(|why| panic!("saying {more}, it sprouts on tern: {why}"));
    }
    let starts = tern.lock().expect("what tern was asked").clone();
    let [plain, kind, under] = starts.as_slice() else {
        panic!("tern is asked three starts: {starts:?}");
    };

    let unsaid = seed_of(&plain.command).expect("a lane saying no kind is handed a seed");
    assert_eq!(
        unsaid.get(KIND),
        None,
        "a lane saying no kind is handed a seed that says none: {unsaid}"
    );
    let seed = seed_of(&kind.command).expect("a lane saying its kind is handed a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, KIND: "build"}),
        "of the first shape, its words as asked, the cell that asked and the kind as said"
    );
    assert!(
        crate::sprout::is_a_sprouts(&kind.command),
        "its command is a sprout's own, which a machine beside can tell: {kind:?}"
    );
    assert_eq!(
        kind.command.len(),
        plain.command.len(),
        "with the words the lane saying no kind has, and no model after them: {kind:?}"
    );
    let said = serde_json::to_value(kind).expect("a start is JSON");
    assert_eq!(
        (said.get(KIND), said["asked"].get(KIND)),
        (None, None),
        "its start has no such key, nor has what it says of its asking: {said}"
    );
    let asked = kind.asked.as_ref().expect("it says who asked");
    assert_eq!(
        asked.words,
        Some(crate::sprout::hash_of("tidy the rows", "")),
        "it is counted by its seed's words and link, which the kind moves nothing of"
    );
    let seed = seed_of(&under.command).expect("a seed");
    assert_eq!(
        (&seed["quest_as"], &seed[KIND]),
        (&json!(HYPHA), &json!("chore")),
        "one that names the id for its hypha too is handed both in the one seed: {seed}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// Below its asker's hold a lane runs a sprout's own command, the
// kind in its seed.
#[tokio::test]
async fn a_lane_below_its_hold_is_handed_the_kind_of_work_in_its_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");

    sprouts(
        &skiff,
        json!({"words": ["tidy", "the", "rows"], KIND: "study"}),
    )
    .await
    .expect("a lane saying its kind begins below its hold");

    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, KIND: "study"}),
        "its holder's command hands its session the kind in a seed of the first shape"
    );
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "and is a sprout's own, word for word: {command:?}"
    );
}

// A model named for a lane is one its asker chose for it by hand,
// so a lane that names a model and says a kind keeps the model: its
// command ends with it, its seed says no kind a harness could move
// the session by, and the log says the model stands.
#[tokio::test]
async fn a_lane_naming_a_model_keeps_it_and_is_handed_no_kind_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let model = "anthropic/claude-fable-5-2";
    let asked = json!({"words": ["tidy", "the", "rows"], KIND: "build", "model": model});

    let before = crate::lines::said().len();
    sprouts(&skiff, asked)
        .await
        .expect("a lane naming a model and saying its kind begins");
    let logged = crate::lines::said().split_off(before);

    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    assert_eq!(seed.get(KIND), None, "its seed says no kind: {seed}");
    assert_eq!(
        command[command.len() - 2..],
        ["--model", model],
        "its command ends with the model it names, as ever"
    );
    assert_eq!(
        times(&logged, MODEL_STANDS),
        1,
        "said once that the model stands: {logged:?}"
    );
}

// A lane that names the hypha it works makes none, so it is handed
// no seed, and the kind has nowhere else to go: the lane starts all
// the same, on the model its machine chooses for any, and the log
// says its session is handed none.
#[tokio::test]
async fn a_lane_naming_the_hypha_it_works_is_handed_no_kind_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let asked = json!({"words": ["tidy", "the", "rows"], "quest": HYPHA, KIND: "glaze"});

    let before = crate::lines::said().len();
    sprouts(&skiff, asked)
        .await
        .expect("a lane naming its hypha and saying its kind begins");
    let logged = crate::lines::said().split_off(before);

    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        !ran.lines().any(|word| word.starts_with(SEED)),
        "a lane naming its hypha is handed no seed: {ran}"
    );
    assert!(
        !ran.contains("glaze"),
        "nor the word of its kind anywhere else: {ran}"
    );
    assert_eq!(
        times(&logged, UNSEEDED),
        1,
        "said once that its session is handed none: {logged:?}"
    );
}

// The word goes into a seed a harness reads a table's row by, so a
// kind of any other shape is no sprout: it is refused whole, in the
// words that say the shape and the word back, and nothing starts.
#[tokio::test]
async fn a_lane_whose_kind_is_of_any_other_shape_is_refused_whole_and_nothing_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let long = "a".repeat(33);
    let long_shown = format!("{long:?}");
    for (other, shown) in [
        (json!(""), "\"\""),
        (json!("Build"), "\"Build\""),
        (json!("2nd"), "\"2nd\""),
        (json!("build it"), "\"build it\""),
        (json!(long), long_shown.as_str()),
        (json!(null), "null"),
        (json!(7), "a number"),
        (json!(["build"]), "a list"),
    ] {
        let asked = json!({"words": ["tidy", "the", "rows"], KIND: other});
        let refused = sprouts(&skiff, asked.clone()).await.err();
        let wanted = format!(
            "a sprout's kind is 1 to 32 of a-z, 0-9 and -, a letter first, which {shown} \
             isn't; say one that is"
        );
        assert_eq!(
            refused,
            Some(wanted),
            "wanted {asked} refused in the words that say the shape"
        );
    }
    assert!(!given.exists(), "nothing was started");
}
