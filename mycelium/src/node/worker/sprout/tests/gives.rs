//! The quest a sprout gives the worker machine beside its own that
//! its lane is asked of, on its own machine's word.
//!
//! A session on skiff, a worker machine kestrel made, sprouts a
//! second session of the quest it works on tern, a worker machine
//! beside it. Kestrel said nothing of tern and that quest, so until
//! this the lane began on tern at a quest tern held nothing of.
//! The cases hold skiff's node to this: it gives tern the quest to
//! write before it asks the start, and says in the start which
//! quest it gives; where tern's end answers that nothing started it
//! takes back what this sprout gave, leaves a gift that stood before
//! it, and tells its asker a lane that works; and it gives nothing,
//! and says nothing given, of a quest its asker doesn't work, one
//! kestrel said tern was given, one not shown to be of its realm,
//! one whose handover names a secret, or to the machine that made
//! it, each lane asked as it was before.

use super::beside::{skiff_beside_machines, sprouts};
use super::maker::skiff_made_by_a_persons;
use super::*;
use crate::share::exchange::Places;

/// The quest skiff's session says it works.
const WORKED: &str = "QEST-20261106-KP0L6A";

/// A quest skiff's session doesn't work.
const ANOTHER: &str = "QEST-20261116-42P0R4";

/// A README that names the realm skiff's node is of.
const OF_THE_REALM: &str = "---\nrealm: work\n---\n# Worked\n";

/// Where skiff keeps the quests it shares.
fn places_of(skiff: &Shared<Memory>) -> Arc<Places> {
    skiff.shares.clone().expect("skiff shares quests")
}

/// Lays `quest` in the store of quests skiff keeps, its README
/// naming skiff's realm.
fn quest_reads(skiff: &Shared<Memory>, quest: &str) {
    let record = places_of(skiff).quests.join(quest);
    fs::create_dir_all(&record).expect("the quest's folder");
    fs::write(record.join("README.md"), OF_THE_REALM).expect("its README");
}

/// A sprout of a lane on `machine` that works `quest`, where it
/// names one.
fn lane_on(machine: &str, quest: Option<&str>) -> Value {
    let mut asked = json!({"words": ["hello"], "on": machine, "zone": "areas/rows"});
    if let Some(quest) = quest {
        asked["quest"] = json!(quest);
    }
    asked
}

/// What the one start `asked` holds says its node gives, as it
/// crosses.
fn gives(asked: &Arc<Mutex<Vec<Start>>>) -> Value {
    let asked = asked.lock().expect("what was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("one start is asked: {asked:?}");
    };
    let said = serde_json::to_value(start).expect("a start is said");
    said["asked"]["gives"].clone()
}

#[tokio::test]
async fn a_lane_of_its_askers_quest_on_a_machine_beside_gives_that_machine_the_quest_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    quest_reads(&skiff, WORKED);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let before = crate::lines::said().len();
    let sprouted = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    let sprouted = sprouted.expect("it sprouts on tern");
    assert_eq!(sprouted.machine, "tern", "where tern says it began");
    assert_eq!(
        gives(&tern),
        json!(WORKED),
        "the start says which quest skiff gives tern on its own word"
    );
    assert!(
        places_of(&skiff).given_to_write("tern", WORKED),
        "and tern is given it to write, so what the lane writes of it comes back"
    );
    let gave = "sprout: skiff gives tern QEST-20261106-KP0L6A to write on its own word, for the \
                lane 4UHC5Q sprouts there";
    let said = crate::lines::said();
    assert!(
        said[before..].iter().any(|line| line == gave),
        "the log says on whose word it was given: {:?}",
        &said[before..]
    );
}

// Tern's end refuses before it hands its node anything, in the words
// that promise nothing started. A gift this sprout made is then
// nobody's to write under, so it is taken back; one that stood
// before, a person's or a carry's, is left as it stood.
#[tokio::test]
async fn a_lane_the_machine_beside_starts_nothing_of_is_refused_and_its_own_gift_taken_back() {
    let refused = "nothing started: tern starts no lane of QEST-20261106-KP0L6A for skiff, \
                   since it keeps no word of the machine that made it that skiff was given it";
    let told = "skiff began no lane: tern didn't take QEST-20261106-KP0L6A on this machine's \
                word, so no session there could load it; sprout it on skiff by name";
    for stood in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_beside_machines(dir.path());
        quest_reads(&skiff, WORKED);
        let places = places_of(&skiff);
        if stood {
            places.offer(WORKED, &[]).expect("shared with its links");
            (places.give_to_write("tern", WORKED)).expect("given by a person");
        }
        let tern = skiff.asks.refusing_starts_as("tern", refused);
        let came = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
        assert_eq!(
            came.expect_err("tern started nothing"),
            told,
            "its asker is told a lane that works, a gift standing before: {stood}"
        );
        assert_eq!(gives(&tern), json!(WORKED), "tern was asked, told the gift");
        assert_eq!(
            places.given_to_write("tern", WORKED),
            stood,
            "only the gift this sprout made is taken back: {stood}"
        );
    }
    // As long as a worker machine's name runs: 34 characters.
    let longest = "m".repeat(34);
    let real = told.replace("skiff", &longest).replace("tern", &longest);
    assert!(
        real.chars().count() < 240,
        "in under 240 characters between machines named as these are"
    );
}

