//! The tests of a line that reached nobody: its sender is told, a
//! minute after the node kept it, where no link sent it on and no
//! session here answers to whom it names, and told why.
//!
//! Long because each case stands up a node, or two with a link
//! between them, and waits out the minute by the paused clock.

use super::*;

/// How long a test waits, by the paused clock, for what the node says
/// a minute after a line came.
const A_WHILE: Duration = Duration::from_secs(150);

/// A presence of `session`, answering to `address`.
fn answers_to(session: &str, address: &str) -> Value {
    let at = jiff::Timestamp::now().to_string();
    json!({"session": session, "addresses": [address], "groups": [],
           "busy": true, "state": "working", "at": at})
}

/// Sends a line from `from` to each of `to` on `store`'s machine,
/// answering with its id.
fn says(store: &Memory, from: &str, to: &[&str]) -> String {
    says_stamped(store, from, to, 0)
}

/// As [`says`], its id saying it was sent `ahead` milliseconds after
/// now.
fn says_stamped(store: &Memory, from: &str, to: &[&str], ahead: i64) -> String {
    sends(store, from, to, ahead, None)
}

/// Sends a line as [`says_stamped`] does, answering the line `re`
/// where there is one.
fn sends(store: &Memory, from: &str, to: &[&str], ahead: i64, re: Option<&str>) -> String {
    static SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let tail = SAID.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-1-{tail:08x}", now.as_millisecond() + ahead);
    let mut body = json!({"v": 1, "id": id, "at": format!("{now:.3}"), "from": from, "to": to,
                          "text": "are you there?", "pid": 1});
    if let Some(re) = re {
        body["re"] = json!(re);
    }
    store.send_here(&id, body);
    id
}

/// Keeps on `store`'s machine a line `from` said on the worker
/// machine `worker` to each of `to`, as a link keeps a worker's word
/// there, answering with its id.
fn said_on(store: &Memory, worker: &str, from: &str, to: &[&str]) -> String {
    static SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let tail = SAID.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-2-{tail:08x}", now.as_millisecond());
    let text = format!("[said on {worker}, a worker machine] are you there?");
    let body = json!({"v": 1, "id": id, "at": format!("{now:.3}"), "from": from, "to": to,
                      "text": text, "pid": 2, "worker": worker});
    store.send_here(&id, body);
    id
}

/// What a node told the sender of the line `id`, each as it is kept.
fn told(store: &Memory, id: &str) -> Vec<Value> {
    (store.message_ids(0).iter())
        .filter_map(|one| store.message(one))
        .filter(|body| {
            body["re"] == id
                && (body["from"].as_str()).is_some_and(|from| from.starts_with("mycelium@"))
        })
        .collect()
}

