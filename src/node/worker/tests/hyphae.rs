//! The quests its node's store holds, read through the worker socket
//! by a room's session: a page of the index, one record, one document,
//! who is answered and who isn't, and what the node says where it
//! hasn't read its store.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::super::{Shared, document, hyphae};
use super::super::hyphae::{LISTED_BYTES, MOST_LISTED};
use super::presence;
use super::reads::{client_of, room, room_below};
use crate::store::memory::Memory;

const KESTRL: &str = "QEST-20261116-KESTRL";

const OSPREY: &str = "QEST-20261101-OSPREY";

const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

const HOVERS: &str = "# Hover Over the Field\n\n- [x] lift\n- [ ] the plan's own words\n";

/// Writes `text` at `relative` in `store`, making its folders.
fn write(store: &Path, relative: &str, text: &str) {
    let path = store.join(relative);
    fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
    fs::write(path, text).expect("written");
}

/// A quest `id` in `store`, titled `title`, active.
fn quest(store: &Path, id: &str, title: &str) {
    let readme = format!("---\nstatus: active\n---\n# {title}\n\nWhat only its README says.\n");
    write(store, &format!("{id}/README.md"), &readme);
}

/// `room`, its node sharing the quest store at `store`.
fn sharing(mut room: Shared<Memory>, store: &Path) -> Shared<Memory> {
    let store = Some(store.to_owned());
    let index = Arc::new(hyphae::Hyphae::at(store.clone()));
    room.documents = Arc::new(document::Documents::of(store, Arc::clone(&index)));
    room.hyphae = index;
    room
}

/// Skiff as a room whose node shares the store at `dir`'s `quests`,
/// holding kestrel's quest with its plan and osprey's: the asking
/// process in a hold its node started in the fence `said` names.
fn roomed(dir: &Path, said: Option<&str>) -> Shared<Memory> {
    let store = dir.join("quests");
    quest(&store, KESTRL, "Teach Kestrel to Hover");
    quest(&store, OSPREY, "Osprey Fishes the Bay");
    write(&store, &format!("{KESTRL}/{PLAN}"), HOVERS);
    sharing(room(dir, said), &store)
}

/// What `room` answers `asked`, the first and only ask of a connection
/// of its own.
async fn answered(room: &Shared<Memory>, asked: Value) -> Value {
    let mut client = client_of(room);
    tokio::task::spawn_blocking(move || client.ask(&asked))
        .await
        .expect("the reader's run")
}

/// The ids of the records `answer` lists.
fn ids(answer: &Value) -> Vec<String> {
    answer["Ok"]["Hyphae"]["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["id"].as_str().map(str::to_owned))
        .collect()
}

// Seats on rooms couldn't look a quest up: the store is on another
// machine and the node's own socket isn't theirs to open (Joel, 1 and 4
// December: "do we have a plan for sharing quest details across cells
// when they want to look stuff up?").
#[tokio::test]
async fn a_fenced_hold_on_a_room_reads_the_index_a_record_and_a_document_from_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(dir.path(), Some("\"fence\""));
    let index = answered(&room, json!({"Hyphae": {}})).await;
    assert_eq!(ids(&index), [OSPREY, KESTRL], "each quest, by id: {index}");
    assert_eq!(index["Ok"]["Hyphae"]["more"], 0, "and none more: {index}");
    let listed = &index["Ok"]["Hyphae"]["records"][1];
    let named: Vec<&str> = listed["documents"]
        .as_array()
        .expect("its documents")
        .iter()
        .filter_map(|document| document["name"].as_str())
        .collect();
    assert_eq!(
        (&listed["title"], &listed["status"], named),
        (
            &json!("Teach Kestrel to Hover"),
            &json!("active"),
            vec!["README.md", PLAN]
        ),
        "a record as the node's own socket lists it: {listed}"
    );
    let one = answered(&room, json!({"Hyphae": {"quest": KESTRL}})).await;
    assert_eq!(
        one,
        json!({"Ok": {"Hypha": {"record": listed}}}),
        "one quest's record, and no document with it"
    );
    let plan = answered(
        &room,
        json!({"Hyphae": {"quest": KESTRL, "document": PLAN}}),
    )
    .await;
    assert_eq!(
        plan,
        json!({"Ok": {"Hypha": {"record": listed, "document": {"Said": HOVERS}}}}),
        "a document its hypha names, whole, with the record"
    );
}

