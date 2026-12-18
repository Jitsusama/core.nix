//! What a node says a session is stuck on, across a link: said beside
//! the presence of that session and of no other, as it comes, moves
//! or is taken back, at once where the session was quiet for its pace
//! and no more often than that, whole and in no patch; kept by the end that
//! hears it with every put of that presence, and let go at a presence
//! that says none; passed on by a home node beside the stub of a
//! session it relays; and read by an end apart from its node from a
//! watch of that node's records.
//!
//! A session held in a program in which nothing presents is said
//! `stuck` in its own node's record inside a minute, and a node that
//! reads that session over a link reads the word only where the link
//! says it and the end that hears it keeps it. The store keeps such a
//! word and a frame has the key, so these hold what lies between the
//! two: with neither, a machine away reads a stuck session as well.

mod to_node;

use super::node_away::goes;
use super::*;

/// A word as a node says one of a session held where nothing presents.
fn word(of: &str) -> Value {
    json!({"why": "not-presenting", "since": 1_000, "by": "node", "of": of})
}

/// A presence as a session says one, `doing` what it says.
fn lane(session: &str, doing: &str) -> Value {
    json!({"session": session, "addresses": [], "groups": [], "doing": doing})
}

/// A presence that shows `address`, which a home node tells a stub of.
fn shown(session: &str, address: &str) -> Value {
    json!({"session": session, "addresses": [address], "groups": [], "state": "busy"})
}

/// What `store` reads `session` stuck on, beside its presence.
fn stuck_read(store: &Memory, session: &str) -> Option<Value> {
    let reading = store.reading();
    reading.stuck.get(session).map(|said| Value::clone(said))
}

/// What `store` keeps `session` as `doing`.
fn doing(store: &Memory, session: &str) -> Option<Value> {
    let kept = store.presences().into_iter();
    let mut kept = kept.filter(|one| one.session == session);
    kept.next().map(|one| one.body["doing"].clone())
}

/// What `frame` says its session is stuck on, where it is a presence.
fn stuck_said(frame: &Frame) -> Option<&Value> {
    match frame {
        Frame::Presence { stuck, .. } => stuck.as_ref(),
        _ => None,
    }
}

// The word crosses with the presence it is of. A session beside it
// that its node says nothing of is read stuck on nothing, and the
// body kept gains no key by the word, which is no part of it.
#[tokio::test(start_paused = true)]
async fn what_a_node_says_its_session_is_stuck_on_crosses_a_link_beside_that_session_alone() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    kestrel.start_here("kest01", lane("kest01", "waits"), true);
    kestrel.start_here("kest02", lane("kest02", "waits"), true);
    let said = word("hold a0466b52 has run 45 s");
    kestrel.say_stuck("kest01", Some(&said));

    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| {
        holds(store, "kest02") && stuck_read(store, "kest01").is_some()
    })
    .await;

    assert_eq!(
        stuck_read(&skiff, "kest01"),
        Some(said),
        "the word skiff reads beside kestrel's session"
    );
    assert_eq!(
        stuck_read(&skiff, "kest02"),
        None,
        "and beside the session kestrel's node says nothing of"
    );
    let kept = skiff.presences();
    let fields = |session: &str| -> Vec<String> {
        let one = (kept.iter().find(|one| one.session == session)).expect("the session stands");
        let body = one.body.as_object().expect("a presence is an object");
        body.keys().cloned().collect()
    };
    assert_eq!(
        fields("kest01"),
        fields("kest02"),
        "the keys of the body kept of the one said stuck, and of the one said without"
    );
}

