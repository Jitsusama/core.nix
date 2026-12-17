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
//!
//! What tern's lane writes of the quest reaches kestrel only once
//! kestrel gives tern the quest, and kestrel gives by the carries a
//! worker machine it made tells it left it. So skiff's node keeps a
//! line of each gift a sprout of its made that stands, and tells it
//! among its carries as one that left skiff for tern: named by the
//! sprout's id where a carry names its session, the newest alone of
//! each machine and quest, and told again by a node started again.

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

/// Has skiff keep its carries under `dir`, as a node given folders
/// does, and not where nothing can be kept.
fn keeps_carries_in(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.carries = dir.join("kept").join("carries.jsonl");
}

/// What skiff's node tells, among its carries, of the quests its
/// sprouts gave: each line it tells that names no session.
fn told_given(skiff: &Shared<Memory>) -> Vec<Value> {
    let told = skiff.store.told_carries().remove("skiff");
    let told = told.unwrap_or_default().into_iter();
    told.filter(|line| line.get("session").is_none()).collect()
}

/// The machine and the quest `line` names, where it is one told of
/// a sprout's gift as a carry that left skiff: timed, named by a
/// sprout's id, left, and saying nothing else.
fn gift_told(line: &Value) -> Option<(&str, &str)> {
    let said = |name: &str| line.get(name).and_then(Value::as_str);
    let timed = said("at").is_some_and(|at| at.parse::<jiff::Timestamp>().is_ok());
    let named = said("sprout").is_some_and(crate::sprout::is_sprout_id);
    let left = said("from") == Some("skiff") && line.get("left") == Some(&json!(true));
    let only = line.as_object().is_some_and(|line| line.len() == 6);
    (timed && named && left && only).then_some((said("to")?, said("quest")?))
}

// Kestrel, which made skiff and tern, gives tern a quest only for a
// carry skiff tells it left skiff for tern, and a sprout kept no
// such line: what the lane wrote on tern reached kestrel by no road.
#[tokio::test]
async fn a_gift_a_sprout_made_that_stands_is_told_as_a_carry_that_left_for_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    quest_reads(&skiff, WORKED);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let sprouted = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    sprouted.expect("it sprouts on tern");
    let told = told_given(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", WORKED))],
        "skiff tells of the gift as left for tern, by the sprout's id: {told:?}"
    );
}

// A refusal in other words may be of a lane that began, so the gift
// stands and is told as one whose start was answered is.
#[tokio::test]
async fn a_gift_left_standing_by_a_lane_refused_in_other_words_is_told_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    quest_reads(&skiff, WORKED);
    let refused = "tern's node answered: it holds as many sessions as it may";
    let _tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    came.expect_err("tern began nothing it says");
    let told = told_given(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", WORKED))],
        "the gift stands, so it is told: {told:?}"
    );
}

// A gift taken back is nobody's to write under, so the machine that
// made both is told of none: told, it would give tern a quest no
// lane of skiff's began there under.
#[tokio::test]
async fn a_gift_taken_back_as_nothing_started_is_told_to_nobody() {
    let refused = "nothing started: tern starts no lane of QEST-20261106-KP0L6A for skiff, \
                   since it keeps no word of the machine that made it that skiff was given it";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    quest_reads(&skiff, WORKED);
    let _tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    came.expect_err("tern started nothing");
    skiff.tell_carries();
    assert_eq!(
        told_given(&skiff),
        Vec::<Value>::new(),
        "nothing is told of a gift that was taken back"
    );
}

// Each sprout of a quest on a machine gives it again, and a cell may
// sprout many: told each, they would crowd the node's carries out of
// what it may tell at once, and the newest says all the older do.
#[tokio::test]
async fn gifts_are_told_the_newest_alone_of_each_machine_and_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    quest_reads(&skiff, WORKED);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let _wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    for machine in ["tern", "wren", "tern"] {
        let sprouted = sprouts(&skiff, lane_on(machine, Some(WORKED))).await;
        sprouted.unwrap_or_else(|why| panic!("it sprouts on {machine}: {why}"));
    }
    let told = told_given(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", WORKED)), Some(("wren", WORKED))],
        "one line of each machine given the quest, the newest first: {told:?}"
    );
}

// Kestrel's node may be silent as the lane is sprouted and skiff's
// started again before kestrel answers: told from its memory alone,
// the gift would be told to nobody.
#[tokio::test]
async fn a_node_started_again_tells_of_the_gifts_its_sprouts_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (first, again) = (dir.path().join("first"), dir.path().join("again"));
    for run in [&first, &again] {
        fs::create_dir_all(run).expect("a run's folder");
    }
    let (mut skiff, _given, _book) = skiff_beside_machines(&first);
    keeps_carries_in(&mut skiff, dir.path());
    quest_reads(&skiff, WORKED);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let sprouted = sprouts(&skiff, lane_on("tern", Some(WORKED))).await;
    sprouted.expect("it sprouts on tern");
    // A node over the same kept carries, with a store that holds
    // nothing the first told.
    let (mut skiff, _given, _book) = skiff_beside_machines(&again);
    keeps_carries_in(&mut skiff, dir.path());
    assert_eq!(told_given(&skiff), Vec::<Value>::new(), "nothing told yet");
    skiff.tell_carries();
    let told = told_given(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", WORKED))],
        "it tells of the gift from what the first run kept: {told:?}"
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
