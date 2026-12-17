//! Which of its node's quests say a need's words, asked through the
//! worker socket by a worker machine's session: a chemosense, answered
//! as the node's own socket answers one, to a hold that reads the
//! realm and to no other.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::far::{asking, dialled, handed, said};
use super::super::presence;
use super::super::reads::{client_of, worker_below, worker_machine};
use crate::node::tests::P4242;
use crate::node::{Shared, document, hyphae};
use crate::store::memory::Memory;

/// kestrel's quest, whose README says why a repack is stopped.
const KESTRL: &str = "QEST-20261116-KESTRL";

/// osprey's quest, which says other things.
const OSPREY: &str = "QEST-20261117-OSPREY";

/// What kestrel's README says.
const STOPPED: &str = "---\nstatus: active\n---\n# Teach Kestrel to Hover\n\nThe night repack \
                       of world is stopped since the grant ran out.\n";

/// What osprey's README says.
const DIVES: &str = "# Ospreys Dive\n\nThey dive at night.\n";

/// `machine`, its node sharing a quest store under `dir` that holds
/// kestrel's quest and osprey's.
fn sharing(mut machine: Shared<Memory>, dir: &Path) -> Shared<Memory> {
    let store = dir.join("quests");
    for (quest, text) in [(KESTRL, STOPPED), (OSPREY, DIVES)] {
        fs::create_dir_all(store.join(quest)).expect("its folder");
        fs::write(store.join(quest).join("README.md"), text).expect("written");
    }
    let store = Some(store);
    let index = Arc::new(hyphae::Hyphae::at(store.clone()));
    machine.documents = Arc::new(document::Documents::of(store, Arc::clone(&index)));
    machine.hyphae = index;
    machine
}

/// What `machine` answers `asked`, the first and only ask of a
/// connection of its own.
async fn answered(machine: &Shared<Memory>, asked: Value) -> Value {
    let mut client = client_of(machine);
    tokio::task::spawn_blocking(move || client.ask(&asked))
        .await
        .expect("the asker's run")
}

/// An ask for the quests that say `words`, `most` rows at the most.
fn chemosense(words: &[&str], most: u64) -> Value {
    json!({"Chemosense": {"words": words, "most": most}})
}

// A session on a worker machine can't open its node's own socket, so
// the ask that names the quest whose record holds its context is
// answered at the worker's.
#[tokio::test]
async fn a_fenced_hold_is_answered_which_quests_say_its_words_as_the_nodes_own_socket_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());

    let reply = answered(&machine, chemosense(&["night", "repack"], 5)).await;

    assert_eq!(
        reply,
        json!({"Ok": {"Chemosense": {"machines": [{
            "machine": "skiff",
            "said": {
                "rows": [{
                    "quest": KESTRL, "title": "Teach Kestrel to Hover", "document": "README.md",
                    "passage": "--- status: active --- # Teach Kestrel to Hover The night \
                                repack of world is stopped since the grant ran out.",
                }],
                "kept_home": 0, "unread": 0, "quests": 2, "saying": [2, 1],
            },
        }]}}}),
        "its own machine's records, under its node's name, letter for letter"
    );
}

// What a strict session reads, a stranger's text may ask it to say, so
// it is refused a passage of any quest in the words it is refused a
// quest's document in; and a process in no hold is, too.
#[tokio::test]
async fn a_hold_that_reads_no_quest_is_refused_a_chemosense_in_the_words_a_quest_is_refused_in() {
    let (strict, loose) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let unheld = worker_below(loose.path(), Some("\"fence\""), None);
    for machine in [
        sharing(
            worker_machine(strict.path(), Some("\"strict\"")),
            strict.path(),
        ),
        sharing(unheld, loose.path()),
    ] {
        let quests = answered(&machine, json!({"Hyphae": {}})).await;
        assert!(quests.get("Err").is_some(), "it reads no quest: {quests}");

        let reply = answered(&machine, chemosense(&["night", "repack"], 5)).await;

        assert_eq!(reply, quests, "and is refused a chemosense in those words");
    }
}