// A session stuck says nothing, so its presence stands still and the
// word alone moves. It goes on the session's pace: at once where the
// link said nothing of the session for that long, as of one stuck,
// and one that moves again inside it when it ends, so a word that
// flaps sends no presence whole more often than what a session says.
#[tokio::test(start_paused = true)]
async fn a_word_crosses_at_once_of_a_session_quiet_for_its_pace_and_else_as_the_pace_ends() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    kestrel.start_here("kest01", lane("kest01", "waits"), true);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| holds(store, "kest01")).await;
    assert_eq!(stuck_read(&skiff, "kest01"), None, "none said yet");
    // Each time here is read from the paused clock, which moves only
    // as the link waits and never with how busy the machine is.
    let brief = Duration::from_secs(1);
    let now = tokio::time::Instant::now;

    tokio::time::advance(paced::PACE).await;
    let began = now();
    let (first, later) = (word("hold a0 has run 45 s"), word("hold a0 has run 105 s"));
    kestrel.say_stuck("kest01", Some(&first));
    until(&skiff, |store| {
        stuck_read(store, "kest01").as_ref() == Some(&first)
    })
    .await;
    assert!(
        now() < began + brief,
        "the word of a session quiet for its pace crossed in {:?}",
        now() - began
    );

    let began = now();
    kestrel.say_stuck("kest01", Some(&later));
    until(&skiff, |store| {
        stuck_read(store, "kest01").as_ref() == Some(&later)
    })
    .await;
    let waited = now() - began;
    assert!(
        waited + brief >= paced::PACE && waited < paced::PACE + brief,
        "the word moved inside the pace crossed in {waited:?}, as the pace ended"
    );

    tokio::time::advance(paced::PACE).await;
    let began = now();
    kestrel.say_stuck("kest01", None);
    until(&skiff, |store| stuck_read(store, "kest01").is_none()).await;
    assert!(
        now() < began + brief,
        "the word taken back, its session quiet for the pace, went in {:?}",
        now() - began
    );
    assert!(holds(&skiff, "kest01"), "its presence stands all along");
}

// Once a session's moved leases went, the next change a far end reads
// of it goes at once and not on the pace. Its node's word alone is no
// such change, so it waits its pace as any word does; and it takes
// nothing from the change to come, which goes at once still, with
// the word as it then reads.
#[tokio::test(start_paused = true)]
async fn a_word_alone_after_a_moved_lease_waits_its_pace_and_one_beside_a_read_change_does_not() {
    let skiff = Memory::default();
    let step = |step: &str| json!({"session": "16V6F4", "step": step});
    skiff.start_here("16V6F4", step("reading"), true);
    let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
    let of_it = |frame: &Frame| presence_of(frame, "16V6F4");
    skiff.hold_here(
        "16V6F4",
        json!({"session": "16V6F4", "leases": [{"kind": "change", "subject": "a"}]}),
    );
    heard_until(&mut lines, of_it).await;
    let leased_at = tokio::time::Instant::now();

    let (first, later) = (word("hold a0 has run 45 s"), word("hold a0 has run 105 s"));
    skiff.say_stuck("16V6F4", Some(&first));
    let alone = heard_until(&mut lines, of_it).await;
    let alone_at = tokio::time::Instant::now();
    assert_eq!(
        alone.last().and_then(stuck_said),
        Some(&first),
        "the word alone went: {alone:?}"
    );
    assert!(
        alone_at >= leased_at + paced::PACE,
        "the word alone went before its pace, as a change a far end reads"
    );

    skiff.say_stuck("16V6F4", Some(&later));
    skiff.start_here("16V6F4", step("editing"), true);
    let both = heard_until(&mut lines, of_it).await;
    let last = both.last().expect("a presence of it");
    assert!(
        matches!(last, Frame::Presence { body, .. } if body["step"] == "editing"),
        "the step went: {both:?}"
    );
    assert_eq!(
        stuck_said(last),
        Some(&later),
        "and the word went with it, in the one presence: {both:?}"
    );
    assert!(
        tokio::time::Instant::now() < alone_at + paced::PACE,
        "the first change read after the leases moved waited on the word's pace"
    );
}

// A patch bears no such word. So a session whose word moved goes
// whole, to an end that takes patches too, and one whose body alone
// moved goes as a patch, which says nothing of the word.
#[tokio::test(start_paused = true)]
async fn a_session_whose_word_moved_goes_whole_and_one_whose_body_moved_goes_as_a_patch() {
    let skiff = Memory::default();
    skiff.start_here("16V6F4", lane("16V6F4", "reads"), true);
    let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |c| c, None);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far_writing, &[Frame::Hello(patching("kestrel")), have]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let of_it = |frame: &Frame| presence_of(frame, "16V6F4") || patch_of(frame, "16V6F4");
    let first = heard_until(&mut lines, of_it).await;
    assert_eq!(
        first.last().map(stuck_said),
        Some(None),
        "one its node says nothing of goes with no word: {first:?}"
    );

    let said = word("hold a0 has run 45 s");
    skiff.say_stuck("16V6F4", Some(&said));
    let came = heard_until(&mut lines, of_it).await;
    let last = came.last().expect("a frame of it");
    assert!(
        matches!(last, Frame::Presence { .. }) && stuck_said(last) == Some(&said),
        "the word come goes in a whole presence: {came:?}"
    );

    tokio::time::advance(paced::PACE).await;
    skiff.start_here("16V6F4", lane("16V6F4", "writes"), true);
    let moved = heard_until(&mut lines, of_it).await;
    assert!(
        matches!(moved.last(), Some(Frame::Patch { set, .. }) if set["doing"] == "writes"),
        "its body moved beside a word that stood, so it goes as a patch: {moved:?}"
    );

    skiff.say_stuck("16V6F4", None);
    let went = heard_until(&mut lines, of_it).await;
    assert!(
        matches!(went.last(), Some(frame @ Frame::Presence { body, .. })
            if stuck_said(frame).is_none() && body["doing"] == "writes"),
        "the word taken back goes in a whole presence that says none: {went:?}"
    );
}