#[tokio::test]
async fn a_document_is_read_through_the_worker_socket_on_the_terms_the_node_sends_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(dir.path(), Some("\"fence\""));
    let store = dir.path().join("quests");
    // Built here, so no line pushed reads as a secret.
    let token = format!("ghp_{}", "a1B2c3".repeat(6));
    write(
        &store,
        &format!("{KESTRL}/research/RSCH-20261116-LIFTED.md"),
        &format!("# What Lifted\n\nexport FORGE={token}\n"),
    );
    write(
        &store,
        &format!("{KESTRL}/attachments/notes.md"),
        "never sent\n",
    );
    let document = |name: &str| json!({"Hyphae": {"quest": KESTRL, "document": name}});
    let kept = answered(&room, document("research/RSCH-20261116-LIFTED.md")).await;
    assert_eq!(
        kept["Ok"]["Hypha"]["document"],
        json!({"Kept": "Token"}),
        "one holding something shaped like a token is kept: {kept}"
    );
    assert!(
        !kept.to_string().contains(&token),
        "and nothing of it is said"
    );
    let unnamed = answered(&room, document("attachments/notes.md")).await;
    assert_eq!(
        unnamed,
        json!({"Err": "the quest's hypha names no such document"}),
        "an attachment is no document"
    );
    let unheld = answered(
        &room,
        json!({"Hyphae": {"quest": "QEST-20261116-MADEUP", "document": "README.md"}}),
    )
    .await;
    assert_eq!(unheld, json!({"Err": "this node holds no such quest"}));
    let none = answered(&room, json!({"Hyphae": {"quest": "QEST-20261116-MADEUP"}})).await;
    assert_eq!(none, json!({"Err": "this node holds no such quest"}));
    let above = answered(&room, json!({"Hyphae": {"quest": "../quests"}})).await;
    assert_eq!(
        above,
        json!({"Err": "this node holds no such quest"}),
        "a quest is asked for by its id, never a path"
    );
}

#[tokio::test]
async fn a_page_of_the_index_holds_so_many_records_and_says_how_many_follow() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    let many = MOST_LISTED + 6;
    for at in 0..many {
        quest(&store, &format!("QEST-20261116-N{at:05}"), "One of Many");
    }
    let room = sharing(room(dir.path(), Some("\"fence\"")), &store);
    let first = answered(&room, json!({"Hyphae": {}})).await;
    let listed = ids(&first);
    assert_eq!(
        (listed.len(), &first["Ok"]["Hyphae"]["more"]),
        (MOST_LISTED, &json!(6)),
        "a page's most, and how many follow it"
    );
    assert_eq!(
        (listed.first(), listed.last()),
        (
            Some(&"QEST-20261116-N00000".to_owned()),
            Some(&"QEST-20261116-N01023".to_owned())
        ),
        "the first by id"
    );
    let rest = answered(&room, json!({"Hyphae": {"after": listed.last()}})).await;
    let followed: Vec<String> = (MOST_LISTED..many)
        .map(|at| format!("QEST-20261116-N{at:05}"))
        .collect();
    assert_eq!(
        (ids(&rest), &rest["Ok"]["Hyphae"]["more"]),
        (followed, &json!(0)),
        "the rest, asked for from after the last: {rest}"
    );
    let past = answered(&room, json!({"Hyphae": {"after": "QEST-20261116-N99999"}})).await;
    assert_eq!(
        past,
        json!({"Ok": {"Hyphae": {"records": [], "more": 0}}}),
        "nothing after the last"
    );
    let no_id = answered(&room, json!({"Hyphae": {"after": "../N00000"}})).await;
    assert_eq!(
        no_id,
        json!({"Err": "the index is listed from after a quest's id"})
    );
}

