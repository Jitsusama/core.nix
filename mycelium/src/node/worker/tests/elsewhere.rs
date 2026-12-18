//! Which machine a quest was read from, said to a worker's session: on the
//! quest's own answer where another machine answered it, and in the index's
//! list for each of the last quests the node read so, until its own index
//! holds the quest.

use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::super::Shared;
use super::beside::{carry, maker_said_given, shares_in};
use super::far::{LATER, OSPREY, SKIFF, asking, dialled, handed, hanging, record_of, said};
use crate::store::memory::Memory;

/// A quest skiff was given whose files haven't come, which the
/// machine that made skiff said tern was given too.
const BOTH: &str = "QEST-20261120-BOTH01";

/// A link's two ends, as a test holds them.
type Link = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// What `machine`'s session reads of `quest` where the machine at the
/// far end of `link` answers `record` for it.
async fn read_from(
    machine: &Shared<Memory>,
    link: &mut Link,
    quest: &str,
    record: &Value,
) -> Value {
    let mut read = asking(machine, json!({"Hyphae": {"quest": quest}}));
    let asked = handed(&mut link.0, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": record}}});
    said(&mut link.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    read.await.expect("the reader's run")
}

/// The first page of `machine`'s index, as its session reads it.
async fn index_of(machine: &Shared<Memory>) -> Value {
    let index = asking(machine, json!({"Hyphae": {}})).await;
    index.expect("the reader's run")["Ok"]["Hyphae"].take()
}

/// The id of each quest `index` lists under `field`, in its order.
fn ids(index: &Value, field: &str) -> Vec<String> {
    let listed = index[field].as_array().map_or(&[][..], Vec::as_slice);
    let id = |each: &Value| match field {
        "elsewhere" => each["record"]["id"].as_str().map(str::to_owned),
        _ => each["id"].as_str().map(str::to_owned),
    };
    listed.iter().filter_map(id).collect()
}

/// The id of the `n`th quest a test reads of osprey.
fn nth(n: usize) -> String {
    format!("QEST-20261201-N{n:05}")
}

// KP0L6A 42c233e0 (5 December 2026), on Joel's "a mycelial network
// that is self supporting and growing": "say in `hyphae list` on a
// room which machine each quest it doesn't hold was heard of from."
// A room's node knows a quest it doesn't hold only by having read it,
// and said nothing of where: our council (000059) found a reader is
// never told whose copy it has. KP0L6A 43d33ee7: the machine is its
// name as this node's link knows it, never a word the record carries.
#[tokio::test]
async fn a_quest_read_from_another_machine_is_said_and_listed_with_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    machine.shares = Some(Arc::new(places));
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry("tern")).await;

    // What the record says of where it is from is the record's own.
    let mut ospreys = record_of(OSPREY);
    ospreys["from"] = json!("kestrel");
    assert_eq!(
        read_from(&machine, &mut osprey, OSPREY, &ospreys).await,
        json!({"Ok": {"Hypha": {"record": ospreys, "from": "osprey"}}}),
        "read from the machine the node hangs from, and said so"
    );
    // Osprey can't answer now, so tern, beside it, does.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut osprey.0, &mut read).await;
    let cant = json!({"Err": "osprey's node gave no answer for the hypha; ask again"});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": cant})).await;
    let asked = handed(&mut tern.0, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": record_of(BOTH)}}});
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Ok": {"Hypha": {"record": record_of(BOTH), "from": "tern"}}}),
        "read from the room beside, and said so"
    );
    // A quest the machine's own index holds is from nowhere else.
    let own = asking(&machine, json!({"Hyphae": {"quest": SKIFF}})).await;
    let own = own.expect("the reader's run")["Ok"]["Hypha"].take();
    assert_eq!(own["record"]["id"], json!(SKIFF), "{own}");
    assert!(own.get("from").is_none(), "its own names no machine: {own}");

    let index = index_of(&machine).await;
    assert_eq!(ids(&index, "records"), [SKIFF], "what it holds: {index}");
    assert_eq!(
        index["elsewhere"],
        json!([
            {"from": "osprey", "record": ospreys},
            {"from": "tern", "record": record_of(BOTH)},
        ]),
        "and each quest it read elsewhere, by id, with the machine"
    );
    // Only the first page says them.
    let rest = asking(&machine, json!({"Hyphae": {"after": SKIFF}})).await;
    assert_eq!(
        rest.expect("the reader's run"),
        json!({"Ok": {"Hyphae": {"records": [], "more": 0}}}),
        "a page from after an id lists none read elsewhere"
    );
}