// The hearing end. The word is kept with the presence it came with,
// stands through each patch after it, which says none, and goes at a
// whole presence that says none.
#[tokio::test(start_paused = true)]
async fn a_word_heard_is_kept_through_the_patches_after_it_until_a_presence_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, _reading, mut tern_writing) = home_over(skiff.clone(), false, dir.path());
    says(&mut tern_writing, &opening("tern")).await;
    let said = word("hold a0 has run 45 s");
    let presence = |doing: &str, stuck: Option<&Value>| Frame::Presence {
        session: "lane01".to_owned(),
        body: lane("lane01", doing),
        leases: None,
        held: None,
        stuck: stuck.cloned(),
        started_by: None,
        held_before: Vec::new(),
        returning: None,
        started_on: crate::wire::StartedOnSaid::default(),
    };
    says(&mut tern_writing, &[presence("waits", Some(&said))]).await;
    until(&skiff, |store| stuck_read(store, "lane01").is_some()).await;
    assert_eq!(
        stuck_read(&skiff, "lane01").as_ref(),
        Some(&said),
        "whole as said"
    );

    let patch = Frame::Patch {
        session: "lane01".to_owned(),
        set: serde_json::Map::from_iter([("doing".to_owned(), json!("writes"))]),
        unset: Vec::new(),
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
        started_on: crate::wire::StartedOnSaid::default(),
    };
    says(&mut tern_writing, &[patch]).await;
    until(&skiff, |store| {
        doing(store, "lane01") == Some(json!("writes"))
    })
    .await;
    assert_eq!(
        stuck_read(&skiff, "lane01").as_ref(),
        Some(&said),
        "a patch says no word, and leaves the one last said standing"
    );

    says(&mut tern_writing, &[presence("reads", None)]).await;
    until(&skiff, |store| {
        doing(store, "lane01") == Some(json!("reads"))
    })
    .await;
    assert_eq!(
        stuck_read(&skiff, "lane01"),
        None,
        "a whole presence that says none takes it back"
    );
}

// The word is another machine's, kept whole and unread, so it is held
// to the most a store keeps of one: a longer one is let go, said in
// the log, and the presence it came with is kept all the same.
#[tokio::test(start_paused = true)]
async fn a_word_heard_past_the_most_a_store_keeps_is_let_go_and_its_presence_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, _reading, mut tern_writing) = home_over(skiff.clone(), false, dir.path());
    says(&mut tern_writing, &opening("tern")).await;
    let long = word(&"a".repeat(store::stuck::MOST));
    let stuck = json!({"Presence": {
        "session": "lane01",
        "body": lane("lane01", "waits"),
        "stuck": long,
    }});
    let mut line = stuck.to_string();
    line.push('\n');
    (tern_writing.write_all(line.as_bytes()).await).expect("the far end speaks");

    let told = said_holding("tern says lane01 is stuck in").await;
    assert!(
        told.contains("so its presence is kept without it"),
        "what the log says of the word let go: {told}"
    );
    until(&skiff, |store| holds(store, "lane01")).await;
    assert_eq!(
        stuck_read(&skiff, "lane01"),
        None,
        "no word past the most is kept"
    );
}