#[tokio::test]
async fn a_page_of_the_index_is_held_to_its_bytes_and_cuts_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    // Each record names 120 documents by 61 letters, some twelve
    // thousand bytes, so a hundred of them are past a page's bytes.
    let (quests, documents) = (100, 120);
    for at in 0..quests {
        let id = format!("QEST-20261116-W{at:05}");
        quest(&store, &id, "One That Names Many");
        for document in 0..documents {
            let name = format!("PLAN-20261116-{document:03}-{}", "n".repeat(43));
            write(&store, &format!("{id}/plans/{name}.md"), "- [ ] one\n");
        }
    }
    let room = sharing(room(dir.path(), Some("\"fence\"")), &store);
    let mut read: Vec<String> = Vec::new();
    let mut pages = 0;
    loop {
        let asking = read
            .last()
            .map_or_else(|| json!({}), |last| json!({"after": last}));
        let page = answered(&room, json!({"Hyphae": asking})).await;
        let listed = ids(&page);
        let bytes: usize = page["Ok"]["Hyphae"]["records"]
            .as_array()
            .expect("its records")
            .iter()
            .map(|record| record.to_string().len())
            .sum();
        assert!(
            !listed.is_empty() && bytes <= LISTED_BYTES,
            "a page holds whole records within its bytes: {} of them, {bytes} bytes",
            listed.len()
        );
        let whole = page["Ok"]["Hyphae"]["records"]
            .as_array()
            .expect("its records")
            .iter()
            .all(|record| record["documents"].as_array().map(Vec::len) == Some(documents + 1));
        assert!(whole, "each record it lists is whole");
        read.extend(listed);
        pages += 1;
        assert_eq!(
            page["Ok"]["Hyphae"]["more"],
            json!(quests - read.len()),
            "and it says how many follow"
        );
        if read.len() == quests {
            break;
        }
    }
    let every: Vec<String> = (0..quests)
        .map(|at| format!("QEST-20261116-W{at:05}"))
        .collect();
    assert_eq!(read, every, "every record once, in order");
    assert!(pages > 1, "a hundred such records are more than one page");
}

// What a strict session reads, a stranger's text may ask it to say, so it
// reads no quest (WCJQSG f0b41a8a); nor does a hold the node can't judge.
#[tokio::test]
async fn a_hold_that_doesnt_read_the_realm_reads_no_quest() {
    let asks = [
        json!({"Hyphae": {}}),
        json!({"Hyphae": {"quest": KESTRL}}),
        json!({"Hyphae": {"quest": KESTRL, "document": PLAN}}),
    ];
    let strict = tempfile::tempdir().expect("a temporary folder");
    let unsaid = tempfile::tempdir().expect("a temporary folder");
    let unheld = tempfile::tempdir().expect("a temporary folder");
    let mut beside = roomed(unheld.path(), Some("\"fence\""));
    beside.starts_apart = false;
    let rooms = [
        (
            roomed(strict.path(), Some("\"strict\"")),
            "runs in the strict fence",
        ),
        (roomed(unsaid.path(), None), "said no fence it started"),
        (beside, "run as its own account"),
    ];
    for (room, why) in rooms {
        for ask in &asks {
            let refused = answered(&room, ask.clone()).await;
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|said| said.contains(why)),
                "{ask} is refused, and why ({why}): {refused}"
            );
            assert!(
                !refused.to_string().contains("Kestrel"),
                "and nothing of the store is said: {refused}"
            );
        }
    }
    let nowhere = tempfile::tempdir().expect("a temporary folder");
    let store = nowhere.path().join("quests");
    quest(&store, KESTRL, "Teach Kestrel to Hover");
    let room = sharing(room_below(nowhere.path(), Some("\"fence\""), None), &store);
    let refused = answered(&room, json!({"Hyphae": {}})).await;
    assert!(
        refused["Err"].is_string() && !refused.to_string().contains("Kestrel"),
        "a process in no hold of the node's reads none: {refused}"
    );
}

