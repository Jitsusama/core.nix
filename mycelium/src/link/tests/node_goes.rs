//! What an end that runs apart from its node says of that node's
//! sessions as the node goes, and as it answers again; and what
//! it weighs at a word of one session while the node stands.

use super::node_away::{goes, node_that};
use super::*;

/// How long the end of a session its node kept waits unsaid for
/// word that the node went.
const WAITS: Duration = Duration::from_secs(5);

/// The presence of `session` as kestrel's node keeps one it
/// presents itself, in its own process.
fn kept_by_its_node(session: &str) -> Value {
    json!({"session": session, "byNode": true})
}

/// Kestrel's end of a link skiff dialled, run apart from kestrel's
/// node at `node` over the store `kestrel`, skiff having said a
/// hello that `reads` word of a node gone or doesn't, and that it
/// has nothing: what skiff reads of it, and where skiff writes.
async fn dialled_over(
    kestrel: &Memory,
    dir: &std::path::Path,
    node: PathBuf,
    reads: bool,
) -> (FarLines, WriteHalf<DuplexStream>) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let (starting, store) = (dialled_starting(dir, node), kestrel.clone());
    tokio::spawn(async move {
        let end = connection(reading, writing);
        let ran = run(store, &realm("kestrel"), end, None, Some(starting)).await;
        ran.map(|_| ())
    });
    let (far_reading, mut far) = tokio::io::split(far);
    let lines = BufReader::new(far_reading).lines();
    let hello = Hello {
        away: reads,
        ..realm("skiff").hello()
    };
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far, &[Frame::Hello(hello), have]).await;
    (lines, far)
}

/// Each frame kestrel says up to and with the first that is the
/// `last` awaited, read as skiff reads them.
async fn said_until(lines: &mut FarLines, last: impl Fn(&Frame) -> bool) -> Vec<Frame> {
    let mut said = Vec::new();
    let read = tokio::time::timeout(PATIENCE, async {
        loop {
            let line = lines.next_line().await.expect("the pipe reads");
            let line = line.expect("kestrel says on");
            let frame: Frame = serde_json::from_str(&line).expect("a frame");
            let awaited = last(&frame);
            said.push(frame);
            if awaited {
                break;
            }
        }
    })
    .await;
    assert!(
        read.is_ok(),
        "kestrel said no such frame in time; it said: {said:?}"
    );
    said
}

/// Whether `frame` is the presence of `session`, whole.
fn presents(frame: &Frame, session: &str) -> bool {
    matches!(frame, Frame::Presence { session: said, .. } if said == session)
}

/// Whether `frame` says `session` ended.
fn ends(frame: &Frame, session: &str) -> bool {
    matches!(frame, Frame::Ended { session: said } if said == session)
}

/// Whether `frame` says kestrel's node gone, naming `session`.
fn names_away(frame: &Frame, session: &str) -> bool {
    matches!(frame, Frame::Away { sessions, .. } if sessions.iter().any(|said| said == session))
}

/// The sessions each `Away` among `said` names, in the order said.
fn named_away(said: &[Frame]) -> Vec<Vec<String>> {
    let named = |frame: &Frame| match frame {
        Frame::Away { sessions, .. } => Some(sessions.clone()),
        _ => None,
    };
    said.iter().filter_map(named).collect()
}

/// The presence of `session` as kestrel's node keeps it, which
/// says the `title`.
fn kept_titled(session: &str, title: &str) -> Value {
    json!({"session": session, "byNode": true, "title": title})
}

/// Whether `frame` is a presence that says the `title`.
fn says_title(frame: &Frame, title: &str) -> bool {
    matches!(frame, Frame::Presence { body, .. } if body["title"] == title)
}

/// Kestrel's link with skiff standing over the store `kestrel`,
/// its node at the socket in `dir` having taken the link's asks,
/// and skiff having read the presence of each of `sessions`, which
/// live on kestrel: the node, what skiff reads, and what holds the
/// link's far side open.
async fn linked_having_presented(
    kestrel: &Memory,
    dir: &std::path::Path,
    sessions: &[&str],
    reads: bool,
) -> (
    tokio::task::JoinHandle<()>,
    FarLines,
    WriteHalf<DuplexStream>,
) {
    let socket = dir.join("node.sock");
    let (node, _relayed, mut took) = node_that(&socket, true, true);
    let (mut lines, far) = dialled_over(kestrel, dir, socket, reads).await;
    let taken = tokio::time::timeout(PATIENCE, took.recv()).await;
    assert!(
        matches!(taken, Ok(Some(()))),
        "kestrel's node took none of the link's asks: {taken:?}"
    );
    for session in sessions {
        said_until(&mut lines, |frame| presents(frame, session)).await;
    }
    (node, lines, far)
}

/// Each of `sessions` lives no more, its presence one kestrel's
/// node kept in its process or one that ended in the same moment,
/// and the node goes, as one that stops lets its presences go a
/// moment ahead of its socket.
async fn goes_with(
    kestrel: &Memory,
    node: tokio::task::JoinHandle<()>,
    dir: &std::path::Path,
    sessions: &[(&str, Value)],
) {
    for (session, body) in sessions {
        kestrel.start_here(session, body.clone(), false);
    }
    goes(node, &dir.join("node.sock")).await;
}