#[tokio::test]
async fn a_chemosense_past_a_bound_is_refused_whole_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());

    let many = answered(&machine, chemosense(&["night"], 6)).await;
    let unknown = answered(
        &machine,
        json!({"Chemosense": {"words": ["night"], "most": 5, "quest": KESTRL}}),
    )
    .await;
    let unbounded = answered(&machine, json!({"Chemosense": {"words": ["night"]}})).await;

    assert_eq!(
        many,
        json!({"Err": "a chemosense asks 1 to 5 rows as `most`, and this one asks 6: ask again \
                       with `most` from 1 to 5"}),
        "more rows than a node says are refused, naming the bound"
    );
    for (reply, key) in [(&unknown, "`quest`"), (&unbounded, "`most`")] {
        let why = reply["Err"].as_str().unwrap_or_default();
        assert!(
            why.contains(key) && !why.contains("unknown variant"),
            "the ask is read as a chemosense and refused whole for {key}: {reply}"
        );
    }
}

// Nothing bounded how often one session asked, so one asking in a loop
// held the node's one turn from every other asker.
#[tokio::test]
async fn a_hold_is_answered_twelve_chemosenses_a_minute_and_told_when_to_ask_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    for nth in 1..=12 {
        let reply = answered(&machine, chemosense(&["night"], 1)).await;
        assert!(reply.get("Ok").is_some(), "ask {nth} is answered: {reply}");
    }
    // One refused for its own bounds is counted as none.
    let unread = answered(&machine, chemosense(&["night"], 6)).await;
    assert!(
        unread["Err"].as_str().unwrap_or_default().contains("rows"),
        "one past a bound is refused for the bound: {unread}"
    );

    let refused = answered(&machine, chemosense(&["night"], 1)).await;

    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(
            "this node answers one asker 12 chemosenses a minute, and this is one more; ask \
             again in "
        ) && why.ends_with(" s"),
        "the thirteenth within the minute is refused, saying when to ask again: {refused}"
    );
}

#[tokio::test]
async fn a_chemosense_is_a_connections_first_and_only_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    let present = client_of(&machine);

    let refused = tokio::task::spawn_blocking(move || {
        let mut present = present;
        let taken = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert!(taken.get("Ok").is_some(), "its presence is held: {taken}");
        present.ask(&chemosense(&["night"], 5))
    })
    .await
    .expect("the asker's run");

    assert_eq!(
        refused,
        json!({"Err": "a watch or a read is asked on a connection of its own"}),
        "a connection holding a presence is answered none"
    );
}

/// Skiff as a worker hanging from osprey, its node sharing the store
/// [`sharing`] lays, the asking process in a fenced hold.
fn hanging(dir: &Path) -> Shared<Memory> {
    let mut machine = sharing(worker_machine(dir, Some("\"fence\"")), dir);
    machine.lends_from = Some("osprey".into());
    machine
}

/// What a link osprey dialled says as it connects, carrying a
/// chemosense where `carries`.
fn carry(carries: bool) -> Value {
    json!({"Carry": {
        "machine": "osprey", "reopens": true, "hyphae": true, "chemosense": carries,
    }})
}

/// What a link a worker beside skiff dialled says as it connects,
/// `machine` its name, carrying a chemosense.
pub(super) fn beside(machine: &str) -> Value {
    json!({"Carry": {
        "machine": machine, "reopens": true, "hyphae": true, "chemosense": true,
    }})
}

/// What skiff's node says of its own records to night and repack.
fn skiffs() -> Value {
    json!({
        "rows": [{
            "quest": KESTRL, "title": "Teach Kestrel to Hover", "document": "README.md",
            "passage": "--- status: active --- # Teach Kestrel to Hover The night repack of \
                        world is stopped since the grant ran out.",
        }],
        "kept_home": 0, "unread": 0, "quests": 2, "saying": [2, 1],
    })
}

/// What osprey's node says of its own records to the same words.
fn ospreys() -> Value {
    json!({
        "rows": [{
            "quest": "QEST-20261201-HOMEQ1", "title": "Why the Repack Stopped",
            "document": "plans/PLAN-20261201-GRANT1.md",
            "passage": "The night repack waits on a grant that ran out on 30 November.",
        }],
        "more": 3, "kept_home": 2, "unread": 1, "quests": 40, "saying": [9, 4],
    })
}

