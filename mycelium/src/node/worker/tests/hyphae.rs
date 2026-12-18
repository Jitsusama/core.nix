//! The quests its node's store holds, read through the worker socket
//! by a worker's session: a page of the index, one record, one document,
//! who is answered and who isn't, what the node says where it hasn't
//! read its store or can't, and what an asker may cost it.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::{Shared, document, hyphae};
use super::super::hyphae::{LISTED_BYTES, MOST_LISTED};
use super::presence;
use super::reads::{client_of, worker_below, worker_machine};
use crate::store::memory::Memory;

mod any_machine;
mod by_document;
mod by_tag;
mod cell_view;
mod chemosense;
mod held_none;
mod in_no_hold;
mod kept_beside;
mod kept_read;
pub(super) mod older;
mod own_socket;
mod shared;
mod view_of_a_copy;
mod viewed;

const KESTRL: &str = "QEST-20261116-KESTRL";

const OSPREY: &str = "QEST-20261101-OSPREY";

const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

const HOVERS: &str = "# Hover Over the Field\n\n- [x] lift\n- [ ] the plan's own words\n";

/// How long a test waits on an answer before it says none came.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a reader is told where the last look couldn't read the store.
const CANT_READ: &str = "this node can't read its store of hyphae now; ask again";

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

/// `machine`, its node sharing the quest store at `store`.
fn sharing(mut machine: Shared<Memory>, store: &Path) -> Shared<Memory> {
    let store = Some(store.to_owned());
    let index = Arc::new(hyphae::Hyphae::at(store.clone()));
    machine.documents = Arc::new(document::Documents::of(store, Arc::clone(&index)));
    machine.hyphae = index;
    machine
}

/// Skiff as a worker whose node shares the store at `dir`'s `quests`,
/// holding kestrel's quest with its plan and osprey's: the asking
/// process in a hold its node started in the fence `said` names.
fn worker_sharing(dir: &Path, said: Option<&str>) -> Shared<Memory> {
    let store = dir.join("quests");
    quest(&store, KESTRL, "Teach Kestrel to Hover");
    quest(&store, OSPREY, "Osprey Fishes the Bay");
    write(&store, &format!("{KESTRL}/{PLAN}"), HOVERS);
    sharing(worker_machine(dir, said), &store)
}

/// What `machine` answers `asked`, the first and only ask of a connection
/// of its own.
async fn answered(machine: &Shared<Memory>, asked: Value) -> Value {
    let mut client = client_of(machine);
    tokio::task::spawn_blocking(move || client.ask(&asked))
        .await
        .expect("the reader's run")
}

/// A runtime with one thread to block on, so a test can hold that
/// thread as a store that stopped answering does, or read what was
/// said on it.
fn blocking_on_one() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .expect("a runtime")
}

