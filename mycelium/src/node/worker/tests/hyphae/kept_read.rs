//! What a worker's node keeps of the quests it read from the machine
//! it hangs from, and answers from while that machine gives no
//! answer: each document that machine answered whole, a record, a
//! view and a recall read of them, said as a copy is, with whose it
//! is, who gave no answer and as of when. What a machine beside
//! answered is not kept, nor a quest marked to keep its documents
//! home, nor more than the store's most; and a kept file found
//! empty reads as not kept.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::beside::{carry, shares_in};
use super::super::far::{
    LATER, OSPREY, PLAN, asking, dialled, handed, hanging, heard, read_of, record_of, said,
};
use super::answered;
use super::viewed::view_of;
use crate::node::Shared;
use crate::store::memory::Memory;

/// What osprey's README of its quest says.
pub(super) const README: &str = "---\nstatus: active\n---\n# Osprey Fishes the Bay\n\nThe halibut run past \
                      the bar at dusk.\n";

/// What its plan says.
pub(super) const FISHES: &str = "# Fishes\n\n- [x] bait\n- [ ] cast past the bar\n";

/// Another plan of it.
const SECOND: &str = "plans/PLAN-20261101-LATERS.md";

/// A link to a node, as the machine at its far end holds it.
pub(super) type Link = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// Skiff as a worker hanging from osprey whose node keeps a folder
/// of its own under `dir`.
pub(super) fn keeping(dir: &Path) -> Shared<Memory> {
    let mut machine = hanging(dir, "\"fence\"");
    machine.shares = Some(Arc::new(shares_in(dir)));
    machine
}

/// Skiff's node begun again in `anew`, a folder of its own, keeping
/// what the node that ran in `dir` kept, with no link to any machine.
pub(super) fn begun_again(anew: &Path, dir: &Path) -> Shared<Memory> {
    let mut machine = hanging(anew, "\"fence\"");
    machine.shares = Some(Arc::new(shares_in(dir)));
    machine
}

/// The ask for the document `name` of `quest`.
pub(super) fn document_of(quest: &str, name: &str) -> Value {
    json!({"Hyphae": {"quest": quest, "document": name}})
}

/// Where a node whose folder lies under `dir` keeps `name` of
/// osprey's `quest`, as read from osprey.
pub(super) fn kept_at(dir: &Path, quest: &str, name: &str) -> std::path::PathBuf {
    let kept = dir.join("state").join("kept-of").join("osprey");
    kept.join(quest).join(name)
}

/// Has a session on `machine` read `name` of `quest`, `link`'s far
/// end answering it whole as `text` under the name `from`.
pub(super) async fn read_whole(
    machine: &Shared<Memory>,
    (from, link): (&str, &mut Link),
    (quest, name): (&str, &str),
    text: &str,
) {
    let mut read = asking(machine, document_of(quest, name));
    let asked = handed(&mut link.0, &mut read).await;
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(quest), "document": {"Said": text},
    }}});
    said(&mut link.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of(from, &answer),
        "read as {from} answered it"
    );
}

/// Whether `answer` is one read of skiff's own kept copy, osprey
/// having given no answer, and says a time it is as of.
fn of_its_copy(answer: &Value) -> bool {
    let said = &answer["Ok"]["Hypha"];
    let as_of = said["asOf"].as_str().unwrap_or("unknown");
    said["from"] == "skiff" && said["asked"] == "osprey" && as_of.starts_with("20")
}

/// Whether `answer` refuses, osprey out of reach and no copy kept.
fn unkept(answer: &Value) -> bool {
    let why = answer["Err"].as_str().unwrap_or_default();
    why.contains("no link reaches osprey now")
}

// The laptop is not the web's memory: more than half the hyphae
// home's index holds stand on no cloud machine, so with home out of
// reach a session there reads none of them. What home answered
// whole once is kept by the node that asked, and read again.
#[tokio::test]
async fn a_document_its_lender_answered_whole_is_read_again_with_no_link_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        read_whole(&machine, ("osprey", &mut osprey), (OSPREY, name), text).await;
    }

    // The node begins again, and no link reaches osprey.
    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        let read = answered(&again, document_of(OSPREY, name)).await;
        assert_eq!(
            read["Ok"]["Hypha"]["document"]["Said"], text,
            "{name} as osprey said it: {read}"
        );
        assert!(
            of_its_copy(&read),
            "said to be skiff's copy, osprey having given no answer, and as of when: {read}"
        );
    }
    let by_tag = answered(&again, document_of("OSPREY", PLAN)).await;
    assert_eq!(
        by_tag["Ok"]["Hypha"]["document"]["Said"], FISHES,
        "and by the tag its id ends in: {by_tag}"
    );
    let record = answered(&again, json!({"Hyphae": {"quest": OSPREY}})).await;
    assert_eq!(
        (
            &record["Ok"]["Hypha"]["record"]["id"],
            &record["Ok"]["Hypha"]["record"]["title"]
        ),
        (&json!(OSPREY), &json!("Osprey Fishes the Bay")),
        "its record, as the copy's README says it: {record}"
    );
    assert!(of_its_copy(&record), "a copy's record too: {record}");
    let never_read = answered(&again, document_of(OSPREY, "JOURNEY.md")).await;
    assert!(
        unkept(&never_read),
        "a document osprey never answered is none it kept: {never_read}"
    );

    // A kept file found empty reads as not kept.
    fs::write(kept_at(dir.path(), OSPREY, PLAN), "").expect("the plan's copy is emptied");
    let empty = answered(&again, document_of(OSPREY, PLAN)).await;
    assert!(unkept(&empty), "an empty copy is no copy: {empty}");
}

