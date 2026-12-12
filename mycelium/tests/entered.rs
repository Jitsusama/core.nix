//! `mycelium entries`: a session's entries asked of this machine's
//! node by a word of its own, and what its reader said printed as it
//! is, a whole line at a time, however the node's answer ends.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use mycelium::node::entries_bounds::QUIET_EVERY;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

/// What `mycelium entries` ends with where the node cut its answer
/// at a bound of its own: not now, as the shared table of exits has
/// it.
const TRY_AGAIN: i32 = 75;

/// Why a node refuses a ninth ask to follow.
const BUSY: &str = "8 asks to follow a session's entries are being answered here already, \
                    the most at once: ask without following, and follow again once one has ended";

/// Why a node ends an answer at its time, after an entry it names.
const TIME: &str =
    "an ask for entries is answered for 300 seconds at most: ask again after this entry";

/// What stands in an answer's lines for a node sending nothing
/// for as long as it takes to say a follow quiet: the node the
/// test plays waits that out there, and sends no line for it.
const WAITED: &str = "(nothing for the node's quiet time)";

/// Why a node ends an answer at its most bytes.
const BYTES: &str =
    "an ask for entries is answered 33554432 bytes at most: ask again after this entry";

/// Runs `mycelium entries` with `words` against a node the test
/// plays at a socket under `home`, which answers its one ask with
/// `answer`, a line each, and hangs up; with what the command
/// printed and said, and reads what the node was asked.
fn asked_of_a_node_answering(
    home: &Path,
    words: &[&str],
    answer: Vec<String>,
) -> (Output, impl FnOnce() -> String) {
    let socket = home.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("mycelium connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        for line in answer {
            (&stream)
                .write_all(format!("{line}\n").as_bytes())
                .expect("the answer is written");
        }
        asked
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
    // Joined only where asked: a word mycelium refuses asks nothing,
    // and its node would wait for an ask that never comes.
    (ran, move || node.join().expect("the node answered"))
}

/// Runs `mycelium entries` with `words` against a node the test
/// plays at a socket under `home`, which answers each ask in turn
/// with the next of `answers`, a line each, waiting out its quiet
/// time at each [`WAITED`], hanging up after each, and is gone
/// once the last is answered, so an ask more finds no node; with
/// what the command printed and said, and each ask the node was
/// made, in order.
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

/// What a command prints to once nothing reads it: the writing end
/// of a pipe whose reading end has gone from every process. A
/// command another case starts at that moment holds each descriptor
/// this process had open then, the reading end among them, until it
/// runs its program, and a line printed before then is taken as
/// read. So the end is given only once the pipe itself says no
/// reader stands, waited on for as long as that takes: it turns on
/// those commands alone, each of which runs its program or ends.
fn read_by_none() -> Stdio {
    let (reads, writes) = std::io::pipe().expect("a pipe");
    drop(reads);
    // Elsewhere a gone reader may poll as neither an error nor a
    // hang-up, which would wait for ever, so the end is given as it
    // is.
    #[cfg(target_os = "linux")]
    {
        use rustix::event::{PollFd, PollFlags, poll};
        let mut looked = [PollFd::new(&writes, PollFlags::empty())];
        while !(looked[0].revents()).intersects(PollFlags::ERR | PollFlags::HUP) {
            match poll(&mut looked, None) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(error) => panic!("the pipe can't be looked at: {error}"),
            }
        }
    }
    Stdio::from(writes)
}

/// The line a node ends its answer with at a bound of its own,
/// naming the entry `after` where it names one.
fn cut(after: Option<&str>, why: &str) -> String {
    match after {
        Some(after) => format!("{{\"Cut\":{{\"after\":\"{after}\",\"why\":\"{why}\"}}}}"),
        None => format!("{{\"Cut\":{{\"why\":\"{why}\"}}}}"),
    }
}

/// The line a node says to an ask that follows while it sends it
/// nothing.
fn quiet() -> String {
    "\"Quiet\"".to_owned()
}

