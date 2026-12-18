//! A window joined back: one on a machine whose link another machine
//! dialled waits at a socket of its own under a token, and what the
//! dialler runs there by its link key carries a stream to it. Return
//! on such a machine opens a dead window without it, since it has no
//! dial of the machine that holds the session.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::hold::back::{Awaited, back, is_a_token, socket};

/// How long a case waits on what should come at once.
const SOON: Duration = Duration::from_secs(30);

/// Whether a window that waits in `dir` takes the socket `at` away
/// inside [`SOON`], a new one waiting to look until one does. A
/// socket takes a connection for as long as any handle of its
/// listener is open, and a process started while one was holds a
/// handle of its own until it runs its own program: so a look made
/// the moment the last handle here is let go may find the socket
/// waited at, and the look after it finds it left. The pause
/// between looks doubles, to a second at most: a look leaves a
/// connection nobody takes in the queue of each window that waits
/// in `dir`, and a look at a queue that is full never ends.
async fn swept(dir: &Path, at: &Path) -> bool {
    let looked = async {
        let mut pause = Duration::from_millis(10);
        loop {
            drop(Awaited::bound_past(dir, Duration::ZERO).expect("a window waits to look"));
            if !at.exists() {
                break;
            }
            tokio::time::sleep(pause).await;
            pause = (pause * 2).min(Duration::from_secs(1));
        }
    };
    tokio::time::timeout(SOON, looked).await.is_ok()
}

// The window's end whole: what is said to the command the dialler
// runs reaches the window that waits by its token, and what the
// window says comes back out, until the window goes.
#[tokio::test]
async fn a_join_dialled_back_reaches_the_window_that_waits_by_its_token() {
    let dir = tempfile::tempdir().expect("a folder");
    let waiting = Awaited::bound(dir.path()).expect("a window waits");
    let token = waiting.token().to_owned();
    let (mut near, far) = tokio::io::duplex(1024);
    let (from_far, to_far) = tokio::io::split(far);
    let carrying = back(dir.path(), &token, "kestrel", from_far, to_far);
    let window = async {
        let joined = waiting.joined(SOON, "kestrel").await;
        let mut stream = joined.expect("it is joined back");
        stream.write_all(b"typed").await.expect("the window types");
        let mut shown = [0; 5];
        stream.read_exact(&mut shown).await.expect("it is shown");
        shown
    };
    let dialler = async {
        let mut typed = [0; 5];
        near.read_exact(&mut typed).await.expect("what was typed");
        near.write_all(b"shown").await.expect("the holder shows");
        let mut rest = Vec::new();
        near.read_to_end(&mut rest).await.expect("the window went");
        (typed, rest)
    };
    let all = async { tokio::join!(carrying, window, dialler) };
    let (carried, shown, (typed, rest)) = tokio::time::timeout(SOON, all)
        .await
        .expect("the window goes, and the carrying with it");

    assert!(is_a_token(&token), "{token:?} is shaped as a token");
    assert_eq!(&typed, b"typed", "what the window typed went out");
    assert_eq!(&shown, b"shown", "what came in was shown in the window");
    assert!(rest.is_empty(), "and the stream ended as the window went");
    assert!(carried.is_ok(), "a window gone is no fault: {carried:?}");
}

// The token is of one use and dies with its socket. Said a second
// time it reaches nothing, and neither does one whose window went
// unjoined.
#[tokio::test]
async fn a_token_is_of_one_use_and_dies_with_its_socket() {
    let dir = tempfile::tempdir().expect("a folder");
    let waiting = Awaited::bound(dir.path()).expect("a window waits");
    let token = waiting.token().to_owned();
    let at = socket(dir.path(), &token);
    let mode = std::fs::metadata(&at).expect("its socket").permissions();
    assert_eq!(mode.mode() & 0o777, 0o600, "the account's alone");

    let first = async {
        let mut first = tokio::net::UnixStream::connect(&at).await?;
        first.write_all(b"kestrel\n").await.map(|()| first)
    };
    let (stream, first) = tokio::join!(waiting.joined(SOON, "kestrel"), first);
    assert!(stream.is_ok() && first.is_ok(), "joined back once");
    assert!(!at.exists(), "its socket is gone once it is joined");
    let (none, sink) = (tokio::io::empty(), tokio::io::sink());
    let again = back(dir.path(), &token, "kestrel", none, sink).await;
    assert_eq!(
        again.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound),
        "the same token reaches nothing a second time"
    );

    let unjoined = Awaited::bound(dir.path()).expect("another window waits");
    let token = unjoined.token().to_owned();
    drop(unjoined);
    assert!(
        !socket(dir.path(), &token).exists(),
        "a window that went takes its socket with it"
    );
}

// A dialler that never comes must not leave a window waiting on it:
// the wait is bounded, and its socket goes with it.
#[tokio::test(start_paused = true)]
async fn a_window_waits_no_longer_than_its_bound() {
    let dir = tempfile::tempdir().expect("a folder");
    let waiting = Awaited::bound(dir.path()).expect("a window waits");
    let at = socket(dir.path(), waiting.token());

    let joined = waiting.joined(Duration::from_secs(20), "kestrel").await;

    assert_eq!(
        joined.map(|_| ()).map_err(|error| error.kind()),
        Err(io::ErrorKind::TimedOut),
        "nobody came inside the bound"
    );
    assert!(!at.exists(), "and the socket went with the wait");
}