// A presence the store refuses while its session still stands here
// is held and put again once it ends here. The other end says such a
// session once, so the put that lands carries the word its node said
// last, come since the presence was first refused.
#[tokio::test(start_paused = true)]
async fn a_presence_held_to_put_again_is_put_with_the_word_its_node_said_last() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    skiff.start_here("moved", json!({"session": "moved"}), true);
    kestrel.start_here("moved", json!({"session": "moved"}), true);
    kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| holds(store, "zz-after")).await;

    // A link's passes run in turn and say the sessions in the order
    // of their ids, so once the later one is here the word was heard.
    let said = word("hold a0 has run 45 s");
    kestrel.say_stuck("moved", Some(&said));
    kestrel.start_here("zz-later", json!({"session": "zz-later"}), true);
    until(&skiff, |store| holds(store, "zz-later")).await;
    assert_eq!(
        stuck_read(&skiff, "moved"),
        None,
        "none is read beside the session while it stands here"
    );

    skiff.start_here("moved", json!({"session": "moved"}), false);
    until(&skiff, |store| lives_on(store, "moved", "kestrel")).await;
    until(&skiff, |store| stuck_read(store, "moved").is_some()).await;
    assert_eq!(
        stuck_read(&skiff, "moved"),
        Some(said),
        "the word said while it was held"
    );
}

// Three machines: kestrel, a worker, says its node's word to skiff,
// the home node that links it, and skiff passes it on to tern beside
// the stub it tells of kestrel's session, and beside no other stub;
// taken back on kestrel, it goes on tern.
#[tokio::test(start_paused = true)]
async fn a_home_node_passes_on_the_word_of_a_session_it_relays_beside_its_stub_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
    kestrel.start_here("kest01", shown("kest01", "K1K1K1"), true);
    kestrel.start_here("kest02", shown("kest02", "K2K2K2"), true);
    let said = word("hold a0 has run 45 s");
    kestrel.say_stuck("kest01", Some(&said));
    let _to_kestrel = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
    let _to_tern = home_linked(&skiff, &tern, "tern", false, dir.path());

    until(&tern, |store| {
        lives_on(store, "kest02", "skiff") && stuck_read(store, "kest01").is_some()
    })
    .await;
    assert_eq!(
        stuck_read(&tern, "kest01").as_ref(),
        Some(&said),
        "the word tern reads beside skiff's stub of kestrel's session"
    );
    assert_eq!(
        stuck_read(&tern, "kest02"),
        None,
        "and beside the stub of the one kestrel's node says nothing of"
    );
    assert_eq!(
        stuck_read(&skiff, "kest01").as_ref(),
        Some(&said),
        "as skiff keeps it of kestrel"
    );

    kestrel.say_stuck("kest01", None);
    until(&tern, |store| stuck_read(store, "kest01").is_none()).await;
    assert!(
        lives_on(&tern, "kest01", "skiff"),
        "the stub stands on tern without the word"
    );
}

/// A stand-in for kestrel's node, for as long as it is held.
pub(super) type Node = tokio::task::JoinHandle<()>;

/// A stand-in for kestrel's node at `socket`. It takes a link's asks
/// and keeps them, as a node does of its own end. To a client that
/// opens in the daemon interface and asks a watch of the sessions it
/// says `first`, then each line given to what it answers with, until
/// it ends. All else it refuses. Ended, it hangs up on every client.
pub(super) fn watched_node(
    socket: &std::path::Path,
    first: Value,
) -> (Node, mpsc::UnboundedSender<Value>) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (say, said) = mpsc::unbounded_channel::<Value>();
    let said = Arc::new(tokio::sync::Mutex::new(said));
    let node = tokio::spawn(async move {
        let mut asked = tokio::task::JoinSet::new();
        while let Ok((stream, _)) = listener.accept().await {
            let (first, said) = (first.clone(), Arc::clone(&said));
            asked.spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let opened: Value = serde_json::from_str(&line).unwrap_or_default();
                if opened["ask"] == "hello" {
                    let Ok(Some(line)) = lines.next_line().await else {
                        return;
                    };
                    let watch: Value = serde_json::from_str(&line).unwrap_or_default();
                    if watch["ask"] != "watch" || watch["kind"] != "session" {
                        return;
                    }
                    let mut said = said.lock().await;
                    let mut next = Some(first);
                    while let Some(line) = next {
                        let line = format!("{line}\n");
                        if writing.write_all(line.as_bytes()).await.is_err() {
                            return;
                        }
                        next = said.recv().await;
                    }
                    return;
                }
                let carry = serde_json::from_str::<crate::wire::Request>(&line);
                let carries = matches!(carry, Ok(crate::wire::Request::Carry { .. }));
                let reply: Reply = if carries {
                    Ok(Response::Carrying)
                } else {
                    Err(format!("not a request this node answers: {line}"))
                };
                let mut answer = serde_json::to_vec(&reply).expect("a reply");
                answer.push(b'\n');
                let _ = writing.write_all(&answer).await;
                // A link's asks are kept until the node ends.
                while carries && matches!(lines.next_line().await, Ok(Some(_))) {}
            });
        }
    });
    (node, say)
}

