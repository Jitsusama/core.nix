//! A carry's handover at a node's pace: the bytes of a handover's
//! file that go to a worker go ahead of every other file the node's
//! links send at that pace, and what the others keep of it.

use super::*;

/// The files of the child's handover a far end asks skiff for, each
/// six times as long as the child's README.
const HANDED: [&str; 4] = ["one.md", "two.md", "three.md", "four.md"];

/// How long after a piece reached it a far end's ask for the next
/// reaches skiff here: far longer than a trip there and back takes.
const NEXT_ASKED_AFTER: Duration = Duration::from_secs(1);

/// Where skiff keeps its quests in `dir`: the child given to tern to
/// write, its handover shared and holding each of [`HANDED`].
fn handing_over(dir: &std::path::Path) -> Places {
    let home = top_and_child(dir, None);
    home.give_to_write("tern", CHILD)
        .expect("the child given to tern to write");
    let handover = home.scratch.join(CHILD).join("handover/skiff");
    std::fs::create_dir_all(&handover).expect("the handover made");
    for name in HANDED {
        std::fs::write(handover.join(name), "0123456789".repeat(27)).expect("its file written");
    }
    home.offer(CHILD, &["handover".to_owned()])
        .expect("the child's handover shared");
    home
}

/// A pace of a hundred bytes a second for a person always there, so
/// each file here waits seconds on the bytes that went before it.
fn a_hundred_a_second() -> Arc<share_pace::Pace> {
    let rates = share_pace::Rates {
        here: 6_000,
        away: None,
    };
    Arc::new(share_pace::Pace::new(rates, Box::new(There)))
}

/// skiff's end of a link with `far`, a worker's link when `worker`,
/// sharing what `shared` keeps at the pace beside it, as two links of
/// one node share both; what is given back is the far end.
fn skiff_with(
    far: &'static str,
    worker: bool,
    shared: (Places, Arc<share_pace::Pace>),
) -> (FarLines, WriteHalf<DuplexStream>) {
    let (near, other) = tokio::io::duplex(1 << 16);
    let (far_reading, far_writing) = tokio::io::split(other);
    tokio::spawn(async move {
        let (home, pace) = shared;
        let (reading, writing) = tokio::io::split(near);
        let made = Connection {
            worker,
            ..connection(reading, writing)
        };
        let skiff = keyed(realm("skiff"), far);
        let paced = (Some(home), Some(pace));
        Box::pin(run_paced(
            Memory::default(),
            &skiff,
            made,
            paced,
            (None, None),
        ))
        .await
    });
    (BufReader::new(far_reading).lines(), far_writing)
}

/// A far end's asks for each of `handed` from its start.
fn asks_for(handed: &[&str]) -> Vec<Frame> {
    let asks = handed.iter().map(|name| {
        Frame::Share(Say::Want {
            quest: CHILD.to_owned(),
            file: format!("scratch/handover/skiff/{name}"),
            at: Some(0),
        })
    });
    asks.collect()
}

/// What tern says as its link with skiff opens where it declares
/// itself a worker.
fn a_worker_opens() -> Vec<Frame> {
    let mut worker = tern_undeclared();
    worker.declared = Some(declares(true));
    let mut said = tern_opens().to_vec();
    said.push(Frame::Machine(Box::new(worker)));
    said
}

/// What osprey says as its link with skiff opens, and its ask for
/// the child's README.
fn osprey_opens_and_asks() -> [Frame; 3] {
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let hello = Frame::Hello(realm("osprey").hello());
    [hello, have, want_readme(CHILD)]
}

/// Whether `frame` carries the file `name` of the child's handover.
fn carries_handed(frame: &Frame, name: &str) -> bool {
    matches!(frame, Frame::Share(Say::File { file, .. }) if file.ends_with(name))
}

/// What skiff has said over `lines` by now and no more: nothing still
/// to come is waited for past a millisecond of the link's clock.
async fn heard_so_far(lines: &mut FarLines) -> Vec<Frame> {
    let mut heard = Vec::new();
    let no_longer = Duration::from_millis(1);
    while let Ok(line) = tokio::time::timeout(no_longer, lines.next_line()).await {
        let line = line.expect("the pipe reads").expect("the link stands");
        heard.push(serde_json::from_str(&line).expect("a frame"));
    }
    heard
}

