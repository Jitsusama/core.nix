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
