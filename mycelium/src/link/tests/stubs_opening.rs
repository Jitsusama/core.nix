//! Which stubs a home node's link tells a worker as the link opens,
//! and of a machine the worker links itself.
//!
//! A worker says with its machine which machines tell it their
//! sessions themselves, and a home node tells it no stub of those: it
//! holds each of their sessions by that machine's own word, and
//! refuses a stub of one. Home's node, as one worker's link was made
//! again, told that worker some 350 stubs in a second and heard each
//! refused: the stubs went in the pass made as the link opened, a
//! frame ahead of the worker's machine, and a machine of more than 64
//! sessions kept its stubs whatever the worker held of it.
//!
//! And that an end another machine dialled, a process apart from
//! its node, tells stubs where it is started as relaying.

use super::*;

/// How many looks a home end waits on a worker that says nothing
/// behind its Have before it tells the worker stubs unheard, as
/// `stubs::spared` sets it.
const LOOKS: u32 = 5;

/// A link of skiff's, a home node holding `skiff`, with kestrel, a
/// worker that opened it saying `hello`; and what kestrel then
/// writes and reads.
async fn opened_by(
    skiff: &Memory,
    dir: &std::path::Path,
    hello: Hello,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    WriteHalf<DuplexStream>,
    tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) {
    let (skiff_end, far_reading, mut far_writing) = home_over(skiff.clone(), true, dir);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far_writing, &[Frame::Hello(hello), have]).await;
    (skiff_end, far_writing, BufReader::new(far_reading).lines())
}

/// Kestrel's machine, saying it links `links` itself.
fn kestrel_linking(links: &[&str]) -> Frame {
    linking(
        &facts::measure("kestrel", &facts::Sources::nowhere()),
        links,
    )
}

/// How many of `heard` say a session of wren's ended.
fn wrens_ended(heard: &[Frame]) -> usize {
    let of_wren =
        |frame: &&Frame| matches!(frame, Frame::Ended { session } if session.starts_with("wren"));
    heard.iter().filter(of_wren).count()
}

/// What kestrel hears until a session newly living on gull is told
/// it, two looks from now: all the link said of what came before.
async fn heard_through_gull(
    skiff: &Memory,
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) -> Vec<Frame> {
    time_passes(2 * LOOK_EVERY).await;
    given_a_session(skiff, "gull01", "gull");
    heard_until(lines, |frame| presence_of(frame, "gull01")).await
}

/// What one of two ends says the other, each run as a link runs it
/// and holding a session of its own, up to its first frame behind
/// its Have: `tapped` names the end read and `other` the one it
/// speaks to, which is passed each frame as it is read.
async fn said_through_its_have(tapped: &'static str, other: &'static str) -> Vec<Frame> {
    let (near, far) = (Memory::default(), Memory::default());
    near.start_here("near01", json!({"session": "near01"}), true);
    far.start_here("far01", json!({"session": "far01"}), true);
    let (near_pipe, near_tap) = tokio::io::duplex(1 << 16);
    let (far_pipe, far_tap) = tokio::io::duplex(1 << 16);
    let _ends = (end(&near, tapped, near_pipe), end(&far, other, far_pipe));
    let (said, mut answered) = tokio::io::split(near_tap);
    let (mut answers, mut passed) = tokio::io::split(far_tap);
    let _back = tokio::spawn(async move { tokio::io::copy(&mut answers, &mut answered).await });
    let mut lines = BufReader::new(said).lines();
    let mut heard = Vec::new();
    let (mut had, mut behind) = (false, false);
    while !behind {
        let line = tokio::time::timeout(PATIENCE, lines.next_line())
            .await
            .expect("the end speaks in time")
            .expect("the pipe reads")
            .expect("the end says a frame more");
        let frame = serde_json::from_str::<Frame>(&line).expect("a frame");
        says(&mut passed, std::slice::from_ref(&frame)).await;
        behind = had;
        had |= matches!(frame, Frame::Have { .. });
        heard.push(frame);
    }
    heard
}