// A session carried off a paced machine waited on its log and its
// scratch while the same two files crossed to another machine of
// the person's, which only keeps them: every link of a node sends
// its files on one allowance, each asking as its file comes up, so
// each piece sent that machine was time the session's waited beside
// it. A worker is sent a carry's files only where the carry goes to
// it, so the bytes of a handover that go to one go first, and
// another link's file waits on them. It is never kept waiting for
// good: one byte of it goes for every fifteen of the handover's,
// which the third file here brings. The link's clock stands still,
// so each file goes when the pace says and no sooner.
#[tokio::test]
async fn a_handovers_bytes_go_to_a_worker_ahead_of_another_links_file_which_keeps_a_share() {
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (home, pace) = (handing_over(dir.path()), a_hundred_a_second());
    let (mut tern, mut terns) = skiff_with("tern", true, (home.clone(), Arc::clone(&pace)));
    let (mut osprey, mut ospreys) = skiff_with("osprey", false, (home, pace));
    says(&mut terns, &a_worker_opens()).await;
    says(&mut terns, &asks_for(&HANDED)).await;
    heard_until(&mut tern, |frame| carries_handed(frame, HANDED[0])).await;

    // The handover's first file has gone, and osprey asks for the
    // child's README.
    says(&mut ospreys, &osprey_opens_and_asks()).await;
    heard_until(&mut tern, |frame| carries_handed(frame, HANDED[2])).await;
    let early = heard_so_far(&mut osprey).await;
    assert!(
        !early.iter().any(|frame| carries_of(frame, CHILD)),
        "osprey's file waits while the handover's first three files go to tern, the \
         worker: {early:?}"
    );

    heard_until(&mut osprey, |frame| carries_of(frame, CHILD)).await;
    let late = heard_so_far(&mut tern).await;
    assert!(
        !late.iter().any(|frame| carries_handed(frame, HANDED[3])),
        "and it goes ahead of the handover's fourth, having waited out fifteen bytes of \
         the handover for each of its own: {late:?}"
    );
}

// The machine a handover goes to asks for its next piece once the
// last has reached it, a trip there and back later, and none of the
// handover is due to go meanwhile. Another link's file doesn't take
// that gap for the handover's end and go into it: it waits a moment
// more, and is behind the next piece when that is asked for. Here
// the worker asks for the handover's second file a second after its
// first went, and no more of the handover has gone than keeps
// osprey's file waiting.
#[tokio::test]
async fn another_links_file_still_waits_a_moment_after_a_handovers_bytes_went_to_a_worker() {
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (home, pace) = (handing_over(dir.path()), a_hundred_a_second());
    let (mut tern, mut terns) = skiff_with("tern", true, (home.clone(), Arc::clone(&pace)));
    let (mut osprey, mut ospreys) = skiff_with("osprey", false, (home, pace));
    says(&mut terns, &a_worker_opens()).await;
    says(&mut terns, &asks_for(&HANDED[..1])).await;
    heard_until(&mut tern, |frame| carries_handed(frame, HANDED[0])).await;

    says(&mut ospreys, &osprey_opens_and_asks()).await;
    // Nothing of the handover is asked for meanwhile, on the link's
    // clock, which stands still but for this.
    tokio::time::sleep(NEXT_ASKED_AFTER).await;
    says(&mut terns, &asks_for(&HANDED[1..2])).await;
    heard_until(&mut tern, |frame| carries_handed(frame, HANDED[1])).await;
    let by_then = heard_so_far(&mut osprey).await;
    assert!(
        !by_then.iter().any(|frame| carries_of(frame, CHILD)),
        "osprey's file went into the second between the handover's first file and tern's \
         ask for its second, ahead of that second: {by_then:?}"
    );
}

// A machine that is no worker is sent a quest's handover as it is
// sent the rest of the quest, to keep, whichever machine a carry goes
// to. Its copy is no carry's, so another link's file asks the pace
// as it comes up and waits on those bytes only what the pace owes.
#[tokio::test]
async fn a_handovers_bytes_sent_a_machine_that_is_no_worker_hold_no_other_links_file_back() {
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (home, pace) = (handing_over(dir.path()), a_hundred_a_second());
    let (mut tern, mut terns) = skiff_with("tern", false, (home.clone(), Arc::clone(&pace)));
    let (mut osprey, mut ospreys) = skiff_with("osprey", false, (home, pace));
    says(&mut terns, &tern_opens()).await;
    says(&mut terns, &asks_for(&HANDED)).await;
    heard_until(&mut tern, |frame| carries_handed(frame, HANDED[0])).await;

    says(&mut ospreys, &osprey_opens_and_asks()).await;
    heard_until(&mut osprey, |frame| carries_of(frame, CHILD)).await;
    let by_then = heard_so_far(&mut tern).await;
    assert!(
        !by_then.iter().any(|frame| carries_handed(frame, HANDED[2])),
        "osprey's file goes ahead of the handover's third, which was asked of the pace \
         after it: {by_then:?}"
    );
}