/// A node's refusal of an ask to follow past the most it answers
/// at once.
fn busy() -> String {
    format!("{{\"Err\":\"{BUSY}\"}}")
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

/// What a command printed and what it said, as text.
fn printed_and_said(ran: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

// The row itself: the portal runs this in a process of its own and
// reads the reader's lines from what it prints, so they are printed
// as the reader said them, however the node cut them into pieces.
#[test]
fn entries_asks_the_node_by_its_word_and_prints_what_the_reader_said_as_it_is() {
    let home = tempfile::tempdir().expect("a home");
    let lines = "{\"type\":\"header\",\"session\":\"s-a\"}\n\
                 {\"type\":\"entry\",\"entry\":{\"id\":\"e2\",\"text\":\"caf\u{e9}\"}}\n\
                 {\"type\":\"caught-up\"}\n";
    // A piece ends where the node cut it: within a line, and within
    // a character of more than one byte.
    let within = lines.find('\u{e9}').expect("a character of two bytes") + 1;
    let (first, rest) = lines.as_bytes().split_at(within);
    let answer = vec![entering(), out(first), out(rest), "\"Ended\"".to_owned()];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a", "--after", "e1"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e1\"}}",
        "it asks for the session's entries after the one named"
    );
    assert_eq!(printed, lines, "and prints what the reader said as it is");
    assert_eq!(said, "", "saying nothing more");
}

#[test]
fn entries_with_no_entry_named_asks_for_the_whole() {
    let home = tempfile::tempdir().expect("a home");
    let answer = vec![entering(), "\"Ended\"".to_owned()];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "{\"Entries\":{\"session\":\"s-a\"}}",
        "it names no entry to read after"
    );
    assert_eq!(
        printed, "",
        "and prints nothing where the reader said nothing"
    );
}

// A node ends its reader at a bound of its own, and what it sent
// after the last line break is no line. The portal reads lines, so
// what is no line is not printed; it asks again after the last
// entry it read, and the end says that there is more to ask for.
#[test]
fn entries_cut_at_the_nodes_bound_prints_whole_lines_alone_and_ends_as_not_now() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"entry\",\"entry\":{\"id\":\"e2\"}}\n";
    let why = "an ask for entries is answered 33554432 bytes at most: ask again after this entry";
    let answer = vec![
        entering(),
        out(format!("{whole}{{\"type\":\"ent")),
        format!("{{\"Cut\":{{\"after\":\"e2\",\"why\":\"{why}\"}}}}"),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("e2") && said.contains(why),
        "and says the entry to ask again after, and why: {said}"
    );
}

#[test]
fn entries_whose_reader_failed_prints_whole_lines_alone_and_fails_saying_why() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"header\",\"session\":\"s-a\"}\n";
    let answer = vec![
        entering(),
        out(format!("{whole}{{\"type\":\"ent")),
        "{\"Failed\":\"pi-record ended as 3\"}".to_owned(),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("pi-record ended as 3"),
        "and says why, in the node's words: {said}"
    );
}

// A node that stops as it answers closes the connection with no
// last line. Ended well, a pipe would read a log cut short as whole.
#[test]
fn entries_at_a_node_that_hangs_up_before_the_end_fails_saying_to_ask_again() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"entry\",\"entry\":{\"id\":\"e2\"}}\n";
    let answer = vec![entering(), out(format!("{whole}{{\"type\":\"ent"))];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("hung up before its answer ended"),
        "and says what the node did: {said}"
    );
}

#[test]
fn entries_the_node_refuses_fails_in_the_nodes_words_and_prints_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let why = "this machine's node was given no reader of entries (--entries-with)";
    let answer = vec![format!("{{\"Err\":\"{why}\"}}")];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert!(
        said.contains(why),
        "it says why, in the node's words: {said}"
    );
    assert_eq!(printed, "", "and prints nothing a pipe reads as a line");
}

// The command is run first right after a build is taken, at a node
// started before it took the word, which refuses it as no request.
#[test]
fn entries_at_a_node_from_before_the_word_fails_saying_to_restart_it() {
    let home = tempfile::tempdir().expect("a home");
    let answer = vec![
        "{\"Err\":\"not a request: unknown variant `Entries`, expected `Machines`\"}".to_owned(),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert!(
        said.contains("restart it on this build"),
        "it says what to do: {said}"
    );
    assert_eq!(printed, "", "and prints nothing a pipe reads as a line");
}

// A node or a reader from before the word answers an ask that
// follows as it answers any: what the log holds, then its end. That
// end is the only sign that nothing was followed, so the command
// says it, where a program would else take a session for ended.
#[test]
fn entries_followed_asks_by_the_word_and_says_where_nothing_followed() {
    let home = tempfile::tempdir().expect("a home");
    let answer = vec![
        entering(),
        quiet(),
        out(entry("e2")),
        quiet(),
        "\"Ended\"".to_owned(),
    ];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--follow"], vec![answer]);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asks,
        ["{\"Entries\":{\"session\":\"s-a\",\"follow\":true}}"],
        "it asks once, to follow"
    );
    assert_eq!(printed, entry("e2"), "a quiet line prints nothing");
    assert!(
        said.contains("the entries were not followed"),
        "and it says that nothing was followed: {said}"
    );
}