/// A session's record as a node's watch says one, running `here` or
/// not, `stuck` where the node says so.
fn record(session: &str, here: bool, stuck: Option<&Value>) -> Value {
    let mut record = json!({
        "key": format!("session:{session}"), "kind": "session", "heard": 1_000,
        "here": here, "state": "busy",
    });
    if let Some(stuck) = stuck {
        record["stuck"] = stuck.clone();
    }
    record
}

/// Skiff's store and kestrel's, kestrel running two sessions that
/// wait, and the two words a node may say of them.
fn two_that_wait() -> ((Memory, Memory), (Value, Value)) {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    kestrel.start_here("kest01", lane("kest01", "waits"), true);
    kestrel.start_here("kest02", lane("kest02", "waits"), true);
    let words = (word("hold a0 has run 45 s"), word("hold b1 has run 45 s"));
    ((skiff, kestrel), words)
}

/// Kestrel's end of a link skiff dialled, run over `kestrel` apart
/// from kestrel's node at `node`, as SSH starts it, and skiff's end of
/// that link over `skiff`.
pub(super) fn dialled_by_skiff(
    dir: &std::path::Path,
    node: PathBuf,
    (kestrel, skiff): (&Memory, &Memory),
) -> [tokio::task::JoinHandle<io::Result<()>>; 2] {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let (store, starting) = (kestrel.clone(), dialled_starting(dir, node));
    let apart = tokio::spawn(async move {
        let end = connection(reading, writing);
        run(store, &member("kestrel"), end, None, Some(starting))
            .await
            .map(|_| ())
    });
    [apart, end(skiff, "skiff", far)]
}

// An end the other machine dialled runs in a process of its own, and
// its node's word is in the node's memory alone. Such an end reads
// the node's records of the sessions: what the first answer of its
// watch says of each session that runs here, and each change after.
#[tokio::test(start_paused = true)]
async fn an_end_apart_from_its_node_tells_what_the_nodes_records_say_its_sessions_are_stuck_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let ((skiff, kestrel), (first, other)) = two_that_wait();
    let records = json!({"id": 1, "records": [
        record("kest01", true, Some(&first)),
        record("kest02", true, None),
    ]});
    let (_node, says) = watched_node(&socket, records);
    let _link = dialled_by_skiff(dir.path(), socket, (&kestrel, &skiff));

    until(&skiff, |store| {
        holds(store, "kest02") && stuck_read(store, "kest01").is_some()
    })
    .await;
    assert_eq!(
        (stuck_read(&skiff, "kest01"), stuck_read(&skiff, "kest02")),
        (Some(first), None),
        "what the watch's first answer said of each"
    );

    // As a watch says a change: the fields that moved, one dropped
    // as null.
    let changed = json!({"id": 1, "gone": [], "changed": [
        {"key": "session:kest01", "stuck": null},
        {"key": "session:kest02", "stuck": other},
    ]});
    says.send(changed).expect("the node says it");
    until(&skiff, |store| {
        stuck_read(store, "kest01").is_none() && stuck_read(store, "kest02").is_some()
    })
    .await;
    assert_eq!(
        stuck_read(&skiff, "kest02"),
        Some(other),
        "the word come since"
    );
}