/// Asks `machine` for `asked` from a thread of the test's own, so the
/// runtime's blocking threads are the node's alone: its answer comes
/// on `answers`.
fn asks(
    machine: &Shared<Memory>,
    asked: Value,
    answers: &tokio::sync::mpsc::UnboundedSender<Value>,
) {
    let (mut client, answers) = (client_of(machine), answers.clone());
    std::thread::spawn(move || {
        let _ = answers.send(client.ask(&asked));
    });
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
async fn a_fenced_hold_on_a_machine_reads_the_index_a_record_and_a_document_from_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    let index = answered(&machine, json!({"Hyphae": {}})).await;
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
    let one = answered(&machine, json!({"Hyphae": {"quest": KESTRL}})).await;
    assert_eq!(
        one,
        json!({"Ok": {"Hypha": {"record": listed}}}),
        "one quest's record, and no document with it"
    );
    let plan = answered(
        &machine,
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
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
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
        "a note\n",
    );
    let most = usize::try_from(document::MOST_SENT).expect("a length");
    write(
        &store,
        &format!("{KESTRL}/research/RSCH-20261116-LENGTH.md"),
        &"a".repeat(most + 1),
    );
    let home = "QEST-20261116-TERNS1";
    write(
        &store,
        &format!("{home}/README.md"),
        "---\nstatus: active\ndocuments: home\n---\n# Terns Keep Theirs\n",
    );
    write(&store, &format!("{home}/{PLAN}"), HOVERS);
    let document = |name: &str| json!({"Hyphae": {"quest": KESTRL, "document": name}});
    let kept = answered(&machine, document("research/RSCH-20261116-LIFTED.md")).await;
    assert_eq!(
        kept["Ok"]["Hypha"]["document"],
        json!({"Kept": "Token"}),
        "one holding something shaped like a token is kept: {kept}"
    );
    assert!(
        !kept.to_string().contains(&token),
        "and nothing of it is said"
    );
    let attached = answered(&machine, document("attachments/notes.md")).await;
    assert_eq!(
        attached["Ok"]["Hypha"]["document"],
        json!({"Said": "a note\n"}),
        "wanted an attachment sent by its name, as a document is: {attached}"
    );
    let long = answered(&machine, document("research/RSCH-20261116-LENGTH.md")).await;
    assert_eq!(
        long["Ok"]["Hypha"]["document"],
        json!({"Kept": "Long"}),
        "one past the most sent is kept, and never cut"
    );
    let kept_home = answered(
        &machine,
        json!({"Hyphae": {"quest": home, "document": PLAN}}),
    )
    .await;
    assert_eq!(
        (
            &kept_home["Ok"]["Hypha"]["document"],
            &kept_home["Ok"]["Hypha"]["record"]["id"]
        ),
        (&json!({"Kept": "Home"}), &json!(home)),
        "a hypha marked to keep its documents home is answered by its record alone"
    );
    let unheld = answered(
        &machine,
        json!({"Hyphae": {"quest": "QEST-20261116-MADEUP", "document": "README.md"}}),
    )
    .await;
    assert_eq!(unheld, json!({"Err": "this node holds no such hypha"}));
}

// One record's ask said the node held no such quest of one its store
// holds and its index doesn't, where the ask for a document of the
// same quest said to ask again.
#[tokio::test]
async fn a_record_the_index_doesnt_hold_is_refused_in_the_indexs_name_and_not_the_stores() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    let no_such = json!({"Err": "this node's index holds no such hypha"});
    let none = answered(
        &machine,
        json!({"Hyphae": {"quest": "QEST-20261116-MADEUP"}}),
    )
    .await;
    assert_eq!(none, no_such, "a quest nothing holds");
    let above = answered(&machine, json!({"Hyphae": {"quest": "../quests"}})).await;
    assert_eq!(
        above, no_such,
        "a quest is asked for by its id, never a path"
    );
    // A folder named as a token is one the store holds and the index
    // never does. Built here, so no line pushed reads as a secret.
    let named_so = format!("ghp_{}", "a1B2c3".repeat(6));
    quest(&dir.path().join("quests"), &named_so, "Named as a Token");
    let record = answered(&machine, json!({"Hyphae": {"quest": named_so}})).await;
    assert_eq!(record, no_such, "the index's word, of what it holds");
    let readme = answered(
        &machine,
        json!({"Hyphae": {"quest": named_so, "document": "README.md"}}),
    )
    .await;
    assert_eq!(
        readme,
        json!({"Err": "this node's store holds that hypha and its index doesn't; ask again"}),
        "and the store's, where a document is asked for"
    );
}

