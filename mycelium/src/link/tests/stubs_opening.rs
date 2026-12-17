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

use super::*;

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
