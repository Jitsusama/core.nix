//! A start the other end asks while this machine's node is away, as
//! it is for the seconds a take of a build restarts it.
//!
//! The owner's seat, 9 December 2026 (82e4f99f, ruled ce94ba22): a
//! start asked of a room in the seconds its node restarted was
//! refused at once, «its node didn't answer: no node answers at …»,
//! though nothing of it had left the room's link, and its asker
//! lost the session to a restart it could not see. The room's link
//! runs apart from its node and sees it come back, so it holds the
//! start until then, no longer than most askers wait, and hands it
//! on once; from 10 December only a start that names itself
//! (bfa76e77). The numbers are spelt here as they are ruled, so
//! these tests name nothing that came with the hold.
//!
//! Long because its cases all stand on the one node and the one
//! dialled link the helpers below make, and split they would each
//! make them again; a case of what comes next goes in a file beside.

use super::*;

/// When kestrel's node heard each start relayed to it, on the link's
/// clock.
pub(super) type Relayed = mpsc::UnboundedReceiver<tokio::time::Instant>;

/// A node at `socket` that takes a link's asks and keeps them, as
/// kestrel's does, and answers each start relayed to it as started
/// on kestrel, telling when it heard it. All else it refuses. Ended,
/// it hangs up on every link.
fn node_at(socket: &std::path::Path) -> (tokio::task::JoinHandle<()>, Relayed) {
    let (node, relayed, _took) = node_that(socket, true, true);
    (node, relayed)
}

/// Each time a node of these tests took a link's asks, told once it
/// had answered so.
pub(super) type Took = mpsc::UnboundedReceiver<()>;

/// A node at `socket` as [`node_at`] makes one, but one that refuses
/// a link's asks unless it `carries`, as a node does of an end it
/// can't prove its own, and that hangs up on a start relayed to it,
/// answering nothing, unless it `answers`.
pub(super) fn node_that(
    socket: &std::path::Path,
    carries: bool,
    answers: bool,
) -> (tokio::task::JoinHandle<()>, Relayed, Took) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, relayed) = mpsc::unbounded_channel();
    let (taking, took) = mpsc::unbounded_channel();
    let node = tokio::spawn(async move {
        let mut asked = tokio::task::JoinSet::new();
        while let Ok((stream, _)) = listener.accept().await {
            let (heard, taking) = (heard.clone(), taking.clone());
            asked.spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let reply: Reply = match serde_json::from_str(&line) {
                    Ok(crate::wire::Request::Relayed { .. }) => {
                        let _ = heard.send(tokio::time::Instant::now());
                        if !answers {
                            return;
                        }
                        Ok(Response::Started(Started {
                            machine: "kestrel".to_owned(),
                            held: "asked".to_owned(),
                            folder: PathBuf::new(),
                            attach: Vec::new(),
                            ..Started::default()
                        }))
                    }
                    Ok(crate::wire::Request::Carry { .. }) if carries => Ok(Response::Carrying),
                    Ok(crate::wire::Request::Carry { .. }) => {
                        Err("this node lets no such end carry its asks".to_owned())
                    }
                    _ => Err(format!("not a request this node answers: {line}")),
                };
                let carries = matches!(reply, Ok(Response::Carrying));
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
                if carries {
                    let _ = taking.send(());
                }
                // A link's asks are kept until the node ends.
                while carries && matches!(lines.next_line().await, Ok(Some(_))) {}
            });
        }
    });
    (node, relayed, took)
}

/// Ends `node`, whose socket goes with it, as a node that restarts
/// leaves none for the seconds it is away.
pub(super) async fn goes(node: tokio::task::JoinHandle<()>, socket: &std::path::Path) {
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
            within: None,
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
    asks_starts(&mut far, &[3], true).await;
    let answers = answered(&mut lines, asked, 1).await;
    let refused = no_node_at(&dir.path().join("node.sock"));
    let [(3, Err(named), after)] = answers.as_slice() else {
        panic!("it is refused: {answers:?}");
    };
    assert_eq!(
        named, &refused,
        "in the words a start with no node was always refused in"
    );
    assert!(
        (Duration::from_secs(25)..Duration::from_secs(26)).contains(after),
        "a start that names itself is held twenty-five seconds, inside the thirty most \
         askers wait: {after:?}"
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

// The owner's seat, 10 December 2026 (617ec9e9): the bound is to
// the handing and not to the node's return, since what an asker has
// to spare is counted from the handing. A node back a second before
// the bound is handed, a quarter second apart, only the starts whose
// turn comes by the bound, and the rest are refused at it. Asked of
// starts that name nothing until those were held no more (bfa76e77),
// and of starts that name themselves since.
#[tokio::test(start_paused = true)]
async fn a_held_start_whose_turn_comes_past_its_bound_is_refused_though_the_node_is_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2, 3, 4, 5, 6, 7, 8, 9], true).await;
    tokio::time::sleep_until(asked + Duration::from_secs(24)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    let answers = answered(&mut lines, asked, 8).await;
    let bound = Duration::from_secs(25);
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
        "and none past the twenty-five seconds: {heard:?}"
    );
}