// A refusal that doesn't say nothing started may be of a lane that
// began, and a session there writes the quest: the gift stands.
#[tokio::test]
async fn a_lane_refused_in_other_words_leaves_what_its_sprout_gave() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    quest_reads(&skiff, WORKED);
    let refused = "tern's node answered: it holds as many sessions as it may";
    let tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    assert_eq!(
        came.expect_err("tern began nothing it says"),
        refused,
        "its asker is told tern's words"
    );
    assert_eq!(gives(&tern), json!(WORKED), "tern was asked, told the gift");
    assert!(
        places_of(&skiff).given_to_write("tern", WORKED),
        "and what the sprout gave stands"
    );
}

/// What stands on skiff before its session sprouts.
type Laid<'a> = &'a dyn Fn(&Shared<Memory>);

// The gift is held to a carry's bounds. A lane past one is asked as
// it was before a sprout gave anything: begun where it was asked,
// nothing given and nothing said given.
#[tokio::test]
async fn a_lane_past_a_carrys_bounds_is_asked_as_before_with_nothing_given() {
    let shown = |skiff: &Shared<Memory>| quest_reads(skiff, WORKED);
    let both = |skiff: &Shared<Memory>| {
        quest_reads(skiff, WORKED);
        quest_reads(skiff, ANOTHER);
    };
    let unshown = |_: &Shared<Memory>| {};
    let said_given = |skiff: &Shared<Memory>| {
        quest_reads(skiff, WORKED);
        let pair = places_of(skiff).state.join("siblings/tern").join(WORKED);
        fs::create_dir_all(&pair).expect("the pair's folder");
        fs::write(pair.join("given"), "").expect("kestrel's word that tern was given it");
    };
    let secret = |skiff: &Shared<Memory>| {
        quest_reads(skiff, WORKED);
        let handover = places_of(skiff).scratch.join(WORKED).join("handover");
        fs::create_dir_all(&handover).expect("its handover");
        fs::write(handover.join("id_ed25519"), "").expect("a key laid in it");
    };
    let cases: [(&str, &str, Option<&str>, Laid<'_>); 6] = [
        ("no quest named", "tern", None, &shown),
        (
            "a quest its asker doesn't work",
            "tern",
            Some(ANOTHER),
            &both,
        ),
        (
            "a quest not shown to be its realm's",
            "tern",
            Some(WORKED),
            &unshown,
        ),
        (
            "a quest kestrel said tern was given",
            "tern",
            Some(WORKED),
            &said_given,
        ),
        (
            "a quest whose handover names a secret",
            "tern",
            Some(WORKED),
            &secret,
        ),
        (
            "the machine that made skiff",
            "kestrel",
            Some(WORKED),
            &shown,
        ),
    ];
    for (what, machine, quest, laid) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut asked = lane_on(machine, quest);
        let (skiff, _given, _book) = if machine == "kestrel" {
            // A lane on the machine that made skiff names no zone.
            asked.as_object_mut().expect("an ask").remove("zone");
            skiff_made_by_a_persons(dir.path())
        } else {
            skiff_beside_machines(dir.path())
        };
        laid(&skiff);
        let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
        let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
        let sprouted = sprouts(&skiff, asked).await;
        let sprouted = sprouted.unwrap_or_else(|why| panic!("{what}: it sprouts: {why}"));
        assert_eq!(sprouted.machine, machine, "{what}: where it was asked");
        let places = places_of(&skiff);
        for (to, starts) in [("tern", &tern), ("kestrel", &kestrel)] {
            for quest in [WORKED, ANOTHER] {
                assert!(
                    !places.given(to, quest),
                    "{what}: {to} is given nothing of {quest}"
                );
            }
            if to == machine {
                assert_eq!(gives(starts), Value::Null, "{what}: nothing is said given");
            }
        }
    }
}
