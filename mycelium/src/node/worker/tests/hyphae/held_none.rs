//! A quest the machine a worker hangs from says it has no document
//! of to give, to a session its book reads as one there: asked of
//! the machines beside the worker too, as a quest is that machine
//! can't be asked for. The realm bounds a read, so a worker beside
//! may hold what the machine that made both doesn't, and answers by
//! its own book of starts. The machines its record names for the
//! quest are asked where it names any, and else each a link here
//! reaches, eight at once and thirty-two at most; a machine that is
//! no worker takes its maker's word. A round of them that ended with
//! none answering and none saying to ask again is remembered a
//! minute, for the last sixty-four such quests: an ask for one of
//! them inside it asks the machine hung from alone, and says so.

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::task::JoinHandle;

use super::super::super::super::Shared;
use super::super::beside::{a_machine, carry, maker_said_given, shares_in, until_reached};
use super::super::far::{LATER, asking, dialled, handed, heard, read_of, record_of, said};
use crate::store::memory::Memory;

/// A quest the machine that made skiff said tern was given too.
const TERNS: &str = "QEST-20261125-TERNS1";

/// A link's two ends, as a test holds them.
type Link = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// How `machine` says it has no document of `quest` to give skiff's
/// session, which its book reads as one there.
fn none_of(machine: &str, quest: &str) -> String {
    format!(
        "{machine}'s node answers skiff no document of {quest}: it holds none of it, or the \
         hypha keeps its documents home. Its open view is answered to any cell: `mycelium \
         hyphae show {quest} --open`"
    )
}

/// What skiff's session is told of `quest` where osprey said so, and
/// `more` of the machines beside.
fn refused(quest: &str, more: &str) -> Value {
    json!({"Err": format!(
        "this node's index holds no {quest}, so it asked osprey, the machine it hangs from: \
         {}{more}",
        none_of("osprey", quest)
    )})
}

/// What a refusal ends with where the machines beside were asked
/// nothing, a round of them having held none within the minute.
const NOR_LATELY: &str = "; and no machine beside it is asked for this quest yet: none of those \
                          asked for it within the last minute held it. Ask again once that minute \
                          is out";

/// Skiff, a worker that hangs from osprey, with the links osprey,
/// tern and wren dialled, in that order.
async fn linked(dir: &std::path::Path) -> (Shared<Memory>, [Link; 3]) {
    let skiff = a_machine(dir);
    let osprey = dialled(&skiff, &carry("osprey")).await;
    until_reached(&skiff, "osprey", true).await;
    let tern = dialled(&skiff, &carry("tern")).await;
    let wren = dialled(&skiff, &carry("wren")).await;
    (skiff, [osprey, tern, wren])
}

/// Hands `link` the ask `read` waits on and has its machine answer
/// `reply`; which of that link's asks it was.
async fn answers(link: &mut Link, read: &mut JoinHandle<Value>, reply: Value) -> Value {
    let asked = handed(&mut link.0, read).await;
    let answer = json!({"ask": asked["ask"], "reply": reply});
    said(&mut link.1, &answer).await;
    asked["ask"].clone()
}

/// The same, `machine` saying it has no document of `quest` to give.
async fn has_none(link: &mut Link, read: &mut JoinHandle<Value>, (machine, quest): (&str, &str)) {
    answers(link, read, json!({"Err": none_of(machine, quest)})).await;
}

/// `machine`'s record of `quest`, as it answers it.
fn record(quest: &str) -> Value {
    json!({"Ok": {"Hypha": {"record": record_of(quest)}}})
}

// Joel, 16 December 2026: anything on one realm should have access
// to the same information. A worker asked the machines beside it
// only where the machine it hangs from couldn't be asked; told by
// that machine that it holds none of a quest, it read nothing,
// though a worker beside it held the quest whole.
#[tokio::test]
async fn a_quest_the_machine_hung_from_has_no_document_of_is_read_from_a_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;

    // A lasting machine is no worker, and takes osprey's word.
    let declared = fs::read(&skiff.declared).expect("the declaration");
    let lasting = crate::declared::Declared::default();
    fs::write(
        &skiff.declared,
        serde_json::to_vec(&lasting).expect("a declaration"),
    )
    .expect("it is written");
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    let told = tokio::select! {
        biased;
        handed = heard(&mut tern.0) => panic!("tern was asked: {handed}"),
        told = &mut read => told,
    };
    assert_eq!(
        told.expect("the reader's run"),
        refused(LATER, ""),
        "a machine that is no worker is told what osprey said, and asks none beside it"
    );
    fs::write(&skiff.declared, declared).expect("it is written again");

    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    let asked = handed(&mut tern.0, &mut read).await;
    assert_eq!(
        (&asked["ask"], &asked["asked"]["Hypha"]["held"]),
        (&json!(0), &json!("5e551011")),
        "tern is asked once osprey has none to give, and told the hold the session runs in: \
         {asked}"
    );
    let line = json!({"ask": 0, "reply": {"Err": none_of("tern", LATER)}});
    said(&mut tern.1, &line).await;
    answers(&mut wren, &mut read, record(LATER)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &record(LATER)),
        "the session reads the record as wren answered it"
    );
}

