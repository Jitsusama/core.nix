//! A far machine's living word of a session this machine holds.
//!
//! A lead's word of 9 December 2026: a session parked here, or living
//! here, that another machine's link keeps saying lives there is one
//! session held twice, and nothing said so. The store refuses that
//! word, and the end holds it among its unkept; one refused past the
//! while a link waits on a word moving between machines (106 seconds,
//! as long as the first machine's end may be held, no bound on a
//! carry), whose
//! body says the session lives there, is said to this machine's node,
//! as a set, each time the set changes. A refusal is also every carry
//! still on its way, so a word refused for less is none. These tests
//! hear it where an end runs apart from its node, as one another
//! machine dialled does, on the line that carries its node's asks.

use super::*;

/// What kestrel's node heard its link's end say on the line that
/// carries its asks, each line with when it came on the link's clock.
type Heard = mpsc::UnboundedReceiver<(tokio::time::Instant, Value)>;

/// The while a link waits on a refused word moving between machines,
/// as it is ruled, spelt here so these tests name nothing that came
/// with it.
const MOVES: Duration = Duration::from_secs(106);

/// A node at `socket` that takes a link's asks, as kestrel's does,
/// and tells each line that link writes it after, with when it came.
/// It refuses all else.
fn node_hearing(socket: &std::path::Path) -> Heard {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (hearing, heard) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let hearing = hearing.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let carries = matches!(
                    serde_json::from_str(&line),
                    Ok(crate::wire::Request::Carry { .. })
                );
                let reply: Reply = if carries {
                    Ok(Response::Carrying)
                } else {
                    Err(format!("not a request this node answers: {line}"))
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
                while carries && let Ok(Some(line)) = lines.next_line().await {
                    let line = serde_json::from_str(&line).unwrap_or(Value::Null);
                    let _ = hearing.send((tokio::time::Instant::now(), line));
                }
            });
        }
    });
    heard
}

/// Kestrel's end of a link skiff dialled, keeping what it hears in
/// `kestrel`, run apart from kestrel's node at `node` as SSH starts
/// it, once skiff has greeted it: what skiff reads of it, and where
/// skiff writes to it.
async fn dialled_by_skiff(
    kestrel: &Memory,
    dir: &std::path::Path,
    node: PathBuf,
) -> (FarLines, WriteHalf<DuplexStream>) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let starting = dialled_starting(dir, node);
    let store = kestrel.clone();
    tokio::spawn(async move {
        let end = connection(reading, writing);
        run(store, &realm("kestrel"), end, None, Some(starting))
            .await
            .map(|_| ())
    });
    let (far_reading, mut far) = tokio::io::split(far);
    let lines = BufReader::new(far_reading).lines();
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far, &[Frame::Hello(realm("skiff").hello()), have]).await;
    (lines, far)
}

/// Skiff's word of `session`, its body `body` with its id.
fn skiffs_word(session: &str, mut body: Value) -> Frame {
    body["session"] = json!(session);
    Frame::Presence {
        session: session.to_owned(),
        body,
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    }
}

/// The next line of the sessions held twice that kestrel's node hears
/// within `within`, with when it came, or none.
async fn twice_heard(heard: &mut Heard, within: Duration) -> Option<(tokio::time::Instant, Value)> {
    tokio::time::timeout(within, async {
        loop {
            let (at, line) = heard.recv().await.expect("the node hears on");
            if line.get("twice").is_some() {
                return (at, line);
            }
        }
    })
    .await
    .ok()
}

/// A kestrel holding a session living here, `lane-7`, and one parked
/// here this boot, `lane-9`, as a holder's park leaves it.
fn kestrel_holding() -> Memory {
    let kestrel = Memory::default();
    kestrel.start_here("lane-7", json!({"session": "lane-7"}), true);
    let parked = json!({"session": "lane-9", "state": "parked"});
    kestrel.start_here("lane-9", parked, false);
    kestrel
}

#[tokio::test(start_paused = true)]
async fn a_far_living_word_of_a_session_held_here_is_said_to_the_node_once_its_while_is_past() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let mut heard = node_hearing(&socket);
    let kestrel = kestrel_holding();
    let (_lines, mut far) = dialled_by_skiff(&kestrel, dir.path(), socket).await;
    let said = tokio::time::Instant::now();
    let living = |id| skiffs_word(id, json!({}));
    says(&mut far, &[living("lane-7"), living("lane-9")]).await;

    let (at, line) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the sessions held twice");
    assert_eq!(
        line,
        json!({"twice": ["lane-7", "lane-9"]}),
        "one living here and one parked here this boot, each said living by skiff"
    );
    let after = at - said;
    assert!(
        (MOVES..MOVES + Duration::from_secs(5)).contains(&after),
        "said once the while a link waits on a moving word is past, and soon: {after:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_far_word_that_says_its_session_parked_or_ended_there_is_no_session_held_twice() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let mut heard = node_hearing(&socket);
    let kestrel = kestrel_holding();
    kestrel.start_here("lane-8", json!({"session": "lane-8"}), true);
    let (_lines, mut far) = dialled_by_skiff(&kestrel, dir.path(), socket).await;
    let words = [
        skiffs_word("lane-9", json!({"state": "parked"})),
        skiffs_word("lane-8", json!({"ended": 1_796_500_000_000_i64})),
        skiffs_word("lane-7", json!({})),
    ];
    says(&mut far, &words).await;

    let (_, line) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the session held twice");
    assert_eq!(
        line,
        json!({"twice": ["lane-7"]}),
        "skiff's words of one parked there and one ended there are no living word"
    );
}