// The word is its node's judgement and never outlives the node: a
// watch that ends takes every word back, said once in the log, and
// the first answer of the watch a node next keeps is all that node
// says, in place of what the end held before.
#[tokio::test(start_paused = true)]
async fn an_end_apart_keeps_no_word_past_its_node_and_takes_the_next_nodes_first_answer_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let ((skiff, kestrel), (first, other)) = two_that_wait();
    let records = json!({"id": 1, "records": [
        record("kest01", true, Some(&first)),
        record("kest02", true, None),
    ]});
    let (node, _says) = watched_node(&socket, records);
    let _link = dialled_by_skiff(dir.path(), socket.clone(), (&kestrel, &skiff));
    until(&skiff, |store| stuck_read(store, "kest01").is_some()).await;

    goes(node, &socket).await;
    until(&skiff, |store| stuck_read(store, "kest01").is_none()).await;
    let told = said_holding("keeps no watch of its sessions").await;
    assert!(
        told.contains("tells no session stuck until one stands again"),
        "what the log says of the watch that ended: {told}"
    );

    let records = json!({"id": 1, "records": [
        record("kest01", true, None),
        record("kest02", true, Some(&other)),
    ]});
    let (_node, _says) = watched_node(&socket, records);
    until(&skiff, |store| stuck_read(store, "kest02").is_some()).await;
    assert_eq!(
        (stuck_read(&skiff, "kest01"), stuck_read(&skiff, "kest02")),
        (None, Some(other)),
        "what the next node's first answer said of each, and nothing from before"
    );
    let unread: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("keeps no watch of its sessions"))
        .collect();
    assert_eq!(
        unread.len(),
        1,
        "said once while no watch stood: {unread:?}"
    );
}

// The end apart mirrors its own machine's sessions alone. What its
// node's record says of a session that runs elsewhere is that
// machine's word, heard by the node, and is never said as this one's.
#[tokio::test(start_paused = true)]
async fn an_end_apart_says_no_word_its_nodes_record_holds_of_a_session_that_runs_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let ((skiff, kestrel), (first, other)) = two_that_wait();
    let records = json!({"id": 1, "records": [
        record("kest01", false, Some(&first)),
        record("kest02", true, Some(&other)),
    ]});
    let (_node, _says) = watched_node(&socket, records);
    let _link = dialled_by_skiff(dir.path(), socket, (&kestrel, &skiff));

    until(&skiff, |store| {
        holds(store, "kest01") && stuck_read(store, "kest02").is_some()
    })
    .await;
    assert_eq!(
        (stuck_read(&skiff, "kest01"), stuck_read(&skiff, "kest02")),
        (None, Some(other)),
        "none of the one the record says runs elsewhere, beside the one that runs here"
    );
}

// A session says its own body, and a key of that body is the
// session's word. One named `stuck` there is no node's word: it
// stays a field of the body, and no end reads the session stuck by
// it, since only a node says so.
#[tokio::test(start_paused = true)]
async fn a_key_named_stuck_in_a_sessions_own_body_is_never_read_as_its_nodes_word() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let mut body = lane("kest01", "waits");
    body["stuck"] = word("what the session says of itself");
    kestrel.start_here("kest01", body, true);
    kestrel.start_here("kest02", lane("kest02", "waits"), true);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    // A link says the sessions in the order of their ids.
    until(&skiff, |store| holds(store, "kest02")).await;

    assert!(holds(&skiff, "kest01"), "the session crossed");
    assert_eq!(
        (stuck_read(&kestrel, "kest01"), stuck_read(&skiff, "kest01")),
        (None, None),
        "what each machine reads it stuck on, its node having said nothing"
    );
}

// A node may say a word as the session's own, for a cause no node
// finds. An end keeps what it hears whole and unread, so one that
// knows neither whose word `session` is nor that cause loses
// nothing: the presence, its body's own key and the word all cross.
#[tokio::test(start_paused = true)]
async fn a_word_said_as_the_sessions_own_crosses_a_link_whole_beside_its_presence() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let said = json!({"why": "peer-silent", "since": 1_797_000_000_000_i64, "by": "session",
                      "of": "[a1b2c3d4] to KESTREL"});
    let mut body = lane("kest01", "waits");
    body["stuck"] = said.clone();
    kestrel.start_here("kest01", body, true);
    kestrel.say_stuck("kest01", Some(&said));
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| stuck_read(store, "kest01").is_some()).await;

    assert_eq!(
        stuck_read(&skiff, "kest01"),
        Some(said.clone()),
        "the word skiff reads beside kestrel's session, as kestrel's node said it"
    );
    let kept = skiff.presences();
    let one = (kept.iter().find(|one| one.session == "kest01")).expect("the session stands");
    assert_eq!(
        (&one.body["stuck"], &one.body["doing"]),
        (&said, &json!("waits")),
        "and the body kept of it, its own key and the rest as the session said them"
    );
}