// KP0L6A, 16 December 2026: an id every machine asked held none of
// is not asked round again inside a minute, so a reader that asks
// over and over for an id nobody holds costs one round a minute and
// not thirty-two asks each time.
#[tokio::test]
async fn a_quest_no_machine_beside_holds_is_asked_of_none_of_them_again_for_a_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    has_none(&mut tern, &mut read, ("tern", LATER)).await;
    has_none(&mut wren, &mut read, ("wren", LATER)).await;
    let none = "; nor did any machine beside it that a link here proves answer for it: 2 asked";
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(LATER, none),
        "each of the two beside was asked, and none is named"
    );

    // Inside the minute osprey alone is asked, and the session is
    // told why no other was.
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(LATER, NOR_LATELY),
        "no machine beside is asked again, and the refusal says when one will be"
    );
    // Another quest is asked of them all the while.
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": TERNS}}));
    has_none(&mut osprey, &mut read, ("osprey", TERNS)).await;
    let second = answers(&mut tern, &mut read, record(TERNS)).await;
    assert_eq!(
        (second, read.await.expect("the reader's run")),
        (json!(1), read_of("tern", &record(TERNS))),
        "tern's second ask is for another quest: it heard nothing of the first again"
    );

    // The minute out, they are asked again.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(60)).await;
    tokio::time::resume();
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    let third = answers(&mut tern, &mut read, record(LATER)).await;
    assert_eq!(
        (third, read.await.expect("the reader's run")),
        (json!(2), read_of("tern", &record(LATER))),
        "tern is asked for the quest again once the minute is out, and answers it"
    );
}

#[tokio::test]
async fn a_round_in_which_a_machine_said_to_ask_again_is_not_remembered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    let busy = json!({"Err": "tern answers skiff 2 hyphae at a time; ask again"});
    answers(&mut tern, &mut read, busy).await;
    has_none(&mut wren, &mut read, ("wren", LATER)).await;
    let none = "; nor did any machine beside it that a link here proves answer for it: 2 asked, \
                1 of which said to ask again; ask again";
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(LATER, none),
        "one of the two said to ask again, and the session is told to"
    );

    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    let second = answers(&mut tern, &mut read, record(LATER)).await;
    assert_eq!(
        (second, read.await.expect("the reader's run")),
        (json!(1), read_of("tern", &record(LATER))),
        "tern is asked again at the next ask, and answers it"
    );
}

// The machines its record names for a quest are asked where it
// names any, as the maker's word bounds what a worker asks: at once,
// where osprey says it has none to give, and no other.
#[tokio::test]
async fn a_machine_the_record_names_is_asked_at_once_where_the_machine_hung_from_has_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    maker_said_given(&shares_in(dir.path()), "tern", TERNS);
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": TERNS}}));
    has_none(&mut osprey, &mut read, ("osprey", TERNS)).await;
    has_none(&mut tern, &mut read, ("tern", TERNS)).await;
    // A why is said in its first two hundred letters.
    let why: String = none_of("tern", TERNS).chars().take(200).collect();
    let none = format!(
        "; and none of the machines beside it that its record says were given the hypha too \
         answered for it: tern ({why})"
    );
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(TERNS, &none),
        "tern, which the record names, was asked and is named with why it answered nothing"
    );

    // That round is remembered as any is.
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": TERNS}}));
    has_none(&mut osprey, &mut read, ("osprey", TERNS)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(TERNS, NOR_LATELY),
        "tern is asked for it by no ask inside the minute"
    );
    // Wren, which the record doesn't name for it, heard nothing of
    // that quest: its first ask is for another.
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    has_none(&mut tern, &mut read, ("tern", LATER)).await;
    let first = answers(&mut wren, &mut read, record(LATER)).await;
    assert_eq!(
        (first, read.await.expect("the reader's run")),
        (json!(0), read_of("wren", &record(LATER))),
        "wren was asked nothing of a quest the record names tern for"
    );
}

#[tokio::test]
async fn no_more_than_sixty_four_quests_are_remembered_as_held_by_no_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = a_machine(dir.path());
    let mut osprey = dialled(&skiff, &carry("osprey")).await;
    until_reached(&skiff, "osprey", true).await;
    let mut tern = dialled(&skiff, &carry("tern")).await;
    let quests: Vec<String> = (0..65)
        .map(|nth| format!("QEST-20261126-NONE{nth:02}"))
        .collect();
    for quest in quests.iter().map(String::as_str) {
        let mut read = asking(&skiff, json!({"Hyphae": {"quest": quest}}));
        has_none(&mut osprey, &mut read, ("osprey", quest)).await;
        has_none(&mut tern, &mut read, ("tern", quest)).await;
        read.await.expect("the reader's run");
    }
    // The last of them is remembered, and the first no longer.
    let (first, last) = (quests[0].as_str(), quests[64].as_str());
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": last}}));
    has_none(&mut osprey, &mut read, ("osprey", last)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        refused(last, NOR_LATELY),
        "the sixty-fifth quest is asked of no machine beside again yet"
    );
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": first}}));
    has_none(&mut osprey, &mut read, ("osprey", first)).await;
    let asked = answers(&mut tern, &mut read, record(first)).await;
    assert_eq!(
        (asked, read.await.expect("the reader's run")),
        (json!(65), read_of("tern", &record(first))),
        "the first, remembered longest, was forgotten, so tern is asked for it again"
    );
}
