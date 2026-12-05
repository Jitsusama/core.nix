//! The leases a worker's session holds, said to the node on the
//! connection that holds its presence: the node writes the session's
//! holding, which the session's account may not, as this machine's
//! own, and lets it go with the presence.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Client, alone_with, own_uid, presence, worker_beside};
use crate::store::Store;
use crate::store::folders::Folders;
use crate::store::memory::Memory;

/// A change lease on `subject`, as the mesh writes one.
pub(super) fn lease(subject: &str) -> Value {
    json!({
        "kind": "change",
        "subject": subject,
        "checkout": "/work/mycelium",
        "since": "2026-12-05T05:00:00Z",
        "until": "2026-12-05T06:00:00Z",
    })
}

/// The holding `store` keeps for `session`, if any.
pub(super) fn held_for(store: &impl Store, session: &str) -> Option<Value> {
    let mut holdings = store.holdings().into_iter();
    holdings.find(|holding| holding["session"] == session)
}

/// Waits until `came`, failing as `what` where it never does.
pub(super) fn comes(what: &str, came: impl Fn() -> bool) {
    let began = Instant::now();
    while !came() {
        assert!(began.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub(super) fn leases(said: &[Value]) -> Value {
    json!({"Leases": {"leases": said}})
}

/// A connection to the worker socket at `worker` that holds
/// `session`, present as `address`.
pub(super) fn present_as(worker: &Path, session: &str, address: &str) -> Client {
    let mut present = Client::connect(worker);
    let taken = present.ask(&json!({"Presence": {"presence": presence(session, address)}}));
    assert_eq!(taken, json!({"Ok": "Present"}));
    present
}

/// Waits until `store` keeps no presence of `session`: the node lets
/// a holding go before the presence, so what is read of the holding
/// after this is read once both are done.
pub(super) fn gone(store: &impl Store, session: &str) {
    comes("its presence was never let go", || {
        !store.presences().iter().any(|kept| kept.session == session)
    });
}

/// Whether `answer` refuses, in words that hold `why`.
pub(super) fn refuses(answer: &Value, why: &str) -> bool {
    answer["Err"]
        .as_str()
        .is_some_and(|said| said.contains(why))
}

// A room's session runs as an account that may not write the mesh's
// folders, yet its harness wrote `leases/SESSION.json` there, which
// the node reads and carries: the last file of the session's that
// kept the store open to it (the owner's ruling of 5 December 2026).
// The session now says its leases on the connection that holds its
// presence and the node writes the holding, as this machine's own,
// and lets it go with the presence. A connection that says none
// leaves a holding as it stands, since an older harness writes its
// own.
#[tokio::test]
async fn a_workers_leases_are_kept_as_its_own_and_go_with_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let standing = json!({"session": "01c3", "leases": [lease("mycelium:flake.nix")]});
    store.hold_here("01c3", standing.clone());
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        let said = [lease("mycelium:src/a.rs"), lease("mycelium:src/b.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        assert_eq!(
            held_for(&held, "01b2"),
            Some(json!({"session": "01b2", "leases": said})),
            "the session's own holding, naming no machine, as its harness wrote it"
        );
        let carried = held.carried_leases();
        assert_eq!(
            carried.get("01b2").map(Vec::len),
            Some(2),
            "so a link carries them as this machine's: {carried:?}"
        );

        // Said again, they are the whole of what it holds.
        assert_eq!(present.ask(&leases(&said[1..])), json!({"Ok": "Leased"}));
        let kept = held_for(&held, "01b2").expect("its holding is kept");
        assert_eq!(kept["leases"], json!(said[1..]), "the list said last");
        // A presence said again says nothing of leases, so they stand,
        // and go with the presence all the same as the connection
        // closes (our round, F32): what the node wrote is the
        // connection's to remember, not the hold's.
        let again = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(again, json!({"Ok": "Present"}));
        assert!(held_for(&held, "01b2").is_some(), "they stand");
        drop(present);
        gone(&held, "01b2");
        assert_eq!(held_for(&held, "01b2"), None, "let go with its presence");

        // None left empties it. A harness says so as it opens each
        // connection (F27), so what a node kept before it started
        // again, which no connection of the new node's wrote, goes.
        let stale = json!({"session": "01b2", "leases": [lease("mycelium:old.rs")]});
        held.hold_here("01b2", stale);
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held_for(&held, "01b2"), None, "an empty list lets it go");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held_for(&held, "01b2"), None, "and what it said before");
        drop(present);

        // One that says no leases leaves what stands for its session.
        let older = present_as(&worker, "01c3", "8WRKR2");
        drop(older);
        gone(&held, "01c3");
        assert_eq!(
            held_for(&held, "01c3"),
            Some(standing),
            "a holding the node didn't write stays as it stood"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A session writes what it likes, so what it may say is bounded, and
// one refused leaves what was kept: at most 256 leases, each an
// object of at most 4096 bytes as the node writes it, and 65536
// bytes in all. Leases open no connection, since they are the
// leases of the session a connection holds. One that is no list is
// refused in words of its own (our round, F33): "not an ask" is
// what a node from before this says, and tells a harness to write
// the file itself.
#[tokio::test]
async fn leases_past_their_bounds_are_refused_whole_and_none_opens_a_connection() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut first = Client::connect(&worker);
        let refused = first.ask(&leases(&[lease("mycelium:src/a.rs")]));
        assert!(
            refuses(&refused, "opens with a presence or a watch"),
            "leases as a connection's first ask: {refused}"
        );
        assert!(held.holdings().is_empty(), "and nothing is kept of them");

        let mut present = present_as(&worker, "01b2", "7WRKR1");
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        let most: Vec<Value> = (0..256).map(|n| lease(&format!("mycelium:{n}"))).collect();
        let mut many = most.clone();
        many.push(lease("mycelium:one-more"));
        // As long as one may be, to the byte, and one byte longer.
        let bare = lease("").to_string().len();
        let longest = lease(&"s".repeat(4096 - bare));
        let longer = lease(&"s".repeat(4097 - bare));
        let heavy: Vec<Value> = (0..17).map(|_| longest.clone()).collect();
        for (asked, why) in [
            (leases(&many), "at most 256 leases"),
            (leases(&[json!("mycelium:src/a.rs")]), "is an object"),
            (leases(&[said[0].clone(), json!(7)]), "is an object"),
            (leases(&[longer]), "at most 4096 bytes"),
            (leases(&heavy), "at most 65536 bytes in all"),
            (
                json!({"Leases": {"leases": {"kind": "change"}}}),
                "leases are a list",
            ),
            (json!({"Leases": {}}), "leases are a list"),
        ] {
            let refused = present.ask(&asked);
            assert!(refuses(&refused, why), "{why}: {refused}");
            assert!(!refuses(&refused, "not an ask"), "{why}: {refused}");
            let kept = held_for(&held, "01b2").expect("what was kept stands");
            assert_eq!(kept["leases"], json!(said), "after {why}");
        }
        // The most it may say is kept, and the longest.
        assert_eq!(present.ask(&leases(&most)), json!({"Ok": "Leased"}));
        let kept = held_for(&held, "01b2").expect("its holding is kept");
        assert_eq!(kept["leases"].as_array().map(Vec::len), Some(256));
        let longest = [longest];
        assert_eq!(present.ask(&leases(&longest)), json!({"Ok": "Leased"}));
        let kept = held_for(&held, "01b2").expect("its holding is kept");
        assert_eq!(kept["leases"], json!(longest), "one of 4096 bytes");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The same over the folders a node opens, where the holding is a
// file other sessions' harnesses read: it is written as a session
// of this machine writes its own, naming no machine, since every
// reader takes one that names a machine as carried from it and
// sends it no further. One carried from another machine under the
// session's id gives way to what the session says here, as its
// presence did, and is never let go for a list said empty. And an
// older harness's own file stays where its connection says none.
#[tokio::test]
async fn the_node_writes_a_workers_holding_as_a_file_of_this_machines_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let mesh = dir.path().join("mesh");
    let store = Folders::open(&mesh, &dir.path().join("claims")).expect("the folders open");
    let file = mesh.join("leases").join("01b2.json");
    let read =
        |file: &Path| -> Option<Value> { serde_json::from_slice(&std::fs::read(file).ok()?).ok() };
    let carried = json!({"session": "01b2", "leases": [lease("core.nix:flake.nix")],
                         "machine": "kestrel"});
    std::fs::write(&file, carried.to_string()).expect("a holding kestrel carried here");
    let older = mesh.join("leases").join("01c3.json");
    let standing = json!({"session": "01c3", "leases": [lease("mycelium:flake.nix")]});
    std::fs::write(&older, standing.to_string()).expect("a holding its harness wrote");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(
            read(&file),
            Some(carried),
            "an empty list lets go no holding another machine carried here"
        );
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        assert_eq!(
            read(&file),
            Some(json!({"session": "01b2", "leases": said})),
            "the file, as a session here writes its own"
        );
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(read(&file), None, "an empty list takes its own file away");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        drop(present);
        gone(&held, "01b2");
        assert_eq!(read(&file), None, "and it goes with the presence");

        let harness = present_as(&worker, "01c3", "8WRKR2");
        drop(harness);
        gone(&held, "01c3");
        assert_eq!(
            read(&older),
            Some(standing),
            "a file the node didn't write stays as it stood"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #915 (F25, F26): the node lets a session's presence
// go in three places besides the connection's close, and no test
// said leases before any of them, so each could lose its letting go
// unseen. And the node asked nothing of whose the holding was by
// then: it took away, or wrote over, one another process had
// written since that process took the session.
#[tokio::test]
async fn a_holding_goes_wherever_its_presence_is_let_go_while_it_stands_as_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let said = [lease("mycelium:src/a.rs")];
        // The connection comes to hold another session, and what
        // stands for that one is none it wrote.
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        let next = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR3")}}));
        assert_eq!(next, json!({"Ok": "Present"}));
        assert_eq!(held_for(&held, "01b2"), None, "let go with the session");
        let standing = json!({"session": "01c3", "leases": [lease("mycelium:flake.nix")]});
        held.hold_here("01c3", standing.clone());
        drop(present);
        gone(&held, "01c3");
        assert_eq!(held_for(&held, "01c3"), Some(standing), "not its to let go");

        // Its session reads as another machine's.
        let mut present = present_as(&worker, "01d4", "7WRKR4");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        held.start_elsewhere("01d4", "tern", presence("01d4", "7WRKR4"));
        let refused = present.ask(&json!({"Presence": {"presence": presence("01d4", "7WRKR4")}}));
        assert!(refuses(&refused, "living or parked"), "{refused}");
        assert_eq!(held_for(&held, "01d4"), None, "let go as the hold ended");
        let unheld = present.ask(&leases(&said));
        assert!(refuses(&unheld, "no presence is held"), "{unheld}");
        drop(present);

        // Another process here takes its session and writes its own
        // holding: leases said before the connection's next presence
        // aren't kept, and what that process wrote is left, then and
        // as the hold ends.
        let mut present = present_as(&worker, "01e5", "7WRKR5");
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        let mut anothers = presence("01e5", "7WRKR5");
        anothers["owner"] = json!({"pid": 1});
        held.start_here("01e5", anothers, true);
        let theirs = json!({"session": "01e5", "leases": [lease("core.nix:flake.nix")]});
        held.hold_here("01e5", theirs.clone());
        let refused = present.ask(&leases(&[lease("mycelium:src/b.rs")]));
        assert!(
            refuses(&refused, "aren't kept") && refuses(&refused, "isn't this node's own"),
            "{refused}"
        );
        assert_eq!(held_for(&held, "01e5"), Some(theirs.clone()));
        let refused = present.ask(&json!({"Presence": {"presence": presence("01e5", "7WRKR5")}}));
        assert!(refuses(&refused, "isn't kept"), "{refused}");
        assert_eq!(
            held_for(&held, "01e5"),
            Some(theirs),
            "what another wrote since is not the node's to let go"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #915 (F28, F29): a hand's holding is its hand's to
// write, counted among its session's, and a session that presented
// under the hand's id wrote over it or took it away. And nothing
// paced the ask: each kept list is a write every link carries at
// once, so a session that said another as fast as it was answered
// kept the node and its links at nothing else.
#[tokio::test]
async fn a_hands_holding_is_left_and_leases_are_kept_60_times_a_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let hands = json!({"session": "01a1-hand", "handOf": "01a1",
                       "leases": [lease("mycelium:src/a.rs")]});
    store.hold_here("01a1-hand", hands.clone());
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut hand = present_as(&worker, "01a1-hand", "7WRKR1");
        let refused = hand.ask(&leases(&[lease("mycelium:src/b.rs")]));
        assert!(refuses(&refused, "is a hand's"), "{refused}");
        assert_eq!(hand.ask(&leases(&[])), json!({"Ok": "Leased"}));
        drop(hand);
        gone(&held, "01a1-hand");
        assert_eq!(
            held_for(&held, "01a1-hand"),
            Some(hands),
            "a hand's holding is neither written over nor taken away"
        );

        let mut present = present_as(&worker, "01b2", "7WRKR2");
        let nth = |n: usize| [lease(&format!("mycelium:{n}"))];
        for n in 0..60 {
            assert_eq!(
                present.ask(&leases(&nth(n))),
                json!({"Ok": "Leased"}),
                "{n}"
            );
        }
        let refused = present.ask(&leases(&nth(60)));
        assert!(
            refuses(&refused, "at most 60 times a minute") && refuses(&refused, "again in"),
            "{refused}"
        );
        let kept = held_for(&held, "01b2").expect("what was kept stands");
        assert_eq!(kept["leases"], json!(nth(59)), "the last kept");
        // Said again as kept, it writes nothing, so it is no refusal.
        assert_eq!(present.ask(&leases(&nth(59))), json!({"Ok": "Leased"}));
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What another than the node leaves over a session's presence.
#[derive(Clone, Copy, Debug)]
enum Over {
    /// A process here that isn't the one its number names now, as a
    /// fenced harness names its own by its fence's number.
    Ended,
    /// A process here that lives.
    Lives,
    /// Another machine, carrying the session.
    Carried,
    /// A holder's park of the session, to start it again.
    Parked,
    /// A park left from before this boot, which no holder starts.
    ParkedBefore,
    /// A pi host's wake of the session, whose pi hasn't named itself.
    Woken,
    /// Nothing that reads.
    Unread,
    /// Nothing at all.
    Gone,
    /// What the store can't open or read.
    Shut,
}

/// The presence of `session` as a pi host here leaves it, having
/// woken it now, until its pi names itself.
fn woken(session: &str) -> Value {
    let mut left = presence(session, "7WRKR1");
    left["hosted"] = json!({});
    left["at"] = json!(jiff::Timestamp::now().to_string());
    left
}

/// Says the leases of 01b2, which `present` holds and which holds
/// none, under each thing `over` leaves over its presence, where
/// `held` reads what stands. A fenced session's harness writes the
/// presence itself a moment before the node does, naming a process
/// the node doesn't see. What another left over a presence the node
/// holds takes nothing from it while it stands for no session, holds
/// no presence or is gone, so leases said then are kept.
fn under_anothers_word(
    present: &mut Client,
    held: &impl Fn(&str) -> Option<Value>,
    over: &impl Fn(&str, Over),
) {
    let (first, second) = (lease("mycelium:src/a.rs"), lease("mycelium:src/b.rs"));
    let own = |leases: &[Value]| json!({"session": "01b2", "leases": leases});
    let said = std::slice::from_ref(&first);
    // Nor does a park from before this boot take anything, where
    // the machine names its boot.
    if crate::store::folders::boot_id().is_some() {
        over("01b2", Over::ParkedBefore);
        let answer = present.ask(&leases(said));
        assert_eq!(answer, json!({"Ok": "Leased"}), "over an old park");
        assert_eq!(held("01b2"), Some(own(said)), "over an old park");
    }
    let given_way = [Over::Gone, Over::Ended, Over::Unread];
    for (what, kept) in given_way.into_iter().zip([&second, &first, &second]) {
        over("01b2", what);
        let kept = std::slice::from_ref(kept);
        let answer = present.ask(&leases(kept));
        assert_eq!(answer, json!({"Ok": "Leased"}), "over {what:?}");
        assert_eq!(held("01b2"), Some(own(kept)), "over {what:?}");
    }
    // One that stands for a session another holds still refuses,
    // as does one a holder parked or a pi host woke, and what was
    // kept stands.
    let kept = own(std::slice::from_ref(&second));
    for what in [Over::Lives, Over::Carried, Over::Parked, Over::Woken] {
        over("01b2", what);
        let refused = present.ask(&leases(said));
        assert!(
            refuses(&refused, "isn't this node's own"),
            "over {what:?}: {refused}"
        );
        assert_eq!(held("01b2"), Some(kept.clone()), "over {what:?}");
    }
    // One the store can't open or read says nothing of whose the
    // session is, so nothing is kept on its word: the ask says
    // why, and what was kept stands.
    over("01b2", Over::Shut);
    let refused = present.ask(&leases(said));
    assert!(refuses(&refused, "couldn't be read"), "{refused}");
    assert_eq!(held("01b2"), Some(kept), "over what can't be read");
}

/// Runs the rules of a session's own holding over `store`, through a
/// node's worker socket, where `stand` puts a holding under a
/// session as another writer would, `held` reads what stands and
/// `over` leaves another's word over a session's presence.
async fn own_rules<S: Store>(
    store: S,
    stand: impl Fn(&str, Value) + Send + 'static,
    held: impl Fn(&str) -> Option<Value> + Send + 'static,
    over: impl Fn(&str, Over) + Send + 'static,
) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let (first, second) = (lease("mycelium:src/a.rs"), lease("mycelium:src/b.rs"));
        let own = |leases: &[Value]| json!({"session": "01b2", "leases": leases});
        // One carried from another machine gives way to what the
        // session holds here, and is never let go for an empty list.
        let carried = json!({"session": "01b2", "leases": [second], "machine": "kestrel"});
        stand("01b2", carried.clone());
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held("01b2"), Some(carried));
        let said = std::slice::from_ref(&first);
        assert_eq!(present.ask(&leases(said)), json!({"Ok": "Leased"}));
        assert_eq!(held("01b2"), Some(own(said)));
        let served = store.clone().carried_leases();
        assert_eq!(
            served.get("01b2").map(Vec::len),
            Some(1),
            "a copy of the store serves it at once: {served:?}"
        );
        // One written since by another isn't the node's to let go.
        let theirs = own(std::slice::from_ref(&second));
        stand("01b2", theirs.clone());
        drop(present);
        gone(&store, "01b2");
        assert_eq!(held("01b2"), Some(theirs), "left as the connection closed");
        // An empty list takes the session's own away, whoever wrote it.
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held("01b2"), None);
        under_anothers_word(&mut present, &held, &over);
        // A presence said under one that lives is refused, and the
        // node's hold of the session ends with it: what it kept goes.
        // A presence is judged by what the store last read, and it
        // reads what another left once it is told of it, so each
        // presence said here waits on that reading.
        over("01b2", Over::Lives);
        comes("the store never read the one that lives", || {
            let read = store.presences();
            let mut its = read.iter().filter(|kept| kept.session == "01b2");
            its.any(|kept| kept.lives && kept.elsewhere.is_none())
        });
        let again = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        let refused = present.ask(&again);
        assert!(refuses(&refused, "isn't kept"), "{refused}");
        assert_eq!(held("01b2"), None, "let go as the hold ended");
        // A session the node holds no presence of is none of its own,
        // whatever is left where its presence would be: one whose
        // hold ended so, one let go as its connection closed, and one
        // it never held.
        drop(present_as(&worker, "01d4", "7WRKR4"));
        gone(&store, "01d4");
        for session in ["01b2", "01d4", "01e5"] {
            for what in [Over::Ended, Over::Unread] {
                over(session, what);
                let refused = store.put_own_leases(session, said);
                assert!(
                    refused.is_err_and(|why| why.to_string().contains("isn't this node's own")),
                    "{session} over {what:?}"
                );
                assert_eq!(held(session), None, "{session} over {what:?}");
            }
        }
        // The session's next presence, over one that gives way, is
        // the node's own again.
        over("01b2", Over::Ended);
        comes("the store never read the one that gives way", || {
            let read = store.presences();
            !read.iter().any(|kept| kept.session == "01b2" && kept.lives)
        });
        assert_eq!(present.ask(&again), json!({"Ok": "Present"}));
        assert_eq!(present.ask(&leases(said)), json!({"Ok": "Leased"}));
        assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
        assert_eq!(held("01b2"), None);
        // A hand's, or one naming another session, is neither written
        // over nor taken away.
        for anothers in [
            json!({"session": "01b2", "handOf": "01a1", "leases": [first.clone()]}),
            json!({"session": "01c3", "leases": [first.clone()]}),
        ] {
            stand("01b2", anothers.clone());
            let refused = present.ask(&leases(said));
            assert!(
                refuses(&refused, "aren't kept"),
                "over {anothers}: {refused}"
            );
            assert_eq!(present.ask(&leases(&[])), json!({"Ok": "Leased"}));
            assert_eq!(held("01b2"), Some(anothers));
        }
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #915 (F31): the fake kept a carried holding by a rule
// no test ran over it, and the folders an older harness's file by
// one no test ran over them, so a test that trusted the fake
// trusted what nothing held it to. The same rules run over both.
#[tokio::test]
async fn each_store_keeps_a_sessions_own_holding_by_the_same_rules() {
    let fake = Memory::default();
    let (standing, reading, others) = (fake.clone(), fake.clone(), fake.clone());
    // The rules stand a holding under one session alone, so the one
    // the fake keeps is that session's, whatever session it names.
    own_rules(
        fake,
        move |session, holding| standing.hold_here(session, holding),
        move |_| reading.holdings().into_iter().next(),
        move |session, what| {
            let mut left = presence(session, "7WRKR1");
            left["owner"] = json!({"pid": 1});
            let shut = [session];
            let shut = matches!(what, Over::Shut).then_some(&shut[..]);
            others.refuse_presences(shut.unwrap_or_default());
            match what {
                Over::Ended => others.start_here(session, left, false),
                Over::Lives => others.start_here(session, left, true),
                Over::Parked | Over::ParkedBefore => {
                    left["state"] = json!("parked");
                    if matches!(what, Over::ParkedBefore) {
                        left["owner"]["bootId"] = json!("an-earlier-boot");
                    }
                    others.start_here(session, left, false);
                }
                Over::Woken => others.start_here(session, woken(session), false),
                Over::Carried | Over::Unread | Over::Gone => {
                    others.start_elsewhere(session, "tern", left);
                }
                Over::Shut => {}
            }
            // The fake keeps nothing it can't read, so its machine
            // lets the presence go and none is left.
            if matches!(what, Over::Unread | Over::Gone) {
                let let_go = others.remove_presence(session, "tern");
                let_go.expect("the presence is let go");
            }
        },
    )
    .await;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let mesh = dir.path().join("mesh");
    let folders = Folders::open(&mesh, &dir.path().join("claims")).expect("the folders open");
    let presences = mesh.join("presence");
    let file = move |session: &str| mesh.join("leases").join(format!("{session}.json"));
    let written = file.clone();
    own_rules(
        folders,
        move |session, holding| {
            std::fs::write(written(session), holding.to_string()).expect("a holding is written");
        },
        move |session| serde_json::from_slice(&std::fs::read(file(session)).ok()?).ok(),
        move |session, what| {
            let boot = crate::store::folders::boot_id();
            // The test's parent, which is of its account and outlives it.
            let parent = std::os::unix::process::parent_id();
            // Only Linux tells when a process began; elsewhere the
            // number is one no process has.
            let ended = if cfg!(target_os = "linux") {
                parent
            } else {
                0x3fff_fff0
            };
            let mut left = presence(session, "7WRKR1");
            let not_running = json!({"pid": ended, "bootId": boot, "startTicks": 1});
            match what {
                Over::Ended => left["owner"] = not_running,
                Over::Lives => left["owner"] = json!({"pid": parent, "bootId": boot}),
                Over::Carried => left["machine"] = json!("tern"),
                Over::Parked | Over::ParkedBefore => {
                    left["owner"] = not_running;
                    left["state"] = json!("parked");
                    if matches!(what, Over::ParkedBefore) {
                        left["owner"]["bootId"] = json!("an-earlier-boot");
                    }
                }
                Over::Woken => left = woken(session),
                Over::Unread | Over::Gone | Over::Shut => {}
            }
            let left = match what {
                Over::Unread => "{".to_owned(),
                _ => left.to_string(),
            };
            // Staged and renamed in, as a harness writes it, so each
            // is a new file whatever its length and the tick it lands
            // in; a folder there is what the store can't read.
            let file = presences.join(format!("{session}.json"));
            let _ = std::fs::remove_dir(&file);
            match what {
                Over::Gone => {
                    let _ = std::fs::remove_file(&file);
                }
                Over::Shut => {
                    let _ = std::fs::remove_file(&file);
                    std::fs::create_dir(&file).expect("a folder in the file's place");
                }
                _ => {
                    let staged = presences.join(format!(".{session}.json.tmp"));
                    std::fs::write(&staged, left).expect("a presence is staged");
                    std::fs::rename(&staged, &file).expect("a presence is written");
                }
            }
        },
    )
    .await;
}