// A follow is one answer among many: the node ends each at a bound
// of its own, naming the last entry it sent whole. The command asks
// again after it by itself, so whoever reads it reads one run of
// whole lines, however many answers it took.
#[test]
fn entries_followed_and_cut_after_a_new_entry_asks_again_after_it_saying_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let answers = vec![
        vec![
            entering(),
            out(format!("{}{{\"type\":\"ent", entry("e2"))),
            cut(Some("e2"), TIME),
        ],
        vec![
            entering(),
            quiet(),
            out(entry("e3")),
            cut(Some("e3"), BYTES),
        ],
        vec![busy()],
    ];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &["s-a", "--follow"], answers);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        asks,
        [
            "{\"Entries\":{\"session\":\"s-a\",\"follow\":true}}",
            "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e2\",\"follow\":true}}",
            "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e3\",\"follow\":true}}",
        ],
        "each ask again is after the entry the node named, following still"
    );
    assert_eq!(
        printed,
        format!("{}{}", entry("e2"), entry("e3")),
        "whole lines alone are printed, what was cut short never"
    );
    assert_eq!(ran.status.code(), Some(1), "refused, it fails: {said}");
    assert!(
        said.contains(BUSY) && !said.contains("ended its answer"),
        "saying the refusal alone, in the node's words: {said}"
    );
}

// A session that writes nothing has its follow ended at the node's
// time, after the entry the ask named. The node said it was quiet,
// having sent nothing for its quiet time, and no line was cut
// short, so nothing is lost by asking the same again: each such ask
// costs the node's whole time. The test waits one quiet time out,
// as a node does before it says so.
#[test]
fn entries_followed_and_cut_at_the_end_of_a_quiet_answer_asks_again_as_it_asked() {
    let home = tempfile::tempdir().expect("a home");
    let caught = "{\"type\":\"caught-up\"}\n";
    let named = vec![
        vec![
            entering(),
            out(caught),
            WAITED.to_owned(),
            quiet(),
            cut(Some("e1"), TIME),
        ],
        vec![busy()],
    ];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--after", "e1", "--follow"], named);

    let ask = "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e1\",\"follow\":true}}";
    assert_eq!(asks, [ask, ask], "it asks again after the entry it named");
    let (printed, said) = printed_and_said(&ran);
    assert_eq!(printed, caught, "having printed what the reader said");
    assert!(said.contains(BUSY), "until it is refused: {said}");
}

// The same of an ask that named no entry, cut naming none: it asks
// for the whole again.
#[test]
fn entries_followed_for_the_whole_and_cut_at_the_end_of_a_quiet_answer_asks_the_whole_again() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "an ask for entries is answered for 300 seconds at most: ask again";
    let unnamed = vec![
        vec![entering(), WAITED.to_owned(), quiet(), cut(None, whole)],
        vec![busy()],
    ];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &["s-a", "--follow"], unnamed);

    let ask = "{\"Entries\":{\"session\":\"s-a\",\"follow\":true}}";
    assert_eq!(asks, [ask, ask], "and for the whole where it named none");
    let (_, said) = printed_and_said(&ran);
    assert!(said.contains(BUSY), "until it is refused: {said}");
}