// A worker's node that restarts takes the presences its own
// process kept with it, and its sessions say them again to the
// node that comes back, a few seconds to a minute on. An end that
// runs on through the restart can say such a session neither
// living nor ended, so it says the node gone and names it, and the
// far end ends nothing: said ended, each is carried out and comes
// back for every machine told. A session another process kept
// ended by itself, and is said so.
#[tokio::test(start_paused = true)]
async fn a_session_its_node_kept_is_named_in_an_away_as_the_node_goes_and_not_said_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let (kept, own) = (kept_by_its_node("lane01"), json!({"session": "lane02"}));
    kestrel.start_here("lane01", kept.clone(), true);
    kestrel.start_here("lane02", own.clone(), true);
    let sessions = ["lane01", "lane02"];
    let (node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &sessions, true).await;

    let before = now();
    goes_with(
        &kestrel,
        node,
        dir.path(),
        &[("lane01", kept), ("lane02", own)],
    )
    .await;
    let said = said_until(&mut lines, |frame| names_away(frame, "lane01")).await;
    assert_eq!(
        named_away(&said).concat(),
        ["lane01".to_owned()],
        "the sessions kestrel names as its node goes: {said:?}"
    );
    assert!(
        !said.iter().any(|frame| ends(frame, "lane01")),
        "the session its node kept was said ended: {said:?}"
    );
    assert!(
        said.iter().any(|frame| ends(frame, "lane02")),
        "the session another process kept, which ended, was not said so: {said:?}"
    );
    let Some(Frame::Away { since, .. }) = said.last() else {
        panic!("an away ends what was read: {said:?}");
    };
    // The link's clock runs ahead of the machine's here, so the
    // moment said may lie before the going by what the link waited.
    let waited = i64::try_from(PATIENCE.as_millis()).expect("a count of milliseconds");
    assert!(
        (before - waited..=now()).contains(since),
        "since when kestrel says its node went, which it did at {before}: {since}"
    );
}

// The node that comes back answers the end's asking, which the
// end says on, so the far end gives each session named its minute
// to say its presence. One that says it to the new node goes
// whole, as a session new to the link does: the end let go of all
// it had sent of it as it named it.
#[tokio::test(start_paused = true)]
async fn a_back_follows_the_nodes_answer_and_a_session_that_presents_again_goes_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let kept = kept_by_its_node("lane01");
    kestrel.start_here("lane01", kept.clone(), true);
    let (node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &["lane01"], true).await;
    goes_with(&kestrel, node, dir.path(), &[("lane01", kept.clone())]).await;
    said_until(&mut lines, |frame| names_away(frame, "lane01")).await;

    let before = now();
    let (_node, _relayed, _took) = node_that(&dir.path().join("node.sock"), true, true);
    let said = said_until(&mut lines, |frame| matches!(frame, Frame::Back { .. })).await;
    let Some(Frame::Back { at }) = said.last() else {
        panic!("a back ends what was read: {said:?}");
    };
    assert!(
        (before..=now()).contains(at),
        "when kestrel says its node answered, which it did after {before}: {at}"
    );
    assert!(
        !said.iter().any(|frame| ends(frame, "lane01")),
        "the session was said ended while its node was gone: {said:?}"
    );

    kestrel.start_here("lane01", kept, true);
    let said = said_until(&mut lines, |frame| presents(frame, "lane01")).await;
    assert!(
        !said.iter().any(|frame| ends(frame, "lane01")),
        "a session that says its presence to the node that came back was said ended: {said:?}"
    );
}

// A session its node kept that ends while the node stands ended
// by itself. Its end waits the few seconds in which word of the
// node's going would come, and is said then.
#[tokio::test(start_paused = true)]
async fn the_end_of_a_session_its_node_kept_is_said_a_few_seconds_on_where_the_node_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let kept = kept_by_its_node("lane01");
    kestrel.start_here("lane01", kept.clone(), true);
    let (_node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &["lane01"], true).await;

    kestrel.start_here("lane01", kept, false);
    let ended = tokio::time::Instant::now();
    let said = said_until(&mut lines, |frame| ends(frame, "lane01")).await;
    let after = ended.elapsed();
    assert!(
        (WAITS..WAITS + LOOK_EVERY * 3).contains(&after),
        "how long after it ended the session's end was said: {after:?}"
    );
    assert!(
        named_away(&said).is_empty(),
        "kestrel said its node gone while it stood: {said:?}"
    );
}