// A row of 10 December 2026, from a trace of the look for lost lanes:
// a home node's stub says its session lives on the machine it names,
// not on the one that told it, yet the store refuses it against a
// session held here as it does that machine's own word, and it is
// counted as one. So the machine named as holding the session twice
// may be one that only passed the stub on. Held as it stands: where
// two rooms that link only their home both hold a session, the stub
// home passes the room whose word it did not keep is the one word of
// the double that reaches a room (our councils 000102 and 000103).
#[tokio::test(start_paused = true)]
async fn a_far_stub_of_a_session_held_here_is_counted_as_its_tellers_own_living_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let mut heard = node_hearing(&socket);
    let kestrel = kestrel_holding();
    let (_lines, mut far) = dialled_by_skiff(&kestrel, dir.path(), socket).await;
    let stub = json!({"addresses": [], "groups": [], "relayedFrom": "tern"});
    says(&mut far, &[skiffs_word("lane-7", stub)]).await;

    let (_, line) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the session held twice");
    assert_eq!(
        line,
        json!({"twice": ["lane-7"]}),
        "skiff's stub of one tern holds is said as skiff's own word is"
    );
}

// Our council on the ended word's third head (000117, F59), 11
// December 2026: a pi that goes on to another session says the one it
// left ended and runs on, and this machine's store holds that id for
// as long as it does. Every far end is told the session ended, so a
// worker of another node may say the id, and that node's stub of it
// comes back here, where the store refuses it. Refused past the
// while, it was said to this machine's node as a session held twice,
// though here it is an id held and no session: it lives in one place
// at most.
#[tokio::test(start_paused = true)]
async fn a_far_stub_of_a_session_whose_own_word_here_says_it_ended_is_no_session_held_twice() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let mut heard = node_hearing(&socket);
    let kestrel = kestrel_holding();
    let left = json!({"session": "lane-8", "ended": 1_796_500_000_000_i64});
    kestrel.start_here("lane-8", left, true);
    let (_lines, mut far) = dialled_by_skiff(&kestrel, dir.path(), socket).await;
    let stub = || json!({"addresses": [], "groups": [], "relayedFrom": "tern"});
    let words = [skiffs_word("lane-8", stub()), skiffs_word("lane-7", stub())];
    says(&mut far, &words).await;

    let (_, line) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the session held twice");
    assert_eq!(
        line,
        json!({"twice": ["lane-7"]}),
        "the one whose own word here says it ended is held by its id alone"
    );
    let own = (kestrel.presences().into_iter()).find(|presence| presence.session == "lane-8");
    assert!(
        own.is_some_and(|presence| presence.elsewhere.is_none()),
        "and skiff's stub of it was refused: the id is kestrel's own still"
    );

    // It stays out as the set moves after.
    says(&mut far, &[skiffs_word("lane-9", json!({}))]).await;
    let (_, more) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears the set grow");
    assert_eq!(
        more,
        json!({"twice": ["lane-7", "lane-9"]}),
        "the ended id is left out at each look, not once"
    );

    // Standing here again, by a word of its own that says no end, it
    // is a session held twice as any other: what was gathered of its
    // end is read again as presence moves.
    kestrel.start_here("lane-8", json!({"session": "lane-8"}), true);
    let (_, all) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the one that stands again");
    assert_eq!(
        all,
        json!({"twice": ["lane-7", "lane-8", "lane-9"]}),
        "one that stands here again is held twice again"
    );
}

#[tokio::test(start_paused = true)]
async fn the_sessions_held_twice_are_said_again_only_as_they_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let mut heard = node_hearing(&socket);
    let kestrel = kestrel_holding();
    let (_lines, mut far) = dialled_by_skiff(&kestrel, dir.path(), socket).await;
    says(&mut far, &[skiffs_word("lane-7", json!({}))]).await;
    let (_, first) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the first");
    assert_eq!(first, json!({"twice": ["lane-7"]}), "one held twice");

    says(&mut far, &[skiffs_word("lane-9", json!({}))]).await;
    let (_, second) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears of the second");
    assert_eq!(
        second,
        json!({"twice": ["lane-7", "lane-9"]}),
        "the set is said whole as it grows"
    );

    // A word that moves but still says it lives there changes nothing.
    says(&mut far, &[skiffs_word("lane-7", json!({"cwd": "/w"}))]).await;
    let again = twice_heard(&mut heard, 2 * MOVES).await;
    assert_eq!(again, None, "the same set is said once");

    // Parked there, lane-7 is held twice no more.
    says(
        &mut far,
        &[skiffs_word("lane-7", json!({"state": "parked"}))],
    )
    .await;
    let (_, fewer) = twice_heard(&mut heard, 3 * MOVES)
        .await
        .expect("kestrel's node hears the set grow smaller");
    assert_eq!(
        fewer,
        json!({"twice": ["lane-9"]}),
        "a word that parks there takes its session out at once"
    );
}