/// A link's answer of one machine's records, `said`, under the name
/// `machine`.
fn answer_of(machine: &str, said: &Value) -> Value {
    json!({"Ok": {"Chemosense": {"machines": [{"machine": machine, "said": said}]}}})
}

// A cell on a worker machine lacks context its maker's records
// hold: its own node holds only what the worker was given. The words
// go to the maker's node over the link it dialled, and its rows come
// back under its name.
#[tokio::test]
async fn a_worker_machines_node_asks_the_machine_it_hangs_from_the_same_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut lines, mut writing) = dialled(&machine, &carry(true)).await;

    let mut read = asking(&machine, chemosense(&["night", "repack"], 5));
    let asked = handed(&mut lines, &mut read).await;
    said(
        &mut writing,
        &json!({"ask": 0, "reply": answer_of("a-name-of-its-own", &ospreys())}),
    )
    .await;

    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Chemosense": {
            "asked": {"words": ["night", "repack"], "most": 5},
            "by": "the worker's session in 5e551011", "held": "5e551011",
        }}}),
        "the words and the bound as they were asked, and which hold of the machine asked"
    );
    assert_eq!(
        read.await.expect("the asker's run"),
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()},
            {"machine": "osprey", "said": ospreys()},
        ]}}}),
        "its own records first, then its maker's, under the name the link knows it by"
    );
}

// The other end chooses what it answers, and a session reads it as
// that machine's own records: an answer past a bound is left out
// whole and never cut.
#[tokio::test]
async fn a_makers_answer_past_a_bound_is_left_out_whole_and_the_maker_said_silent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut lines, mut writing) = dialled(&machine, &carry(true)).await;
    let with = |change: &dyn Fn(&mut Value)| {
        let mut said = ospreys();
        change(&mut said);
        answer_of("osprey", &said)
    };
    let two = json!({"Ok": {"Chemosense": {"machines": [
        {"machine": "osprey", "said": ospreys()}, {"machine": "tern", "said": ospreys()},
    ]}}});
    let past = [
        with(&|said| said["rows"] = json!([said["rows"][0], said["rows"][0]])),
        with(&|said| said["rows"][0]["passage"] = json!("n".repeat(361))),
        with(&|said| said["rows"][0]["passage"] = json!("night\nrepack")),
        with(&|said| said["rows"][0]["quest"] = json!("../QEST-20261201-HOMEQ1")),
        with(&|said| said["rows"][0]["title"] = json!("t".repeat(201))),
        with(&|said| said["rows"][0]["document"] = json!("d".repeat(256))),
        with(&|said| said["saying"] = json!([9, 4, 1])),
        with(&|said| said["quests"] = json!(u64::from(u32::MAX) + 1)),
        two,
        json!({"Ok": {"Hypha": {"record": {"id": KESTRL}}}}),
    ];
    for (ask, answer) in past.iter().enumerate() {
        let mut read = asking(&machine, chemosense(&["night", "repack"], 1));
        handed(&mut lines, &mut read).await;
        said(&mut writing, &json!({"ask": ask, "reply": answer})).await;

        let reply = read.await.expect("the asker's run");

        let machines = &reply["Ok"]["Chemosense"]["machines"];
        assert_eq!(machines[0]["machine"], json!("skiff"), "{reply}");
        assert!(machines[0]["said"].is_object(), "its own stand: {reply}");
        let silent = machines[1]["silent"].as_str().unwrap_or_default();
        assert!(
            machines[1]["machine"] == json!("osprey")
                && machines[1].get("said").is_none()
                && silent.starts_with("osprey answered a chemosense "),
            "answer {ask} is left out whole: {reply}"
        );
    }
}

// A machine is said with what its node said or with why it said
// nothing, one of the two. A reader that took the rows of an answer
// holding both would say as a machine's records what the same answer
// calls silent, so one holding both, or neither, is no answer.
#[tokio::test]
async fn a_makers_answer_that_says_both_or_neither_is_no_answer_and_the_maker_said_silent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut lines, mut writing) = dialled(&machine, &carry(true)).await;
    let one = |one: Value| json!({"Ok": {"Chemosense": {"machines": [one]}}});
    let neither_one = [
        one(json!({"machine": "osprey", "said": ospreys(), "silent": "it is busy"})),
        one(json!({"machine": "osprey"})),
    ];
    for (ask, answer) in neither_one.iter().enumerate() {
        let mut read = asking(&machine, chemosense(&["night", "repack"], 5));
        handed(&mut lines, &mut read).await;
        said(&mut writing, &json!({"ask": ask, "reply": answer})).await;

        let reply = read.await.expect("the asker's run");

        let machines = &reply["Ok"]["Chemosense"]["machines"];
        assert!(machines[0]["said"].is_object(), "its own stand: {reply}");
        assert_eq!(
            machines[1],
            json!({
                "machine": "osprey",
                "silent": "osprey answered a chemosense past its bounds, so none of it is said",
            }),
            "answer {ask} is no machine's records: {reply}"
        );
    }
}

