//! A worker's session's sprout that says why its lane's session
//! stays on the machine it starts on: the session is handed the why
//! in its seed and nowhere else of its start, below its asker's
//! hold on a machine a person works at and on the machine that made
//! a worker where that is one; a lane that lands on a machine made
//! to work is refused, as is one that names the hypha it works on,
//! which is handed no seed to say it; and a why of any other shape
//! is no sprout.
//!
//! A machine a person works at sends the sessions nobody attends to
//! machines made for them. Two sessions started there for work only
//! that machine serves were carried off with the rest, since nothing
//! said they stay: whoever starts such a session says why, and the
//! session keeps the word.

use super::beside::{a_machine, sprouts};
use super::made_as::{SEED, seed_of, sprouts_own};
use super::maker::skiff_made_by_a_persons;
use super::*;

/// The key a sprout says the why under, and its seed hands it to
/// its session under.
const STAYS: &str = "stays";

/// A why, as a sprout below says it.
const WHY: &str = "it drives the browser on this desk";

/// The hypha one sprout below names as the one its lane works.
const HYPHA: &str = "QEST-20261207-K3STR1";

/// What skiff says of a sprout saying why its session stays whose
/// lane lands on `there`, a machine it reads as none a person works
/// at, whole.
fn none_works_at(there: &str) -> String {
    format!(
        "skiff starts a session that says why it stays only on a machine a person works at, \
         and reads {there} as none, so nothing was started: name one with --on, or leave \
         `stays` out"
    )
}

/// What skiff says of a sprout that says why its session stays and
/// names the hypha its lane works on, whole.
const UNSEEDED: &str = "skiff hands a lane that names the hypha it works on no seed, and only \
                        a seed says why its session stays, so nothing was started: leave \
                        `quest` out, its session making a hypha of its own, or leave `stays` \
                        out";

// A session on a machine a person works at asks its node's worker
// socket, and its lane begins below its hold there. Nothing made
// that machine, so a session that says why it stays is kept there:
// the why rides in the seed of its command, as one line however it
// was spaced, beside the model and the kind where the lane says
// those, and the lane is the lane that said none in all else.
#[tokio::test]
async fn a_lane_on_a_machine_nothing_made_is_handed_why_it_stays_in_its_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");

    let asked =
        json!({"words": ["tidy", "the", "rows"], STAYS: " it drives the\nbrowser on this desk "});
    sprouts(&skiff, asked)
        .await
        .expect("a lane saying why it stays begins below its hold");

    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, STAYS: WHY}),
        "its holder's command hands its session the why in a seed of the first shape"
    );
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "and is a sprout's own, word for word: {command:?}"
    );

    let model = "anthropic/claude-fable-5-2";
    let asked = json!({"words": ["tidy"], STAYS: WHY, "kind": "chore", "model": model});
    let _ = fs::remove_file(&given);
    sprouts(&skiff, asked)
        .await
        .expect("a lane naming a model and saying why it stays begins");
    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    assert_eq!(
        (seed.get("kind"), &seed[STAYS]),
        (None, &json!(WHY)),
        "a model named takes the kind out of its seed and leaves the why: {seed}"
    );
}