// Only what the machine hung from answered is kept: what a machine
// beside answers is its own copy, of which nothing says how it
// stands to home's.
#[tokio::test]
async fn what_a_machine_beside_answered_is_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut tern = dialled(&machine, &carry("tern")).await;
    read_whole(&machine, ("tern", &mut tern), (LATER, "README.md"), README).await;
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    read_whole(
        &machine,
        ("osprey", &mut osprey),
        (OSPREY, "README.md"),
        README,
    )
    .await;

    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let ospreys = answered(&again, document_of(OSPREY, "README.md")).await;
    assert!(of_its_copy(&ospreys), "what osprey answered: {ospreys}");
    let terns = answered(&again, document_of(LATER, "README.md")).await;
    assert!(unkept(&terns), "and not what tern did: {terns}");
}

// Where osprey's link stands and it says nothing, the kept copy is
// read once osprey, asked, has been silent two seconds; inside them
// osprey's own word is the one taken, and it is what is kept from
// then.
#[tokio::test]
async fn a_lender_asked_and_silent_two_seconds_has_the_kept_document_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        read_whole(&machine, ("osprey", &mut osprey), (OSPREY, name), text).await;
    }

    let mut read = asking(&machine, document_of(OSPREY, PLAN));
    let _unanswered = handed(&mut osprey.0, &mut read).await;
    // The reader's own thread holds the clock still, so the wait is
    // let run by hand and by no sleep.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    let read = read.await.expect("the reader's run");
    assert_eq!(
        read["Ok"]["Hypha"]["document"]["Said"], FISHES,
        "the plan as osprey last said it: {read}"
    );
    assert!(
        of_its_copy(&read),
        "skiff's copy, osprey silent the while: {read}"
    );

    // Inside the two seconds osprey's word is taken, and kept.
    let newer = "# Fishes\n\n- [x] bait\n- [x] cast past the bar\n";
    let mut read = asking(&machine, document_of(OSPREY, PLAN));
    let asked = handed(&mut osprey.0, &mut read).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(1)).await;
    tokio::time::resume();
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(OSPREY), "document": {"Said": newer},
    }}});
    said(
        &mut osprey.1,
        &json!({"ask": asked["ask"], "reply": answer}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "osprey's own word, inside the two seconds, and as no copy's"
    );
    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let kept = answered(&again, document_of(OSPREY, PLAN)).await;
    assert_eq!(
        kept["Ok"]["Hypha"]["document"]["Said"], newer,
        "what osprey said last is what is kept: {kept}"
    );
}

// A quest marked to keep its documents home is answered whole by no
// machine, so none of it is kept; and a copy whose README bears the
// mark all the same is never read, and is let go as it is asked for.
#[tokio::test]
async fn a_copy_whose_readme_keeps_its_documents_home_is_never_read_and_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        read_whole(&machine, ("osprey", &mut osprey), (OSPREY, name), text).await;
        read_whole(&machine, ("osprey", &mut osprey), (LATER, name), text).await;
    }
    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let kept = answered(&again, document_of(OSPREY, PLAN)).await;
    assert!(of_its_copy(&kept), "kept while it bears no mark: {kept}");

    // The mark is laid on the copy's README.
    let marked = "---\nstatus: active\ndocuments: home\n---\n# Osprey Fishes the Bay\n";
    fs::write(kept_at(dir.path(), OSPREY, "README.md"), marked).expect("the mark is laid");
    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    for asked in [
        document_of(OSPREY, PLAN),
        document_of(OSPREY, "README.md"),
        json!({"Hyphae": {"quest": OSPREY}}),
        view_of(OSPREY),
    ] {
        let refused = answered(&again, asked).await;
        assert!(
            refused["Err"].is_string(),
            "nothing of it is read: {refused}"
        );
    }
    assert!(
        !kept_at(dir.path(), OSPREY, "README.md").exists()
            && !kept_at(dir.path(), OSPREY, PLAN).exists(),
        "and its copy is let go"
    );

    // Osprey says another quest keeps its documents home now.
    let mut read = asking(&machine, document_of(LATER, PLAN));
    let asked = handed(&mut osprey.0, &mut read).await;
    let home = json!({"Ok": {"Hypha": {
        "record": record_of(LATER), "document": {"Kept": "Home"},
    }}});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": home})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &home),
        "osprey's word, as it said it"
    );
    assert!(
        !kept_at(dir.path(), LATER, "README.md").exists()
            && !kept_at(dir.path(), LATER, PLAN).exists(),
        "what was kept of it before is let go"
    );
}