// A maker that says nothing costs a session none of its own node's
// rows: why it said nothing stands in its place, on one line.
#[tokio::test]
async fn a_maker_that_answers_no_chemosense_is_said_silent_beside_this_machines_rows() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let ask = || asking(&machine, chemosense(&["night", "repack"], 5));
    let silent = |why: &str| {
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()}, {"machine": "osprey", "silent": why},
        ]}}})
    };

    let (older, _held) = dialled(&machine, &carry(false)).await;
    let from_before = ask().await.expect("the asker's run");
    drop(older);

    assert_eq!(
        from_before,
        silent("osprey's link here is too old to carry a chemosense"),
        "a link from before the ask is handed none"
    );

    let (mut lines, mut writing) = dialled(&machine, &carry(true)).await;
    let mut read = ask();
    let asked = handed(&mut lines, &mut read).await;
    let refusal = format!(
        "osprey answers skiff\none chemosense at a time{}",
        " x".repeat(200)
    );
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": {"Err": refusal}}),
    )
    .await;
    let refused = read.await.expect("the asker's run");

    let shown: String = refusal.replace('\n', " ").chars().take(200).collect();
    assert_eq!(
        refused,
        silent(&shown),
        "its refusal is said on one line of 200 letters at the most"
    );
}

/// Asks skiff's node night and repack, and has osprey, whose link
/// `osprey` and `to_osprey` are the far end of, refuse it as asleep:
/// the asker's run, and what osprey's link was handed.
async fn asked_of_a_maker_asleep(
    machine: &Shared<Memory>,
    (osprey, to_osprey): (&mut Lines<BufReader<OwnedReadHalf>>, &mut OwnedWriteHalf),
) -> (tokio::task::JoinHandle<Value>, Value) {
    let mut read = asking(machine, chemosense(&["night", "repack"], 5));
    let asked = handed(osprey, &mut read).await;
    let asleep = json!({"ask": asked["ask"], "reply": {"Err": "osprey is asleep"}});
    said(to_osprey, &asleep).await;
    (read, asked)
}

// The maker holds every worker's records, and it sleeps: a cell on
// a worker would then find no record another worker keeps. So where
// the maker says nothing, the workers beside this one are asked the
// same words, each of its own records.
#[tokio::test]
async fn a_worker_whose_maker_is_silent_asks_the_workers_beside_it_the_same_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut osprey, mut to_osprey) = dialled(&machine, &carry(true)).await;
    let (mut tern, mut to_tern) = dialled(&machine, &beside("tern")).await;
    let (mut kestrel, mut to_kestrel) = dialled(&machine, &beside("kestrel")).await;

    let osprey = (&mut osprey, &mut to_osprey);
    let (mut read, asked) = asked_of_a_maker_asleep(&machine, osprey).await;
    let of_kestrel = handed(&mut kestrel, &mut read).await;
    let of_tern = handed(&mut tern, &mut read).await;
    let busy = "kestrel answers skiff one chemosense at a time; ask again";
    let refused = json!({"ask": of_kestrel["ask"], "reply": {"Err": busy}});
    said(&mut to_kestrel, &refused).await;
    let answered = json!({"ask": of_tern["ask"], "reply": answer_of("tern", &ospreys())});
    said(&mut to_tern, &answered).await;

    assert_eq!(
        (&of_kestrel["asked"], &of_tern["asked"]),
        (&asked["asked"], &asked["asked"]),
        "each is asked what the maker was: the words, the bound and the hold"
    );
    assert_eq!(
        read.await.expect("the asker's run"),
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()},
            {"machine": "osprey", "silent": "osprey is asleep"},
            {"machine": "tern", "said": ospreys()},
            {"machine": "kestrel", "silent": busy},
        ]}}}),
        "its own, its maker's silence, then the worker that named a quest ahead of the one \
         that said nothing"
    );
}

