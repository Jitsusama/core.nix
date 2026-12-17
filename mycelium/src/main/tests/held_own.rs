//! The case of the hold a session runs in, asked of a node that
//! takes the ask and never answers. A module of the command's cases.

use std::io::{self, BufRead as _, BufReader, Read as _};
use std::os::unix::net::UnixListener;
use std::time::Duration;

use super::super::own_held;

/// How long what stands in for the node holds on, saying nothing,
/// before it hangs up itself: twelve times what the command waits
/// for its answer, and as long as the crate's cases give a builder
/// under load. No run of a command that gives up ends on it: there
/// the asker hangs up first, which is what is waited for. It ends
/// only the run of a command that would read on for ever, which
/// then reads the hang-up and is told apart by why it failed.
const HOLDS_ON: Duration = Duration::from_secs(60);

// Our council on the listing (000191, on what `mycelium holds` says
// of a folder it can't read) found beside it that the command read
// its node's answer with no bound: a node that took the ask and
// never answered held `mycelium holds` for ever, and with it the
// session's own look at whether a window is joined to it. Shown
// with the command as installed and a socket that says nothing:
// ended from outside after fifteen seconds, nothing printed.
#[test]
fn a_node_that_takes_the_ask_and_never_answers_is_given_up_on_and_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("worker.sock");
    let listener = UnixListener::bind(&socket).expect("a socket to answer at");
    // What it was asked, and whether its asker hung up first.
    let silent = std::thread::spawn(move || {
        let (mut asker, _) = listener.accept().expect("an asker");
        let mut ask = String::new();
        let read = BufReader::new(&asker).read_line(&mut ask);
        read.expect("its ask is read");
        let bounded = asker.set_read_timeout(Some(HOLDS_ON));
        bounded.expect("a bound on how long it holds on");
        (ask, matches!(asker.read(&mut [0]), Ok(0)))
    });

    let read = own_held(&socket);

    let why = read.expect_err("a node that said nothing gave no record");
    assert!(
        matches!(
            why.kind(),
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
        ),
        "it read on until its node hung up, where it is to give up for its own bound: \
         {why:?}"
    );
    assert_eq!(
        why.to_string(),
        "its node took the ask and didn't answer within 5 seconds",
        "what it gave up for is said in words a reader of `holds` can act on"
    );
    let (ask, left) = silent.join().expect("what stood in for the node ends");
    assert_eq!(
        ask, "{\"HeldOwn\":{}}\n",
        "it asked its own hold, whole, before it waited"
    );
    assert!(
        left,
        "the asker was still connected when what stood in for its node hung up"
    );
}
