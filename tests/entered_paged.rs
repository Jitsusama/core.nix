//! `mycelium entries` asking for a page of a session's log: how
//! many of its last entries, before which and how light, each a
//! word the command says to the node as it was given, and what a
//! follow that began with a page asks again for.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use mycelium::node::entries_bounds::QUIET_EVERY;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Output};

/// Why a node ends an answer at its time, after an entry it names.
const TIME: &str =
    "an ask for entries is answered for 300 seconds at most: ask again after this entry";

/// What stands in an answer's lines for a node sending nothing
/// for as long as it takes to say a follow quiet: the node the
/// test plays waits that out there, and sends no line for it.
const WAITED: &str = "(nothing for the node's quiet time)";

/// Why a node refuses a ninth ask to follow.
const BUSY: &str = "8 asks to follow a session's entries are being answered here already, \
                    the most at once: ask without following, and follow again once one has ended";

/// Runs `mycelium entries` with `words` against a node the test
/// plays at a socket under `home`, which answers each ask in turn
/// with the next of `answers`, a line each, waiting out its quiet
/// time at each [`WAITED`], hanging up after each; with how the
/// command ended and each ask the node was made, in order. A
/// command that asks nothing is answered nothing.
fn asked_of_a_node_answering_each(
    home: &Path,
    words: &[&str],
    answers: Vec<Vec<String>>,
) -> (Output, Vec<String>) {
    let socket = home.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let mut asks = Vec::new();
        for answer in answers {
            let (stream, _) = listener.accept().expect("an asker connects");
            let mut asked = String::new();
            BufReader::new(&stream)
                .read_line(&mut asked)
                .expect("its ask is read");
            // The test's own word that the command has ended.
            if asked.is_empty() {
                break;
            }
            for line in answer {
                if line == WAITED {
                    std::thread::sleep(QUIET_EVERY);
                    continue;
                }
                (&stream)
                    .write_all(format!("{line}\n").as_bytes())
                    .expect("the answer is written");
            }
            asks.push(asked.trim_end().to_owned());
        }
        asks
    });
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg("entries")
        .args(words)
        .env("HOME", home)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");
    // Wakes a node still waiting for an ask the command never made;
    // one that answered them all is gone, and nothing connects.
    drop(UnixStream::connect(&socket));
    (ran, node.join().expect("the node answered"))
}

/// A whole line a reader says of the entry `id`.
fn entry(id: &str) -> String {
    format!("{{\"type\":\"entry\",\"entry\":{{\"id\":\"{id}\"}}}}\n")
}

/// The node's first line where it has skiff's reader say them.
fn entering() -> String {
    "{\"Ok\":{\"Entering\":{\"machine\":\"skiff\"}}}".to_owned()
}

/// The line a node sends `bytes` of what a reader said as.
fn out(bytes: impl AsRef<[u8]>) -> String {
    format!("{{\"Out\":\"{}\"}}", STANDARD.encode(bytes))
}