// The owner's seat, 10 December 2026 (bfa76e77), on council 000007's
// read of #2190: an asker past every machine's room waits as little
// as a second, so a start that names nothing, held and handed on
// after its asker gave up, was a session nobody knew of. Nothing
// finds such a start again, so it is held no more.
#[tokio::test(start_paused = true)]
async fn a_start_that_names_nothing_is_refused_at_once_while_its_node_is_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], false).await;
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Err(why), after)] = answers.as_slice() else {
        panic!("it is refused: {answers:?}");
    };
    assert_eq!(
        why,
        &no_node_at(&dir.path().join("node.sock")),
        "in the words a start with no node was always refused in"
    );
    assert!(
        *after < Duration::from_secs(1),
        "and at once, as before any start was held: {after:?}"
    );
    // The node back well inside what a start was once held is handed
    // nothing of it.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(relayed.try_recv().is_err(), "its node never hears of it");
}

// Council 000007, 10 December 2026: a held start waited on its node
// TAKING the link's asks, so a node back at its socket that refused
// them, as a node does of an end it can't prove its own, held every
// start its whole bound with the node standing there, and then said
// it was away. A start is handed to the node over a connection of
// its own, whatever the node says of the link's asks: a node that
// answers at all is back.
#[tokio::test(start_paused = true)]
async fn a_node_back_that_refuses_the_links_asks_is_handed_a_held_start_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], true).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (_node, mut relayed, _took) = node_that(&dir.path().join("node.sock"), false, true);
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Ok(Response::Started(_)), after)] = answers.as_slice() else {
        panic!("the start is started by the node that came back: {answers:?}");
    };
    assert!(
        (Duration::from_secs(3)..Duration::from_secs(5)).contains(after),
        "as soon as the node answered the link at all: {after:?}"
    );
    assert!(relayed.recv().await.is_some(), "the node was handed it");
}

// Council 000007, 10 December 2026: a link can't tell a node that
// restarts from one that is gone, so each start asked of a machine
// whose node had stopped for good waited its whole bound in silence
// for the refusal it once had at once, and an asker with less to
// wait than that never heard it and so never passed the machine
// over. A node away a minute is not restarting: nothing is held for
// it.
#[tokio::test(start_paused = true)]
async fn a_node_away_a_minute_has_no_start_held_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    tokio::time::sleep(Duration::from_secs(61)).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], true).await;
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Err(why), after)] = answers.as_slice() else {
        panic!("it is refused: {answers:?}");
    };
    assert_eq!(
        why,
        &no_node_at(&dir.path().join("node.sock")),
        "in the words a start with no node was always refused in"
    );
    assert!(
        *after < Duration::from_secs(1),
        "and at once, though it names itself: {after:?}"
    );
}

// Council 000007's rows, 10 December 2026: what the page says most
// firmly of the hold had no test. Each case below pins one of them
// as #2190 left it.

// A start the node was asked may have begun, so it is never held,
// whatever came of it: a node that takes the start and goes without
// a word is asked it once, and the start is refused then and there.
#[tokio::test(start_paused = true)]
async fn a_start_the_node_was_asked_is_never_held_though_the_node_went_without_a_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (_node, mut relayed, _took) = node_that(&socket, true, false);
    let (mut lines, mut far) = dialled_by_skiff(dir.path(), socket).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[1], true).await;
    let answers = answered(&mut lines, asked, 1).await;
    let [(1, Err(why), after)] = answers.as_slice() else {
        panic!("a start its node hung up on is refused: {answers:?}");
    };
    assert!(
        why.starts_with("its node didn't answer: "),
        "in the words of a node that didn't answer: {why}"
    );
    assert!(
        *after < Duration::from_secs(1),
        "and at once, held for nothing: {after:?}"
    );
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(relayed.recv().await.is_some(), "the node was asked it");
    assert!(relayed.try_recv().is_err(), "once, and never again");
}