// Nothing held who the log names for a document read through this
// path: the line is said on the thread that reads the store, where no
// test looked.
#[test]
fn a_document_read_through_the_worker_socket_is_logged_to_the_hold_that_asked() {
    blocking_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_sharing(dir.path(), Some("\"fence\""));
        let (answers, mut answered) = tokio::sync::mpsc::unbounded_channel();
        let plan = json!({"Hyphae": {"quest": KESTRL, "document": PLAN}});
        asks(&machine, plan, &answers);
        let plan = tokio::time::timeout(PATIENCE, answered.recv())
            .await
            .expect("the ask is answered")
            .expect("an answer");
        assert_eq!(
            plan["Ok"]["Hypha"]["document"],
            json!({"Said": HOVERS}),
            "the plan, sent: {plan}"
        );
        // The runtime's one blocking thread read the store and said so.
        let said = tokio::task::spawn_blocking(crate::lines::said)
            .await
            .expect("its lines");
        let sent = format!(
            "mycelium: the worker's session in 5e551011 asked for {KESTRL}'s {PLAN}, which was \
             sent"
        );
        assert!(
            said.contains(&sent),
            "the log names the hold as who asked: {said:?}"
        );
    });
}

#[tokio::test]
async fn a_page_of_the_index_holds_so_many_records_and_says_how_many_follow() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    let many = MOST_LISTED + 6;
    for at in 0..many {
        quest(&store, &format!("QEST-20261116-N{at:05}"), "One of Many");
    }
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), &store);
    let first = answered(&machine, json!({"Hyphae": {}})).await;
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
    let rest = answered(&machine, json!({"Hyphae": {"after": listed.last()}})).await;
    let followed: Vec<String> = (MOST_LISTED..many)
        .map(|at| format!("QEST-20261116-N{at:05}"))
        .collect();
    assert_eq!(
        (ids(&rest), &rest["Ok"]["Hyphae"]["more"]),
        (followed, &json!(0)),
        "the rest, asked for from after the last: {rest}"
    );
    let past = answered(
        &machine,
        json!({"Hyphae": {"after": "QEST-20261116-N99999"}}),
    )
    .await;
    assert_eq!(
        past,
        json!({"Ok": {"Hyphae": {"records": [], "more": 0}}}),
        "nothing after the last"
    );
    let no_id = answered(&machine, json!({"Hyphae": {"after": "../N00000"}})).await;
    assert_eq!(
        no_id,
        json!({"Err": "the index is listed from after a hypha's id"})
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
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), &store);
    let mut read: Vec<String> = Vec::new();
    let mut pages = 0;
    // How many bytes the page before held, were there one.
    let mut before: Option<usize> = None;
    loop {
        let asking = read
            .last()
            .map_or_else(|| json!({}), |last| json!({"after": last}));
        let page = answered(&machine, json!({"Hyphae": asking})).await;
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
        let first = page["Ok"]["Hyphae"]["records"][0].to_string().len();
        assert!(
            before.is_none_or(|before| before + first > LISTED_BYTES),
            "a page is as full as its bytes let it be: the one before held {before:?}, and \
             this one's first record is {first} more"
        );
        before = Some(bytes);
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
    // The last two name what no read of the quests does, and a hold
    // that reads none is told so before the node reads what it asked.
    let asks = [
        json!({"Hyphae": {}}),
        json!({"Hyphae": {"quest": KESTRL}}),
        json!({"Hyphae": {"quest": KESTRL, "document": PLAN}}),
        json!({"Hyphae": {"document": PLAN}}),
        json!({"Hyphae": {"quest": KESTRL, "after": OSPREY}}),
    ];
    let strict = tempfile::tempdir().expect("a temporary folder");
    let unsaid = tempfile::tempdir().expect("a temporary folder");
    let unheld = tempfile::tempdir().expect("a temporary folder");
    let mut beside = worker_sharing(unheld.path(), Some("\"fence\""));
    beside.starts_apart = false;
    let machines = [
        (
            worker_sharing(strict.path(), Some("\"strict\"")),
            "runs in the strict fence",
        ),
        (
            worker_sharing(unsaid.path(), None),
            "said no fence it started",
        ),
        (beside, "run as its own account"),
    ];
    for (machine, why) in machines {
        for ask in &asks {
            let refused = answered(&machine, ask.clone()).await;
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
        assert!(
            machine.hyphae.records().is_empty(),
            "nor is the store looked at for it ({why})"
        );
    }
    let nowhere = tempfile::tempdir().expect("a temporary folder");
    let store = nowhere.path().join("quests");
    quest(&store, KESTRL, "Teach Kestrel to Hover");
    let machine = sharing(
        worker_below(nowhere.path(), Some("\"fence\""), None),
        &store,
    );
    let refused = answered(&machine, json!({"Hyphae": {}})).await;
    assert!(
        refused["Err"].is_string() && !refused.to_string().contains("Kestrel"),
        "a process in no hold of the node's reads none: {refused}"
    );
}

#[tokio::test]
async fn an_ask_of_the_quests_is_a_connections_first_and_only_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(dir.path(), Some("\"fence\""));
    let (present, alone) = (client_of(&machine), client_of(&machine));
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
            "a document is asked for by its hypha and its name",
        ),
        (
            json!({"Hyphae": {"quest": KESTRL, "after": OSPREY}}),
            "the index is listed from after an id, and of no one hypha",
        ),
        (
            json!({"Hyphae": {"quest": KESTRL, "body": true}}),
            "not an ask of the worker socket",
        ),
    ];
    for (ask, why) in misnamed {
        let refused = answered(&machine, ask.clone()).await;
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|said| said.starts_with(why)),
            "{ask} names what no read of the quests does: {refused}"
        );
    }
}