/// What a command said on its error stream, as text.
fn said(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

// A long log is read from its end back: the portal asks for the
// last entries before the first it shows, in the reader's lighter
// form, and the command says each of those words to the node as
// it was given, beside the session.
#[test]
fn entries_asked_for_a_page_says_the_node_how_many_before_which_and_how_light() {
    let home = tempfile::tempdir().expect("a home");
    let page = format!("{}{}", entry("e7"), entry("e8"));
    let answers = vec![vec![entering(), out(&page), "\"Ended\"".to_owned()]];
    let words = ["s-a", "--last", "50", "--before", "e9", "--lean"];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &words, answers);

    assert_eq!(
        asks,
        ["{\"Entries\":{\"session\":\"s-a\",\"last\":50,\"before\":\"e9\",\"lean\":true}}"],
        "it asks once, for that page: {}",
        said(&ran)
    );
    assert_eq!(ran.status.code(), Some(0), "and ends well: {}", said(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        page,
        "having printed what the reader said of it as it is"
    );
}

// A follow may begin with a page, the last entries a log holds.
// Where the node cuts its answer after a new entry, what follows
// that entry is asked whole: an ask again that still counted the
// last would be said only those, and lose what was written past
// them while nothing was asked.
#[test]
fn entries_followed_from_a_page_and_cut_after_a_new_entry_asks_again_for_all_that_follows() {
    let home = tempfile::tempdir().expect("a home");
    let cut = format!("{{\"Cut\":{{\"after\":\"e2\",\"why\":\"{TIME}\"}}}}");
    let answers = vec![
        vec![entering(), out(entry("e2")), cut],
        vec![format!("{{\"Err\":\"{BUSY}\"}}")],
    ];
    let words = ["s-a", "--follow", "--last", "50", "--lean"];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &words, answers);

    assert_eq!(
        asks,
        [
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true,\"last\":50,\"lean\":true}}",
            "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e2\",\"follow\":true,\"lean\":true}}",
        ],
        "the ask again is after the entry the node named, following and as light still, \
         and counts no last: {}",
        said(&ran)
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        entry("e2"),
        "what the first answer held is printed"
    );
    assert_eq!(ran.status.code(), Some(1), "refused then, it fails");
    assert!(
        said(&ran).contains(BUSY),
        "in the node's words: {}",
        said(&ran)
    );
}

// A follow of a log that holds nothing yet may begin with a page
// too. The node said the answer quiet and it held no whole line:
// no page was said, since there was none to say, so the ask again
// counts no last either. One that still did would be said only
// that many of what was written since, and lose the rest. The test
// waits one quiet time out, as a node does before it says so.
#[test]
fn entries_followed_from_a_page_and_cut_quiet_having_read_nothing_asks_again_for_the_whole() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "an ask for entries is answered for 300 seconds at most: ask again";
    let answers = vec![
        vec![
            entering(),
            WAITED.to_owned(),
            "\"Quiet\"".to_owned(),
            format!("{{\"Cut\":{{\"why\":\"{whole}\"}}}}"),
        ],
        vec![format!("{{\"Err\":\"{BUSY}\"}}")],
    ];
    let words = ["s-a", "--follow", "--last", "50"];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &words, answers);

    assert_eq!(
        asks,
        [
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true,\"last\":50}}",
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true}}",
        ],
        "the ask again follows the whole, and counts no last: {}",
        said(&ran)
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "",
        "nothing was said, so nothing is printed"
    );
    assert_eq!(ran.status.code(), Some(1), "refused then, it fails");
    assert!(
        said(&ran).contains(BUSY),
        "in the node's words: {}",
        said(&ran)
    );
}

// A follow that began with a page of a log that held no entry is
// said a line, what its reader says first, and then nothing: the
// node says the answer quiet and names no entry. The ask again is
// the ask as it was, its count with it, since no entry was passed
// to ask on after.
#[test]
fn entries_followed_from_a_page_and_cut_quiet_having_read_no_entry_asks_the_same_again() {
    let home = tempfile::tempdir().expect("a home");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    let whole = "an ask for entries is answered for 300 seconds at most: ask again";
    let answers = vec![
        vec![
            entering(),
            out(header),
            WAITED.to_owned(),
            "\"Quiet\"".to_owned(),
            format!("{{\"Cut\":{{\"why\":\"{whole}\"}}}}"),
        ],
        vec![format!("{{\"Err\":\"{BUSY}\"}}")],
    ];
    let words = ["s-a", "--follow", "--last", "50"];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &words, answers);

    assert_eq!(
        asks,
        [
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true,\"last\":50}}",
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true,\"last\":50}}",
        ],
        "the ask again is the ask as it was, its count with it: {}",
        said(&ran)
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        header,
        "what the reader said first is printed"
    );
    assert_eq!(ran.status.code(), Some(1), "refused then, it fails");
    assert!(
        said(&ran).contains(BUSY),
        "in the node's words: {}",
        said(&ran)
    );
}
