//! The hypha a sprout gives the worker machine beside its own that
//! its lane lands on, on its own machine's word, where it asks so.
//!
//! A session on skiff, a worker machine kestrel made, makes a ramus
//! of the hypha it works and sprouts a session into it on tern, a
//! worker machine beside it. Kestrel said nothing of tern and the
//! ramus, so a lane begun there stands where nothing holds the
//! ramus. The cases hold skiff's node to this, of a sprout that
//! asks the gift: it gives the machine the lane lands on the ramus
//! to write before it asks the start, the machine it names or the
//! one the lane is placed on, and says in the start which hypha it
//! gives; where that machine's end answers that nothing started it
//! takes back what this sprout gave, leaves a gift that stood
//! before it, and tells its asker the sprout that works; it starts
//! nothing, and gives nothing, where the hypha is no ramus of the
//! one its asker works, isn't shown to be of its realm, or names a
//! secret in its handover; and it starts the lane with nothing
//! given where nothing needs giving, or where the sprout asks no
//! gift.
//!
//! What tern's lane writes of the ramus reaches kestrel only once
//! kestrel gives tern the ramus, and kestrel gives by the carries a
//! worker machine it made tells it left it. So skiff's node keeps a
//! line of each gift a sprout of its made that stands, and tells it
//! among its carries as one that left skiff for tern: named by the
//! sprout's id where a carry names its session, the newest alone of
//! each machine and hypha, and told again by a node started again.

use super::beside::{skiff_beside_machines, sprouts};
use super::maker::skiff_made_by_a_persons;
use super::placed::{asked_beside, at_home_and_full};
use super::*;
use crate::share::exchange::Places;

/// The hypha skiff's session says it works.
const WORKED: &str = "QEST-20261106-KP0L6A";

/// A ramus of it, which skiff's session made.
const RAMUS: &str = "QEST-20261116-42P0R4";

/// A hypha skiff's session doesn't work, and no ramus of one.
const ANOTHER: &str = "QEST-20261120-7ZH2Q1";

/// Where skiff keeps the hyphae it shares.
fn places_of(skiff: &Shared<Memory>) -> Arc<Places> {
    skiff.shares.clone().expect("skiff shares hyphae")
}

/// Lays the hypha `id` in the store skiff keeps, its README naming
/// the `realm` it is of and the hypha `above` it, each where one is
/// given.
fn hypha_reads(skiff: &Shared<Memory>, id: &str, realm: Option<&str>, above: Option<&str>) {
    let record = places_of(skiff).quests.join(id);
    fs::create_dir_all(&record).expect("the hypha's folder");
    let realm = realm.map(|realm| format!("realm: {realm}\n"));
    let above = above.map(|above| format!("parent: {above}\n"));
    let front = [realm, above].into_iter().flatten().collect::<String>();
    let readme = format!("---\n{front}---\n# A Hypha\n");
    fs::write(record.join("README.md"), readme).expect("its README");
}

/// Lays [`RAMUS`] on skiff as a ramus of the hypha its session
/// works, of skiff's realm.
fn ramus_reads(skiff: &Shared<Memory>) {
    hypha_reads(skiff, RAMUS, Some("work"), Some(WORKED));
}

