//! What a worker's node kept of the quests it read from the machine
//! it hangs from, read by a session on a machine beside it: the end
//! of a link, asking the node's own socket for that session, is
//! answered a quest the node's index holds none of from what it
//! kept, the record saying whose it was kept of, and a recall asked
//! so reads what it kept too; any other asker at that socket is
//! answered of the node's own store alone. And the node whose
//! session asked says what a machine beside answered so as that
//! machine's copy, the machine it hangs from having given no
//! answer, counts it, and keeps none of it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::beside::carry;
use super::super::far::{LATER, OSPREY, PLAN, asking, dialled, handed, record_of, said};
use super::answered;
use super::kept_read::{FISHES, README, begun_again, document_of, keeping, kept_at, read_whole};
use super::own_socket::HOLDS_NONE;
use crate::node::Shared;
use crate::store::memory::Memory;
use crate::wire::{AskedBy, Chemosense};

/// Skiff's node begun again in `anew` over what the node that ran
/// in `dir` kept, asked at its own socket by this process, of the
/// node's own account: the end of a link it dialled.
fn asked_by_a_links_end(anew: &Path, dir: &Path) -> Shared<Memory> {
    let mut again = begun_again(anew, dir);
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    again.client = Some(pid);
    again.client_user = Some(rustix::process::geteuid().as_raw());
    again
}

/// Who a link's end says asked: a session on tern.
fn of_tern() -> AskedBy {
    AskedBy {
        machine: "tern".to_owned(),
        by: "the session in 5e551011".to_owned(),
    }
}

/// What `skiff`'s own socket answers for `quest`, and its document
/// `name`, to an asker that says `asked_by` asked, as a line's JSON.
async fn told(
    skiff: &Shared<Memory>,
    (quest, name): (&str, Option<&str>),
    asked_by: Option<AskedBy>,
) -> Value {
    let name = name.map(str::to_owned);
    let answer = skiff.hypha(quest.to_owned(), name, asked_by).await;
    serde_json::to_value(answer).expect("an answer")
}

/// Has skiff's node, under `dir`, keep osprey's README and plan of
/// its quest, as a session there read them of osprey.
async fn kept_of_osprey(dir: &Path) {
    let machine = keeping(dir);
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    for (name, text) in [("README.md", README), (PLAN, FISHES)] {
        read_whole(&machine, ("osprey", &mut osprey), (OSPREY, name), text).await;
    }
}

// Only the machine that read a quest keeps it, so a session on a
// machine beside, which read nothing while the machine both hang
// from could be reached, reads none of it after: the link's end
// that asks for it was answered from the node's own store alone.
#[tokio::test]
async fn a_links_end_is_answered_a_quest_this_node_kept_of_the_machine_it_hangs_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_of_osprey(dir.path()).await;
    let anew = tempfile::tempdir().expect("a temporary folder");
    let mut again = asked_by_a_links_end(anew.path(), dir.path());

    let plan = told(&again, (OSPREY, Some(PLAN)), Some(of_tern())).await;
    let read = &plan["Ok"]["Hypha"];
    assert_eq!(
        (&read["document"]["Said"], &read["record"]["keptOf"]),
        (&json!(FISHES), &json!("osprey")),
        "the plan as osprey said it, its record saying whose it was kept of: {plan}"
    );
    let by_tag = told(&again, ("OSPREY", None), Some(of_tern())).await;
    let read = &by_tag["Ok"]["Hypha"]["record"];
    assert_eq!(
        (&read["id"], &read["keptOf"]),
        (&json!(OSPREY), &json!("osprey")),
        "its record by the tag its id ends in, which says the whole id: {by_tag}"
    );
    let never_read = told(&again, (OSPREY, Some("JOURNEY.md")), Some(of_tern())).await;
    assert_eq!(
        never_read,
        json!({"Err": HOLDS_NONE}),
        "a document osprey never answered is refused as the node's own store refuses it"
    );

    // Only a link's end is read a copy at this socket.
    let unnamed = told(&again, (OSPREY, Some(PLAN)), None).await;
    assert_eq!(
        unnamed,
        json!({"Err": HOLDS_NONE}),
        "an asker that names nobody is answered of the node's own store alone"
    );
    again.client_user = again.client_user.map(|user| user + 1);
    let unbelieved = told(&again, (OSPREY, Some(PLAN)), Some(of_tern())).await;
    assert_eq!(
        unbelieved,
        json!({"Err": HOLDS_NONE}),
        "and so is one of another account, whatever it names"
    );
}

