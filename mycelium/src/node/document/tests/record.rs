//! A quest's record asked for alone, with no document named: answered
//! as a document's ask is, less the document, and refused and logged
//! as one is.

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use super::super::{Documents, Sent, sent};
use super::{KESTRL, PLAN, hovering, write};
use crate::node::hyphae::Hyphae;

const TERNS: &str = "QEST-20261116-TERNS1";

// An ask had to name a document, so one that wanted only what a quest
// is and which documents it has had one sent that it then dropped: over
// a link, as much as 256 KiB to learn a title.
#[test]
fn a_quests_record_is_answered_alone_where_no_document_is_named() {
    let (dir, documents) = hovering();
    let fish = "---\ndocuments: home\n---\n# Fish\n";
    write(dir.path(), &format!("{TERNS}/README.md"), fish);
    let got = documents.record("tern", KESTRL).expect("its record");
    assert_eq!(got.document, None, "no document was asked for");
    let names: Vec<&str> = got.record["documents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|document| document["name"].as_str())
        .collect();
    assert_eq!(
        (&got.record["title"], names),
        (
            &Value::from("Teach Kestrel to Hover"),
            vec!["README.md", PLAN]
        ),
        "the record says what the quest is and names its documents"
    );
    let home = documents.record("tern", TERNS).expect("its record");
    assert_eq!(
        (&home.record["title"], &home.document),
        (&Value::from("Fish"), &None),
        "a hypha that keeps its documents home is answered by its record, as ever"
    );
    for quest in ["QEST-20261116-ABSENT", "../QEST-20261116-KESTRL", ""] {
        assert_eq!(
            documents.record("tern", quest),
            Err("this node holds no such hypha".to_owned()),
            "{quest:?} is no quest this node holds"
        );
    }
    // A quest the index holds still and the store no longer does, or
    // holds as a link to another folder, is gone, as it is for one
    // asking for its document: the record is no word of what is there.
    let alone = |store: &std::path::Path| {
        sent(store, Some(got.record.clone()), KESTRL, None)
            .map(Sent::answer)
            .map_err(|missing| missing.said())
    };
    assert_eq!(
        alone(dir.path()).map(|hypha| hypha.document),
        Ok(None),
        "the record the index held is sent while the store holds the quest"
    );
    fs::remove_file(dir.path().join(KESTRL).join("README.md")).expect("its README taken away");
    assert_eq!(
        alone(dir.path()),
        Err("this node holds no such hypha"),
        "a record is never sent for a folder that holds no README, which is no quest"
    );
    fs::remove_dir_all(dir.path().join(KESTRL)).expect("the quest taken away");
    assert_eq!(
        alone(dir.path()),
        Err("this node holds no such hypha"),
        "a record is never sent for a quest the store no longer holds"
    );
    let elsewhere = tempfile::tempdir().expect("a temporary folder");
    write(elsewhere.path(), "README.md", "# Elsewhere\n");
    std::os::unix::fs::symlink(elsewhere.path(), dir.path().join(KESTRL)).expect("a link");
    assert_eq!(
        alone(dir.path()),
        Err("this node holds no such hypha"),
        "nor for one swapped for a link to another folder"
    );
    assert_eq!(
        crate::lines::said(),
        [
            format!("mycelium: tern asked for {KESTRL}'s record, which was sent"),
            format!("mycelium: tern asked for {TERNS}'s record, which was sent"),
            "mycelium: tern asked for a hypha this node doesn't hold".to_owned(),
        ],
        "each ask is one line of who and which, and names nothing made up"
    );
}

#[test]
fn a_record_asked_alone_is_never_said_to_be_gone_where_the_node_cant_know() {
    let (dir, _documents) = hovering();
    // An index of another store, which holds none of this one's, as
    // while a look is under way or for a quest past what it holds.
    let elsewhere = tempfile::tempdir().expect("a temporary folder");
    let index = Arc::new(Hyphae::at(Some(elsewhere.path().to_owned())));
    let unheld = Documents::of(Some(dir.path().to_owned()), index);
    assert_eq!(
        unheld.record("tern", KESTRL),
        Err("this node's store holds that hypha and its index doesn't; ask again".to_owned()),
        "a quest the index doesn't hold yet isn't said to be gone"
    );
    // The store is there and is no folder, so nothing says what it holds.
    let store = dir.path().join("a-file");
    fs::write(&store, "no folder").expect("a file");
    let index = Arc::new(Hyphae::at(Some(dir.path().to_owned())));
    let unread = Documents::of(Some(store), index);
    assert_eq!(
        unread.record("tern", KESTRL),
        Err("the store of hyphae can't be read now; ask again".to_owned()),
        "a store that can't be read isn't said to hold no such hypha"
    );
    let said = crate::lines::said();
    assert_eq!(
        said.first().map(String::as_str),
        Some("mycelium: tern asked for the record of a hypha its index doesn't hold"),
        "the log says which was asked for: {said:?}"
    );
    assert!(
        said.last().is_some_and(|line| line.starts_with(
            "mycelium: tern asked for a hypha's record while the store of hyphae can't be read: "
        )),
        "and why it couldn't be had: {said:?}"
    );
}

#[tokio::test]
async fn a_record_asked_alone_takes_its_turn_as_a_document_does() {
    let (_dir, documents) = hovering();
    let mut documents = Arc::new(documents);
    // The first ask makes the index's first look on a thread begun for
    // it, so it is given the patience a node gives, not the test's.
    let first = Arc::clone(&documents).asked("tern".to_owned(), KESTRL.to_owned(), None);
    let sent = first.await.expect("its record");
    assert_eq!(
        (&sent.record["id"], &sent.document),
        (&Value::from(KESTRL), &None),
        "the record alone, read in its turn"
    );
    let patient = documents.patience;
    let alone = Arc::get_mut(&mut documents).expect("the read let go of them");
    alone.patience = Duration::from_millis(50);
    let ask = |asker: &str| Arc::clone(&documents).asked(asker.to_owned(), KESTRL.to_owned(), None);
    // A store that stopped answering holds every turn it was given.
    let turns = Arc::clone(&documents.reading);
    let held = turns
        .acquire_many(u32::try_from(turns.available_permits()).expect("a few"))
        .await
        .expect("the turns");
    assert_eq!(
        ask("osprey").await,
        Err("this node is reading as many documents as it reads at once; ask again".to_owned()),
        "an ask that finds no turn is answered, and waits on nobody for good"
    );
    drop(held);
    // A read that must end is given the patience a node gives.
    let alone = Arc::get_mut(&mut documents).expect("the asks let go of them");
    alone.patience = patient;
    let again = Arc::clone(&documents).asked("osprey".to_owned(), KESTRL.to_owned(), None);
    let sent = again.await.expect("its record, once a turn is free");
    assert_eq!(sent.document, None, "a turn given back is one to read in");
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line
            == "mycelium: osprey asked for a hypha's record while 4 were being read, and was \
                told to ask again"),
        "and the log says a record was asked for, not a document: {said:?}"
    );
}