/// A sprout of a lane on `machine` into [`RAMUS`] that asks that
/// machine be given it.
fn lane_given_on(machine: &str) -> Value {
    json!({"words": ["hello"], "on": machine, "zone": "areas/rows", "quest": RAMUS,
           "give": true})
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

/// What skiff tells a sprout that asked it to give `to` the hypha
/// `id` where it wasn't given.
fn unmade(to: &str, id: &str) -> String {
    format!(
        "skiff can't give {to} hypha {id} to write, so nothing was started: a sprout that \
         names no hypha starts a session that makes a hypha of its own"
    )
}

#[tokio::test]
async fn a_lane_asked_to_give_its_askers_ramus_gives_the_machine_beside_the_ramus_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    ramus_reads(&skiff);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let before = crate::lines::said().len();
    let sprouted = sprouts(&skiff, lane_given_on("tern")).await;
    let sprouted = sprouted.expect("it sprouts on tern");
    assert_eq!(sprouted.machine, "tern", "where tern says it began");
    assert_eq!(
        gives(&tern),
        json!(RAMUS),
        "the start says which hypha skiff gives tern on its own word"
    );
    assert!(
        places_of(&skiff).given_to_write("tern", RAMUS),
        "and tern is given it to write, so what the lane writes of it comes back"
    );
    assert!(
        !places_of(&skiff).given("tern", WORKED),
        "the ramus alone is given, and nothing of the hypha above it"
    );
    let gave = "sprout: skiff gives tern QEST-20261116-42P0R4 to write on its own word, for the \
                lane 4UHC5Q sprouts there";
    let said = crate::lines::said();
    assert!(
        said[before..].iter().any(|line| line == gave),
        "the log says on whose word it was given: {:?}",
        &said[before..]
    );
}

// A lane that names no machine, from a hold in its sessions' home on
// a full cloud machine, is placed on a machine beside. The gift goes
// where the lane lands, which its asker never named.
#[tokio::test]
async fn a_lane_placed_on_a_machine_beside_gives_that_machine_its_askers_ramus() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    ramus_reads(&skiff);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    at_home_and_full(&mut skiff, dir.path());
    let asked = json!({"words": ["plan the trip"], "quest": RAMUS, "give": true});
    let sprouted = sprouts(&skiff, asked).await;
    let sprouted = sprouted.expect("it sprouts where it is placed");
    let start = asked_beside(&sprouted, &tern, &wren);
    let said = serde_json::to_value(&start).expect("a start is said");
    assert_eq!(
        said["asked"]["gives"],
        json!(RAMUS),
        "the start {} was asked says the hypha skiff gives it",
        sprouted.machine
    );
    let places = places_of(&skiff);
    for machine in ["tern", "wren"] {
        assert_eq!(
            places.given_to_write(machine, RAMUS),
            machine == sprouted.machine,
            "the machine the lane lands on is given it, and no other: {machine}"
        );
    }
}

// Tern's end refuses before it hands its node anything, in the words
// that promise nothing started. A gift this sprout made is then
// nobody's to write under, so it is taken back; one that stood
// before, a person's or a carry's, is left as it stood.
#[tokio::test]
async fn a_lane_the_machine_beside_starts_nothing_of_is_refused_and_its_own_gift_taken_back() {
    let refused = "nothing started: tern starts no lane of QEST-20261116-42P0R4 for skiff, \
                   since it keeps no word of the machine that made it that skiff was given it";
    let told = unmade("tern", RAMUS);
    for stood in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_beside_machines(dir.path());
        ramus_reads(&skiff);
        let places = places_of(&skiff);
        if stood {
            places.offer(RAMUS, &[]).expect("shared with its links");
            (places.give_to_write("tern", RAMUS)).expect("given by a person");
        }
        let tern = skiff.asks.refusing_starts_as("tern", refused);
        let came = sprouts(&skiff, lane_given_on("tern")).await;
        assert_eq!(
            came.expect_err("tern started nothing"),
            told,
            "its asker is told the sprout that works, a gift standing before: {stood}"
        );
        assert_eq!(gives(&tern), json!(RAMUS), "tern was asked, told the gift");
        assert_eq!(
            places.given_to_write("tern", RAMUS),
            stood,
            "only the gift this sprout made is taken back: {stood}"
        );
    }
    // As long as a worker machine's name and a hypha's id run: 34
    // characters and 40.
    let (longest, id) = ("m".repeat(34), "q".repeat(40));
    let real = told.replace("skiff", &longest).replace("tern", &longest);
    let real = real.replace(RAMUS, &id);
    assert!(
        real.len() < 240,
        "in under 240 bytes between machines and of a hypha named as these are: {}",
        real.len()
    );
}