// The token is the one word of a link key's asker that picks a
// socket, so it is let be nothing but a token.
#[tokio::test]
async fn a_word_shaped_as_no_token_names_no_socket() {
    let dir = tempfile::tempdir().expect("a folder");
    for word in [
        "",
        "self",
        "../0123456789abcdef",
        "0123456789ABCDEF",
        "0123456789abcde",
    ] {
        assert!(!is_a_token(word), "{word:?} is no token");
        let (none, sink) = (tokio::io::empty(), tokio::io::sink());
        let carried = back(dir.path(), word, "kestrel", none, sink).await;
        assert_eq!(
            carried.map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "{word:?} is refused before a socket is looked for"
        );
    }
    let unknown = "0123456789abcdef";
    assert!(is_a_token(unknown), "{unknown:?} is shaped as one");
    let (none, sink) = (tokio::io::empty(), tokio::io::sink());
    let carried = back(dir.path(), unknown, "kestrel", none, sink).await;
    assert_eq!(
        carried.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound),
        "and one no window waits by reaches nothing"
    );
}

// The token alone would let any machine whose key is pinned here
// join in the dialler's place, once it learnt the token, and read
// what is typed at the window. So the window keeps the name of the
// machine it asked to dial back, and takes the stream of that
// machine's key alone: another's is let go, and the window waits on.
#[tokio::test]
async fn a_window_takes_the_stream_of_the_machine_it_asked_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    let waiting = Awaited::bound(dir.path()).expect("a window waits");
    let token = waiting.token().to_owned();
    let (mut anothers, far) = tokio::io::duplex(1024);
    let (from_far, to_far) = tokio::io::split(far);
    let another = back(dir.path(), &token, "osprey", from_far, to_far);
    let (mut diallers, far) = tokio::io::duplex(1024);
    let (from_far, to_far) = tokio::io::split(far);
    let dialler = async {
        // Only once the other machine's was let go, so the window is
        // seen to wait on past it.
        let mut shown = Vec::new();
        let ended = anothers.read_to_end(&mut shown).await;
        let carried = back(dir.path(), &token, "kestrel", from_far, to_far).await;
        (ended, shown, carried)
    };
    let window = async {
        let joined = waiting.joined(SOON, "kestrel").await;
        let mut stream = joined.expect("the dialler joins it back");
        stream.write_all(b"typed").await.expect("the window types");
    };
    let read = async {
        let mut typed = Vec::new();
        let read = diallers.read_to_end(&mut typed).await;
        (read, typed)
    };
    let all = async { tokio::join!(another, dialler, window, read) };
    let (another, (ended, shown, carried), (), (read, typed)) =
        tokio::time::timeout(SOON, all).await.expect("each ends");

    assert!(
        another.is_ok(),
        "another's key is told nothing: {another:?}"
    );
    assert!(ended.is_ok() && shown.is_empty(), "and shown nothing");
    assert!(carried.is_ok() && read.is_ok(), "the dialler's is carried");
    assert_eq!(typed, b"typed", "and what is typed goes to it alone");
}

// A window killed outright never takes its socket away, and nothing
// else did: the folder kept one for each. The next window to wait
// takes away those nobody waits at, and leaves one that is waited at.
// One bound this moment is left too, since its window may be about
// to listen there. The sweep of the one nobody waits at is waited
// on: a process started as it was bound keeps its listener open
// until it runs its own program, and it reads as waited at for as
// long.
#[tokio::test]
async fn a_window_that_waits_sweeps_the_sockets_no_window_waits_at() {
    let dir = tempfile::tempdir().expect("a folder");
    let left = socket(dir.path(), "0123456789abcdef");
    // Bound and let go with its file kept, as a kill leaves one.
    drop(std::os::unix::net::UnixListener::bind(&left).expect("a socket"));
    let other = dir.path().join("0123456789abcdef.sock");
    drop(std::os::unix::net::UnixListener::bind(&other).expect("a socket"));
    let waited = Awaited::bound(dir.path()).expect("a window waits");
    let token = waited.token().to_owned();
    let waited_at = socket(dir.path(), &token);
    assert!(left.exists(), "one bound this moment is left");

    let second = Awaited::bound_past(dir.path(), Duration::ZERO).expect("another waits");

    assert!(
        swept(dir.path(), &left).await,
        "a window that waits sweeps it"
    );
    assert!(other.exists(), "what is no window's socket is left be");
    assert!(waited_at.exists(), "a socket a window waits at is kept");
    let (none, sink) = (tokio::io::empty(), tokio::io::sink());
    let joining = back(dir.path(), &token, "kestrel", none, sink);
    let (joined, carried) = tokio::join!(waited.joined(SOON, "kestrel"), joining);
    assert!(joined.is_ok(), "and the sweep's look took no join of its");
    assert!(carried.is_ok(), "{carried:?}");
    drop(second);
}

// What tells a socket nobody waits at from one that is waited at is
// whether it takes a connection, and it takes one for as long as any
// handle of its listener is open, whoever holds it. A window that
// waits leaves such a socket, however long it has stood, and one
// that waits once the last handle is let go takes it away.
#[tokio::test]
async fn a_socket_is_left_for_as_long_as_a_handle_of_its_listener_is_open() {
    let dir = tempfile::tempdir().expect("a folder");
    let left = socket(dir.path(), "0123456789abcdef");
    let bound = std::os::unix::net::UnixListener::bind(&left).expect("a socket");
    let held = bound.try_clone().expect("a second handle of its listener");
    drop(bound);

    let first = Awaited::bound_past(dir.path(), Duration::ZERO).expect("a window waits");
    let second = Awaited::bound_past(dir.path(), Duration::ZERO).expect("another waits");

    assert!(
        left.exists(),
        "neither sweeps a socket whose listener a handle keeps open"
    );
    drop(held);
    assert!(
        swept(dir.path(), &left).await,
        "a window that waits once the handle is let go sweeps it"
    );
    drop((first, second));
}
