//! What an end that runs apart from its node says of that node's
//! sessions as the node goes, and as it answers again.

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