// A refusal that doesn't say nothing started may be of a lane that
// began, and a session there writes the hypha: the gift stands.
#[tokio::test]
async fn a_lane_refused_in_other_words_leaves_what_its_sprout_gave() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    ramus_reads(&skiff);
    let refused = "tern's node answered: it holds as many sessions as it may";
    let tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_given_on("tern")).await;
    assert_eq!(
        came.expect_err("tern began nothing it says"),
        refused,
        "its asker is told tern's words"
    );
    assert_eq!(gives(&tern), json!(RAMUS), "tern was asked, told the gift");
    assert!(
        places_of(&skiff).given_to_write("tern", RAMUS),
        "and what the sprout gave stands"
    );
}

/// Has skiff keep its carries under `dir`, as a node given folders
/// does, and not where nothing can be kept.
fn keeps_carries_in(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.carries = dir.join("kept").join("carries.jsonl");
}

/// What skiff's node tells, among its carries, of the hyphae its
/// sprouts gave: each line it tells that names no session.
fn told_of_gifts(skiff: &Shared<Memory>) -> Vec<Value> {
    let told = skiff.store.told_carries().remove("skiff");
    let told = told.unwrap_or_default().into_iter();
    told.filter(|line| line.get("session").is_none()).collect()
}

/// The machine and the hypha `line` names, where it is one told of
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

// Kestrel, which made skiff and tern, gives tern a hypha only for a
// carry skiff tells it left skiff for tern, and a sprout carries no
// session: untold, what the lane wrote on tern reached kestrel by no
// road.
#[tokio::test]
async fn a_gift_a_sprout_made_that_stands_is_told_as_a_carry_that_left_for_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    ramus_reads(&skiff);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let sprouted = sprouts(&skiff, lane_given_on("tern")).await;
    sprouted.expect("it sprouts on tern");
    let told = told_of_gifts(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", RAMUS))],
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
    ramus_reads(&skiff);
    let refused = "tern's node answered: it holds as many sessions as it may";
    let _tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_given_on("tern")).await;
    assert_eq!(
        came.expect_err("tern began nothing it says"),
        refused,
        "its asker is told tern's words"
    );
    let told = told_of_gifts(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", RAMUS))],
        "the gift stands, so it is told: {told:?}"
    );
}

// A gift taken back is nobody's to write under, so the machine that
// made both is told of none: told, it would give tern a hypha no
// lane of skiff's began there under.
#[tokio::test]
async fn a_gift_taken_back_as_nothing_started_is_told_to_nobody() {
    let refused = "nothing started: tern starts no lane of QEST-20261116-42P0R4 for skiff, \
                   since it keeps no word of the machine that made it that skiff was given it";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    ramus_reads(&skiff);
    let tern = skiff.asks.refusing_starts_as("tern", refused);
    let came = sprouts(&skiff, lane_given_on("tern")).await;
    came.expect_err("tern started nothing");
    assert_eq!(gives(&tern), json!(RAMUS), "tern was asked, told the gift");
    skiff.tell_carries();
    assert_eq!(
        told_of_gifts(&skiff),
        Vec::<Value>::new(),
        "nothing is told of a gift that was taken back"
    );
}

// Each sprout of a hypha on a machine gives it again, and a cell may
// sprout many: told each, they would crowd the node's carries out of
// what it may tell at once, and the newest says all the older do.
#[tokio::test]
async fn gifts_are_told_the_newest_alone_of_each_machine_and_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    keeps_carries_in(&mut skiff, dir.path());
    ramus_reads(&skiff);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let _wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    for machine in ["tern", "wren", "tern"] {
        let sprouted = sprouts(&skiff, lane_given_on(machine)).await;
        sprouted.unwrap_or_else(|why| panic!("it sprouts on {machine}: {why}"));
    }
    let told = told_of_gifts(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", RAMUS)), Some(("wren", RAMUS))],
        "one line of each machine given the hypha, the newest first: {told:?}"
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
    ramus_reads(&skiff);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let sprouted = sprouts(&skiff, lane_given_on("tern")).await;
    sprouted.expect("it sprouts on tern");
    // A node over the same kept carries, with a store that holds
    // nothing the first told.
    let (mut skiff, _given, _book) = skiff_beside_machines(&again);
    keeps_carries_in(&mut skiff, dir.path());
    assert_eq!(
        told_of_gifts(&skiff),
        Vec::<Value>::new(),
        "nothing told yet"
    );
    skiff.tell_carries();
    let told = told_of_gifts(&skiff);
    assert_eq!(
        told.iter().map(gift_told).collect::<Vec<_>>(),
        [Some(("tern", RAMUS))],
        "it tells of the gift from what the first run kept: {told:?}"
    );
}