// A maker that answers holds what the workers beside hold, so asking
// them too would cost each a reading for nothing.
#[tokio::test]
async fn a_worker_whose_maker_answers_asks_no_worker_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut osprey, mut to_osprey) = dialled(&machine, &carry(true)).await;
    let (mut tern, mut to_tern) = dialled(&machine, &beside("tern")).await;

    let mut read = asking(&machine, chemosense(&["night", "repack"], 5));
    let asked = handed(&mut osprey, &mut read).await;
    let answered = json!({"ask": asked["ask"], "reply": answer_of("osprey", &ospreys())});
    said(&mut to_osprey, &answered).await;

    assert_eq!(
        read.await.expect("the asker's run"),
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()},
            {"machine": "osprey", "said": ospreys()},
        ]}}}),
        "its own and its maker's, and no other machine's"
    );

    // The first ask tern's link is ever handed is the one after,
    // which the maker refuses: the one it answered reached tern not
    // at all.
    let osprey = (&mut osprey, &mut to_osprey);
    let (mut read, _) = asked_of_a_maker_asleep(&machine, osprey).await;
    let first = handed(&mut tern, &mut read).await;
    assert_eq!(first["ask"], json!(0), "tern's link was handed none before");
    let refused = json!({"ask": 0, "reply": {"Err": "tern is asleep too"}});
    said(&mut to_tern, &refused).await;
    read.await.expect("the asker's run");
}

// A session reads eight machines of an answer at the most, so the
// answer names six beside its own and its maker: those that named a
// quest first, then those that named none, then the silent.
#[tokio::test]
async fn an_answer_names_six_workers_beside_at_the_most_those_that_named_a_quest_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path());
    let (mut osprey, mut to_osprey) = dialled(&machine, &carry(true)).await;
    let names = [
        "avocet", "bittern", "curlew", "dunlin", "egret", "fulmar", "godwit", "heron",
    ];
    let mut links = Vec::new();
    for name in names {
        links.push(dialled(&machine, &beside(name)).await);
    }
    let none = json!({"rows": [], "kept_home": 0, "unread": 0, "quests": 3, "saying": [0, 0]});

    let osprey = (&mut osprey, &mut to_osprey);
    let (mut read, _) = asked_of_a_maker_asleep(&machine, osprey).await;
    for (name, (lines, writing)) in names.iter().zip(&mut links) {
        let asked = handed(lines, &mut read).await;
        let reply = match *name {
            "avocet" => json!({"Err": "avocet is asleep"}),
            "bittern" => answer_of(name, &none),
            _ => answer_of(name, &ospreys()),
        };
        said(writing, &json!({"ask": asked["ask"], "reply": reply})).await;
    }

    let reply = read.await.expect("the asker's run");
    let answered: Vec<&str> = (reply["Ok"]["Chemosense"]["machines"].as_array())
        .expect("its machines")
        .iter()
        .filter_map(|one| one["machine"].as_str())
        .collect();
    assert_eq!(
        answered,
        [
            "skiff", "osprey", "curlew", "dunlin", "egret", "fulmar", "godwit", "heron"
        ],
        "the six that named a quest, by name; the one that named none and the silent one \
         are left out: {reply}"
    );
}

/// `machine`, where a session that says the fence `fence` claims
/// the program of the hold 5e551011: the node's own socket judges
/// who asks it by the sessions that claim the asker.
fn claimed(machine: Shared<Memory>, fence: &str) -> Shared<Memory> {
    let mut says = presence("0c0c", "HELD01");
    says["owner"] = json!({"pid": P4242});
    says["fence"] = json!(fence);
    machine.store.start_here("0c0c", says, true);
    machine.read_sessions();
    machine
}