// Held once: a node that came back and went again before a held
// start's turn leaves that start refused, not held a second time.
#[tokio::test(start_paused = true)]
async fn a_held_start_whose_node_went_again_before_its_turn_is_refused_and_not_held_twice() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], true).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (node, mut relayed, mut took) = node_that(&socket, true, true);
    took.recv().await.expect("the node takes the link's asks");
    // Gone again inside the quarter second before the handing.
    goes(node, &socket).await;
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Err(why), after)] = answers.as_slice() else {
        panic!("the start finds no node again and is refused: {answers:?}");
    };
    assert_eq!(why, &no_node_at(&socket), "in the words it always was");
    assert!(
        (Duration::from_secs(3)..Duration::from_secs(5)).contains(after),
        "as its turn came, and not at the end of a second hold: {after:?}"
    );
    assert!(relayed.try_recv().is_err(), "no node heard of it");
}

// A node killed outright leaves its socket's file with nothing
// listening at it, which reads as no node as a socket gone does.
#[tokio::test(start_paused = true)]
async fn a_start_is_held_too_where_the_nodes_socket_stands_and_nothing_listens_at_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (node, _relayed) = node_at(&socket);
    let (mut lines, mut far) = dialled_by_skiff(dir.path(), socket.clone()).await;
    node.abort();
    let _ = node.await;
    assert!(socket.exists(), "its socket's file is left behind");
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2], true).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    std::fs::remove_file(&socket).expect("the node that starts clears the file");
    let (_node, mut relayed) = node_at(&socket);
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Ok(Response::Started(_)), after)] = answers.as_slice() else {
        panic!("the start is started once the node is back, not refused: {answers:?}");
    };
    assert!(
        *after >= Duration::from_secs(3),
        "and answered only then: {after:?}"
    );
    assert!(relayed.recv().await.is_some(), "the node was handed it");
}

// The hold is the link's: once the other end hangs up, a start held
// for it is handed to nobody, though the node comes back inside its
// bound.
#[tokio::test(start_paused = true)]
async fn a_start_held_as_its_link_ends_is_handed_to_no_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (lines, mut far) = linked_with_its_node_away(dir.path()).await;
    asks_starts(&mut far, &[2], true).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    drop((lines, far));
    tokio::time::sleep(Duration::from_secs(2)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(
        relayed.try_recv().is_err(),
        "the node, back, hears nothing of a start whose link is gone"
    );
}

// A link dialled while its node is away has had its asks taken by
// no node yet, and holds a start all the same until one takes them.
#[tokio::test(start_paused = true)]
async fn a_link_begun_while_its_node_is_away_holds_a_start_until_the_node_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (mut lines, mut far) = dialled_by_skiff(dir.path(), socket.clone()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[1], true).await;
    tokio::time::sleep(Duration::from_secs(8)).await;
    let (_node, mut relayed) = node_at(&socket);
    let answers = answered(&mut lines, asked, 1).await;
    let [(1, Ok(Response::Started(_)), after)] = answers.as_slice() else {
        panic!("the start is started once a node is there, not refused: {answers:?}");
    };
    assert!(
        *after >= Duration::from_secs(8),
        "and answered only then: {after:?}"
    );
    assert!(relayed.recv().await.is_some(), "the node was handed it");
}

// A place is given back as a held start ends, so eight more are held
// once eight were refused at their bound.
#[tokio::test(start_paused = true)]
async fn the_places_of_starts_refused_at_their_bound_hold_the_next_eight() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_starts(&mut far, &[2, 3, 4, 5, 6, 7, 8, 9], true).await;
    let first = answered(&mut lines, asked, 8).await;
    assert!(
        (first.iter()).all(|(_, reply, after)| reply.is_err() && *after >= Duration::from_secs(25)),
        "the first eight are refused at their bound: {first:?}"
    );
    let again = tokio::time::Instant::now();
    asks_starts(&mut far, &[12, 13, 14, 15, 16, 17, 18, 19], true).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    let answers = answered(&mut lines, again, 8).await;
    assert!(
        (answers.iter()).all(|(_, reply, _)| matches!(reply, Ok(Response::Started(_)))),
        "the next eight are held and started once the node is back: {answers:?}"
    );
    let mut heard = 0;
    while relayed.try_recv().is_ok() {
        heard += 1;
    }
    assert_eq!(heard, 8, "the node was handed those eight and no other");
}