/// What stands on skiff before its session sprouts.
type Laid<'a> = &'a dyn Fn(&Shared<Memory>);

// A sprout that asks the gift asks that its lane's machine hold the
// hypha before anything starts there. Where skiff can't give it, a
// lane begun all the same would stand where nothing holds its
// hypha, so nothing starts, and its asker is told the sprout that
// works on every machine; the log says what kept the gift.
#[tokio::test]
async fn a_lane_asked_to_give_what_skiff_cant_starts_nothing_and_is_told_the_sprout_that_works() {
    let absent = |_: &Shared<Memory>| {};
    let above_none = |skiff: &Shared<Memory>| hypha_reads(skiff, RAMUS, Some("work"), None);
    let above_another = |skiff: &Shared<Memory>| {
        hypha_reads(skiff, RAMUS, Some("work"), Some(ANOTHER));
    };
    let unshown = |skiff: &Shared<Memory>| hypha_reads(skiff, RAMUS, None, Some(WORKED));
    let secret = |skiff: &Shared<Memory>| {
        ramus_reads(skiff);
        let handover = places_of(skiff).scratch.join(RAMUS).join("handover");
        fs::create_dir_all(&handover).expect("its handover");
        fs::write(handover.join("id_ed25519"), "").expect("a key laid in it");
    };
    let cases: [(&str, Laid<'_>); 5] = [
        ("a hypha skiff holds no README of", &absent),
        ("a hypha that names none above it", &above_none),
        ("a ramus of a hypha its asker doesn't work", &above_another),
        ("a ramus not shown to be its realm's", &unshown),
        ("a ramus whose handover names a secret", &secret),
    ];
    for (what, laid) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _book) = skiff_beside_machines(dir.path());
        laid(&skiff);
        let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
        let before = crate::lines::said().len();
        let came = sprouts(&skiff, lane_given_on("tern")).await;
        assert_eq!(
            came.expect_err("nothing is given, so nothing starts"),
            unmade("tern", RAMUS),
            "{what}: its asker is told the sprout that works"
        );
        assert!(
            tern.lock().expect("what tern was asked").is_empty() && !given.exists(),
            "{what}: nothing is started, on tern or here"
        );
        assert!(
            !places_of(&skiff).given("tern", RAMUS),
            "{what}: tern is given nothing of it"
        );
        let kept = "sprout: skiff gives tern nothing of QEST-20261116-42P0R4 on its own word \
                    for the lane 4UHC5Q sprouts there, so it starts none: ";
        let said = crate::lines::said();
        assert!(
            said[before..].iter().any(|line| line.starts_with(kept)),
            "{what}: the log says what kept the gift: {:?}",
            &said[before..]
        );
    }
}

// Nothing needs giving where the lane's machine holds the hypha by
// another word, or is the one every hypha comes home to: the lane
// is asked as it stands, nothing given and nothing said given.
#[tokio::test]
async fn a_lane_asked_to_give_where_nothing_needs_giving_starts_with_nothing_given() {
    let said_given = |skiff: &Shared<Memory>| {
        let pair = places_of(skiff).state.join("siblings/tern").join(RAMUS);
        fs::create_dir_all(&pair).expect("the pair's folder");
        fs::write(pair.join("given"), "").expect("kestrel's word that tern was given it");
    };
    let nothing = |_: &Shared<Memory>| {};
    let cases: [(&str, &str, Laid<'_>); 2] = [
        ("a ramus kestrel said tern was given", "tern", &said_given),
        ("the machine that made skiff", "kestrel", &nothing),
    ];
    for (what, machine, laid) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut asked = lane_given_on(machine);
        let (skiff, _given, _book) = if machine == "kestrel" {
            // A lane on the machine that made skiff names no zone.
            asked.as_object_mut().expect("an ask").remove("zone");
            skiff_made_by_a_persons(dir.path())
        } else {
            skiff_beside_machines(dir.path())
        };
        ramus_reads(&skiff);
        laid(&skiff);
        let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
        let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
        let sprouted = sprouts(&skiff, asked).await;
        let sprouted = sprouted.unwrap_or_else(|why| panic!("{what}: it sprouts: {why}"));
        assert_eq!(sprouted.machine, machine, "{what}: where it was asked");
        let places = places_of(&skiff);
        for (to, starts) in [("tern", &tern), ("kestrel", &kestrel)] {
            assert!(
                !places.given(to, RAMUS),
                "{what}: {to} is given nothing of it"
            );
            if to == machine {
                assert_eq!(gives(starts), Value::Null, "{what}: nothing is said given");
            }
        }
    }
}

