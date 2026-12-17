//! A window joined back: one on a machine whose link another machine
//! dialled waits at a socket of its own under a token, and what the
//! dialler runs there by its link key carries a stream to it. Return
//! on such a machine opens a dead window without it, since it has no
//! dial of the machine that holds the session.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::hold::back::{Awaited, back, is_a_token, socket};

/// How long a case waits on what should come at once.
const SOON: Duration = Duration::from_secs(30);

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
    let carrying = back(dir.path(), &token, from_far, to_far);
    let window = async {
        let mut stream = waiting.joined(SOON).await.expect("it is joined back");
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

    let first = tokio::net::UnixStream::connect(&at);
    let (stream, first) = tokio::join!(waiting.joined(SOON), first);
    assert!(stream.is_ok() && first.is_ok(), "joined back once");
    assert!(!at.exists(), "its socket is gone once it is joined");
    let again = back(dir.path(), &token, tokio::io::empty(), tokio::io::sink()).await;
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

    let joined = waiting.joined(Duration::from_secs(20)).await;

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
        let carried = back(dir.path(), word, tokio::io::empty(), tokio::io::sink()).await;
        assert_eq!(
            carried.map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "{word:?} is refused before a socket is looked for"
        );
    }
    let unknown = "0123456789abcdef";
    assert!(is_a_token(unknown), "{unknown:?} is shaped as one");
    let carried = back(dir.path(), unknown, tokio::io::empty(), tokio::io::sink()).await;
    assert_eq!(
        carried.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound),
        "and one no window waits by reaches nothing"
    );
}