/// What `machine`'s node answers `ask` on its own socket, where the
/// kernel names this process as the one that asks.
pub(super) fn asking_own(machine: &Shared<Memory>, ask: Value) -> tokio::task::JoinHandle<Value> {
    let mut node = machine.clone();
    node.client = i32::try_from(std::process::id()).ok();
    node.client_started = crate::node::started_at(node.client, &node.processes);
    let asked = serde_json::from_value(ask).expect("a chemosense");
    tokio::spawn(async move {
        serde_json::to_value(node.chemosense(asked).await).expect("an answer is JSON")
    })
}

/// The machines `reply` names, in its order.
fn machines_in(reply: &Value) -> Vec<&str> {
    (reply["Ok"]["Chemosense"]["machines"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|one| one["machine"].as_str())
        .collect()
}

/// What `read` is answered with `link` handed nothing. An ask
/// passed on stands on that link unanswered for as long as a
/// machine is waited on, so a line read from it fails at once.
async fn unpassed(
    link: &mut Lines<BufReader<OwnedReadHalf>>,
    read: &mut tokio::task::JoinHandle<Value>,
) -> Value {
    tokio::select! {
        biased;
        handed = link.next_line() => panic!("the link was handed an ask: {handed:?}"),
        answered = read => answered.expect("the asker's run"),
    }
}

// A machine that hangs from none is sent what its workers share and
// no more, so a record a worker alone keeps is no file there, and a
// session there found it by no words. Its node asks each machine its
// links reach the same words, at the same time as it reads its own.
#[tokio::test]
async fn a_node_that_hangs_from_no_machine_asks_each_machine_its_links_reach_the_same_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    let (mut osprey, mut to_osprey) = dialled(&machine, &beside("osprey")).await;
    let (mut tern, mut to_tern) = dialled(&machine, &beside("tern")).await;

    let mut read = asking(&machine, chemosense(&["night", "repack"], 5));
    let of_osprey = handed(&mut osprey, &mut read).await;
    let of_tern = handed(&mut tern, &mut read).await;
    let answered = json!({"ask": of_osprey["ask"], "reply": answer_of("osprey", &ospreys())});
    said(&mut to_osprey, &answered).await;
    let asleep = json!({"ask": of_tern["ask"], "reply": {"Err": "tern is asleep"}});
    said(&mut to_tern, &asleep).await;

    assert_eq!(
        of_osprey["asked"],
        json!({"Chemosense": {
            "asked": {"words": ["night", "repack"], "most": 5},
            "by": "the worker's session in 5e551011", "held": "5e551011",
        }}),
        "the words and the bound as they were asked, and which hold of the machine asked"
    );
    assert_eq!(
        of_tern["asked"], of_osprey["asked"],
        "each is asked the same"
    );
    assert_eq!(
        read.await.expect("the asker's run"),
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()},
            {"machine": "osprey", "said": ospreys()},
            {"machine": "tern", "silent": "tern is asleep"},
        ]}}}),
        "its own records first, then the machine that named a quest, then the silent one"
    );
}

// Where sessions run as the node's own account they ask its own
// socket, which asked no machine: a session there read its own
// machine's records and no worker's. A session in a hold the node
// keeps is one, so its ask goes to each machine reached. The end of
// a link asks on that socket too, for another machine, and runs in
// no hold: it is answered of this machine alone, as is a strict
// session and an ask of the realm's quests, which a link's end
// puts.
#[tokio::test]
async fn a_session_in_a_hold_asking_the_nodes_own_socket_has_each_machine_reached_asked_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    let machine = claimed(machine, "fence");
    let (mut osprey, mut to_osprey) = dialled(&machine, &beside("osprey")).await;
    let plain = json!({"words": ["night", "repack"], "most": 5});

    let mut read = asking_own(&machine, plain.clone());
    let asked = handed(&mut osprey, &mut read).await;
    let answered = json!({"ask": asked["ask"], "reply": answer_of("osprey", &ospreys())});
    said(&mut to_osprey, &answered).await;

    assert_eq!(
        asked["asked"],
        json!({"Chemosense": {
            "asked": plain, "by": "the session in 5e551011", "held": "5e551011",
            "session": "0c0c",
        }}),
        "the words and the bound as they were asked, and which hold and session asked"
    );
    assert_eq!(
        read.await.expect("the asker's run"),
        json!({"Ok": {"Chemosense": {"machines": [
            {"machine": "skiff", "said": skiffs()},
            {"machine": "osprey", "said": ospreys()},
        ]}}}),
        "its own records first, then what the machine reached says of its own"
    );

    let of_realm = json!({"words": ["night", "repack"], "most": 5, "of_realm": true});
    let alone = asking_own(&machine, of_realm)
        .await
        .expect("the asker's run");
    assert_eq!(
        machines_in(&alone),
        ["skiff"],
        "an ask of the realm's quests is passed on to no machine: {alone}"
    );
    let (unheld, strict) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    for (fence, program, at) in [
        ("fence", None, unheld.path()),
        ("strict", Some(P4242), strict.path()),
    ] {
        let said = format!("\"{fence}\"");
        let machine = sharing(worker_below(at, Some(said.as_str()), program), at);
        let machine = claimed(machine, fence);
        let _link = dialled(&machine, &beside("osprey")).await;
        let alone = asking_own(&machine, plain.clone())
            .await
            .expect("the asker's run");
        assert_eq!(
            machines_in(&alone),
            ["skiff"],
            "a process in no hold, and a strict session, is answered of this machine \
             alone: {alone}"
        );
    }
}