// A cut that names no new entry, or names one in an answer that
// held no whole line, where a line was cut short or the node never
// said the answer quiet, says neither that asking again reads
// further nor that it costs a node's wait. It is never asked again,
// so a node or reader that cuts at once, having sent no whole line
// and said no quiet, is not asked in a spin.
#[test]
fn entries_followed_and_cut_short_after_the_entry_asked_ends_as_not_now_and_asks_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let again = vec![entering(), "\"Ended\"".to_owned()];
    let named = vec![
        vec![
            entering(),
            quiet(),
            out("{\"type\":\"ent"),
            cut(Some("e1"), TIME),
        ],
        again.clone(),
    ];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--after", "e1", "--follow"], named);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert_eq!(printed, "", "what was cut short is not printed");
    assert!(
        said.contains("after the entry e1") && said.contains(TIME),
        "and it says the entry to ask again after, and why: {said}"
    );

    // A cut with no quiet said before it is no session gone quiet:
    // a node says a follow quiet before it ends one it sent nothing.
    let home = tempfile::tempdir().expect("a home");
    let whole = "an ask for entries is answered for 300 seconds at most: ask again";
    let unnamed = vec![vec![entering(), cut(None, whole)], again.clone()];

    let (ran, asks) = asked_of_a_node_answering_each(home.path(), &["s-a", "--follow"], unnamed);

    let (_, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert!(
        said.contains("naming no entry") && said.contains(whole),
        "and it says that no entry was named, and why: {said}"
    );

    // A cut that names another entry in an answer that held no whole
    // line read nothing new: no node names an entry it didn't send.
    let home = tempfile::tempdir().expect("a home");
    let unsent = vec![vec![entering(), cut(Some("e9"), TIME)], again];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--after", "e1", "--follow"], unsent);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert_eq!(printed, "", "nothing was sent to print");
    assert!(
        said.contains("after the entry e9") && said.contains(TIME),
        "and it says the entry named, and why: {said}"
    );
}

// A cut that names the entry asked after is asked nothing again
// though that answer held a whole line, where the line was no
// entry: a reader says lines before its first entry, and a node
// names the entry asked where it sent none whole, so such an answer
// read nothing new, however many lines it printed.
#[test]
fn entries_followed_and_cut_after_the_entry_asked_having_read_no_entry_ends_as_not_now() {
    let home = tempfile::tempdir().expect("a home");
    let caught = "{\"type\":\"caught-up\"}\n";
    let answers = vec![
        vec![entering(), out(caught), cut(Some("e1"), TIME)],
        vec![entering(), "\"Ended\"".to_owned()],
    ];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--after", "e1", "--follow"], answers);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert_eq!(printed, caught, "the line that is no entry is printed");
    assert!(
        said.contains("after the entry e1") && said.contains(TIME),
        "and it says the entry to ask again after, and why: {said}"
    );
}

// A node says a follow quiet only having sent it nothing for its
// quiet time, so an answer said quiet and cut sooner than that
// after its ask cost no wait of a node's: asked the same again, a
// node or reader that says quiet and cuts at once would be asked in
// a spin. It ends as not now, like a cut that said no quiet.
#[test]
fn entries_followed_and_said_quiet_sooner_than_a_node_says_it_ends_as_not_now() {
    let home = tempfile::tempdir().expect("a home");
    let answers = vec![
        vec![entering(), quiet(), cut(Some("e1"), TIME)],
        vec![entering(), "\"Ended\"".to_owned()],
    ];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--after", "e1", "--follow"], answers);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert_eq!(printed, "", "nothing was sent to print");
    assert!(
        said.contains("after the entry e1") && said.contains(TIME),
        "and it says the entry to ask again after, and why: {said}"
    );
}

// A node that refuses a follow is answering its most already, and
// one that hangs up is going or gone: asked again at once by each
// command left running, either would be asked by all of them at
// once. Whoever ran the command asks again, at a pace of its own.
#[test]
fn entries_followed_and_refused_or_hung_up_on_fails_and_asks_nothing_again() {
    let home = tempfile::tempdir().expect("a home");
    let again = vec![entering(), "\"Ended\"".to_owned()];

    let (ran, asks) = asked_of_a_node_answering_each(
        home.path(),
        &["s-a", "--follow"],
        vec![vec![busy()], again.clone()],
    );

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "refused, it fails: {said}");
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert!(said.contains(BUSY), "in the node's words: {said}");
    assert_eq!(printed, "", "and prints nothing");

    let home = tempfile::tempdir().expect("a home");
    let hangs_up = vec![entering(), quiet(), out(entry("e2"))];

    let (ran, asks) =
        asked_of_a_node_answering_each(home.path(), &["s-a", "--follow"], vec![hangs_up, again]);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "hung up on, it fails: {said}");
    assert_eq!(asks.len(), 1, "having asked once: {asks:?}");
    assert!(
        said.contains("hung up before its answer ended"),
        "saying what the node did: {said}"
    );
    assert_eq!(printed, entry("e2"), "what came whole is printed");
}