// A recall on a machine beside names a record of ended work with
// the machine both hang from out of reach: the link's end asks the
// node which of its records say the words, and what it kept is
// among them.
#[tokio::test]
async fn a_links_end_recall_reads_what_this_node_kept_among_its_own_records() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_of_osprey(dir.path()).await;
    let anew = tempfile::tempdir().expect("a temporary folder");
    let mut again = asked_by_a_links_end(anew.path(), dir.path());
    let asked = Chemosense {
        words: vec!["halibut".to_owned(), "dusk".to_owned()],
        most: 5,
        of_realm: false,
    };

    let recalled = again.chemosense(asked.clone()).await;
    let recalled = serde_json::to_value(recalled).expect("an answer");
    let machines = &recalled["Ok"]["Chemosense"]["machines"];
    let said = &machines[0]["said"];
    assert_eq!(
        (machines.as_array().map(Vec::len), &machines[0]["machine"]),
        (Some(1), &json!("skiff")),
        "one answer, of this machine alone, as a link lets it cross: {recalled}"
    );
    assert_eq!(
        (&said["rows"][0]["quest"], &said["rows"][0]["document"]),
        (&json!(OSPREY), &json!("README.md")),
        "the kept record is named among its own: {recalled}"
    );
    let with_kept = said["quests"].as_u64();

    again.client_user = again.client_user.map(|user| user + 1);
    let own = again.chemosense(asked).await;
    let own = serde_json::to_value(own).expect("an answer");
    let said = &own["Ok"]["Chemosense"]["machines"][0]["said"];
    assert_eq!(
        said["rows"],
        json!([]),
        "any other asker is answered of the node's own records alone: {own}"
    );
    let alone = said["quests"].as_u64();
    assert_eq!(
        with_kept,
        alone.map(|quests| quests + 1),
        "and a link's end is said one quest more was read, the one kept: {recalled}"
    );
}

// The node whose session asked says a copy as a copy: what a
// machine beside answered of what it kept was said as that
// machine's own record, with no word of the machine that gave no
// answer or of how old the copy is, and was counted in nothing.
#[tokio::test]
async fn what_a_machine_beside_kept_is_said_as_its_copy_and_counted_and_not_kept_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = keeping(dir.path());
    let mut tern = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, document_of(LATER, PLAN));
    let asked = handed(&mut tern.0, &mut read).await;
    let mut record = record_of(LATER);
    record["keptOf"] = json!("osprey");
    let answer = json!({"Ok": {"Hypha": {"record": record, "document": {"Said": FISHES}}}});
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    let read = read.await.expect("the reader's run");
    let copy = &read["Ok"]["Hypha"];
    assert_eq!(
        (&copy["document"]["Said"], &copy["from"], &copy["asked"]),
        (&json!(FISHES), &json!("tern"), &json!("osprey")),
        "tern's copy, osprey having given no answer: {read}"
    );
    let as_of = copy["asOf"].as_str().unwrap_or("unknown");
    assert!(as_of.starts_with("20"), "and as of when: {read}");

    let counted = answered(&machine, json!({"Hyphae": {}})).await;
    assert_eq!(
        counted["Ok"]["Hyphae"]["copies"]["read"],
        json!({"tern": 1}),
        "counted as a read answered from tern's copy: {counted}"
    );
    assert!(
        !kept_at(dir.path(), LATER, PLAN).exists(),
        "and this node keeps none of what a machine beside answered"
    );
}