// The owner's seat, 10 December 2026 (bfa76e77, on council 000007):
// the far end held a start twenty-five seconds whatever its asker
// waited, so an asker with less to wait was told it failed and the
// start began after. The asking end knows its asker's wait, so it
// says what is left of it on the start's frame, and the far end
// holds no start past that less ten seconds, which is what a node
// may take to begin one. The word is spelt here as it is ruled.

/// Skiff asks kestrel `ask` as a start, one that names itself where
/// `named`, whose asker waits `within` milliseconds more for its
/// answer, said on the frame as an end that knows the word says it.
async fn asks_a_start_waited_on(
    far: &mut WriteHalf<DuplexStream>,
    ask: u64,
    named: bool,
    within: u64,
) {
    let mut start: Start =
        serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
    start.once = named.then(|| format!("skiff-{ask}"));
    let asked: Frame =
        serde_json::from_value(json!({"Start": {"ask": ask, "start": start, "within": within}}))
            .expect("a start's frame");
    says(far, &[asked]).await;
}

#[tokio::test(start_paused = true)]
async fn a_start_is_held_no_longer_than_its_asker_says_it_waits_less_ten_seconds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_a_start_waited_on(&mut far, 2, true, 15_000).await;
    let answers = answered(&mut lines, asked, 1).await;
    let [(2, Err(why), after)] = answers.as_slice() else {
        panic!("it is refused: {answers:?}");
    };
    assert_eq!(
        why,
        &no_node_at(&dir.path().join("node.sock")),
        "in the words a start with no node was always refused in"
    );
    assert!(
        (Duration::from_secs(5)..Duration::from_secs(6)).contains(after),
        "an asker that waits fifteen seconds has its start held five, so its refusal \
         reaches it ten seconds before it gives up: {after:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_start_whose_asker_waits_ten_seconds_or_less_is_not_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_a_start_waited_on(&mut far, 2, true, 10_000).await;
    asks_a_start_waited_on(&mut far, 3, true, 1).await;
    let answers = answered(&mut lines, asked, 2).await;
    for (ask, reply, after) in &answers {
        assert_eq!(
            reply.as_ref().err(),
            Some(&no_node_at(&dir.path().join("node.sock"))),
            "start {ask} is refused in the words it always was"
        );
        assert!(
            *after < Duration::from_secs(1),
            "and at once, its asker having no time for a hold: {after:?}"
        );
    }
    // The node back three seconds on is handed neither, though each
    // names itself.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let (_node, mut relayed) = node_at(&dir.path().join("node.sock"));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(relayed.try_recv().is_err(), "its node never hears of them");
}

// A start that names nothing was held by no end from 10 December,
// since one handed on after its asker gave up was a session nobody
// knew of. Where its asker says how long it waits, that can't be:
// the hold ends ten seconds before the asker does.
#[tokio::test(start_paused = true)]
async fn a_start_that_names_nothing_is_held_where_its_asker_says_how_long_it_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_a_start_waited_on(&mut far, 2, false, 30_000).await;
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

// The asking end's half: the wait an asker gives a start is known
// only where it is asked, so the end that writes the start's frame
// says what is left of it there.
#[tokio::test]
async fn the_end_that_asks_a_start_says_how_long_its_asker_still_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far, asks) = skiff_asking_tern(dir.path(), realm("tern").hello()).await;
    let Frame::Start { start, .. } = start_of(0) else {
        panic!("a start");
    };
    let mut asking = std::pin::pin!(asks.ask_within("tern", *start, Duration::from_secs(40)));
    let asked = tokio::select! {
        biased;
        asked = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })) => asked,
        reply = &mut asking => panic!("tern was asked nothing: {reply:?}"),
    };
    let said = serde_json::to_value(asked.last()).expect("a frame is said");
    let within = said["Start"]["within"].as_u64();
    assert!(
        within.is_some_and(|within| (20_000..=40_000).contains(&within)),
        "the frame says what is left of its asker's forty seconds, in milliseconds: {said}"
    );
}