// A quest's open view is read of the kept copy where this machine's
// index holds none of the quest, ahead of any machine beside.
#[tokio::test]
async fn a_view_is_read_of_what_the_node_kept_of_a_quest_its_index_holds_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        read_whole(&machine, ("osprey", &mut osprey), (OSPREY, name), text).await;
    }

    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let mut tern = dialled(&again, &carry("tern")).await;
    let mut read = asking(&again, view_of(OSPREY));
    let view = tokio::select! {
        view = &mut read => view.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("its kept copy is read, tern asked nothing: {asked}"),
    };
    let open = &view["Ok"]["Hypha"]["document"]["Open"];
    assert_eq!(
        open["documents"][1]["items"][0]["text"], "- [ ] cast past the bar",
        "what the kept plan leaves open: {view}"
    );
    assert!(of_its_copy(&view), "said as a copy is: {view}");
    let counted = answered(&again, json!({"Hyphae": {}})).await;
    assert_eq!(
        counted["Ok"]["Hyphae"]["copies"]["read"],
        json!({"skiff": 1}),
        "and counted as a view read from a copy: {counted}"
    );
}

// A recall names a record of ended work with home out of reach: the
// node reads what it kept too, once the machine it hangs from has
// said nothing, and says its rows under this machine's name after
// that machine's silence.
#[tokio::test]
async fn a_recall_reads_what_the_node_kept_where_the_machine_hung_from_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    read_whole(
        &machine,
        ("osprey", &mut osprey),
        (OSPREY, "README.md"),
        README,
    )
    .await;

    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let asked = json!({"Chemosense": {"words": ["halibut", "dusk"], "most": 5}});
    let recalled = answered(&again, asked).await;
    let machines = recalled["Ok"]["Chemosense"]["machines"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let named: Vec<(&Value, bool)> = machines
        .iter()
        .map(|one| (&one["machine"], one["silent"].is_string()))
        .collect();
    assert_eq!(
        named,
        [
            (&json!("skiff"), false),
            (&json!("osprey"), true),
            (&json!("skiff"), false)
        ],
        "its own records, osprey's silence, then what it kept: {recalled}"
    );
    assert_eq!(
        (
            &machines[0]["said"]["rows"],
            &machines[2]["said"]["rows"][0]["quest"],
            &machines[2]["said"]["rows"][0]["document"]
        ),
        (&json!([]), &json!(OSPREY), &json!("README.md")),
        "the kept record is the one named: {recalled}"
    );
}

// The store is held to a most in bytes, eight thousand in a test:
// a document that would take it past is not kept, and what is kept
// stands.
#[tokio::test]
async fn a_document_that_would_take_the_kept_store_past_its_most_is_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let (long, longer) = ("- [ ] row\n".repeat(500), "- [ ] row\n".repeat(400));
    read_whole(
        &machine,
        ("osprey", &mut osprey),
        (OSPREY, "README.md"),
        README,
    )
    .await;
    read_whole(&machine, ("osprey", &mut osprey), (OSPREY, PLAN), &long).await;
    read_whole(&machine, ("osprey", &mut osprey), (OSPREY, SECOND), &longer).await;

    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let kept = answered(&again, document_of(OSPREY, PLAN)).await;
    assert_eq!(
        kept["Ok"]["Hypha"]["document"]["Said"],
        long.as_str(),
        "what fits is kept: {kept}"
    );
    let past = answered(&again, document_of(OSPREY, SECOND)).await;
    assert!(unkept(&past), "and what would pass the most is not: {past}");
}

// What a node did while the machine it hangs from was out of reach
// is read from its list after, and a node begins again each time a
// newer build is laid: a record and a document read of what it kept
// were counted in nothing, a read refused with none kept was too,
// and what was counted went with the node that counted it.
#[tokio::test]
async fn reads_of_what_a_node_kept_and_refusals_for_want_of_it_are_counted_past_its_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    read_whole(
        &machine,
        ("osprey", &mut osprey),
        (OSPREY, "README.md"),
        README,
    )
    .await;

    let anew = tempfile::tempdir().expect("a temporary folder");
    let again = begun_again(anew.path(), dir.path());
    let record = answered(&again, json!({"Hyphae": {"quest": OSPREY}})).await;
    assert!(of_its_copy(&record), "a record of its copy: {record}");
    let document = answered(&again, document_of(OSPREY, "README.md")).await;
    assert!(of_its_copy(&document), "a document of it: {document}");
    let none = answered(&again, document_of(LATER, "README.md")).await;
    assert!(unkept(&none), "and a quest it kept none of: {none}");

    let third = tempfile::tempdir().expect("a temporary folder");
    let after = begun_again(third.path(), dir.path());
    let counted = answered(&after, json!({"Hyphae": {}})).await;
    let copies = &counted["Ok"]["Hyphae"]["copies"];
    assert_eq!(
        (&copies["read"], &copies["refused"]),
        (&json!({"skiff": 2}), &json!({"noneKept": 1})),
        "a node begun after says what the one before it read and refused: {counted}"
    );
    let since = copies["since"].as_str().unwrap_or("unknown");
    assert!(since.starts_with("20"), "and since when: {counted}");
}