// KP0L6A 43d33ee7: "the 64 records and 16 KiB each are said ... with
// what happens past them (the oldest goes; a larger one is not
// remembered and the list says nothing of it)". Another machine wrote
// each, so what a node keeps of them is bounded whatever they say.
#[tokio::test]
async fn the_last_sixty_four_quests_read_are_listed_and_none_past_sixteen_kibibytes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for n in 0..65 {
        let quest = nth(n);
        let read = read_from(&machine, &mut osprey, &quest, &record_of(&quest)).await;
        assert_eq!(read["Ok"]["Hypha"]["from"], json!("osprey"), "{read}");
    }
    let listed = ids(&index_of(&machine).await, "elsewhere");
    let last: Vec<String> = (1..65).map(nth).collect();
    assert_eq!(listed, last, "the last sixty-four, the first read gone");

    // One read again is the newest, so the next goes in its place.
    read_from(&machine, &mut osprey, &nth(1), &record_of(&nth(1))).await;
    read_from(&machine, &mut osprey, &nth(65), &record_of(&nth(65))).await;
    let listed = ids(&index_of(&machine).await, "elsewhere");
    let mut last: Vec<String> = (3..66).map(nth).collect();
    last.insert(0, nth(1));
    assert_eq!(listed, last, "the one read longest ago goes");

    // A record past sixteen kibibytes is read, and not remembered:
    // neither it nor what was remembered of its quest before.
    for quest in [nth(66), nth(1)] {
        let mut long = record_of(&quest);
        long["title"] = json!("x".repeat(16 * 1024));
        let read = read_from(&machine, &mut osprey, &quest, &long).await;
        assert_eq!(read["Ok"]["Hypha"]["record"], long, "read whole");
    }
    let listed = ids(&index_of(&machine).await, "elsewhere");
    let last: Vec<String> = (3..66).map(nth).collect();
    assert_eq!(listed, last, "the list says nothing of either");
}

// Our council (000061): nothing held the sixteen kibibytes at their
// edge, so the bound could drift to a kibibyte and unlist honest
// records; nothing held that a quest read again is listed as last
// read, and from whom; and nothing said what the list holds of a
// quest refused since.
#[tokio::test]
async fn a_quest_is_listed_as_last_read_up_to_sixteen_kibibytes_as_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", BOTH);
    machine.shares = Some(Arc::new(places));
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry("tern")).await;
    // A record as long as written as sixteen kibibytes and `over`.
    let as_long = |over: usize| {
        let mut record = record_of(BOTH);
        let rest = record.to_string().len() - "Osprey Fishes the Bay".len();
        record["title"] = json!("x".repeat(16 * 1024 + over - rest));
        record
    };
    let most = as_long(0);
    assert_eq!(most.to_string().len(), 16 * 1024, "exactly the most");
    read_from(&machine, &mut osprey, BOTH, &most).await;
    assert_eq!(
        index_of(&machine).await["elsewhere"],
        json!([{"from": "osprey", "record": most}]),
        "a record of exactly sixteen kibibytes is remembered"
    );

    // Read again, of tern this time since osprey can't answer now:
    // tern's copy and tern's name stand in place of osprey's.
    let mut terns = record_of(BOTH);
    terns["title"] = json!("Tern Keeps Its Own Copy");
    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut osprey.0, &mut read).await;
    let cant = json!({"Err": "osprey's node gave no answer for the hypha; ask again"});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": cant})).await;
    let asked = handed(&mut tern.0, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {"record": terns}}});
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    read.await.expect("the reader's run");
    let last = json!([{"from": "tern", "record": terns}]);
    assert_eq!(
        index_of(&machine).await["elsewhere"],
        last,
        "listed as it was last read, and from the machine that answered then"
    );

    // Osprey refuses the quest since: the list says it as last read.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": BOTH}}));
    let asked = handed(&mut osprey.0, &mut read).await;
    let refusal = json!({"Err": "osprey answers skiff no such hypha"});
    said(
        &mut osprey.1,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    let refused = read.await.expect("the reader's run");
    assert!(refused.get("Err").is_some(), "refused: {refused}");
    assert_eq!(
        index_of(&machine).await["elsewhere"],
        last,
        "a quest refused since is listed still, as it was last read"
    );

    // One byte more as written is read, and not remembered.
    let read = read_from(&machine, &mut osprey, BOTH, &as_long(1)).await;
    assert_eq!(read["Ok"]["Hypha"]["from"], json!("osprey"), "read whole");
    let index = index_of(&machine).await;
    assert!(
        index.get("elsewhere").is_none(),
        "and listed no more: {index}"
    );
}

// The same: a quest is listed as read elsewhere only while the machine's
// own index holds none of it. Once its files come, it is the machine's own,
// listed once and with no machine.
#[tokio::test]
async fn a_quest_the_machines_own_index_comes_to_hold_is_listed_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    read_from(&machine, &mut osprey, LATER, &record_of(LATER)).await;
    let index = index_of(&machine).await;
    assert_eq!(ids(&index, "elsewhere"), [LATER], "read of osprey: {index}");

    let folder = dir.path().join("quests").join(LATER);
    fs::create_dir_all(&folder).expect("the quest's folder");
    fs::write(folder.join("README.md"), "# Later, Here\n").expect("its README");
    let (looking, later) = (
        Arc::clone(&machine.hyphae),
        Instant::now() + Duration::from_secs(60),
    );
    let look = tokio::task::spawn_blocking(move || looking.ready(later));
    look.await.expect("the look's run");
    let index = index_of(&machine).await;
    assert_eq!(
        (ids(&index, "records"), index.get("elsewhere")),
        (vec![LATER.to_owned(), SKIFF.to_owned()], None),
        "its own now, and read from nowhere else: {index}"
    );
}
