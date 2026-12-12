//! What a link a newer one takes over leaves of its machine, and
//! what the newer link owes it.
//!
//! On 12 December 2026 ten links to rooms ended inside a quarter of
//! an hour, each as the tunnel under it reached its twelfth hour,
//! and each was made anew within seconds. Every one read meanwhile
//! as a room lost: its sessions out of reach, its record unready, a
//! drop counted against its link. A link made anew while the old
//! one stands takes it over, which is how a link is to move to a
//! fresh tunnel before the old one ends; and until that day a link
//! taken over laid every mark of a drop as it left, for the newer
//! link to take off a moment on. These hold a takeover to laying
//! none, at either machine, and hold the marks to being laid all the
//! same where they are owed: by a newer link that ends before it
//! stands, and by an older one whose newer link asked too long ago
//! to be waiting yet, or asked and is gone. And they hold a takeover
//! to dropping what the machine's node alone said, as a drop does.
//!
//! The last holds the older end, where it runs apart from its node,
//! to asking that node no more once it let its machine's claim go.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::*;

/// The ends of one link, skiff's first.
type Ends = (
    tokio::task::JoinHandle<io::Result<()>>,
    tokio::task::JoinHandle<io::Result<()>>,
);

/// Whether `store` holds `session` as one `machine` carries, in reach.
pub(super) fn carries(store: &Memory, session: &str, machine: &str) -> bool {
    store.presences().iter().any(|one| {
        one.session == session
            && one.elsewhere.as_deref() == Some(machine)
            && one.unreachable_since.is_none()
    })
}

/// Whether `store` reads `machine` as out of reach: a session it
/// carries marked so, or its record unready.
fn out_of_reach(store: &Memory, machine: &str) -> bool {
    let marked = store
        .presences()
        .iter()
        .any(|one| one.elsewhere.as_deref() == Some(machine) && one.unreachable_since.is_some());
    let unready = (store.machines().iter())
        .any(|one| one.name == machine && one.state == Readiness::Unreachable);
    marked || unready
}

/// Skiff and kestrel, each with a session of its own, and the ends
/// of a link between them that stands: each carries the other's
/// session.
async fn standing() -> (Memory, Memory, Ends) {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    skiff.start_here("harbor", json!({"session": "harbor"}), true);
    kestrel.start_here("walgit", json!({"session": "walgit"}), true);
    let first = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| carries(store, "walgit", "kestrel")).await;
    until(&kestrel, |store| carries(store, "harbor", "skiff")).await;
    (skiff, kestrel, first)
}

/// Looks at `store` as it stands each time a change it tells is
/// heard from now on, and keeps whether any look read `machine` as
/// out of reach. A mark laid and taken off before the look's turn
/// comes passes unseen, so a case counts the link's endings as
/// well, which stay.
pub(super) fn watched(store: &Memory, machine: &'static str) -> Arc<AtomicBool> {
    let seen = Arc::new(AtomicBool::new(false));
    let (store, saw) = (store.clone(), Arc::clone(&seen));
    let mut changes = store.changes().expect("a memory store tells its changes");
    tokio::spawn(async move {
        while changes.changes.recv().await.is_some() {
            if out_of_reach(&store, machine) {
                saw.store(true, Ordering::Relaxed);
            }
        }
    });
    seen
}