// A look that once found the store absent, or once read it, left the
// node saying it had read: a store that then couldn't be read was
// answered as one holding none, or with what it held before, and one
// that never could was told to wait on a look that had ended.
#[tokio::test]
async fn a_store_that_cant_be_read_is_refused_and_never_answered_as_one_that_holds_none() {
    let cant = json!({"Err": CANT_READ});
    let asks = || [json!({"Hyphae": {}}), json!({"Hyphae": {"quest": KESTRL}})];
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A store that is there and is no folder can't be read, which says
    // nothing of what it holds.
    let unread = dir.path().join("a-file");
    fs::write(&unread, "no folder\n").expect("written");
    let unreading = sharing(worker_machine(dir.path(), Some("\"fence\"")), &unread);
    for ask in asks() {
        assert_eq!(
            answered(&unreading, ask).await,
            cant,
            "a store no look could read holds no answer"
        );
    }
    // One that isn't there holds no quest, and a node sharing none
    // holds none either.
    let gone = tempfile::tempdir().expect("a temporary folder");
    let store = gone.path().join("quests");
    let absent = sharing(worker_machine(gone.path(), Some("\"fence\"")), &store);
    let none = json!({"Ok": {"Hyphae": {"records": [], "more": 0}}});
    assert_eq!(answered(&absent, json!({"Hyphae": {}})).await, none);
    let apart = tempfile::tempdir().expect("a temporary folder");
    let shares_none = worker_machine(apart.path(), Some("\"fence\""));
    assert_eq!(answered(&shares_none, json!({"Hyphae": {}})).await, none);
    // The absent store appears as what can't be read. The look is
    // made as if asked two seconds on, so it is one of its own and the
    // asks after it share it.
    let later = || Instant::now() + Duration::from_secs(2);
    fs::write(&store, "no folder\n").expect("written");
    absent.hyphae.ready(later());
    for ask in asks() {
        assert_eq!(
            answered(&absent, ask).await,
            cant,
            "a store found absent once isn't one that holds none for good"
        );
    }
    // And one that was read stops being readable.
    let read = tempfile::tempdir().expect("a temporary folder");
    let reading = worker_sharing(read.path(), Some("\"fence\""));
    let index = answered(&reading, json!({"Hyphae": {}})).await;
    assert_eq!(ids(&index).len(), 2, "read while it could be: {index}");
    let store = read.path().join("quests");
    fs::rename(&store, read.path().join("moved")).expect("moved away");
    fs::write(&store, "no folder\n").expect("written");
    reading.hyphae.ready(later());
    for ask in asks() {
        assert_eq!(
            answered(&reading, ask).await,
            cant,
            "what an earlier look found isn't said as what the store holds now"
        );
    }
}