// A machine made to work is emptied whole, whatever a session on it
// says, so a why said there would promise what nothing keeps. A
// worker's node refuses the lane that says one, below its asker's
// hold as on a worker beside it, naming the machine it would land
// on and what its asker can do, and starts nothing.
#[tokio::test]
async fn a_lane_that_lands_on_a_machine_made_to_work_is_refused_saying_why_it_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_made_by_a_persons(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    for (asked, there) in [
        (json!({"words": ["tidy"], STAYS: WHY}), "skiff"),
        (
            json!({"words": ["tidy"], "folder": "none", STAYS: WHY}),
            "skiff",
        ),
        (
            json!({"words": ["tidy"], "on": "tern", "zone": "areas/rows", STAYS: WHY}),
            "tern",
        ),
    ] {
        let refused = sprouts(&skiff, asked.clone()).await.err();
        assert_eq!(
            refused,
            Some(none_works_at(there)),
            "wanted {asked} refused naming {there}"
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// The machine that made a worker may be one a person works at, and a
// session on the worker may start one there that stays there. Where
// a link has spoken of that machine since the node began and it is
// no worker by what it declares, the lane is asked of it, the why
// in the seed of the start it is handed; until a link has, the node
// can't read it so and refuses.
#[tokio::test]
async fn a_lane_on_the_machine_that_made_a_worker_says_why_it_stays_once_a_link_spoke_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    let asked = json!({"words": ["tidy", "the", "rows"], "on": "kestrel", STAYS: WHY});

    let refused = sprouts(&skiff, asked.clone()).await.err();
    assert_eq!(
        refused,
        Some(none_works_at("kestrel")),
        "no link has spoken of kestrel since skiff's node began"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "so kestrel is asked nothing"
    );

    let now = jiff::Timestamp::now().as_millisecond();
    skiff.store.mark_linked("kestrel", now).expect("standing");
    sprouts(&skiff, asked)
        .await
        .expect("it sprouts on the machine that made skiff");
    let starts = kestrel.lock().expect("what kestrel was asked").clone();
    let [start] = starts.as_slice() else {
        panic!("kestrel is asked one start: {starts:?}");
    };
    let seed = seed_of(&start.command).expect("a lane saying why it stays is handed a seed");
    assert_eq!(seed[STAYS], json!(WHY), "which says the why: {seed}");
    let said = serde_json::to_value(start).expect("a start is JSON");
    assert_eq!(
        (said.get(STAYS), said["asked"].get(STAYS)),
        (None, None),
        "its start has no such key, nor has what it says of its asking: {said}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A lane that names the hypha it works makes none, so it is handed
// no seed, and the why has nowhere else to go. Started all the
// same, its session would be carried off its machine as any other
// is, which is what the word is said to prevent: the lane is
// refused before its asker's hold is read, the log says a line of
// it, and nothing starts.
#[tokio::test]
async fn a_lane_naming_the_hypha_it_works_is_refused_saying_why_it_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let asked = json!({"words": ["tidy", "the", "rows"], "quest": HYPHA, STAYS: WHY});

    let before = crate::lines::said().len();
    let refused = sprouts(&skiff, asked).await.err();
    let logged = crate::lines::said().split_off(before);

    assert_eq!(refused.as_deref(), Some(UNSEEDED), "refused in words");
    let line = format!("a sprout is refused at a worker socket: {UNSEEDED}");
    assert!(
        logged.contains(&line),
        "the log says a line of it: {logged:?}"
    );
    let ran = fs::read_to_string(&given).unwrap_or_default();
    assert!(
        !ran.lines().any(|word| word.starts_with(SEED)) && ran.is_empty(),
        "nothing was started: {ran}"
    );
}

// A machine's name runs to 34 characters where a provider gives it
// one, and a refusal is read in a line: that one stays under 240
// characters on a machine named so.
#[tokio::test]
async fn the_refusal_of_a_why_beside_a_hypha_is_under_240_characters_at_the_longest_name() {
    let longest = "v2s-kestrel-provider-a1b2c3-012345";
    assert_eq!(longest.len(), 34, "as long as a provider's name");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = a_machine(dir.path(), longest);
    let asked = json!({"words": ["tidy", "the", "rows"], "quest": HYPHA, STAYS: WHY});

    let refused = sprouts(&machine, asked).await.expect_err("it is refused");

    assert_eq!(
        refused,
        UNSEEDED.replacen("skiff", longest, 1),
        "it names the machine whole"
    );
    let long = refused.chars().count();
    assert!(long < 240, "in {long} characters: {refused}");
}

// A session stays by the word, so a why of any other shape is no
// sprout: it is refused whole, in the words that say the shape and
// what is wrong with the one said, and nothing starts.
#[tokio::test]
async fn a_lane_whose_why_is_of_any_other_shape_is_refused_whole_and_nothing_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let long = "a".repeat(241);
    for (other, shown) in [
        (json!(""), "empty"),
        (json!("  \n "), "empty"),
        (json!(long), "241 characters long"),
        (json!("2026"), "without a letter in it"),
        (json!("its desk\u{1b}[2J"), "with a control character in it"),
        (json!(null), "null"),
        (json!(7), "a number"),
        (json!(["it stays"]), "a list"),
    ] {
        let asked = json!({"words": ["tidy", "the", "rows"], STAYS: other});
        let refused = sprouts(&skiff, asked.clone()).await.err();
        let wanted = format!(
            "a sprout's `stays` is one line of 1 to 240 characters saying why its session \
             stays where it starts, and this one is {shown}: say why in a sentence, or leave \
             the word out"
        );
        assert_eq!(
            refused,
            Some(wanted),
            "wanted {asked} refused in the words that say the shape"
        );
    }
    assert!(!given.exists(), "nothing was started");
}