// An end another machine dialled is asked by its own node over the
// node's socket, so there the wait rides the node's line to the end,
// and the end says what is left of it on the frame as any asking end
// does.
#[tokio::test(start_paused = true)]
async fn a_dialled_end_says_on_a_starts_frame_the_wait_its_node_handed_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let listener = tokio::net::UnixListener::bind(&socket).expect("the node listens");
    let _node = tokio::spawn(async move {
        // Kestrel's node takes the link's asks and hands it one start
        // of its own, whose asker waits fifteen seconds more.
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                if !matches!(
                    serde_json::from_str(&line),
                    Ok(crate::wire::Request::Carry { .. })
                ) {
                    return;
                }
                let carrying = serde_json::to_string(&Reply::Ok(Response::Carrying));
                let handed = json!({
                    "ask": 1,
                    "asked": {"Start": {"work": {}, "command": ["pi"]}},
                    "within": 15_000,
                });
                let said = format!("{}\n{handed}\n", carrying.expect("a reply"));
                let _ = writing.write_all(said.as_bytes()).await;
                while matches!(lines.next_line().await, Ok(Some(_))) {}
            });
        }
    });
    let (mut lines, _far) = dialled_by_skiff(dir.path(), socket).await;
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let said = serde_json::to_value(heard.last()).expect("a frame is said");
    let within = said["Start"]["within"].as_u64();
    assert!(
        within.is_some_and(|within| (5_000..=15_000).contains(&within)),
        "the frame says what is left of the fifteen seconds its node handed it: {said}"
    );
}

// What was so before the asker's wait was said, and stays: the hold
// is twenty-five seconds at the most, however long an asker waits.
#[tokio::test(start_paused = true)]
async fn a_start_whose_asker_waits_long_is_held_twenty_five_seconds_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    let asked = tokio::time::Instant::now();
    asks_a_start_waited_on(&mut far, 2, true, 90_000).await;
    // A wait too long to count is read as any long one, and ends no
    // link.
    asks_a_start_waited_on(&mut far, 3, true, u64::MAX).await;
    let answers = answered(&mut lines, asked, 2).await;
    for (ask, reply, after) in &answers {
        assert_eq!(
            reply.as_ref().err(),
            Some(&no_node_at(&dir.path().join("node.sock"))),
            "start {ask} is refused in the words it always was"
        );
        assert!(
            (Duration::from_secs(25)..Duration::from_secs(26)).contains(after),
            "held twenty-five seconds and no longer: {after:?}"
        );
    }
}

// Council 000009 on pull 2208, 10 December 2026: the wait a start's
// frame says was counted from when the link's loop heard the start,
// and a frame waits its turn before that, behind whatever the loop
// is in. So a start that waited seven seconds to be heard was held
// seven seconds past its asker's wait less ten, and handed on after
// its asker gave up. It is counted from when its line was read.
#[tokio::test(start_paused = true)]
async fn a_starts_wait_is_counted_from_when_its_frame_was_read_not_heard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far) = linked_with_its_node_away(dir.path()).await;
    // Each of these is refused at once, and skiff reads no answer
    // yet: kestrel's end fills the pipe with them and stands in a
    // write, hearing nothing more. The clock stands still, so a
    // sleep ends only once every task waits: the end in its write.
    let many: Vec<u64> = (100..1_100).collect();
    asks_starts(&mut far, &many, false).await;
    tokio::time::sleep(Duration::from_millis(1)).await;
    let asked = tokio::time::Instant::now();
    asks_a_start_waited_on(&mut far, 2, true, 15_000).await;
    // And this one once the line is read off the pipe.
    tokio::time::sleep(Duration::from_millis(1)).await;
    tokio::time::advance(Duration::from_secs(7)).await;
    let answers = answered(&mut lines, asked, many.len() + 1).await;
    let Some((2, Err(_), after)) = answers.last() else {
        panic!(
            "the start that waited is refused last: {:?}",
            answers.last()
        );
    };
    assert!(
        *after < Duration::from_secs(8),
        "its asker had eight seconds left as it was heard, too little for a hold, so \
         it is refused then and not held five more: {after:?}"
    );
}