#[tokio::test]
async fn an_ask_of_the_quests_is_a_connections_first_and_only_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(dir.path(), Some("\"fence\""));
    let (present, alone) = (client_of(&room), client_of(&room));
    tokio::task::spawn_blocking(move || {
        let mut present = present;
        let taken = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert!(taken.get("Ok").is_some(), "its presence is held: {taken}");
        assert_eq!(
            present.ask(&json!({"Hyphae": {}})),
            json!({"Err": "a watch or a read is asked on a connection of its own"}),
            "a connection holding a presence reads no quest"
        );
        let mut alone = alone;
        let index = alone.ask(&json!({"Hyphae": {}}));
        assert_eq!(ids(&index).len(), 2, "its one ask is answered: {index}");
        assert!(alone.hung_up(), "and the node hangs up after it");
    })
    .await
    .expect("the readers' run");
    let misnamed = [
        (
            json!({"Hyphae": {"document": PLAN}}),
            "a document is asked for by its quest and its name",
        ),
        (
            json!({"Hyphae": {"quest": KESTRL, "after": OSPREY}}),
            "the index is listed from after an id, and of no one quest",
        ),
        (
            json!({"Hyphae": {"quest": KESTRL, "body": true}}),
            "not an ask of the worker socket",
        ),
    ];
    for (ask, why) in misnamed {
        let refused = answered(&room, ask.clone()).await;
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|said| said.starts_with(why)),
            "{ask} names what no read of the quests does: {refused}"
        );
    }
}

#[tokio::test]
async fn a_node_that_hasnt_read_its_store_says_so_and_not_that_it_holds_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A store that is there and is no folder can't be read, which says
    // nothing of what it holds.
    let unread = dir.path().join("a-file");
    fs::write(&unread, "no folder\n").expect("written");
    let unreading = sharing(room(dir.path(), Some("\"fence\"")), &unread);
    for ask in [json!({"Hyphae": {}}), json!({"Hyphae": {"quest": KESTRL}})] {
        assert_eq!(
            answered(&unreading, ask).await,
            json!({"Err": "this node hasn't read its quest store yet; ask again"}),
            "an index nothing has read holds no answer"
        );
    }
    // One that isn't there holds no quest, and a node sharing none
    // holds none either.
    let gone = tempfile::tempdir().expect("a temporary folder");
    let absent = sharing(
        room(gone.path(), Some("\"fence\"")),
        &gone.path().join("quests"),
    );
    let none = json!({"Ok": {"Hyphae": {"records": [], "more": 0}}});
    assert_eq!(answered(&absent, json!({"Hyphae": {}})).await, none);
    let apart = tempfile::tempdir().expect("a temporary folder");
    let shares_none = room(apart.path(), Some("\"fence\""));
    assert_eq!(answered(&shares_none, json!({"Hyphae": {}})).await, none);
}

#[tokio::test]
async fn the_log_says_which_hold_read_which_quest_and_never_what_it_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    // Ids no other test reads, since the log says a line once a minute.
    let logged = "QEST-20261116-LOGGED";
    for id in [logged, "QEST-20261116-LOGGE2", "QEST-20261116-LOGGE3"] {
        quest(&store, id, "Told to Nobody");
    }
    let room = sharing(room(dir.path(), Some("\"fence\"")), &store);
    let _ = answered(&room, json!({"Hyphae": {}})).await;
    let _ = answered(&room, json!({"Hyphae": {"quest": logged}})).await;
    let _ = answered(&room, json!({"Hyphae": {"quest": "QEST-20261116-MADEUP"}})).await;
    let said = crate::lines::said();
    for line in [
        "the worker's session in 5e551011 read the index of quests: 3 records",
        "the worker's session in 5e551011 read the record of QEST-20261116-LOGGED",
    ] {
        assert!(
            said.iter().any(|said| said == line),
            "the log says {line:?}: {said:?}"
        );
    }
    assert!(
        !said
            .iter()
            .any(|line| line.contains("Told to Nobody") || line.contains("MADEUP")),
        "and never what a record held, nor a name an asker made up: {said:?}"
    );
}
