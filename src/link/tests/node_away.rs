//! A start the other end asks while this machine's node is away, as
//! it is for the seconds a take of a build restarts it.
//!
//! The owner's seat, 9 December 2026 (82e4f99f, ruled ce94ba22): a
//! start asked of a room in the seconds its node restarted was
//! refused at once, «its node didn't answer: no node answers at …»,
//! though nothing of it had left the room's link, and its asker
//! lost the session to a restart it could not see. The room's link
//! runs apart from its node and sees it come back, so it holds the
//! start until then, no longer than every asker waits, and hands it
//! on once. The numbers are spelt here as they are ruled, so these
//! tests name nothing that came with the hold.

use super::*;

/// When kestrel's node heard each start relayed to it, on the link's
/// clock.
type Relayed = mpsc::UnboundedReceiver<tokio::time::Instant>;

/// A node at `socket` that takes a link's asks and keeps them, as
/// kestrel's does, and answers each start relayed to it as started
/// on kestrel, telling when it heard it. All else it refuses. Ended,
/// it hangs up on every link.
fn node_at(socket: &std::path::Path) -> (tokio::task::JoinHandle<()>, Relayed) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, relayed) = mpsc::unbounded_channel();
    let node = tokio::spawn(async move {
        let mut asked = tokio::task::JoinSet::new();
        while let Ok((stream, _)) = listener.accept().await {
            let heard = heard.clone();
            asked.spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let reply: Reply = match serde_json::from_str(&line) {
                    Ok(crate::wire::Request::Relayed { .. }) => {
                        let _ = heard.send(tokio::time::Instant::now());
                        Ok(Response::Started(Started {
                            machine: "kestrel".to_owned(),
                            held: "asked".to_owned(),
                            folder: PathBuf::new(),
                            attach: Vec::new(),
                        }))
                    }
                    Ok(crate::wire::Request::Carry { .. }) => Ok(Response::Carrying),
                    _ => Err(format!("not a request this node answers: {line}")),
                };
                let carries = matches!(reply, Ok(Response::Carrying));
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
                // A link's asks are kept until the node ends.
                while carries && matches!(lines.next_line().await, Ok(Some(_))) {}
            });
        }
    });
    (node, relayed)
}

/// Ends `node`, whose socket goes with it, as a node that restarts
/// leaves none for the seconds it is away.
async fn goes(node: tokio::task::JoinHandle<()>, socket: &std::path::Path) {
    node.abort();
    let _ = node.await;
    std::fs::remove_file(socket).expect("its socket goes with it");
}

/// Kestrel's end of a link skiff dialled, run apart from kestrel's
/// node at `node` as SSH starts it, once skiff has greeted it: what
/// skiff reads of it, and where skiff writes to it.
async fn dialled_by_skiff(
    dir: &std::path::Path,
    node: PathBuf,
) -> (FarLines, WriteHalf<DuplexStream>) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let starting = dialled_starting(dir, node);
    tokio::spawn(async move {
        let end = connection(reading, writing);
        run(
            Memory::default(),
            &realm("kestrel"),
            end,
            None,
            Some(starting),
        )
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

/// Skiff asks kestrel each of `asks` as a start, one that names
/// itself where `named`.
async fn asks_starts(far: &mut WriteHalf<DuplexStream>, asks: &[u64], named: bool) {
    for &ask in asks {
        let mut start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        start.once = named.then(|| format!("skiff-{ask}"));
        let asked = Frame::Start {
            ask,
            start: Box::new(start),
        };
        says(far, &[asked]).await;
    }
}

/// The next `count` answers kestrel gives to starts, each with its
/// ask and how long after `since` it came on the link's clock.
async fn answered(
    lines: &mut FarLines,
    since: tokio::time::Instant,
    count: usize,
) -> Vec<(u64, Reply, Duration)> {
    let mut answers = Vec::new();
    tokio::time::timeout(PATIENCE, async {
        while answers.len() < count {
            let line = lines.next_line().await.expect("the pipe reads");
            let line = line.expect("kestrel answers");
            if let Frame::Started { ask, reply } = serde_json::from_str(&line).expect("a frame") {
                answers.push((ask, reply, since.elapsed()));
            }
        }
    })
    .await
    .expect("kestrel answers each start");
    answers
}

/// Kestrel's link with skiff standing, its node at `socket` having
/// started one start for skiff and then gone away: what skiff reads
/// and writes.
async fn linked_with_its_node_away(dir: &std::path::Path) -> (FarLines, WriteHalf<DuplexStream>) {
    let socket = dir.join("node.sock");
    let (node, _relayed) = node_at(&socket);
    let (mut lines, mut far) = dialled_by_skiff(dir, socket.clone()).await;
    asks_starts(&mut far, &[1], true).await;
    let first = answered(&mut lines, tokio::time::Instant::now(), 1).await;
    assert!(
        matches!(first.as_slice(), [(1, Ok(Response::Started(_)), _)]),
        "a start asked while the node is there is started: {first:?}"
    );
    goes(node, &socket).await;
    (lines, far)
}

/// What a start is refused in where no node is at `socket` to take
/// it, as it was before any was held.
fn no_node_at(socket: &std::path::Path) -> String {
    format!(
        "its node didn't answer: no node answers at {}: No such file or directory (os error 2)",
        socket.display()
    )
}

#[tokio::test(start_paused = true)]
async fn a_start_asked_while_its_node_is_away_is_handed_on_once_the_node_is_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], true).await;
    // Away for three seconds, as a node that takes a build is.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Ok(Response::Started(started)), after)] = answers.as_slice() else {
        panic!("the start is started once the node is back, not refused: {answers:?}");
    };
    assert_eq!(started.machine, "kestrel", "by the node that came back");
    assert!(
        *after >= Duration::from_secs(3),
        "and answered only then: {after:?}"
    );
    assert!(relayed.recv().await.is_some(), "the node was handed it");
    assert!(relayed.try_recv().is_err(), "once, and no more");
}