// Each reader asking while the first look hadn't ended held a thread
// of the node's for as long as it waited, with no most to how many.
#[test]
fn readers_asking_at_once_hold_two_looks_and_the_rest_are_answered_with_what_is_held() {
    blocking_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_sharing(dir.path(), Some("\"fence\""));
        // The one thread a look runs on is held, as a store that
        // stopped answering holds it.
        let (release, held) = std::sync::mpsc::channel::<()>();
        let stalled = tokio::task::spawn_blocking(move || {
            // Ends once the test lets go of its end.
            let _ = held.recv();
        });
        let (answers, mut answered) = tokio::sync::mpsc::unbounded_channel();
        for _ in 0..3 {
            asks(&machine, json!({"Hyphae": {}}), &answers);
        }
        let first = tokio::time::timeout(PATIENCE, answered.recv())
            .await
            .expect("one is answered while two looks wait")
            .expect("an answer");
        assert_eq!(
            first,
            json!({"Err": "this node hasn't read its store of hyphae yet; ask again"}),
            "the reader past two looks waits on none, and nothing is held to answer it with"
        );
        drop(release);
        stalled.await.expect("the held thread ends");
        for _ in 0..2 {
            let looked = tokio::time::timeout(PATIENCE, answered.recv())
                .await
                .expect("a look that got its turn ends")
                .expect("an answer");
            assert_eq!(ids(&looked), [OSPREY, KESTRL], "and is answered: {looked}");
        }
    });
}

#[tokio::test]
async fn the_log_says_which_hold_read_which_quest_and_never_what_it_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    let logged = "QEST-20261116-LOGGED";
    for id in [logged, "QEST-20261116-LOGGE2", "QEST-20261116-LOGGE3"] {
        quest(&store, id, "Told to Nobody");
    }
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), &store);
    let _ = answered(&machine, json!({"Hyphae": {}})).await;
    let _ = answered(&machine, json!({"Hyphae": {"quest": logged}})).await;
    let _ = answered(
        &machine,
        json!({"Hyphae": {"quest": "QEST-20261116-MADEUP"}}),
    )
    .await;
    let said = crate::lines::said();
    for line in [
        "the worker's session in 5e551011 read the index of hyphae: 3 records",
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

// Whoever asks picks the quest a line names, so a session reading
// each quest's record in turn wrote a line an ask, as fast as it
// asked, and pushed the realm reads' lines out of what the log
// remembered having said.
#[tokio::test]
async fn the_log_names_so_many_reads_of_one_hold_in_a_minute_and_then_says_only_that_more_were() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    let many = 70;
    for at in 0..many {
        quest(&store, &format!("QEST-20261116-L{at:05}"), "One of Many");
    }
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), &store);
    for at in 0..many {
        let one = json!({"Hyphae": {"quest": format!("QEST-20261116-L{at:05}")}});
        let record = answered(&machine, one).await;
        assert!(
            record["Ok"]["Hypha"].is_object(),
            "each is answered: {record}"
        );
    }
    let again = json!({"Hyphae": {"quest": "QEST-20261116-L00000"}});
    let _ = answered(&machine, again).await;
    let said = crate::lines::said();
    let reader = "the worker's session in 5e551011 read";
    let named = said
        .iter()
        .filter(|line| line.starts_with(&format!("{reader} the record of ")))
        .count();
    let more = said
        .iter()
        .filter(|line| {
            **line == format!("{reader} more of the hyphae than the log names in a minute")
        })
        .count();
    assert_eq!(
        (named, more),
        (64, 1),
        "sixty-four reads are named, each once, and the rest said once as more: {said:?}"
    );
}