// An asker that heard no answer asks again under the name it gave
// its lane. The ask again is left to the start, which answers the
// lane its first began: nothing is given a second time, and it is
// refused nothing though the hypha no longer reads as a ramus.
#[tokio::test]
async fn a_lane_asked_again_under_its_name_is_given_nothing_twice_and_refused_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    ramus_reads(&skiff);
    let _tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = || {
        let mut asked = lane_given_on("tern");
        asked["once"] = json!("01J-mine");
        asked
    };
    let first = sprouts(&skiff, asked()).await.expect("it sprouts on tern");
    hypha_reads(&skiff, RAMUS, Some("work"), None);
    let before = crate::lines::said().len();

    let again = sprouts(&skiff, asked()).await;

    let again = again.expect("asked again, it is answered its lane");
    assert_eq!(
        (&again.machine, &again.held),
        (&first.machine, &first.held),
        "the same lane both times"
    );
    let said = crate::lines::said();
    assert!(
        !said[before..]
            .iter()
            .any(|line| line.contains(" gives tern ")),
        "and nothing is said of a gift the second time: {:?}",
        &said[before..]
    );
}

// A sprout that names a hypha and asks no gift is asked as it
// stands: the hypha is told to its lane and given to no machine.
#[tokio::test]
async fn pin_that_a_lane_naming_a_ramus_that_asks_no_gift_is_begun_with_nothing_given() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    ramus_reads(&skiff);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let mut asked = lane_given_on("tern");
    asked.as_object_mut().expect("an ask").remove("give");
    let sprouted = sprouts(&skiff, asked).await;
    let sprouted = sprouted.expect("it sprouts on tern");
    assert_eq!(sprouted.machine, "tern", "where it was asked");
    assert_eq!(gives(&tern), Value::Null, "nothing is said given");
    assert!(
        !places_of(&skiff).given("tern", RAMUS),
        "and tern is given nothing of it"
    );
}

// The word asks that a machine be given the hypha the sprout names,
// so it means nothing of a sprout that names none: refused before
// its asker's hold is read, whole, and never read as not said.
#[tokio::test]
async fn a_lane_that_asks_a_gift_and_names_no_hypha_is_refused_before_anything_starts() {
    let told = "skiff takes `give` on a sprout only with `quest`, the hypha it gives, so \
                nothing was started: name the hypha or leave `give` out";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows", "give": true});
    let came = sprouts(&skiff, asked).await;
    assert_eq!(
        came.expect_err("a gift of no hypha"),
        told,
        "the machine first, and the two ways on"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty() && !given.exists(),
        "nothing is started, on tern or here"
    );
    let real = told.replace("skiff", &"m".repeat(34));
    assert!(real.len() < 240, "in under 240 bytes: {}", real.len());
    // Said as anything but a yes or a no, the ask is refused whole.
    let mut wordy = lane_given_on("tern");
    wordy["give"] = json!("yes");
    let came = sprouts(&skiff, wordy).await;
    let why = came.expect_err("a gift asked in a word");
    assert!(
        why.contains("invalid type") && why.contains("boolean"),
        "an ask whose `give` is no yes or no is no ask: {why}"
    );
}