#[tokio::test(start_paused = true)]
async fn a_start_is_held_no_longer_than_its_asker_waits_and_refused_as_it_always_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], false).await;
    asks_starts(&mut far, &[3], true).await;
    let answers = answered(&mut lines, asked, 2).await;
    let refused = no_node_at(&dir.path().join("node.sock"));
    let [(2, Err(unnamed), first), (3, Err(named), second)] = answers.as_slice() else {
        panic!("each is refused, the one that names nothing first: {answers:?}");
    };
    assert_eq!(
        (unnamed, named),
        (&refused, &refused),
        "each in the words a start with no node was always refused in"
    );
    assert!(
        (Duration::from_secs(15)..Duration::from_secs(16)).contains(first),
        "a start that names nothing is held fifteen seconds: {first:?}"
    );
    assert!(
        (Duration::from_secs(25)..Duration::from_secs(26)).contains(second),
        "and one that names itself twenty-five, inside the thirty its asker waits: {second:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn eight_starts_are_held_at_once_and_handed_on_a_quarter_second_apart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2, 3, 4, 5, 6, 7, 8, 9, 10], true).await;
    let over = answered(&mut lines, asked, 1).await;
    let [(_, Err(why), after)] = over.as_slice() else {
        panic!("one of the nine is refused while the eight are held: {over:?}");
    };
    assert_eq!(
        why,
        &no_node_at(&dir.path().join("node.sock")),
        "the ninth in the words a start with no node was always refused in"
    );
    assert!(
        *after < Duration::from_secs(5),
        "and at once, well before any held start's bound: {after:?}"
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    let answers = answered(&mut lines, asked, 8).await;
    assert!(
        (answers.iter()).all(|(_, reply, _)| matches!(reply, Ok(Response::Started(_)))),
        "the eight held are started once the node is back: {answers:?}"
    );
    let mut heard = Vec::new();
    while let Ok(at) = relayed.try_recv() {
        heard.push(at);
    }
    assert_eq!(heard.len(), 8, "the node was handed the eight and no more");
    assert!(
        (heard.windows(2))
            .all(|pair| pair[1].duration_since(pair[0]) >= Duration::from_millis(250)),
        "no two in the same quarter second, so a node just started isn't handed all at once: \
         {heard:?}"
    );
}

// The owner's seat, 10 December 2026 (617ec9e9): the fifteen seconds
// are to the handing and not to the node's return, since the five to
// spare are counted from the handing. A node back a second before
// the bound is handed, a quarter second apart, only the starts whose
// turn comes by the bound, and the rest are refused at it.
#[tokio::test(start_paused = true)]
async fn a_held_start_whose_turn_comes_past_its_bound_is_refused_though_the_node_is_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2, 3, 4, 5, 6, 7, 8, 9], false).await;
    tokio::time::sleep_until(asked + Duration::from_secs(14)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    let answers = answered(&mut lines, asked, 8).await;
    let bound = Duration::from_secs(15);
    let refused = no_node_at(&dir.path().join("node.sock"));
    let mut started = 0;
    for (ask, reply, after) in &answers {
        match reply {
            Ok(Response::Started(_)) => started += 1,
            Err(why) => {
                assert_eq!(why, &refused, "start {ask} in the words it always was");
                assert!(
                    (bound..bound + Duration::from_secs(1)).contains(after),
                    "start {ask} is refused at the bound, not before: {after:?}"
                );
            }
            Ok(other) => panic!("start {ask} is started or refused: {other:?}"),
        }
    }
    assert!(
        (1..=4).contains(&started),
        "those whose turn came in the last second are started, four at the most: {answers:?}"
    );
    let mut heard = Vec::new();
    while let Ok(at) = relayed.try_recv() {
        heard.push(at.duration_since(asked));
    }
    assert_eq!(
        heard.len(),
        started,
        "the node was handed those and no other"
    );
    assert!(
        heard.iter().all(|after| *after <= bound),
        "and none past the fifteen seconds: {heard:?}"
    );
}