// A program that follows ends the command by closing what it reads
// it by. The command learns of it as it prints the next entry, and
// ends there: it asks nothing again for a reader that has gone.
#[test]
fn entries_followed_ends_well_once_what_it_prints_to_has_closed_and_asks_nothing_again() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let running = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .args(["entries", "s-a", "--follow"])
        .env("HOME", home.path())
        .env_remove("MYCELIUM_WORKER_SOCKET")
        // Its reader has gone before the node says a line.
        .stdout(read_by_none())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let node = std::thread::spawn(move || {
        let mut asks = Vec::new();
        // The first ask is answered; one more would only be counted.
        for answered in [true, false] {
            let (stream, _) = listener.accept().expect("an asker connects");
            let mut asked = String::new();
            BufReader::new(&stream)
                .read_line(&mut asked)
                .expect("its ask is read");
            // The test's own word that the command has ended.
            if asked.is_empty() {
                break;
            }
            asks.push(asked);
            if !answered {
                continue;
            }
            // A cut after a new entry, which a reader still there
            // would have the command ask again after. The command
            // may be gone before the last line is written.
            for line in [entering(), out(entry("e2")), cut(Some("e2"), TIME)] {
                let _ = (&stream).write_all(format!("{line}\n").as_bytes());
            }
        }
        asks
    });

    let ran = running.wait_with_output().expect("mycelium ends");
    // Wakes a node still waiting for an ask the command never made;
    // one that was asked twice is gone, and nothing connects.
    drop(UnixStream::connect(&socket));
    let asks = node.join().expect("the node answered");

    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(said, "", "saying nothing");
    assert_eq!(asks.len(), 1, "having asked once and never again: {asks:?}");
}

/// How long the node the test plays waits for a follower to hang
/// up once it said its answer quiet, before it cuts that answer as
/// to a follower still there.
const STILL_THERE: Duration = Duration::from_secs(2);

// A session that writes nothing has its follower print nothing, so
// one whose reader has gone would never learn of it as it prints,
// and would hold a turn of the node's follows for as long as the
// session stayed quiet. It looks at what it prints to each time
// the node says the answer quiet, and ends there.
#[test]
fn entries_followed_ends_well_at_a_quiet_once_what_it_prints_to_has_closed() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let running = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .args(["entries", "s-a", "--follow"])
        .env("HOME", home.path())
        .env_remove("MYCELIUM_WORKER_SOCKET")
        // Its reader has gone before the node says a line.
        .stdout(read_by_none())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let node = std::thread::spawn(move || {
        let mut asks = Vec::new();
        // The first ask is answered; one more would only be counted.
        for answered in [true, false] {
            let (stream, _) = listener.accept().expect("an asker connects");
            let mut asked = String::new();
            BufReader::new(&stream)
                .read_line(&mut asked)
                .expect("its ask is read");
            // The test's own word that the command has ended.
            if asked.is_empty() {
                break;
            }
            asks.push(asked);
            if !answered {
                continue;
            }
            for line in [entering(), quiet()] {
                let _ = (&stream).write_all(format!("{line}\n").as_bytes());
            }
            // A command that ended hangs up, which ends this read;
            // one still there has its answer cut, as a follow sent
            // nothing is, and would ask again.
            stream
                .set_read_timeout(Some(STILL_THERE))
                .expect("a time to read by");
            let _ = BufReader::new(&stream).read_line(&mut String::new());
            let whole = "an ask for entries is answered for 300 seconds at most: ask again";
            let _ = (&stream).write_all(format!("{}\n", cut(None, whole)).as_bytes());
        }
        asks
    });

    let ran = running.wait_with_output().expect("mycelium ends");
    // Wakes a node still waiting for an ask the command never made;
    // one that was asked twice is gone, and nothing connects.
    drop(UnixStream::connect(&socket));
    let asks = node.join().expect("the node answered");

    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(said, "", "saying nothing");
    assert_eq!(asks.len(), 1, "having asked once and never again: {asks:?}");
}