// A far end whose hello says no `away` reads neither word, and
// would hold a session named in one as living for as long as its
// link stood. It is said each end as it comes.
#[tokio::test(start_paused = true)]
async fn a_far_end_that_reads_no_away_is_said_each_end_at_once_as_the_node_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let kept = kept_by_its_node("lane01");
    kestrel.start_here("lane01", kept.clone(), true);
    let (node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &["lane01"], false).await;

    goes_with(&kestrel, node, dir.path(), &[("lane01", kept)]).await;
    let ended = tokio::time::Instant::now();
    let mut said = said_until(&mut lines, |frame| ends(frame, "lane01")).await;
    let after = ended.elapsed();
    assert!(
        after < WAITS,
        "how long after it went the session's end was said: {after:?}"
    );
    let (_node, _relayed, _took) = node_that(&dir.path().join("node.sock"), true, true);
    kestrel.start_here("lane02", json!({"session": "lane02"}), true);
    said.extend(said_until(&mut lines, |frame| presents(frame, "lane02")).await);
    let of_its_node = |frame: &&Frame| matches!(frame, Frame::Away { .. } | Frame::Back { .. });
    assert_eq!(
        said.iter().filter(of_its_node).count(),
        0,
        "kestrel said its node gone or back to an end that reads neither: {said:?}"
    );
}

// A worker's link with a worker beside it runs, at one of its two
// ends, apart from its node, and that end passed over every session
// it tells at each word of one: it may owe word of its node's going.
// While its node stands and no session's end waits unsaid it owes
// none, and weighs the one session that moved, as an end its node
// keeps does.
#[tokio::test(start_paused = true)]
async fn an_end_apart_from_a_node_that_stands_weighs_the_one_session_that_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let sessions = ["lane01", "lane02", "lane03", "lane04"];
    for session in sessions {
        kestrel.start_here(session, kept_titled(session, "a title"), true);
    }
    let (_node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &sessions, true).await;
    // A word of one waits out no pace from here on.
    time_passes(paced::PACE).await;
    built::taken("weighed");

    kestrel.start_here("lane01", kept_titled("lane01", "another title"), true);
    said_until(&mut lines, |frame| says_title(frame, "another title")).await;

    let weighed = built::taken("weighed");
    assert_eq!(
        weighed, 1,
        "one of four sessions moved while kestrel's node stood, and its end weighed \
         {weighed} to say it"
    );
}

// Whether its node keeps a session is a word of its presence, and
// may come in a word after its first that moves nothing else of
// who lives here. The end names the session as its node goes all
// the same, and says no end of it.
#[tokio::test(start_paused = true)]
async fn a_session_its_node_came_to_keep_in_a_later_word_is_named_as_the_node_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    kestrel.start_here("lane01", json!({"session": "lane01"}), true);
    let (node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &["lane01"], true).await;
    time_passes(paced::PACE).await;
    let kept = kept_titled("lane01", "kept");
    kestrel.start_here("lane01", kept.clone(), true);
    said_until(&mut lines, |frame| says_title(frame, "kept")).await;

    goes_with(&kestrel, node, dir.path(), &[("lane01", kept)]).await;
    let said = said_until(&mut lines, |frame| names_away(frame, "lane01")).await;
    assert!(
        !said.iter().any(|frame| ends(frame, "lane01")),
        "the session its node came to keep was said ended: {said:?}"
    );
}

// A word of one session, said while the node stands, leaves what
// the end knows of which sessions the node keeps: as the node goes
// after it, each is named and none is said ended.
#[tokio::test(start_paused = true)]
async fn a_word_of_one_session_ahead_of_the_node_going_leaves_each_it_kept_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let sessions = ["lane01", "lane02"];
    for session in sessions {
        kestrel.start_here(session, kept_titled(session, "a title"), true);
    }
    let (node, mut lines, _far) =
        linked_having_presented(&kestrel, dir.path(), &sessions, true).await;
    time_passes(paced::PACE).await;
    let moved = kept_titled("lane01", "another title");
    kestrel.start_here("lane01", moved.clone(), true);
    said_until(&mut lines, |frame| says_title(frame, "another title")).await;

    let other = kept_titled("lane02", "a title");
    let kept = [("lane01", moved), ("lane02", other)];
    goes_with(&kestrel, node, dir.path(), &kept).await;
    // Named in one word or in two, as the end came to read them.
    let named = std::cell::RefCell::new(Vec::new());
    let said = said_until(&mut lines, |frame| {
        if let Frame::Away { sessions: gone, .. } = frame {
            named.borrow_mut().extend(gone.iter().cloned());
        }
        named.borrow().len() == sessions.len()
    })
    .await;
    let mut named = named.into_inner();
    named.sort();
    assert_eq!(named, sessions, "those named as the node goes: {said:?}");
    let ended = |frame: &Frame| matches!(frame, Frame::Ended { .. });
    assert!(
        !said.iter().any(ended),
        "a session its node kept was said ended: {said:?}"
    );
}

// An end whose node is gone as its link opens knows none of that
// node's sessions, and its Have names none. It says the node gone
// first, so the far end takes that Have as one that can end
// nothing.
#[tokio::test(start_paused = true)]
async fn an_end_whose_node_is_gone_as_its_link_opens_says_so_ahead_of_its_have() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kestrel = Memory::default();
    let socket = dir.path().join("node.sock");
    let (mut lines, _far) = dialled_over(&kestrel, dir.path(), socket, true).await;

    let said = said_until(&mut lines, |frame| matches!(frame, Frame::Have { .. })).await;
    assert_eq!(
        named_away(&said),
        [Vec::<String>::new()],
        "what kestrel said of its node, gone, ahead of its Have: {said:?}"
    );
}