// Each ask a session puts costs every machine reached a reading, and
// the node's own socket counted none. A session in a hold is
// answered there as many a minute as on the worker socket, and a
// process in no hold, which asks no machine, is counted as nothing.
#[tokio::test]
async fn a_hold_asking_the_nodes_own_socket_is_answered_twelve_chemosenses_a_minute() {
    let (held, unheld) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let machine = sharing(worker_machine(held.path(), Some("\"fence\"")), held.path());
    let machine = claimed(machine, "fence");
    let one = json!({"words": ["night"], "most": 1});
    for nth in 1..=12 {
        let reply = asking_own(&machine, one.clone()).await.expect("its run");
        assert!(reply.get("Ok").is_some(), "ask {nth} is answered: {reply}");
    }

    let refused = asking_own(&machine, one.clone()).await.expect("its run");

    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(
            "this node answers one asker 12 chemosenses a minute, and this is one more; ask \
             again in "
        ) && why.ends_with(" s"),
        "the thirteenth within the minute is refused, saying when to ask again: {refused}"
    );
    let at = unheld.path();
    let machine = claimed(
        sharing(worker_below(at, Some("\"fence\""), None), at),
        "fence",
    );
    for nth in 1..=13 {
        let reply = asking_own(&machine, one.clone()).await.expect("its run");
        assert!(
            reply.get("Ok").is_some(),
            "ask {nth} of a process in no hold is answered: {reply}"
        );
    }
}

// An ask of the realm's quests is one a link's end puts for another
// machine, and a machine asked passes an ask on to none. Nothing
// but this keeps one a worker's session puts from costing each
// machine reached a reading: the worker socket takes the key.
#[tokio::test]
async fn an_ask_of_the_realm_on_the_worker_socket_is_passed_on_to_no_machine() {
    let (alone, below) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let none = sharing(
        worker_machine(alone.path(), Some("\"fence\"")),
        alone.path(),
    );
    let of_realm = json!({"Chemosense": {"words": ["night"], "most": 5, "of_realm": true}});
    for (machine, link) in [
        (none, beside("osprey")),
        (hanging(below.path()), carry(true)),
    ] {
        let (mut osprey, _to_osprey) = dialled(&machine, &link).await;

        let mut read = asking(&machine, of_realm.clone());
        let reply = unpassed(&mut osprey, &mut read).await;

        assert_eq!(
            machines_in(&reply),
            ["skiff"],
            "it is answered of this machine alone: {reply}"
        );
    }
}

// A worker's own socket is the one a link's end asks for another
// machine, so its node asks no machine from there, whoever asks: a
// session in a hold it keeps is answered of this machine alone.
#[tokio::test]
async fn a_node_that_hangs_from_a_machine_asks_no_machine_from_its_own_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = claimed(hanging(dir.path()), "fence");
    let (mut osprey, _to_osprey) = dialled(&machine, &carry(true)).await;

    let mut read = asking_own(&machine, json!({"words": ["night"], "most": 5}));
    let reply = unpassed(&mut osprey, &mut read).await;

    assert_eq!(
        machines_in(&reply),
        ["skiff"],
        "its maker, which a link reaches, is asked nothing: {reply}"
    );
}
