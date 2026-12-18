//! A join carried to its holder through a pipe: a terminal on another
//! machine says a join's frames into a stream, the stream's far end is
//! piped to the holder, and the holder hears what a terminal beside it
//! would have said. No window opens from a machine whose link another
//! machine dialled while every join is an SSH of the terminal's own,
//! and a join said in the link's frames would wait out each stall of
//! a node's one thread.

use std::fs;
use std::path::Path;
use std::time::Duration;

use rustix::fs::{FlockOperation, flock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use crate::hold::attach::{SIZE_UNSAID, join_through};
use crate::hold::piped::piped;
use crate::hold::{Held, Said, Size, socket};

/// How long a case waits on what should come at once.
const SOON: Duration = Duration::from_secs(30);

/// A record in `dir` of a hold `id` whose holder counts no joins, as
/// one held since before holders counted is.
fn holds_uncounted(dir: &Path, id: &str) {
    let one = Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: std::process::id(),
        parked: false,
        since: "2026-12-17T22:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&one).expect("a record");
    fs::write(dir.join(format!("{id}.json")), record).expect("it is written");
}

/// The marks of joins of `id` in `dir`, and whether each is still
/// locked by its join.
fn marks(dir: &Path, id: &str) -> Vec<bool> {
    let entries = fs::read_dir(dir).expect("the folder is read");
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with(&format!("{id}.")) && name.ends_with(".join")
        })
        .map(|entry| {
            let mark = fs::File::open(entry.path()).expect("a mark opens");
            flock(&mark, FlockOperation::NonBlockingLockShared).is_err()
        })
        .collect()
}

// The whole road but the machines between: a terminal's end says a
// join into one end of a stream, the other end is piped to the
// holder, and the holder reads each frame as said and is read back.
#[tokio::test]
async fn a_join_said_through_a_pipe_reaches_its_holder_frame_for_frame() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = socket(dir.path(), "ab12");
    let listener = tokio::net::UnixListener::bind(&at).expect("a holder listens");
    let wider = Size {
        rows: 40,
        cols: 120,
    };
    let holding = async {
        let (mut stream, _) = listener.accept().await.expect("joined");
        let mut said = Vec::new();
        while said.len() < 3 {
            let frame = Said::read(&mut stream).await.expect("a frame is read");
            said.push(frame.expect("three frames are said"));
        }
        stream.write_all(b"shown").await.expect("it shows");
        said
    };
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (from_far, to_far) = tokio::io::split(far);
    let piping = piped(&at, from_far, to_far);
    let (tell, sizes) = mpsc::unbounded_channel();
    tell.send(wider).expect("a new size is told");
    let mut shown = Vec::new();
    let joining = join_through(
        tokio::io::split(near),
        SIZE_UNSAID,
        None,
        &b"k"[..],
        &mut shown,
        sizes,
    );
    let all = async { tokio::join!(holding, piping, joining) };
    let (said, piped, joined) = tokio::time::timeout(SOON, all)
        .await
        .expect("the holder lets go, and so do the pipe and the join");

    assert_eq!(
        said,
        [
            Said::Size(SIZE_UNSAID),
            Said::Size(wider),
            Said::Typed(b"k".to_vec())
        ],
        "the holder hears what a terminal beside it would have said"
    );
    assert!(
        piped.is_ok(),
        "the pipe ends as its holder lets go: {piped:?}"
    );
    assert!(joined.is_ok(), "and the join with it: {joined:?}");
    assert_eq!(shown, b"shown", "what the holder showed is shown");
}

// A window that dropped must not read as one still joined: the pipe's
// near end gone, its holder is left at once.
#[tokio::test]
async fn a_pipe_whose_near_end_went_leaves_its_holder() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = socket(dir.path(), "ab12");
    let listener = tokio::net::UnixListener::bind(&at).expect("a holder listens");
    let holding = async {
        let (mut stream, _) = listener.accept().await.expect("joined");
        let mut rest = Vec::new();
        stream.read_to_end(&mut rest).await.expect("it is left");
        rest
    };
    let piping = piped(&at, &b"typed"[..], tokio::io::sink());
    let both = async { tokio::join!(holding, piping) };
    let (rest, piped) = tokio::time::timeout(SOON, both)
        .await
        .expect("the holder is left once nothing more comes in");

    assert_eq!(rest, b"typed", "all that came in went to the holder first");
    assert!(piped.is_ok(), "a near end gone is no fault: {piped:?}");
}

// A session that lost its window must read as one that did, so a
// join through a pipe is counted as any join is.
#[tokio::test]
async fn a_join_through_a_pipe_is_marked_for_as_long_as_it_lasts() {
    let dir = tempfile::tempdir().expect("a folder");
    holds_uncounted(dir.path(), "ab12");
    let at = socket(dir.path(), "ab12");
    let listener = tokio::net::UnixListener::bind(&at).expect("a holder listens");
    let (near, far) = tokio::io::duplex(1024);
    let (from_far, to_far) = tokio::io::split(far);
    let folder = dir.path().to_owned();
    let holding = async move {
        let (mut stream, _) = listener.accept().await.expect("joined");
        let mut byte = [0; 1];
        stream.read_exact(&mut byte).await.expect("a byte comes");
        let marked = marks(&folder, "ab12");
        drop(stream);
        marked
    };
    let mut near = near;
    let typing = async {
        near.write_all(b"k").await.expect("a key goes in");
        near
    };
    let piping = piped(&at, from_far, to_far);
    let all = async { tokio::join!(holding, piping, typing) };
    let (marked, piped, _near) = tokio::time::timeout(SOON, all)
        .await
        .expect("the holder lets go");

    assert!(
        piped.is_ok(),
        "the pipe ends as its holder lets go: {piped:?}"
    );
    assert_eq!(marked, [true], "one mark, locked, while it is joined");
    // The lock goes as the join's file closes, and a process this
    // one starts meanwhile holds a copy of that file until it runs
    // its own program: so the mark is waited on, never read once.
    let left = async {
        while marks(dir.path(), "ab12") != [false] {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let left = tokio::time::timeout(SOON, left).await;
    assert!(left.is_ok(), "and let go once the join is over");
}