#[tokio::test]
async fn the_first_frame_an_end_says_behind_its_have_is_its_machine() {
    // Proves, over two ends run as a link runs them, what the wait
    // on a worker's first word stands on: an end says its machine
    // right behind its Have. A frame said between the two ends the
    // wait a frame early, and a link made again is told each stub
    // its worker refuses.
    for (tapped, other) in [("skiff", "kestrel"), ("kestrel", "skiff")] {
        let heard = said_through_its_have(tapped, other).await;

        assert!(
            matches!(heard.last(), Some(Frame::Machine(_))),
            "{tapped} says its machine right behind its Have, and said {heard:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_worker_of_an_older_build_keeps_the_stubs_of_a_linked_machine_past_sixty_four() {
    // Proves a worker whose hello doesn't say it keeps `many` of a
    // worker's sessions is held to the fewer it keeps: a machine it
    // links that holds one more than those keeps its stubs, since
    // that machine tells it no more of them itself.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(stubs::MOST_FROM + 1);
    let hello = Hello {
        many: false,
        ..realm("kestrel").hello()
    };
    let (_skiff_end, mut far_writing, mut lines) = opened_by(&skiff, dir.path(), hello).await;
    says(&mut far_writing, &[kestrel_linking(&[])]).await;
    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "wren063")).await;

    says(&mut far_writing, &[kestrel_linking(&["wren"])]).await;
    heard.extend(heard_through_gull(&skiff, &mut lines).await);

    assert_eq!(
        wrens_ended(&heard),
        0,
        "an end that keeps the fewer keeps the stubs of a machine past them: {heard:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_worker_that_says_no_facts_is_told_its_stubs_as_its_link_opens() {
    // Proves an end that never says its machine, by its hello, is
    // waited on for none: its stubs go in the pass made as its link
    // opens.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(1);
    let hello = Hello {
        facts: false,
        ..realm("kestrel").hello()
    };
    let opened = tokio::time::Instant::now();
    let (_skiff_end, _far_writing, mut lines) = opened_by(&skiff, dir.path(), hello).await;
    heard_until(&mut lines, |frame| presence_of(frame, "wren000")).await;
    let took = opened.elapsed();

    assert!(
        took < LOOK_EVERY,
        "its stubs wait on no look, and were told {took:?} after it opened"
    );
}

#[tokio::test(start_paused = true)]
async fn a_worker_that_says_a_session_behind_its_have_is_told_its_stubs_as_that_is_heard() {
    // Proves the stubs wait on what an end says right behind its
    // Have, where its machine goes, and on nothing after: one that
    // says a session of its own there is told its stubs as that is
    // heard, with no look waited on.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(1);
    let opened = tokio::time::Instant::now();
    let (_skiff_end, mut far_writing, mut lines) =
        opened_by(&skiff, dir.path(), realm("kestrel").hello()).await;
    says(&mut far_writing, &[present("lane01")]).await;
    heard_until(&mut lines, |frame| presence_of(frame, "wren000")).await;
    let took = opened.elapsed();

    assert!(
        took < LOOK_EVERY,
        "its stubs wait on no look, and were told {took:?} after it opened"
    );
}

#[tokio::test(start_paused = true)]
async fn a_worker_that_keeps_many_is_told_no_stub_of_a_linked_machine_of_sixty_five() {
    // Proves a worker that says it keeps `many` of a worker's
    // sessions is spared the stubs of a machine it links that holds
    // more than 64 and no more than those many: that machine tells
    // it each of them itself, so each stub was refused there.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(stubs::MOST_FROM + 1);
    let (_skiff_end, mut far_writing, mut lines) =
        opened_by(&skiff, dir.path(), realm("kestrel").hello()).await;
    says(&mut far_writing, &[kestrel_linking(&[])]).await;
    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "wren063")).await;

    says(&mut far_writing, &[kestrel_linking(&["wren"])]).await;
    heard.extend(heard_through_gull(&skiff, &mut lines).await);

    assert_eq!(
        wrens_ended(&heard),
        stubs::MOST_FROM,
        "each stub told of a machine it links, of 65 sessions, ends there: {heard:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_home_end_tells_a_worker_no_stub_before_it_hears_which_machines_the_worker_links() {
    // Proves the stubs a worker is told wait for its machine, said a
    // frame behind its Have: one of a machine the worker links
    // itself is never told, so none is refused there and none is
    // said ended, and one of a machine it doesn't link is told once
    // the worker's machine is heard.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(1);
    let (_skiff_end, mut far_writing, mut lines) =
        opened_by(&skiff, dir.path(), realm("kestrel").hello()).await;
    says(&mut far_writing, &[kestrel_linking(&["wren"])]).await;
    let heard = heard_through_gull(&skiff, &mut lines).await;

    let of_wren = |frame: &&Frame| {
        presence_of(frame, "wren000")
            || matches!(frame, Frame::Ended { session } if session == "wren000")
    };
    let said: Vec<&Frame> = heard.iter().filter(of_wren).collect();
    assert!(
        said.is_empty(),
        "nothing is said of a session whose machine the worker links itself: {said:?}"
    );
    assert!(
        heard.iter().any(|frame| presence_of(frame, "tern01")),
        "a session of a machine it doesn't link is told it: {heard:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_worker_that_never_says_its_machine_is_told_its_stubs_after_five_looks() {
    // Proves the wait on a worker's machine is bounded: an end whose
    // hello says it says its machine, and that says nothing at all
    // behind its Have, is told its stubs unheard once five looks
    // came by, and no sooner.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(1);
    let opened = tokio::time::Instant::now();
    let (_skiff_end, _far_writing, mut lines) =
        opened_by(&skiff, dir.path(), realm("kestrel").hello()).await;
    heard_until(&mut lines, |frame| presence_of(frame, "wren000")).await;
    let took = opened.elapsed();

    assert!(
        ((LOOKS - 1) * LOOK_EVERY..(LOOKS + 2) * LOOK_EVERY).contains(&took),
        "its stubs are told at the fifth look after it opened, and were {took:?} after"
    );
}

// An end of a link another machine dialled runs apart from its
// node, in a process SSH started. Started as relaying, it tells a
// machine that is no worker a stub of a worker's session, as an end
// the node keeps does: nothing else of how it runs keeps one back.
#[tokio::test]
async fn an_end_another_machine_dialled_tells_it_a_workers_session_where_it_relays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
    kestrel.start_here(
        "kest01",
        json!({"session": "kest01", "addresses": ["K1K1K1"], "groups": []}),
        true,
    );
    let _to_kestrel = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
    let starting = Starting {
        relays: true,
        ..dialled_starting(dir.path(), dir.path().join("node.sock"))
    };
    let (near, pipe) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = skiff.clone();
    let _skiffs_end = tokio::spawn(async move {
        let dialled = connection(reading, writing);
        run(store, &member("skiff"), dialled, None, Some(starting)).await
    });
    let _terns_end = end(&tern, "tern", pipe);
    let told = |store: &Memory| {
        let mut all = store.presences().into_iter();
        all.find(|presence| presence.session == "kest01")
    };
    until(&tern, |store| told(store).is_some()).await;
    let stub = told(&tern).expect("the worker's session, told");
    assert_eq!(
        stub.body[stubs::RELAYED_FROM],
        "kestrel",
        "as a stub, which names the machine it lives on: {:?}",
        stub.body
    );
}