/// The words of the one thing a node told the sender of `id`, waited
/// for.
async fn told_once(store: &Memory, id: &str) -> String {
    tokio::time::timeout(A_WHILE, async {
        while told(store, id).is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the sender of {id} is told it reached nobody"));
    let told = told(store, id);
    assert_eq!(told.len(), 1, "told once: {told:?}");
    told[0]["text"].as_str().expect("it says words").to_owned()
}

/// Each thing a node said whose words name the line `id`.
fn naming(store: &Memory, id: &str) -> Vec<Value> {
    (store.message_ids(0).iter())
        .filter_map(|one| store.message(one))
        .filter(|body| {
            (body["from"].as_str()).is_some_and(|from| from.starts_with("mycelium@"))
                && (body["text"].as_str()).is_some_and(|text| text.contains(id))
        })
        .collect()
}

/// Waits for the node to say a line holding `words` in its log, and
/// answers with it.
async fn logged(words: &str) -> String {
    let said = || (crate::lines::said().into_iter()).find(|line| line.contains(words));
    tokio::time::timeout(A_WHILE, async {
        loop {
            if let Some(line) = said() {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the node says {words:?} in its log"))
}

/// Waits until the node of each of `machines`, its socket under `dir`,
/// answers: it takes a client only once it has read what its store
/// held as it started, which it tells nobody of, so a line said after
/// comes as a change, as a session's does.
async fn started(dir: &Path, machines: &[&str]) {
    for machine in machines {
        let socket = dir.join(machine).join("work.sock");
        let answered = ask(socket, Request::Machines).await;
        assert!(answered.is_ok(), "{machine}'s node answers: {answered:?}");
    }
}

/// A node of skiff, alone, on `store`, its socket in a folder of its
/// own under `dir`.
fn skiff(
    dir: &Path,
    store: &Memory,
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
) {
    alone(store, "skiff", &socket_in(dir, "skiff"))
}

/// Where the node of `machine` listens: in a folder under `dir` that
/// is its owner's alone, as a node's socket must be.
fn socket_in(dir: &Path, machine: &str) -> PathBuf {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(dir.join(machine))
        .expect("the machine's folder, its owner's alone");
    dir.join(machine).join("work.sock")
}

// A line sent to a seat that no session answered to went nowhere and
// said nothing: its sender waited on an answer that could not come.
#[tokio::test(start_paused = true)]
async fn the_sender_of_a_line_that_reached_nobody_is_told_after_a_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);

    // The look is exact by the paused clock: due at the minute, and
    // looked for each five seconds.
    let id = says(&store, "OWN001", &["@NOBODY"]);
    tokio::time::sleep(Duration::from_secs(59)).await;
    assert!(
        told(&store, &id).is_empty(),
        "nothing is told of a line under a minute old"
    );
    tokio::time::sleep(Duration::from_secs(7)).await;
    assert_eq!(told(&store, &id).len(), 1, "it is told at the minute");
    let words = told_once(&store, &id).await;
    assert!(
        words.contains(&id) && words.contains("NOBODY"),
        "it names the line and whom it was for: {words}"
    );
    assert!(
        words.contains("no session is known by that address"),
        "it says why: {words}"
    );
    let notice = &told(&store, &id)[0];
    assert_eq!(notice["from"], "mycelium@skiff", "the node's own word");
    assert_eq!(notice["to"], json!(["@OWN001"]), "to the sender alone");
    assert_eq!(notice["intent"], "finding");

    tokio::time::sleep(Duration::from_secs(180)).await;
    assert_eq!(
        told(&store, &id).len(),
        1,
        "a line is told once, however long it stands"
    );
    assert!(
        told(&store, notice["id"].as_str().expect("its id")).is_empty(),
        "and nothing is told of what the node said"
    );
}

// Only a line whose every target is a peer's address, that reached
// none of them, is told: one a session here answers to, living or
// parked, a group's, the machine's, the node's own and one that
// reached any of those it names are not. Nor is one the store held
// as the node started, one answering a line said to the whole
// machine, which stays on it, or one naming more addresses than a
// telling does. The line said last is told, and each before it was
// judged before it.
#[tokio::test(start_paused = true)]
async fn a_line_that_reached_someone_or_names_no_peer_alone_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let kept_before = says(&store, "OWN001", &["@NOBODY"]);
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    store.start_here("s-near", answers_to("s-near", "NEAR01"), true);
    // Parked, so its process is gone while its holder starts it again
    // for what is sent to it: it stands, as the links read it.
    let mut parked = answers_to("s-doze", "DOZE01");
    parked["state"] = json!("parked");
    store.start_here("s-doze", parked, false);

    let to_machine = says(&store, "OWN001", &["#machine"]);
    let untold = [
        says(&store, "OWN001", &["@NEAR01"]),
        says(&store, "OWN001", &["@DOZE01"]),
        says(&store, "OWN001", &["@near01"]),
        says(&store, "OWN001", &["#peer/near01"]),
        says(&store, "OWN001", &["@NEAR01", "@NOBODY"]),
        says(&store, "OWN001", &["#harness"]),
        says(&store, "OWN001", &["@NOBODY", "#harness"]),
        says(&store, "mycelium@skiff", &["@NOBODY"]),
        says(&store, "github@skiff", &["@NOBODY"]),
        kept_before,
        sends(&store, "OWN001", &["@NOBODY"], 0, Some(&to_machine)),
        says(&store, "OWN001", &["@NOBODY"; 17]),
        to_machine,
    ];
    tokio::time::sleep(Duration::from_secs(5)).await;
    let last = says(&store, "OWN001", &["@NOBODY"]);
    told_once(&store, &last).await;
    for id in untold {
        assert!(
            told(&store, &id).is_empty(),
            "{id} reached someone or names no peer alone: {:?}",
            store.message(&id)
        );
    }
}

// What is told says which it is, by what the node knows: no session
// known by the address, its machine out of reach, its machine in
// reach with the line sent there by no link, or its session here
// ended. A machine is in reach with a line sent by no link only where
// the link is the node's own, which holds its claim, so the node
// knows what it sent. A peer's own group is its address spelled
// another way, and is told as its address is.
#[tokio::test(start_paused = true)]
async fn the_sender_is_told_which_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    // Kept before the node starts, with no link to wren: out of reach.
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-old", answers_to("s-old", "OLD001"), false);
    tokio::time::timeout(PATIENCE, async {
        let out_of_reach = || {
            let kept = store.presences();
            (kept.iter()).any(|one| one.session == "s-wren" && one.unreachable_since.is_some())
        };
        while !out_of_reach() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("a machine no link reaches is out of reach once the node starts");
    let _linked = (store.claim("tern"))
        .expect("tern's claim is asked for")
        .expect("held as the node's own link with tern holds it");
    store.start_elsewhere("s-tern", "tern", answers_to("s-tern", "TERN01"));

    let cases = [
        ("ASK001", "@NOBODY", "no session is known by that address"),
        (
            "ASK002",
            "@WREN01",
            "its session's machine, wren, is out of reach",
        ),
        (
            "ASK003",
            "@TERN01",
            "its session's machine, tern, is in reach and no link has sent it there",
        ),
        (
            "ASK004",
            "@OLD001",
            "the session known by that address here has ended",
        ),
        (
            "ASK005",
            "#peer/nobody",
            "no session is known by that address",
        ),
        (
            "ASK006",
            "#Peer.WREN01",
            "its session's machine, wren, is out of reach",
        ),
    ];
    let said = cases.map(|(from, to, why)| (says(&store, from, &[to]), why));
    for (id, why) in said {
        let words = told_once(&store, &id).await;
        assert!(words.contains(why), "{id} is told {why:?}: {words}");
    }
}

/// Keeps on `store` what the worker machine `worker` last said it
/// is, linking each of `links` itself, as its link's end says them.
fn says_it_links(store: &Memory, worker: &str, links: &[&str]) {
    let mut said = placement::tests::machine(worker, "linux", 32, &[]);
    said.links = links.iter().map(|one| (*one).to_owned()).collect();
    store.put_machine(&said).expect("a memory store keeps");
}

/// Waits until `store` reads `session` as out of reach, as a node
/// that starts with no link to its machine leaves it.
async fn out_of_reach(store: &Memory, session: &str) {
    tokio::time::timeout(PATIENCE, async {
        let out_of_reach = || {
            let kept = store.presences();
            (kept.iter()).any(|one| one.session == session && one.unreachable_since.is_some())
        };
        while !out_of_reach() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("a machine no link reaches is out of reach once the node starts");
}

// Council 20261206T064625345-000038 (F21), 6 December 2026: a room
// sends each line its own sessions say to every machine a person
// works at, so that machine keeps a line one room's seat said to a
// session on another room. Where it could not reach that room it
// told the sender, a minute on, that the line reached nobody, though
// the rooms' own link, which its node doesn't run, had carried it,
// and a seat told so says its line again. A line kept as said on a
// worker for a session on a machine that worker says it links went
// there from the worker, in reach of this node or not, so the node
// tells nobody and its log counts it. One for an address known
// nowhere ends here and is told of, as is a line said here for that
// same session.
#[tokio::test(start_paused = true)]
async fn a_workers_line_for_a_session_on_a_machine_it_links_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    out_of_reach(&store, "s-wren").await;
    let _linked = (store.claim("osprey"))
        .expect("osprey's claim is asked for")
        .expect("held as the node's own link with osprey holds it");
    store.start_elsewhere("s-osprey", "osprey", answers_to("s-osprey", "OSPR01"));
    says_it_links(&store, "tern", &["osprey", "wren"]);

    let past = [
        said_on(&store, "tern", "ASK001", &["@WREN01"]),
        said_on(&store, "tern", "ASK004", &["@OSPR01"]),
        said_on(&store, "tern", "ASK005", &["@NOBODY", "@WREN01"]),
    ];
    let ends_here = said_on(&store, "tern", "ASK002", &["@NOBODY"]);
    let said_here = says(&store, "ASK003", &["@WREN01"]);
    let words = told_once(&store, &ends_here).await;
    assert!(
        words.contains("no session is known by that address"),
        "a worker's line for an address known nowhere ends here: {words}"
    );
    let words = told_once(&store, &said_here).await;
    assert!(
        words.contains("its session's machine, wren, is out of reach"),
        "a line said here for a session out of reach is told of: {words}"
    );
    // The log says them at the look after the one that judged them,
    // so nothing is told of them after it.
    let line = logged("lines kept a minute as said on a worker are told of to nobody").await;
    assert!(
        line.starts_with("mycelium: 3 lines ")
            && line.contains("as that worker says it links the machine"),
        "the log says how many it tells nobody of, and why: {line}"
    );
    for id in &past {
        assert!(
            naming(&store, id).is_empty(),
            "tern's own link sends its line on, so skiff's node tells nobody: {:?}",
            naming(&store, id)
        );
    }
}

// Council 20261206T083717390-000040, 6 December 2026: that rule
// went by any presence on another machine, so a worker that links
// no other, as one this node made may, and a room stopped long ago
// whose presence stays, each left a line truly lost with no node to
// tell of it: the room's own node tells nothing of a line bound
// past its store. A worker's line is passed over only by that
// worker's own word that it links the machine, which a node too old
// to say, a worker kept by no record and one that links another
// machine alone never gave, whatever another worker's record says
// (council 20261206T090742801-000041).
#[tokio::test(start_paused = true)]
async fn a_workers_line_for_a_session_on_a_machine_it_links_not_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    out_of_reach(&store, "s-wren").await;
    says_it_links(&store, "tern", &["osprey"]);
    says_it_links(&store, "gull", &[]);
    store.mark_worker("gull", true);
    says_it_links(&store, "osprey", &["wren"]);

    let lost = [
        (
            "links another alone",
            said_on(&store, "tern", "ASK001", &["@WREN01"]),
        ),
        (
            "links none",
            said_on(&store, "gull", "ASK002", &["@WREN01"]),
        ),
        (
            "is kept by no record",
            said_on(&store, "kestrel", "ASK003", &["@WREN01"]),
        ),
    ];
    for (case, id) in lost {
        let words = told_once(&store, &id).await;
        assert!(
            words.contains("its session's machine, wren, is out of reach"),
            "a worker that {case} carried no line there, so its sender is told: {words}"
        );
    }
}

// Council 20261206T090742801-000041, 6 December 2026: the worker's
// word is of the machine and not of the session, and this node's
// presence of a session on a machine it can't reach says only where
// the session was. One that ended there since leaves a line the
// worker's link held back, with no node to tell of it. So the
// worker's word passes a line over only while that presence still
// counts, as a link counts it: ten minutes from when this node last
// reached the machine.
#[tokio::test(start_paused = true)]
async fn a_workers_line_for_a_session_long_out_of_reach_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let long_ago = jiff::Timestamp::now().as_millisecond() - 11 * 60 * 1000;
    (store.mark_unreachable("s-wren", "wren", long_ago, None, i64::MAX))
        .expect("a memory store keeps");
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    out_of_reach(&store, "s-wren").await;
    says_it_links(&store, "tern", &["wren"]);

    let lost = said_on(&store, "tern", "ASK001", &["@WREN01"]);
    let words = told_once(&store, &lost).await;
    assert!(
        words.contains("its session's machine, wren, is out of reach"),
        "a session this node last saw eleven minutes ago may be gone, so its sender is told: \
         {words}"
    );
}

/// Where the node of tern listens, a room no person works at that
/// declares a worker, and the dial that reaches it as one, its link
/// on `store`.
fn room_of_tern(dir: &Path, store: &Memory) -> (PathBuf, PipedToWorker) {
    let socket = socket_in(dir, "tern");
    let declared = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    fs::write(socket.with_file_name("declared.json"), declared.to_string())
        .expect("what tern declares is written");
    fs::write(socket.with_file_name("unattended"), "").expect("no person works there");
    let dial = PipedToWorker(Piped {
        machine: "tern",
        store: store.clone(),
        socket: socket.clone(),
        held: dir.join("held"),
        proven: false,
        asks_back: false,
        shares: None,
    });
    (socket, dial)
}

// KP0L6A's ruling (b4157c41), 6 December 2026: a room's line for a
// session on a room beside it crossed the rooms' own link, and the
// machine a person works at, which keeps every line a room's own
// sessions say, judged it by its own presences. A session it never
// saw, as one begun while it could not reach that room or one of a
// room past those it is told of, read there as an address known
// nowhere, and the sender was told its line reached nobody. The
// room's end names, with the line, the machines it links itself
// that a session answering it lives on, and the node that kept the
// line tells nobody; a line for an address the room knows nowhere
// either is still told of.
#[tokio::test(start_paused = true)]
async fn a_workers_line_whose_path_it_names_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_store = Memory::default();
    let (far_socket, dial) = room_of_tern(dir.path(), &far_store);
    let _far = alone(&far_store, "tern", &far_socket);
    let store = Memory::default();
    let _node = node(
        &store,
        "skiff",
        vec![dial],
        None,
        &socket_in(dir.path(), "skiff"),
    );
    started(dir.path(), &["tern", "skiff"]).await;
    far_store.start_here("s-tern", answers_to("s-tern", "TERN01"), true);
    tokio::time::timeout(PATIENCE, async {
        while !store.presences().iter().any(|one| one.session == "s-tern") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("skiff hears of tern's session");
    // Tern alone holds a session of wren's, by a link with wren that
    // its node doesn't run: skiff never saw it.
    let _linked = (far_store.claim("wren"))
        .expect("wren's claim is asked for")
        .expect("held as a link with wren holds it");
    far_store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));

    let named = says(&far_store, "TERN01", &["@WREN01"]);
    // KP0L6A's go on that change (6d7040e4), row (a): one line for
    // both, which went on by the path named for the one.
    let both = says(&far_store, "TERN01", &["@WREN01", "@NOBODY"]);
    let ends_here = says(&far_store, "TERN01", &["@NOBODY"]);
    tokio::time::timeout(A_WHILE, async {
        while naming(&store, &ends_here).is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the sender of a line that ends here is told of it");
    let told = naming(&store, &ends_here);
    let words = told[0]["text"].as_str().expect("it says words");
    assert!(
        words.contains("@NOBODY: no session is known by that address"),
        "a room's line for an address it knows nowhere ends here: {words}"
    );
    assert!(
        store.message(&named).is_some(),
        "skiff keeps each line a room's own session says"
    );
    assert!(
        !store.presences().iter().any(|one| one.session == "s-wren"),
        "skiff never saw wren's session"
    );
    assert!(
        naming(&store, &named).is_empty() && naming(&far_store, &named).is_empty(),
        "tern names the line's path, so neither node tells its sender of it: {words}"
    );
    assert!(
        store.message(&both).is_some()
            && naming(&store, &both).is_empty()
            && naming(&far_store, &both).is_empty(),
        "a far end a line was sent to stands for the whole of it, so a line for two \
         addresses, one down a path named and one known nowhere, is told of for neither: {:?}",
        naming(&store, &both)
    );
    let line = logged("of its lines went on to wren").await;
    assert!(
        line.starts_with("skiff takes tern's word that 2 of its lines "),
        "the log says whose word it took, of how many lines and for which machines: {line}"
    );
}

// A burst to a dead address is one finding a minute for its sender,
// and each line of it is named. A session that asked two seats that
// had moved was told of the first; the second was only counted, and
// the count said only if a later line of its also reached nobody, so
// a sender that had seen the node speak up took its silence for a
// line delivered. Lines judged at one look are told together, and
// those judged within the minute after are held and told together
// once the minute is up, whether or not their sender says more: the
// first eight by name, the rest as a count.
#[tokio::test(start_paused = true)]
async fn a_sender_is_told_once_a_minute_of_every_line_that_reached_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;

    let first = says(&store, "OWN001", &["@NOBODY"]);
    let beside = says(&store, "OWN001", &["@NOONE1"]);
    let others = says(&store, "OWN002", &["@NOBODY"]);
    // Judged ten seconds after the first is told of: ten lines, where
    // one finding names eight.
    tokio::time::sleep(Duration::from_secs(10)).await;
    let burst: Vec<String> = (0..10)
        .map(|_| says(&store, "OWN001", &["@NOBODY"]))
        .collect();

    let words = told_once(&store, &first).await;
    assert!(
        words.contains(&beside) && words.contains("@NOONE1: no session is known by that address"),
        "lines judged at one look are told together: {words}"
    );
    assert_eq!(naming(&store, &beside).len(), 1, "in the one finding");
    told_once(&store, &others).await;

    // The look is exact by the paused clock, so the minute is held to
    // within five seconds either side.
    tokio::time::sleep(Duration::from_secs(55)).await;
    for id in &burst {
        assert!(
            naming(&store, id).is_empty(),
            "a line judged within the minute is held: {id}"
        );
    }
    tokio::time::sleep(Duration::from_secs(10)).await;
    let held = told(&store, &burst[0]);
    assert_eq!(
        held.len(),
        1,
        "what was held is told once the minute is up, though its sender said no more: {held:?}"
    );
    let words = held[0]["text"].as_str().expect("it says words");
    for id in &burst[..8] {
        assert!(words.contains(id), "{id} is named: {words}");
    }
    for id in &burst[8..] {
        assert!(!words.contains(id), "{id} is counted: {words}");
    }
    // Our round on #988 (F34): what a finding says of the lines after
    // its first is said of each whatever its own reason, and so says
    // only that they wait as the first does.
    assert!(
        words.contains("These lines of yours wait as it does, each for the reason beside it: "),
        "the lines named after the first wait as it does: {words}"
    );
    assert!(
        words.contains("2 more of your lines wait as it does since you were last told"),
        "it says how many it doesn't name, and no more of them: {words}"
    );

    tokio::time::sleep(Duration::from_secs(180)).await;
    for id in &burst[..8] {
        assert_eq!(naming(&store, id).len(), 1, "each is told of once: {id}");
    }
}

// The watch holds so many lines at once, and so many senders' last
// tellings, and a line past either was passed over without a word:
// the log couldn't tell a line that reached someone from one the
// node never looked at.
#[tokio::test(start_paused = true)]
async fn a_line_passed_over_at_the_most_watched_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;

    // Three past the 1,024 lines watched at once.
    for _ in 0..1027 {
        says(&store, "OWN001", &["@NOBODY"]);
    }
    let line = logged("were watched").await;
    assert!(
        line.contains("3 lines kept while 1024 were watched are told of to nobody"),
        "it says how many it never looked at: {line}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_telling_dropped_at_the_most_senders_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;

    // Three past the 256 senders whose last telling is kept.
    let said: Vec<String> = (0..259)
        .map(|sender| says(&store, &format!("ASK{sender:03}"), &["@NOBODY"]))
        .collect();
    let line = logged("senders were told").await;
    assert!(
        line.contains(
            "3 lines that reached nobody are told of to nobody, as 256 senders were told"
        ),
        "it says how many tellings it dropped: {line}"
    );
    let told_of = said.iter().filter(|id| !told(&store, id).is_empty());
    assert_eq!(told_of.count(), 256, "and the rest are told");
}

// A line a link sent on reached its far end, and one that came from a
// far end is held there: neither is told, though no session here
// answers to whom it names. A line seats on one machine say to each
// other comes up from it where that machine's node knows no session
// by the address, and telling its sender it was held back would be
// false every time; nor is it less held there where that machine
// reads out of reach by the look, as it does once the link has
// dropped (F52 of the round's second reading). The line said last is
// sent on too, as one for a peer known nowhere is, so the node it
// ends at tells its sender.
#[tokio::test(start_paused = true)]
async fn a_line_a_far_end_has_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_socket = socket_in(dir.path(), "kestrel");
    let far_store = Memory::default();
    let _far = alone(&far_store, "kestrel", &far_socket);
    let dial = Piped {
        machine: "kestrel",
        store: far_store.clone(),
        socket: far_socket,
        held: dir.path().join("held"),
        proven: false,
        asks_back: false,
        shares: None,
    };
    let store = Memory::default();
    let socket = socket_in(dir.path(), "skiff");
    let _node = node(&store, "skiff", vec![dial], None, &socket);
    started(dir.path(), &["kestrel", "skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    far_store.start_here("s-kes", answers_to("s-kes", "KES001"), true);
    tokio::time::timeout(PATIENCE, async {
        while !store.presences().iter().any(|one| one.session == "s-kes") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("skiff hears of kestrel's session");
    // Skiff alone holds a session of kestrel's by this address, as one
    // kestrel's node let go of and skiff has yet to hear went.
    store.start_elsewhere("s-gone", "kestrel", answers_to("s-gone", "KES002"));
    // And one by this address that reads out of reach, as each of
    // kestrel's does once a link with it has dropped.
    store.start_elsewhere("s-left", "kestrel", answers_to("s-left", "KES003"));
    let left = jiff::Timestamp::now().as_millisecond();
    store
        .mark_unreachable("s-left", "kestrel", left, Some(left), i64::MAX)
        .expect("it is marked out of reach");

    let sent_on = says(&store, "OWN001", &["@KES001"]);
    let came_up = says(&far_store, "KES001", &["@KES002"]);
    let held_there = says(&far_store, "KES001", &["@KES003"]);
    tokio::time::timeout(PATIENCE, async {
        let crossed = || {
            far_store.message(&sent_on).is_some()
                && store.message(&came_up).is_some()
                && store.message(&held_there).is_some()
        };
        while !crossed() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("each line crosses the link");
    tokio::time::sleep(Duration::from_secs(10)).await;
    let last = says(&store, "OWN001", &["@NOBODY"]);
    let words = told_once(&store, &last).await;
    assert_eq!(
        told(&store, &last)[0]["from"],
        "mycelium@kestrel",
        "the node a line ends at tells of it: {words}"
    );
    for id in [sent_on, came_up, held_there] {
        assert!(
            told(&store, &id).is_empty() && told(&far_store, &id).is_empty(),
            "a line a far end has is told by neither node: {id}: {:?}",
            told(&store, &id)
        );
    }
}

// Our round on #946 (F29): a link another machine dialled runs in a
// process of its own, on a store it opened itself, so what it sent
// never reached its machine's node, which told the sender of every
// line that link delivered that no link had sent it. A node judges a
// line by the links it runs itself: where a link apart from it reaches
// the machine a line is for, or any machine while a line names an
// address known nowhere, it can't know, and tells nobody. The node at
// the link's other end, whose link is its own, tells of the line that
// ends there.
#[tokio::test(start_paused = true)]
async fn a_line_a_link_apart_from_the_node_may_have_carried_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_socket = socket_in(dir.path(), "kestrel");
    let far_store = Memory::default();
    let _far = alone(&far_store, "kestrel", &far_socket);
    // Kestrel's end of the link holds a store of its own, opened apart
    // from its node's, as the end of a link skiff dialled does.
    let dial = Piped {
        machine: "kestrel",
        store: far_store.apart(),
        socket: far_socket,
        held: dir.path().join("held"),
        proven: false,
        asks_back: false,
        shares: None,
    };
    let store = Memory::default();
    let socket = socket_in(dir.path(), "skiff");
    let _node = node(&store, "skiff", vec![dial], None, &socket);
    started(dir.path(), &["kestrel", "skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    far_store.start_here("s-kes", answers_to("s-kes", "KES001"), true);
    tokio::time::timeout(PATIENCE, async {
        let each_knows = || {
            let knows = |store: &Memory, session: &str| {
                (store.presences().iter()).any(|one| one.session == session)
            };
            knows(&store, "s-kes") && knows(&far_store, "s-own")
        };
        while !each_knows() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("each node hears of the other's session");

    let delivered = says(&far_store, "KES001", &["@OWN001"]);
    tokio::time::timeout(PATIENCE, async {
        while store.message(&delivered).is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the link apart from kestrel's node delivers the line");
    tokio::time::sleep(Duration::from_secs(10)).await;
    let dead = says(&far_store, "KES001", &["@NOBODY"]);
    let words = told_once(&far_store, &dead).await;
    assert_eq!(
        told(&far_store, &dead)[0]["from"],
        "mycelium@skiff",
        "the node whose own link carried the line tells of it: {words}"
    );
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(
        told(&far_store, &dead).len(),
        1,
        "and the node that can't know what its link sent tells nothing"
    );
    assert!(
        told(&far_store, &delivered).is_empty() && told(&store, &delivered).is_empty(),
        "a line the link apart delivered is told by neither node"
    );
}

// The second reading of our round on #946 (F48): a link that ends
// marks its far machine's sessions out of reach, so once a link apart
// from the node had dropped, nothing the node read said one had ever
// stood, and it told the sender of a line that link had delivered
// that its session's machine was out of reach, and of one it had sent
// on that no session was known. A link apart from its node marks that
// it stands, where the node reads it, and a node tells nobody of a
// line bound past its store that such a link may have carried: one
// sent while it stood, or a little before it last did. One that ends
// in its own store it tells of still, so its silence is of those
// lines alone.
#[tokio::test(start_paused = true)]
async fn a_line_a_link_apart_carried_is_never_told_though_that_link_has_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_socket = socket_in(dir.path(), "kestrel");
    let far_store = Memory::default();
    let _far = alone(&far_store, "kestrel", &far_socket);
    // Kestrel's end is the end of a link skiff dialled in every way:
    // it asks back for its node, as the one holding skiff's claim
    // there, and holds a store opened apart.
    holds_claim(&far_socket, "skiff");
    let dial = Piped {
        machine: "kestrel",
        store: far_store.apart(),
        socket: far_socket,
        held: dir.path().join("held"),
        proven: false,
        asks_back: true,
        shares: None,
    };
    let store = Memory::default();
    let socket = socket_in(dir.path(), "skiff");
    let (stop, dialling) = node(&store, "skiff", vec![dial], None, &socket);
    started(dir.path(), &["kestrel", "skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    far_store.start_here("s-kes", answers_to("s-kes", "KES001"), true);
    let knows = |store: &Memory, session: &str| {
        (store.presences().into_iter()).find(|one| one.session == session)
    };
    tokio::time::timeout(PATIENCE, async {
        while knows(&store, "s-kes").is_none() || knows(&far_store, "s-own").is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("each node hears of the other's session");

    far_store.start_here("s-old", answers_to("s-old", "OLD001"), false);
    let delivered = says(&far_store, "KES001", &["@OWN001"]);
    let sent_on = says(&far_store, "KES001", &["@NOBODY"]);
    // From another sender, so that what its sender is told is paced
    // apart from the two above.
    let ended_here = says(&far_store, "KES002", &["@OLD001"]);
    tokio::time::timeout(PATIENCE, async {
        while store.message(&delivered).is_none() || store.message(&sent_on).is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the link apart from kestrel's node carries each line");
    tokio::time::sleep(Duration::from_secs(20)).await;
    drop(stop);
    let ended = tokio::time::timeout(PATIENCE, dialling).await;
    assert!(ended.is_ok(), "skiff's node ends, and its link with it");
    tokio::time::timeout(PATIENCE, async {
        let out_of_reach =
            || knows(&far_store, "s-own").is_some_and(|one| one.unreachable_since.is_some());
        while !out_of_reach() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("kestrel's end of the link marks skiff's session out of reach");

    tokio::time::sleep(A_WHILE).await;
    let words = told_once(&far_store, &ended_here).await;
    assert!(
        words.contains("the session known by that address here has ended"),
        "kestrel's node tells of a line that ends in its own store: {words}"
    );
    assert_eq!(told(&far_store, &ended_here)[0]["from"], "mycelium@kestrel");
    for id in [delivered, sent_on] {
        assert!(
            told(&far_store, &id).is_empty(),
            "a line the link apart carried is never told: {:?}",
            told(&far_store, &id)
        );
    }
}

// The second reading of our round on #946 (F56): a reading of the
// presences that came up short says nothing of the sessions it leaves
// out, each of which may stand as it did, yet the node judged by it
// as by any other, and told the sender of a line a living session
// here had that no session was known by its address. A line due while
// the presences read short is passed over, and one due once they read
// whole again is told as any is.
#[tokio::test(start_paused = true)]
async fn a_line_due_while_the_presences_read_short_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    store.start_here("s-near", answers_to("s-near", "NEAR01"), true);

    store.refuse_presences(&["s-near"]);
    let id = says(&store, "OWN001", &["@NEAR01"]);
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&store, &id).is_empty(),
        "the session it names may stand, unread: {:?}",
        told(&store, &id)
    );

    store.refuse_presences(&[]);
    let dead = says(&store, "OWN001", &["@NOBODY"]);
    told_once(&store, &dead).await;
    assert!(
        told(&store, &id).is_empty(),
        "and the line passed over stays untold: {:?}",
        told(&store, &id)
    );

    // Our round on #988 (F33): a line whose first looks read short
    // was noted by the first that read whole, half a minute on, as
    // one no session stood for, though one had as it came and ended
    // meanwhile, and its sender was told it reached nobody. Whether
    // one stood for such a line the node can't say, so it tells
    // nobody.
    store.start_here("s-brief", answers_to("s-brief", "BRIEF1"), true);
    store.refuse_presences(&["s-own"]);
    let unseen = says(&store, "OWN003", &["@BRIEF1"]);
    tokio::time::sleep(Duration::from_secs(30)).await;
    store.start_here("s-brief", answers_to("s-brief", "BRIEF1"), false);
    store.refuse_presences(&[]);
    let last = says(&store, "OWN004", &["@NOBODY"]);
    told_once(&store, &last).await;
    assert!(
        told(&store, &unseen).is_empty(),
        "a session may have stood for it unseen, and read it: {:?}",
        told(&store, &unseen)
    );
}

// A session here that was given a line and ended inside the minute
// had its sender told the line reached nobody, which the node can't
// know: the session stood when the line was kept and may have read
// it. One that had ended before the line came is told as it was.
#[tokio::test(start_paused = true)]
async fn a_line_for_a_session_here_that_ended_since_is_told_as_one_it_may_have_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    store.start_here("s-near", answers_to("s-near", "NEAR01"), true);
    store.start_here("s-old", answers_to("s-old", "OLD001"), false);

    let heard = says(&store, "OWN001", &["@NEAR01"]);
    let both = says(&store, "OWN002", &["@NEAR01", "@NOBODY"]);
    let unheard = says(&store, "OWN003", &["@OLD001"]);
    // The node's look, each five seconds, has seen the line by now,
    // and the paused clock stands still while it reads.
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(
        told(&store, &heard).is_empty() && told(&store, &both).is_empty(),
        "nothing is told of a line a session here stands for"
    );
    store.start_here("s-near", answers_to("s-near", "NEAR01"), false);

    let words = told_once(&store, &heard).await;
    assert!(
        words.contains(
            "@NEAR01: the session known by that address here has ended since, and may have read it"
        ),
        "it says the session stood and may have read it: {words}"
    );
    assert!(
        !words.contains("reached nobody"),
        "and never that the line reached nobody: {words}"
    );
    let words = told_once(&store, &both).await;
    assert!(
        words.contains("has ended since, and may have read it")
            && words.contains("@NOBODY: no session is known by that address")
            && !words.contains("reached nobody"),
        "a line one of whose seats may have read it isn't said to have reached nobody: {words}"
    );
    let words = told_once(&store, &unheard).await;
    assert!(
        words.contains("reached nobody")
            && words.contains("@OLD001: the session known by that address here has ended.")
            && !words.contains("since, and may"),
        "one ended before the line came is told as before: {words}"
    );

    // Our round on #988 (F32, F33). A session that came to stand
    // after the node first looked at a line, and ended inside the
    // minute, may have read it as well: who stood was noted once.
    // And one that stood, and has ended here while a session by its
    // address is known on a machine in reach, was told of as ended
    // with none left to answer, whatever link reaches that machine:
    // the node can say neither that the line reached nobody nor that
    // none is left, and where the link is none of its own it can't
    // know what was sent. It tells nobody of either.
    let _linked = (store.claim("tern"))
        .expect("tern's claim is asked for")
        .expect("held as the node's own link with tern holds it");
    store.start_here("s-move", answers_to("s-move", "MOVE01"), true);
    store.start_here("s-roam", answers_to("s-roam", "ROAM01"), true);
    let came = says(&store, "OWN004", &["@CAME01"]);
    let moved = says(&store, "OWN005", &["@MOVE01"]);
    let roamed = says(&store, "OWN006", &["@ROAM01"]);
    tokio::time::sleep(Duration::from_secs(10)).await;
    store.start_here("s-came", answers_to("s-came", "CAME01"), true);
    store.start_here("s-move", answers_to("s-move", "MOVE01"), false);
    store.start_here("s-roam", answers_to("s-roam", "ROAM01"), false);
    store.start_elsewhere("s-moved", "tern", answers_to("s-moved", "MOVE01"));
    store.start_elsewhere("s-roamed", "wren", answers_to("s-roamed", "ROAM01"));
    tokio::time::sleep(Duration::from_secs(10)).await;
    store.start_here("s-came", answers_to("s-came", "CAME01"), false);
    let last = says(&store, "OWN007", &["@OLD001"]);

    let words = told_once(&store, &came).await;
    assert!(
        words.contains("@CAME01: the session known by that address here has ended since")
            && !words.contains("reached nobody"),
        "one that stood at any look since the line came may have read it: {words}"
    );
    told_once(&store, &last).await;
    assert!(
        told(&store, &moved).is_empty(),
        "one whose session is on a machine the node's own link reaches: {:?}",
        told(&store, &moved)
    );
    assert!(
        told(&store, &roamed).is_empty(),
        "one whose session is on a machine a link apart reaches: {:?}",
        told(&store, &roamed)
    );
}

// A link counts a session's own id as a name it answers to, and the
// telling read only the addresses its presence lists: a line to a
// living session by its id was told as one for an address nobody
// is known by.
#[tokio::test(start_paused = true)]
async fn a_line_to_a_session_by_its_own_id_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-near", answers_to("s-near", "NEAR01"), true);

    let by_id = says(&store, "OWN001", &["@S-Near"]);
    tokio::time::sleep(Duration::from_secs(5)).await;
    let last = says(&store, "OWN002", &["@NOBODY"]);
    told_once(&store, &last).await;
    assert!(
        told(&store, &by_id).is_empty(),
        "a session answers to its own id: {:?}",
        told(&store, &by_id)
    );
}

// A session here whose own word says it ended, as a pi that goes on
// to another session says of the one it left, stands for a line no
// longer though its writer runs on, as a link reads one: a line for
// an address it alone answers to reached nobody, and its sender is
// told so, where it was told nothing for as long as that pi ran (our
// council on the ended word's third head, 000117: F49).
#[tokio::test(start_paused = true)]
async fn a_line_for_a_session_here_whose_own_word_says_it_ended_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    let mut left = answers_to("s-left", "LEFT01");
    left["ended"] = json!(jiff::Timestamp::now().as_millisecond());
    store.start_here("s-left", left, true);

    let line = says(&store, "OWN001", &["@LEFT01"]);
    let words = told_once(&store, &line).await;
    assert!(
        words.contains("the session known by that address here has ended"),
        "one whose word says it ended answers to its address no longer: {words}"
    );
}

// A sender's name may hold `_`, as a group's token may, and its id
// carries its name: the id's own check refused the `_`, so such a
// sender was never told.
#[tokio::test(start_paused = true)]
async fn a_sender_whose_name_holds_an_underscore_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;

    let id = says(&store, "own_1", &["@NOBODY"]);
    let words = told_once(&store, &id).await;
    assert!(
        words.contains(&id) && words.contains("no session is known by that address"),
        "it is told as any sender is: {words}"
    );
}

// What a telling quotes of another's words is bounded, but for a
// machine's name, which went into the finding and the node's log as
// its presence file wrote it, whatever it held.
#[tokio::test(start_paused = true)]
async fn a_machine_whose_name_is_no_plain_one_is_not_quoted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    // Kept before the node starts, with no link to it: out of reach.
    let odd = "wren\nmycelium: told all";
    store.start_elsewhere("s-odd", odd, answers_to("s-odd", "ODD001"));
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    tokio::time::timeout(PATIENCE, async {
        let out_of_reach = || {
            let kept = store.presences();
            (kept.iter())
                .filter(|one| one.elsewhere.is_some())
                .all(|one| one.unreachable_since.is_some())
        };
        while !out_of_reach() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("a machine no link reaches is out of reach once the node starts");

    let plain = says(&store, "OWN001", &["@WREN01"]);
    let quoted = says(&store, "OWN002", &["@ODD001"]);
    let words = told_once(&store, &plain).await;
    assert!(
        words.contains("@WREN01: its session's machine, wren, is out of reach"),
        "a plain name is quoted: {words}"
    );
    let words = told_once(&store, &quoted).await;
    assert!(
        words.contains("@ODD001: its session's machine is out of reach")
            && !words.contains("told all"),
        "one that is no plain name is left out: {words}"
    );
}

// A line is watched where its id says it was sent within five
// minutes of now. One stamped longer ago came with a link's catch-up.
// One stamped further ahead was watched all the same, though a link
// notes the far ends of none stamped far from now, so the node could
// be asked where a line went that nothing had noted.
#[tokio::test(start_paused = true)]
async fn a_line_stamped_over_five_minutes_from_now_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;
    let minute = 60 * 1000;

    // Each from a sender of its own, so each is told of apart.
    let back = says_stamped(&store, "OWN001", &["@NOBODY"], -6 * minute);
    let ahead = says_stamped(&store, "OWN002", &["@NOBODY"], 6 * minute);
    let near = [
        says_stamped(&store, "OWN003", &["@NOBODY"], -4 * minute),
        says_stamped(&store, "OWN004", &["@NOBODY"], 4 * minute),
    ];
    for id in &near {
        told_once(&store, id).await;
    }
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(
        told(&store, &back).is_empty(),
        "one stamped six minutes back came with a catch-up: {:?}",
        told(&store, &back)
    );
    assert!(
        told(&store, &ahead).is_empty(),
        "one stamped six minutes ahead is none a link notes: {:?}",
        told(&store, &ahead)
    );
}

// A line held for its sender's minute was told by the reasons of the
// look that judged it, a minute old by then: one a session had come
// to answer meanwhile was still told as having none. A held line is
// judged again as it is told, and only one that still reaches nobody
// is named.
#[tokio::test(start_paused = true)]
async fn a_line_held_for_its_senders_minute_is_judged_again_as_it_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _node = skiff(dir.path(), &store);
    started(dir.path(), &["skiff"]).await;

    let first = says(&store, "OWN001", &["@NOBODY"]);
    tokio::time::sleep(Duration::from_secs(10)).await;
    let answered = says(&store, "OWN001", &["@LATE01"]);
    let dead = says(&store, "OWN001", &["@NOONE1"]);
    told_once(&store, &first).await;
    // Both are judged ten seconds on, and held; then a session comes
    // to answer one of them, and reads what was sent within the hour.
    tokio::time::sleep(Duration::from_secs(20)).await;
    store.start_here("s-late", answers_to("s-late", "LATE01"), true);

    let words = told_once(&store, &dead).await;
    assert!(
        words.contains("@NOONE1: no session is known by that address"),
        "the line that still reaches nobody is told of: {words}"
    );
    assert!(
        naming(&store, &answered).is_empty(),
        "and the one a session came to answer is not: {:?}",
        naming(&store, &answered)
    );
}

/// Stands this process, in the stand-in for `/proc` beside `socket`,
/// as the one that holds the claim on `machine` the node there keeps
/// under its state folder, as the end of a link with that machine
/// holds it while it runs: the claim's file open and locked whole,
/// by a process sshd started that nothing marks a session's.
/// Answers with what says it is open there, for a test to take away.
fn holds_claim(socket: &Path, machine: &str) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let claims = socket.with_file_name("state").join("claims");
    fs::create_dir_all(&claims).expect("the claims' folder is made");
    let claim = claims.join(format!("{machine}.lock"));
    fs::write(&claim, "").expect("the claim's file is made");
    let pid = std::process::id();
    let process = socket.with_file_name("proc").join(pid.to_string());
    for folder in ["fd", "fdinfo"] {
        fs::create_dir_all(process.join(folder)).expect("its folder is made");
    }
    let before = "S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0";
    fs::write(
        process.join("stat"),
        format!("{pid} (mycelium) {before} 4242 0 0\n"),
    )
    .expect("its stat is written");
    fs::write(
        process.join("status"),
        "Name:\tmycelium\nState:\tS (sleeping)\nPPid:\t1\n",
    )
    .expect("its status is written");
    fs::write(process.join("cgroup"), "0::/system.slice/sshd.service\n")
        .expect("its group is written");
    let numbered = fs::metadata(&claim).expect("the claim is read").ino();
    let open = process.join("fd").join("7");
    // Left as it is where the test stood it before.
    let _ = std::os::unix::fs::symlink(&claim, &open);
    fs::write(
        process.join("fdinfo").join("7"),
        format!(
            "pos:\t0\nflags:\t0100001\nmnt_id:\t29\nino:\t{numbered}\n\
             lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:{numbered} 0 EOF\n"
        ),
    )
    .expect("its lock is written");
    open
}

/// Says to the node at `socket`, as the end of a link with `machine`
/// that runs apart from it, how each of `lines` fared there, and
/// answers what the node said, as it wrote it.
async fn fared(socket: &Path, machine: &str, lines: &[(&str, &str)]) -> Value {
    let lines: Vec<Value> = lines.iter().map(|(id, how)| json!([id, how])).collect();
    asked(
        socket,
        json!({"Fared": {"machine": machine, "lines": lines}}),
    )
    .await
}

/// Says to the node at `socket`, as [`fared`] does, that the end of
/// the link with `machine` held the line `id` back, in a word it
/// made at `made`, by the wall clock in milliseconds.
async fn held_as_of(socket: &Path, machine: &str, id: &str, made: i64) -> Value {
    let word = json!({"machine": machine, "lines": [[id, "held"]], "made": made});
    asked(socket, json!({ "Fared": word })).await
}

/// What the node at `socket` answers `ask`, as it wrote it.
async fn asked(socket: &Path, ask: Value) -> Value {
    let socket = socket.to_owned();
    let asked = tokio::task::spawn_blocking(move || {
        use std::io::{BufRead, Write};
        let mut stream =
            std::os::unix::net::UnixStream::connect(socket).expect("the node's socket opens");
        writeln!(stream, "{ask}").expect("the ask is written");
        let mut answer = String::new();
        io::BufReader::new(stream)
            .read_line(&mut answer)
            .expect("the node answers");
        serde_json::from_str(&answer).expect("an answer")
    });
    tokio::time::timeout(PATIENCE, asked)
        .await
        .expect("the node answers in time")
        .expect("the ask is made")
}

/// A node of skiff on `store`, alone, with a session of its own that
/// says lines and one of tern's, in reach by a link the node doesn't
/// run, as the end of one tern dialled writes it; the node's socket.
async fn skiff_beside_tern(
    dir: &Path,
    store: &Memory,
) -> (
    PathBuf,
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
) {
    let socket = socket_in(dir, "skiff");
    let (stop, node) = alone(store, "skiff", &socket);
    started(dir, &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    store.start_elsewhere("s-tern", "tern", answers_to("s-tern", "TERN01"));
    (socket, stop, node)
}

// KP0L6A's ruling (c5937279, 5ec1b36f), 6 December 2026: on a machine
// another dialled, its end of that link runs apart from its node,
// which told nobody of any line bound past its store, so a room's
// session never heard that its line was held back. That end says to
// its node how each line fared there: sent, there already, or held
// back. The node takes the link as its own for a line on that end's
// word of that line alone, so one it held back is told of as any
// line no link of its own sent is, one it sent is told of to nobody,
// and one it said nothing of stays as it was.
#[tokio::test(start_paused = true)]
async fn a_line_an_end_apart_says_it_held_back_is_told_of_by_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");

    let held = says(&store, "OWN001", &["@TERN01"]);
    let sent = says(&store, "OWN001", &["@TERN01"]);
    let there = says(&store, "OWN001", &["@TERN01"]);
    let unsaid = says(&store, "OWN001", &["@TERN01"]);
    let nowhere = says(&store, "OWN002", &["@NOBODY"]);
    let words = [
        (held.as_str(), "held"),
        (sent.as_str(), "sent"),
        (there.as_str(), "there"),
        (nowhere.as_str(), "held"),
    ];
    assert_eq!(
        fared(&socket, "tern", &words).await,
        json!({"Ok": "Noted"}),
        "the node takes the word of the process that holds tern's claim"
    );
    let tern = |sent: bool| Some(vec![("tern".to_owned(), sent)]);
    assert_eq!(
        (store.far_has(&sent), store.far_has(&there)),
        (tern(true), tern(false)),
        "one sent or there already is noted as a link of the node's own notes it"
    );
    assert_eq!(
        store.far_has(&held),
        Some(Vec::new()),
        "and one held back as at no far end"
    );
    let told_of = told_once(&store, &held).await;
    assert!(
        told_of.contains("tern, is in reach and no link has sent it there"),
        "a line the end held back is told of as one no link sent: {told_of}"
    );
    let told_of = told_once(&store, &nowhere).await;
    assert!(
        told_of.contains("no session is known by that address"),
        "and one for an address known nowhere, which that link didn't send on: {told_of}"
    );
    tokio::time::sleep(A_WHILE).await;
    for (id, why) in [
        (&sent, "one the end sent"),
        (&there, "one its far end held already"),
        (&unsaid, "one the end said nothing of"),
    ] {
        assert!(
            told(&store, id).is_empty() && naming(&store, id).is_empty(),
            "{why} is told of to nobody: {:?}",
            naming(&store, id)
        );
    }
}

// The same ruling's first bar: who says a link's word is proved by
// the process at the socket's other end holding that machine's
// claim, never by a word in what it says, so a session here can't
// say a line was sent that wasn't. A word from any other process is
// refused, the log says so once an hour at most, and its lines are
// judged as they were.
#[tokio::test(start_paused = true)]
async fn a_links_word_from_a_process_that_holds_no_claim_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;

    let unproven = says(&store, "OWN001", &["@NOBODY"]);
    let anothers = says(&store, "OWN002", &["@NOBODY"]);
    let refused = |answer: &Value| {
        (answer["Err"].as_str()).is_some_and(|why| why.contains("holds no claim on"))
    };
    for _ in 0..2 {
        let answer = fared(&socket, "tern", &[(&unproven, "held")]).await;
        assert!(refused(&answer), "with no claim held: {answer}");
    }
    // Tern's claim proves nothing of wren's lines, though wren's
    // claim is there to be held.
    let open = holds_claim(&socket, "tern");
    let claims = socket.with_file_name("state").join("claims");
    fs::write(claims.join("wren.lock"), "").expect("wren's claim is made");
    let answer = fared(&socket, "wren", &[(&anothers, "held")]).await;
    assert!(refused(&answer), "with another machine's claim: {answer}");
    // Nor does tern's claim opened and not locked, as any process
    // of the account may open it while a link holds it.
    let info = open.parent().and_then(Path::parent).expect("its folder");
    fs::write(info.join("fdinfo").join("7"), "pos:\t0\nflags:\t0100001\n")
        .expect("its lock is let go");
    let answer = fared(&socket, "tern", &[(&unproven, "held")]).await;
    assert!(
        refused(&answer),
        "with the claim open and unlocked: {answer}"
    );
    let said: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("holds no claim on"))
        .collect();
    assert_eq!(said.len(), 1, "the log says so once: {said:?}");

    tokio::time::sleep(A_WHILE).await;
    for id in [&unproven, &anothers] {
        assert!(
            naming(&store, id).is_empty(),
            "a line a refused word named is judged as it was: {:?}",
            naming(&store, id)
        );
    }
}

// The same ruling's fourth bar: an end that sends a line and dies
// before it says so leaves its node holding its last word of that
// line, that it was held back. So a word counts only while the
// process that said it still holds the claim, and by its start as
// it was read when it said so, since another may take its id; and
// what an end said nothing of is told of to nobody while that end
// said anything within two minutes of the line.
#[tokio::test(start_paused = true)]
async fn a_links_word_counts_only_while_its_end_holds_the_claim() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    let open = holds_claim(&socket, "tern");

    let dropped = says(&store, "OWN001", &["@NOBODY"]);
    let answer = fared(&socket, "tern", &[(&dropped, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the word is taken");
    fs::remove_file(&open).expect("the end lets its claim go");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        naming(&store, &dropped).is_empty(),
        "a line whose end holds the claim no longer is told of to nobody: {:?}",
        naming(&store, &dropped)
    );

    holds_claim(&socket, "tern");
    let retaken = says(&store, "OWN001", &["@NOBODY"]);
    let answer = fared(&socket, "tern", &[(&retaken, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the word is taken");
    let stat = open.parent().and_then(Path::parent).expect("its folder");
    let said = fs::read_to_string(stat.join("stat")).expect("its stat");
    fs::write(stat.join("stat"), said.replace(" 4242 ", " 4243 ")).expect("another starts");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        naming(&store, &retaken).is_empty(),
        "nor one whose end's id another process has taken since: {:?}",
        naming(&store, &retaken)
    );

    // The process that holds the claim now speaks for the link, and
    // what the one before it said is no word of its own: that end
    // may have sent the line as it went.
    let before = says(&store, "OWN001", &["@NOBODY"]);
    let answer = fared(&socket, "tern", &[(&before, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the word is taken");
    let said = fs::read_to_string(stat.join("stat")).expect("its stat");
    fs::write(stat.join("stat"), said.replace(" 4243 ", " 4244 ")).expect("another starts");
    let answer = fared(&socket, "tern", &[]).await;
    assert_eq!(
        answer,
        json!({"Ok": "Noted"}),
        "the next end's word is taken"
    );
    tokio::time::sleep(A_WHILE).await;
    assert!(
        naming(&store, &before).is_empty(),
        "nor one the end before this one said it held back: {:?}",
        naming(&store, &before)
    );
}

// The same ruling: nothing is read from what an end didn't say. A
// link that drops leaves its far machine's sessions out of reach,
// or none known at all, so the presences alone don't say such a
// link stands, and a line it said nothing of may have left over it.
// While that end says anything, as it does each minute, a line it
// named in no word is told of to nobody; the one it said it held
// back is told of.
#[tokio::test(start_paused = true)]
async fn a_line_an_end_apart_said_nothing_of_is_told_of_to_nobody_while_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let socket = socket_in(dir.path(), "skiff");
    let _node = alone(&store, "skiff", &socket);
    started(dir.path(), &["skiff"]).await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    holds_claim(&socket, "tern");

    let unsaid = says(&store, "OWN001", &["@NOBODY"]);
    let held = says(&store, "OWN002", &["@NOBODY"]);
    let answer = fared(&socket, "tern", &[(&held, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the word is taken");
    let told_of = told_once(&store, &held).await;
    assert!(
        told_of.contains("no session is known by that address"),
        "the line the end held back is told of: {told_of}"
    );
    tokio::time::sleep(A_WHILE).await;
    assert!(
        naming(&store, &unsaid).is_empty(),
        "one it said nothing of may have left over it: {:?}",
        naming(&store, &unsaid)
    );
}

// The same ruling's third bar: a word that comes once its line was
// judged changes nothing told of it, either way.
#[tokio::test(start_paused = true)]
async fn a_links_word_of_a_line_already_judged_changes_nothing_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");

    let late = says(&store, "OWN001", &["@TERN01"]);
    let told_of = says(&store, "OWN002", &["@TERN01"]);
    let answer = fared(&socket, "tern", &[(&told_of, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the word is taken");
    told_once(&store, &told_of).await;
    tokio::time::sleep(A_WHILE).await;
    assert!(told(&store, &late).is_empty(), "one said nothing of");

    let words = [(late.as_str(), "held"), (told_of.as_str(), "sent")];
    assert_eq!(fared(&socket, "tern", &words).await, json!({"Ok": "Noted"}));
    tokio::time::sleep(A_WHILE).await;
    assert!(
        naming(&store, &late).is_empty(),
        "a line judged before its word came is told of no more for it: {:?}",
        naming(&store, &late)
    );
    assert_eq!(
        told(&store, &told_of).len(),
        1,
        "and one told of is told once, whatever is said of it after"
    );
}

// The same ruling, over a link itself: kestrel is a room skiff
// dialled, so its end of that link runs apart from its node, and a
// session there says a line for a session on wren, which is out of
// reach. Kestrel's end holds it back from skiff, where nobody
// answers to it, and nothing told its sender. The end says so to
// its node now, which tells the sender as it would of a link of its
// own; of the line that link sent to skiff it tells nobody.
#[tokio::test(start_paused = true)]
async fn a_rooms_node_tells_of_a_line_its_dialled_link_held_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_socket = socket_in(dir.path(), "kestrel");
    let far_store = Memory::default();
    // Kept before kestrel's node starts, with no link to wren: out
    // of reach.
    far_store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01"));
    let _far = alone(&far_store, "kestrel", &far_socket);
    // Kestrel's end is this process, which holds its claim on skiff.
    holds_claim(&far_socket, "skiff");
    let dial = Piped {
        machine: "kestrel",
        store: far_store.apart(),
        socket: far_socket,
        held: dir.path().join("held"),
        proven: false,
        asks_back: true,
        shares: None,
    };
    let store = Memory::default();
    let socket = socket_in(dir.path(), "skiff");
    let _node = node(&store, "skiff", vec![dial], None, &socket);
    started(dir.path(), &["kestrel", "skiff"]).await;
    out_of_reach(&far_store, "s-wren").await;
    store.start_here("s-own", answers_to("s-own", "OWN001"), true);
    far_store.start_here("s-kes", answers_to("s-kes", "KES001"), true);
    tokio::time::timeout(PATIENCE, async {
        let knows = |store: &Memory, session: &str| {
            (store.presences().iter()).any(|one| one.session == session)
        };
        while !knows(&store, "s-kes") || !knows(&far_store, "s-own") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("each node hears of the other's session");

    let sent = says(&far_store, "KES001", &["@OWN001"]);
    let held = says(&far_store, "KES002", &["@WREN01"]);
    tokio::time::timeout(PATIENCE, async {
        while store.message(&sent).is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the link apart from kestrel's node sends the line for skiff");
    let words = told_once(&far_store, &held).await;
    assert!(
        words.contains("wren, is out of reach"),
        "kestrel's node tells of the line its link held back: {words}"
    );
    assert_eq!(told(&far_store, &held)[0]["from"], "mycelium@kestrel");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&far_store, &sent).is_empty() && told(&store, &sent).is_empty(),
        "and of the line that link sent, neither node tells"
    );
    assert!(
        store.message(&held).is_none(),
        "the line held back never crossed"
    );
}

// Council 20261206T131047327-000044 (F1, F18, F22): an end that sends
// a line it said it held back says so in a word that may come late,
// or never, and its node meanwhile told the sender that no link sent
// it. So that end marks first that it stands apart, and the node
// counts no word of a line held back that is older than the mark;
// one from since the last mark counts as before.
#[tokio::test(start_paused = true)]
async fn a_word_of_a_line_held_back_counts_for_nothing_once_its_end_marked_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");
    let wall = jiff::Timestamp::now().as_millisecond();
    store
        .mark_apart(wall - 600_000)
        .expect("a memory store marks");

    let held = says(&store, "OWN001", &["@TERN01"]);
    let taken = fared(&socket, "tern", &[(&held, "held")]).await;
    assert_eq!(taken, json!({"Ok": "Noted"}), "the word is taken");
    let told_of = told_once(&store, &held).await;
    assert!(
        told_of.contains("tern, is in reach and no link has sent it there"),
        "a word from since the last mark counts: {told_of}"
    );

    let left = says(&store, "OWN001", &["@TERN01"]);
    let taken = fared(&socket, "tern", &[(&left, "held")]).await;
    assert_eq!(taken, json!({"Ok": "Noted"}), "the word is taken");
    // The end sends it then, and marks before its frame goes.
    store
        .mark_apart(wall + 600_000)
        .expect("a memory store marks");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&store, &left).is_empty() && naming(&store, &left).is_empty(),
        "a line held back and sent since its word is told of to nobody: {:?}",
        naming(&store, &left)
    );
}

// Council 20261206T140937203-000047 (F3, F7, F19, F26), the first
// row of the follow-up by KP0L6A's ruling (a216c0a9): a word that a
// line was held back, still on its way to the node as the end sent
// that line and marked, was counted as said when the node took it,
// which is after the mark, so the sender was told that no link sent
// a line that went. A word says when its end made it, and the node
// counts it as said then, or as it takes it where that is sooner.
#[tokio::test(start_paused = true)]
async fn a_word_of_a_line_held_back_counts_as_said_when_its_end_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    holds_claim(&socket, "tern");
    let wall = jiff::Timestamp::now().as_millisecond();
    let noted = json!({"Ok": "Noted"});
    store
        .mark_apart(wall - 1_000)
        .expect("a memory store marks");

    let held = says(&store, "OWN001", &["@TERN01"]);
    let taken = held_as_of(&socket, "tern", &held, wall - 500).await;
    assert_eq!(taken, noted, "the word is taken");
    let told_of = told_once(&store, &held).await;
    assert!(
        told_of.contains("tern, is in reach and no link has sent it there"),
        "a word made since the mark counts: {told_of}"
    );

    // The end made its word, sent the line and marked as it went,
    // and only then did its node take the word.
    let left = says(&store, "OWN001", &["@TERN01"]);
    let taken = held_as_of(&socket, "tern", &left, wall - 2_000).await;
    assert_eq!(taken, noted, "the word is taken");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&store, &left).is_empty() && naming(&store, &left).is_empty(),
        "a word made before its end's mark counts for nothing: {:?}",
        naming(&store, &left)
    );

    // Council 20261206T181326055-000053 (F1, F6, F12): an end
    // stamps both by one clock, so a word made in the mark's own
    // millisecond is the ordinary tie, and it is from before the
    // mark: the end said it, then sent the line and marked.
    let tied = says(&store, "OWN001", &["@TERN01"]);
    let taken = held_as_of(&socket, "tern", &tied, wall - 1_000).await;
    assert_eq!(taken, noted, "the word is taken");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&store, &tied).is_empty() && naming(&store, &tied).is_empty(),
        "nor does one made in the mark's own millisecond: {:?}",
        naming(&store, &tied)
    );

    // No word counts as said later than its node took it.
    store
        .mark_apart(wall + 300_000)
        .expect("a memory store marks");
    let ahead = says(&store, "OWN001", &["@TERN01"]);
    let taken = held_as_of(&socket, "tern", &ahead, wall + 600_000).await;
    assert_eq!(taken, noted, "the word is taken");
    tokio::time::sleep(A_WHILE).await;
    assert!(
        told(&store, &ahead).is_empty() && naming(&store, &ahead).is_empty(),
        "nor does one that says a time ahead of its node's: {:?}",
        naming(&store, &ahead)
    );
}

// The same round (F15, F16, F3, F23): the claim says which link a
// process ends, and any process of the account may take one no link
// holds, or set another file in an open one's place between the
// node's readings. So a word is taken only of a process that may
// speak as a link's end at all, which no session's or fenced one
// is, and only where the lock the kernel says it holds is on the
// claim's own file, and whole.
#[tokio::test(start_paused = true)]
async fn a_links_word_is_refused_to_a_session_and_to_a_lock_on_another_file() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    let open = holds_claim(&socket, "tern");
    let process = open.parent().and_then(Path::parent).expect("its folder");
    let line = says(&store, "OWN001", &["@TERN01"]);
    let refused = |answer: &Value| {
        (answer["Err"].as_str()).is_some_and(|why| why.contains("holds no claim on"))
    };
    let put = |file: &str, said: &str| {
        fs::write(process.join(file), said).expect("the stand-in is written");
    };
    let read = |file: &str| fs::read_to_string(process.join(file)).expect("the stand-in");

    let group = read("cgroup");
    put(
        "cgroup",
        "0::/user.slice/user-1000.slice/user@1000.service/agents.slice/\
         pi-host-work-background.service\n",
    );
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(refused(&answer), "from one of pi's hosts: {answer}");
    put("cgroup", &group);

    let status = read("status");
    put("status", &format!("{status}NoNewPrivs:\t1\n"));
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(refused(&answer), "from a fenced process: {answer}");
    put("status", &status);

    let info = read("fdinfo/7");
    let claim = socket.with_file_name("state").join("claims");
    let numbered = fs::metadata(claim.join("tern.lock"))
        .expect("the claim is read")
        .ino();
    let another = format!("00:1d:{}", numbered + 1);
    put(
        "fdinfo/7",
        &info.replace(&format!("00:1d:{numbered}"), &another),
    );
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(refused(&answer), "with its lock on another file: {answer}");
    put("fdinfo/7", &info.replace("WRITE", "READ "));
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(refused(&answer), "with a lock others share: {answer}");
    put("fdinfo/7", &info.replace("FLOCK", "POSIX"));
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(refused(&answer), "with a lock on a part of it: {answer}");
    assert_eq!(
        store.far_has(&line),
        Some(Vec::new()),
        "no word refused notes its line as sent"
    );

    put("fdinfo/7", &info);
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "the end itself is taken");
}

// The council at the merged head (000047, F9, F23): a session's
// claim on the asker is the third thing that bars a word, and no
// test stood a presence that claims it, so the node could hand the
// proof no claims at all and every test stayed green. A process
// that runs below one a session's presence names as its own is no
// link's end, whatever claim it holds. The presence names the
// asker's forebear and not the asker, which is this node's own
// process here: a claim on that marks no asker (81f95296).
#[tokio::test(start_paused = true)]
async fn a_links_word_is_refused_to_a_process_a_sessions_presence_claims() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    let open = holds_claim(&socket, "tern");
    let process = open.parent().and_then(Path::parent).expect("its folder");
    // What started the asker, which nothing but the claim marks.
    let above = std::process::id() + 1;
    let forebear = process.with_file_name(above.to_string());
    fs::create_dir_all(&forebear).expect("the forebear's folder is made");
    let status = |parent: u32| format!("Name:\tmycelium\nState:\tS (sleeping)\nPPid:\t{parent}\n");
    fs::write(forebear.join("status"), status(1)).expect("its status is written");
    fs::write(forebear.join("cgroup"), "0::/system.slice/sshd.service\n")
        .expect("its group is written");
    fs::write(process.join("status"), status(above)).expect("the asker's is written");
    let line = says(&store, "OWN001", &["@TERN01"]);
    let mut claiming = answers_to("s-claims", "CLAIM1");
    claiming["owner"] = json!({"pid": above, "startTicks": 4242});
    store.start_here("s-claims", claiming, true);

    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert!(
        (answer["Err"].as_str()).is_some_and(|why| why.contains("holds no claim on")),
        "from a process a session's presence claims: {answer}"
    );
    assert_eq!(
        store.far_has(&line),
        Some(Vec::new()),
        "and its line is not noted as sent"
    );

    store.start_here("s-claims", answers_to("s-claims", "CLAIM1"), true);
    let answer = fared(&socket, "tern", &[(&line, "sent")]).await;
    assert_eq!(
        answer,
        json!({"Ok": "Noted"}),
        "taken once no presence claims it"
    );
}

// The same round (F8, F21): the stand-in for what the kernel says of
// a claim held is written by hand, so nothing held the node to what
// the kernel says of a lock really taken, as a store takes a claim
// (`flock`, whole and without waiting).
#[cfg(target_os = "linux")]
#[tokio::test(start_paused = true)]
async fn a_links_word_is_taken_by_what_the_kernel_says_of_a_claim_held() {
    use rustix::fs::{FlockOperation, flock};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
    let open = holds_claim(&socket, "tern");
    let process = open.parent().and_then(Path::parent).expect("its folder");
    // What the kernel says this process holds open, in the place of
    // what the stand-in wrote of it.
    let kernel = Path::new("/proc").join(std::process::id().to_string());
    for folder in ["fd", "fdinfo"] {
        fs::remove_dir_all(process.join(folder)).expect("the stand-in's is taken away");
        std::os::unix::fs::symlink(kernel.join(folder), process.join(folder))
            .expect("the kernel's is set in its place");
    }
    let claim = socket.with_file_name("state").join("claims");
    let held = fs::File::open(claim.join("tern.lock")).expect("the claim opens");
    let line = says(&store, "OWN001", &["@TERN01"]);
    let refused = |answer: &Value| {
        (answer["Err"].as_str()).is_some_and(|why| why.contains("holds no claim on"))
    };

    let answer = fared(&socket, "tern", &[(&line, "held")]).await;
    assert!(
        refused(&answer),
        "with the claim open and no lock: {answer}"
    );
    flock(&held, FlockOperation::NonBlockingLockShared).expect("it is locked with others");
    let answer = fared(&socket, "tern", &[(&line, "held")]).await;
    assert!(refused(&answer), "with a lock others share: {answer}");
    flock(&held, FlockOperation::NonBlockingLockExclusive).expect("the claim is taken");
    let answer = fared(&socket, "tern", &[(&line, "held")]).await;
    assert_eq!(answer, json!({"Ok": "Noted"}), "with the claim held");
    flock(&held, FlockOperation::Unlock).expect("the claim is let go");
    let answer = fared(&socket, "tern", &[(&line, "held")]).await;
    assert!(refused(&answer), "with the claim let go: {answer}");
}

// A hand mutant that kept whatever a word named as a line held back
// passed every test. What a word names is said by a process apart,
// and a node keeps 4,096 lines an end held back: named what is no
// line's id, or longer than one, that many times over, the end's
// room was full, and a line it truly held back after was told of to
// nobody (the mutants run for this pull's go, 6 December 2026).
#[tokio::test(start_paused = true)]
async fn a_links_word_of_what_is_no_lines_id_takes_no_lines_room() {
    let long = "a".repeat(97);
    for unfit in ["../", long.as_str()] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let (socket, _stop, _node) = skiff_beside_tern(dir.path(), &store).await;
        holds_claim(&socket, "tern");

        for word in 0..4 {
            let named: Vec<String> = (0..1024).map(|n| format!("{unfit}{word}-{n}")).collect();
            let lines: Vec<(&str, &str)> = named.iter().map(|id| (id.as_str(), "held")).collect();
            assert_eq!(
                fared(&socket, "tern", &lines).await,
                json!({"Ok": "Noted"}),
                "the word is taken, whatever it names"
            );
        }
        let held = says(&store, "OWN001", &["@TERN01"]);
        assert_eq!(
            fared(&socket, "tern", &[(&held, "held")]).await,
            json!({"Ok": "Noted"})
        );
        let told_of = told_once(&store, &held).await;
        assert!(
            told_of.contains("no link has sent it there"),
            "a line held back after 4,096 that are none is told of all the same: {told_of}"
        );
    }
}

// K205V7's finding (71a58353), 7 December 2026: a node brings up
// four of a provider's programs at a time, so as it starts a room
// late in the queue is dialled a minute or more on. A line said for a
// session there three seconds after the start was told of, a minute
// on, as having reached nobody, its session's machine out of reach,
// twelve seconds before that room's link said hello and took it. A
// line for a machine whose way still waits its first turn, or ended
// it under a minute ago, is told of only once that is so no longer.
#[tokio::test(start_paused = true)]
async fn a_line_for_a_machine_whose_way_waits_its_first_turn_is_told_of_only_after_it() {
    lines_wait_out_a_first_turn(true).await;
}

// The rooms of that morning were ways a file gave, which name no
// machine until their links say hello: the store keeps which machine
// each reached before the node last started, and it is by that name
// that a line for a session there waits its way's first turn.
#[tokio::test(start_paused = true)]
async fn a_line_for_a_machine_its_way_reached_before_waits_that_ways_first_turn() {
    lines_wait_out_a_first_turn(false).await;
}

/// Twenty-one rooms a provider's program reaches, each named as it
/// is dialled where `named`, and otherwise known only as the machine
/// the store keeps its way reached before: a line for a session on
/// one that waits its first turn is told of only after that turn.
async fn lines_wait_out_a_first_turn(named: bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let provider = told_provider(dir.path());
    let store = Memory::default();
    let room = |number: usize| format!("room-{number:02}");
    let rooms = 1..=21;
    let dials: Vec<Program> = (rooms.clone())
        .map(|number| Program {
            program: provider.display().to_string(),
            place: room(number),
            named: Arc::new(if named {
                std::sync::OnceLock::from(room(number))
            } else {
                std::sync::OnceLock::new()
            }),
            booked: named.then(|| room(number)),
            heard: Arc::default(),
            worker: true,
        })
        .collect();
    for dial in dials.iter().filter(|_| !named) {
        let way = dial.lasting().expect("a program's way has a lasting name");
        (store.keep_named_over(&way, &dial.place)).expect("the machine it reached is kept");
    }
    for number in rooms.clone() {
        let (session, address) = (format!("s-{number:02}"), format!("ROOM{number:02}"));
        store.start_elsewhere(&session, &room(number), answers_to(&session, &address));
    }
    let _node = node(
        &store,
        "skiff",
        dials,
        None,
        &socket_in(dir.path(), "skiff"),
    );
    started(dir.path(), &["skiff"]).await;

    // Each room whose program hasn't started yet waits its turn: no
    // program says hello, so each holds its turn as long as one may.
    let waits = |number: &usize| {
        !dir.path()
            .join(format!("started-{}", room(*number)))
            .exists()
    };
    let waiting: Vec<(usize, String)> = (rooms.filter(waits))
        .map(|number| {
            let (from, to) = (format!("ASK{number:03}"), format!("@ROOM{number:02}"));
            (number, says(&store, &from, &[&to]))
        })
        .collect();
    assert!(
        waiting.len() > 4,
        "most ways wait their turn as the lines are said: {waiting:?}"
    );
    tokio::time::sleep(Duration::from_secs(75)).await;
    for (number, id) in &waiting {
        let told = told(&store, id);
        assert!(
            told.is_empty(),
            "a line for {}, whose way waited its first turn, is told of to nobody a minute on: \
             {told:?}",
            room(*number)
        );
    }
    // No link came up, so each is told of once its way's turn is over.
    for (number, id) in &waiting {
        let words = tokio::time::timeout(Duration::from_secs(900), told_once(&store, id))
            .await
            .expect("a line whose way's first turn is long over is told of");
        let why = format!("its session's machine, {}, is out of reach", room(*number));
        assert!(words.contains(&why), "and told why: {words}");
    }
}