/// Waits for `older`, an end of a link with `machine`, to end as one
/// a newer link with it took over.
pub(super) async fn taken_over(older: tokio::task::JoinHandle<io::Result<()>>, machine: &str) {
    let ended = tokio::time::timeout(PATIENCE, older)
        .await
        .expect("the older end lets its claim go in time")
        .expect("the older end runs to its end");
    assert!(
        ended
            .as_ref()
            .is_err_and(|why| taken_over_by(why) == Some(machine)),
        "the older end leaves as one a newer link with {machine} took over: {ended:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_a_newer_one_takes_over_lays_no_mark_of_a_drop() {
    let (skiff, kestrel, (first, first_far)) = standing().await;
    let at_skiff = watched(&skiff, "kestrel");
    let at_kestrel = watched(&kestrel, "skiff");

    let _second = linked(&skiff, &kestrel, 1 << 16);
    taken_over(first, "kestrel").await;
    taken_over(first_far, "skiff").await;
    // A session begun since crosses only by the newer link, so once
    // skiff holds it that link stands and every mark is as it stays.
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;

    assert!(
        !at_skiff.load(Ordering::Relaxed),
        "skiff read kestrel out of reach while its newer link took over"
    );
    assert!(
        !at_kestrel.load(Ordering::Relaxed),
        "kestrel read skiff out of reach while its newer link took over"
    );
    assert_eq!(
        (skiff.endings("kestrel", 0), kestrel.endings("skiff", 0)),
        (0, 0),
        "a takeover counted as a drop of the link, at skiff and at kestrel"
    );
    assert!(
        carries(&skiff, "walgit", "kestrel"),
        "skiff still carries kestrel's session, in reach: {:?}",
        skiff.presences()
    );
    assert!(
        carries(&kestrel, "harbor", "skiff"),
        "kestrel still carries skiff's session, in reach: {:?}",
        kestrel.presences()
    );
}

/// Skiff's end of a newer link with kestrel, as far as its hello,
/// given `starting` by its node where it has one, and what its far
/// end reads and writes: that end has said it is kestrel and no
/// more.
async fn newer(
    skiff: &Memory,
    starting: Option<Starting>,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    WriteHalf<DuplexStream>,
) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = skiff.clone();
    let second = tokio::spawn(async move {
        let skiff = member("skiff");
        run(store, &skiff, connection(reading, writing), None, starting).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut far_lines = BufReader::new(far_reading).lines();
    let hello = [Frame::Hello(member("kestrel").hello())];
    let ((), heard) = tokio::join!(says(&mut far_writing, &hello), far_lines.next_line());
    assert!(
        matches!(heard, Ok(Some(_))),
        "skiff's newer end says its hello: {heard:?}"
    );
    (second, far_lines, far_writing)
}

/// Holds that skiff counts one drop of its link with kestrel and
/// reads kestrel's session out of reach, `why` saying whose marks
/// those are.
fn marked_once(skiff: &Memory, why: &str) {
    assert_eq!(skiff.endings("kestrel", 0), 1, "{why}");
    assert!(
        out_of_reach(skiff, "kestrel"),
        "and skiff reads kestrel out of reach: {:?}",
        skiff.presences()
    );
    assert!(
        !carries(skiff, "walgit", "kestrel"),
        "and kestrel's session no longer reads in reach: {:?}",
        skiff.presences()
    );
}

#[tokio::test(start_paused = true)]
async fn a_newer_link_that_ends_before_it_stands_lays_the_marks_the_older_left_it() {
    let (skiff, _kestrel, (first, _first_far)) = standing().await;
    // The newer link is one kestrel dialled, whose end asks its node
    // before it stands. A node that takes the call and says nothing
    // holds it there: let in, with kestrel's claim, its end unmade.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let listener = tokio::net::UnixListener::bind(&node).expect("the node binds");
    let starting = dialled_starting(dir.path(), node);
    let (second, _far_lines, _far_writing) = newer(&skiff, Some(starting)).await;
    let _called = tokio::time::timeout(PATIENCE, listener.accept())
        .await
        .expect("the newer end calls its node in time")
        .expect("the node takes the call");
    taken_over(first, "kestrel").await;
    // It ends here, as one whose dial was dropped does.
    second.abort();
    let ended = second.await;
    assert!(
        ended
            .as_ref()
            .is_err_and(tokio::task::JoinError::is_cancelled),
        "the newer end is ended before it stands: {ended:?}"
    );

    marked_once(
        &skiff,
        "no link carries kestrel, so its link's drop is counted, and once",
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_asked_for_by_a_link_since_gone_marks_its_own_drop() {
    let (skiff, _kestrel, (first, _first_far)) = standing().await;
    // An ask as a newer link writes it, with no link behind it: one
    // that asked and ended inside the older link's look, as where
    // the path under its dial went as it was made.
    skiff.ask_at("kestrel", jiff::Timestamp::now().as_millisecond());
    taken_over(first, "kestrel").await;

    marked_once(
        &skiff,
        "no link took kestrel's claim up, so the older link's drop is counted, and once",
    );
}

#[tokio::test(start_paused = true)]
async fn a_takeover_drops_what_the_machines_node_alone_said() {
    let (skiff, _kestrel, (first, _first_far)) = standing().await;
    let mut told = facts::measure("kestrel", &facts::Sources::nowhere());
    told.attended = facts::Attended::ByAPerson;
    told.arrival_fence = facts::ArrivalFence::AsDeclared;
    skiff
        .put_machine(&told)
        .expect("a record of what kestrel's node said");
    // The newer link's far end never says its machine, as a node
    // started again that measures nothing: what stood in the record
    // may be the word of the run before.
    let (_second, mut far_lines, _far_writing) = newer(&skiff, None).await;
    taken_over(first, "kestrel").await;
    // What opens the newer link is written once its end is made.
    let opened = tokio::time::timeout(PATIENCE, far_lines.next_line()).await;
    assert!(
        matches!(opened, Ok(Ok(Some(_)))),
        "skiff's newer end opens its link: {opened:?}"
    );

    let words = (skiff.machines().into_iter())
        .find(|one| one.name == "kestrel")
        .map(|one| (one.attended, one.arrival_fence));
    assert_eq!(
        words,
        Some((facts::Attended::Untold, facts::ArrivalFence::Strict)),
        "kestrel's record kept what its node said before the newer link took over"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_asked_for_too_long_ago_marks_its_own_drop() {
    let (skiff, _kestrel, (first, _first_far)) = standing().await;
    // An ask six seconds old as it is first seen: its link waited
    // ten for the claim, and may have been refused and gone since.
    let asked = jiff::Timestamp::now().as_millisecond() - 6_000;
    skiff.ask_at("kestrel", asked);
    taken_over(first, "kestrel").await;

    marked_once(
        &skiff,
        "the link's drop is counted: no newer link is known to wait for its claim",
    );
}

/// A node at `socket` as kestrel's is while a newer link takes an
/// older one over: it takes the asks of the first end that asks to
/// carry them and of the second, hangs up on the first as the
/// second's take its place, and refuses each asking after those, as
/// a node does an end that holds no claim. How many it heard.
fn node_of_a_takeover(socket: &std::path::Path) -> Arc<AtomicUsize> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let heard = Arc::new(AtomicUsize::new(0));
    let (asked, newer) = (Arc::clone(&heard), Arc::new(tokio::sync::Notify::new()));
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (asked, newer) = (Arc::clone(&asked), Arc::clone(&newer));
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let carry = serde_json::from_str::<crate::wire::Request>(&line);
                if !matches!(carry, Ok(crate::wire::Request::Carry { .. })) {
                    return;
                }
                let turn = asked.fetch_add(1, Ordering::Relaxed);
                let reply: Reply = match turn {
                    0 | 1 => Ok(Response::Carrying),
                    _ => Err("this node lets no such end carry its asks".to_owned()),
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
                match turn {
                    0 => newer.notified().await,
                    1 => {
                        newer.notify_one();
                        while matches!(lines.next_line().await, Ok(Some(_))) {}
                    }
                    _ => {}
                }
            });
        }
    });
    heard
}

/// A link between skiff and kestrel that skiff dialled, kestrel's
/// end run apart from its node, whose socket is `node.sock` in
/// `dir`, as SSH starts it: its ends, skiff's first.
fn dialled(skiff: &Memory, kestrel: &Memory, dir: &std::path::Path) -> Ends {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(far);
    let starting = dialled_starting(dir, dir.join("node.sock"));
    let kestrel = kestrel.clone();
    let apart = tokio::spawn(async move {
        let far = connection(reading, writing);
        run(kestrel, &member("kestrel"), far, None, Some(starting))
            .await
            .map(|_| ())
    });
    (end(skiff, "skiff", near), apart)
}

// An end taken over lets its machine's claim go and leaves a second
// on. Its node had hung up on it as the newer end's asking took its
// place, so it asked the node again half a second on, was refused
// as an end that holds no claim, and said so in the log of the
// machine that dialled it: at every hand-on, of a link that had
// only moved. The newer end looks for the claim each quarter second
// and asks its node as it takes it; the node hangs up on the older
// end then, whose asking comes again half a second after that, and
// which leaves a second after its claim went. So the case is red
// for as long as the look and the half second together are the
// shorter; the node's count holds it whatever is said.
#[tokio::test(start_paused = true)]
async fn an_end_a_newer_link_takes_over_asks_its_node_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = node_of_a_takeover(&dir.path().join("node.sock"));
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    skiff.start_here("harbor", json!({"session": "harbor"}), true);
    kestrel.start_here("walgit", json!({"session": "walgit"}), true);
    let (first, first_far) = dialled(&skiff, &kestrel, dir.path());
    until(&skiff, |store| carries(store, "walgit", "kestrel")).await;
    until(&kestrel, |store| carries(store, "harbor", "skiff")).await;

    let _second = dialled(&skiff, &kestrel, dir.path());
    taken_over(first, "kestrel").await;
    taken_over(first_far, "skiff").await;

    let refused: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("can't carry its node's asks"))
        .collect();
    assert!(
        refused.is_empty(),
        "the end taken over said its node refused it: {refused:#?}"
    );
    let heard = asked.load(Ordering::Relaxed);
    assert_eq!(
        heard, 2,
        "kestrel's node heard {heard} askings, where the older end's first and the newer \
         end's are the two there are to hear"
    );
}
