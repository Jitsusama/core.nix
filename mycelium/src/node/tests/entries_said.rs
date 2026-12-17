//! The tests of a session's entries said as data: the lines its
//! log holds, which the person's own login asks a node for and the
//! node has this machine's reader say, a piece at a time.
//!
//! Each asker here speaks the node's socket in JSON as written, so
//! what a case holds is what a program of another kind would read;
//! but one whose connection holds no more as it asks, which no
//! socket served here can be left as: it hands the node's own
//! answering a connection of its making.

use super::recalled::{Node, began, socket_in};
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

mod as_session;
// And those a session asks at the worker socket.
mod at_worker;

mod refused;

/// What a node says on one connection, a line at a time.
pub(super) type Said = tokio::io::Lines<BufReader<UnixStream>>;

/// The most bytes one piece of what a reader said carries.
const PIECE_MOST: usize = 64 * 1024;

/// Leaves skiff's node in `dir` a reader of entries, before it
/// starts, that does `script`, a shell's words.
fn reader_doing(dir: &Path, script: &str) {
    let beside = dir.join("skiff");
    // This account's alone to enter, as the node asks of its socket's.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&beside)
        .expect("the node's folder");
    fs::write(beside.join("entries-with"), script).expect("the reader is left");
}

/// The command a node on `socket` runs as its machine's reader
/// of entries: the script a test of those leaves beside the
/// socket before its node starts, as `entries-with`, and none
/// where it left none.
pub(super) fn entries_with(socket: &Path) -> Vec<String> {
    let script = fs::read_to_string(socket.with_file_name("entries-with"));
    let run = |script| ["/bin/sh".to_owned(), "-c".to_owned(), script];
    script
        .map(|script| run(script).to_vec())
        .unwrap_or_default()
}

/// Leaves skiff's node in `dir` a reader that keeps the line it is
/// handed as `asked` beside the socket, says `lines` as they are
/// and then does `then`, a shell's words.
pub(super) fn reader_saying(dir: &Path, lines: &str, then: &str) {
    let beside = dir.join("skiff");
    let (asked, said) = (beside.join("asked"), beside.join("said"));
    reader_doing(
        dir,
        &format!(
            "read -r ask; printf '%s\\n' \"$ask\" > '{}'; cat '{}'; {then}",
            asked.display(),
            said.display()
        ),
    );
    fs::write(said, lines).expect("what it says is left");
}

/// The line the reader of skiff's node in `dir` was handed, where
/// it was handed one.
pub(super) fn handed(dir: &Path) -> Option<Value> {
    let asked = fs::read_to_string(dir.join("skiff").join("asked")).ok()?;
    Some(serde_json::from_str(&asked).expect("an ask is JSON"))
}

/// Skiff's node in `dir`, asked by this process as the person's own
/// login, begun at 4242 by the kernel's word.
pub(super) fn skiff(dir: &Path) -> Node {
    skiff_keeping(dir, &Memory::default())
}

/// [`skiff`], its node keeping what it knows in `store`.
pub(super) fn skiff_keeping(dir: &Path, store: &Memory) -> Node {
    let socket = socket_in(dir);
    let dials = Vec::<Piped>::new();
    let node = node_sharing(store, "skiff", dials, None, &socket, None);
    asks_as_the_person(&socket);
    began(&socket, 4242);
    node
}

/// Asks skiff's node in `dir` for `ask` on a connection of its own,
/// a line as a client writes it, and answers what it says there.
pub(super) async fn asks(dir: &Path, ask: &Value) -> Said {
    let mut asking = UnixStream::connect(socket_in(dir))
        .await
        .expect("the node's socket is open");
    asking
        .write_all(format!("{ask}\n").as_bytes())
        .await
        .expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// An ask for the entries of the session `session`, whole.
pub(super) fn entries_of(session: &str) -> Value {
    json!({"Entries": {"session": session}})
}

/// The next line `said` holds, as JSON.
pub(super) async fn next(said: &mut Said) -> Value {
    let line = tokio::time::timeout(PATIENCE, said.next_line())
        .await
        .expect("the node says a line in time")
        .expect("the node's line is read")
        .expect("the node says a line before it hangs up");
    serde_json::from_str(&line).expect("the node says JSON")
}

/// What `said` holds from here on: the bytes of each piece, in
/// order, and the line that ends them. Each piece is held to the
/// most one carries.
pub(super) async fn rest(said: &mut Said) -> (String, Value) {
    let mut bytes = Vec::new();
    loop {
        let line = next(said).await;
        let Some(piece) = line.get("Out").and_then(Value::as_str) else {
            let text = String::from_utf8(bytes).expect("what the reader said is text");
            return (text, line);
        };
        let piece = run::bytes(piece).expect("a piece is base64");
        assert!(piece.len() <= PIECE_MOST, "a piece of {}", piece.len());
        bytes.extend(piece);
    }
}

/// What skiff's node in `dir` says of `ask` once it has said that
/// skiff's reader reads them.
pub(super) async fn entering(dir: &Path, ask: &Value) -> Said {
    let mut said = asks(dir, ask).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Ok": {"Entering": {"machine": "skiff"}}}),
        "the node says first that skiff's reader reads them"
    );
    said
}

/// What skiff's node in `dir` says of `ask` once it reads it there:
/// the bytes of each piece and the line that ends them.
async fn entered(dir: &Path, ask: &Value) -> (String, Value) {
    rest(&mut entering(dir, ask).await).await
}

/// The bytes `said` holds next, a piece at a time, until they come
/// to `whole`'s length.
pub(super) async fn as_far_as(said: &mut Said, whole: &str) -> String {
    let mut bytes = Vec::new();
    while bytes.len() < whole.len() {
        let line = next(said).await;
        let piece = line.get("Out").and_then(Value::as_str);
        let piece = piece.unwrap_or_else(|| panic!("the answer ended as {line}"));
        bytes.extend(run::bytes(piece).expect("a piece is base64"));
    }
    String::from_utf8(bytes).expect("what the reader said is text")
}

/// Has `time` pass at once for each ask this thread's node is
/// answering, with nothing waited out: the clock is held, set on by
/// `time` and let go again, so what was waiting for a moment within
/// it has been woken, and nothing begun after this has.
pub(super) async fn passes(time: Duration) {
    tokio::time::pause();
    tokio::time::advance(time).await;
    tokio::time::resume();
}

/// The line a reader says of the entry `id`, `more` bytes of text
/// in it.
pub(super) fn entry(id: &str, more: usize) -> String {
    let text = "t".repeat(more);
    let line = json!({"type": "entry", "entry": {"type": "message", "id": id, "text": text}});
    format!("{line}\n")
}

/// Whether the node's log on this thread says a reader of entries
/// failed, and names the session s-a in no line of it.
pub(super) fn said_its_reader_failed() -> bool {
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("s-a")),
        "the log names the session: {said:?}"
    );
    said.iter()
        .any(|line| line.contains("a reader of entries failed"))
}

// The row itself: the person's own login asks for a session's
// entries after one it holds, the reader is handed that ask as one
// line, and what it says comes whole and unchanged, then that it
// ended well.
#[tokio::test]
async fn the_persons_own_login_is_said_a_sessions_entries_as_the_reader_says_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    let caught_up = "{\"type\":\"caught-up\",\"last\":\"e2\"}\n";
    let lines = format!("{header}{}{}{caught_up}", entry("e1", 5), entry("e2", 5));
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0"}});
    let (said, ended) = entered(dir.path(), &ask).await;
    assert_eq!(said, lines, "each line the reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a", "after": "e0"})),
        "the reader is handed the ask on one line"
    );
}

// What a session wrote is read to the person's own login and to
// a session, any the node keeps or, to a strictly fenced one, only
// what it started, so an agent's process the node
// proves no session for is refused: the refusal says who is read
// what, that no session is proved to ask, and why none is, and no
// reader is run for it.
#[tokio::test]
async fn an_agent_no_session_is_proved_for_is_refused_saying_who_is_read_what() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let _node = skiff(dir.path());
    asks_below(&socket_in(dir.path()), P7003);

    let mut said = asks(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "this asker, judged a strictly fenced agent, can't read a session's \
                       entries: the person's own login reads any session's, a session reads \
                       any this node keeps, or only those it started where it is strictly \
                       fenced, and no session is proved to ask here: this asks from no \
                       session this node knows"}),
        "wanted an agent proved no session refused, saying who is read what"
    );
    assert_eq!(handed(dir.path()), None, "and no reader heard its ask");
}

// An ask is held to ids before a reader hears it: a session or an
// entry named by what could be a path is refused, saying which,
// and the entry's refusal ends with the command that asks it, as
// it is typed of this node's realm, an id still to say where the
// ask's was none. An entry to read on after beside one to read
// before is refused whole by the page's words, whatever it names,
// so it is told of no id to say in a command that names none.
#[tokio::test]
async fn an_ask_that_names_what_is_no_id_is_refused_before_a_reader_hears_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let _node = skiff(dir.path());

    let mut said = asks(dir.path(), &entries_of("../s-a")).await;
    let refused = next(&mut said).await;
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(why.starts_with("a session is named by its id"), "{refused}");
    let ask = json!({"Entries": {"session": "s-a", "after": "e 1"}});
    let mut said = asks(dir.path(), &ask).await;
    let refused = next(&mut said).await;
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("the entry to read after is named by its id")
            && why.ends_with(
                ": where ID stands, say the id a reader said of an entry, in `mycelium \
                 --realm work entries s-a --after ID`"
            ),
        "{refused}"
    );
    let ask = json!({"Entries": {"session": "s-a", "after": "e 1", "last": 5, "before": "e9"}});
    let mut said = asks(dir.path(), &ask).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "an ask for the entries before one reads on after none: its page is \
                       counted back from that one; that page, read on after none, is \
                       `mycelium --realm work entries s-a --last 5 --before e9`"}),
        "beside an entry to read before, in the page's words"
    );
    assert_eq!(handed(dir.path()), None, "and no reader heard any of them");
}

// A log is read from its end back, a page at a time: an ask says
// how many of the last entries it wants, before which entry and
// in the reader's lighter form, and the reader is handed each of
// those words as the ask said it. The node reads none of them: it
// says on what the reader says, as it does of any ask.
#[tokio::test]
async fn an_ask_for_the_last_entries_before_one_is_handed_the_reader_as_it_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e7", 5), entry("e8", 5));
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let asked = json!({"session": "s-a", "last": 2000, "before": "e9", "lean": true});
    let (said, ended) = entered(dir.path(), &json!({"Entries": asked})).await;
    assert_eq!(said, lines, "each line the reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
    assert_eq!(
        handed(dir.path()),
        Some(asked),
        "the reader is handed how many, before which and how light, as said"
    );
}

// A page is held to its shape before a reader hears of it, each
// refusal saying which word is amiss and ending with the command
// that asks for the page it could have meant, as it is typed of
// this node's realm, a name that opens with `-` said in it as
// `ID`, since typed back it would be read as a flag: a
// count that is none or past the most, however far below nought
// or past what the word holds, an entry to read before that is no
// id, one named with no count, which would ask for all a log held
// before it, one named by an ask that follows, since what is
// written next comes after it, and one named beside an entry to
// read on after, since a page is counted back from the one.
#[tokio::test]
async fn an_ask_for_a_page_out_of_shape_is_refused_before_a_reader_hears_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let _node = skiff(dir.path());

    let count = "an ask for the last of a session's entries says how many, from 1 to 2000: \
                 the most is `mycelium --realm work entries s-a --last 2000`";
    let id = "the entry to read before is named by its id, of letters, digits, - and _, 96 at \
              most: where ID stands, say the id a reader said of an entry, in `mycelium \
              --realm work entries s-a --last 5 --before ID`";
    let uncounted = "an ask for the entries before one says how many of the last it wants, \
                     from 1 to 2000: the most is `mycelium --realm work entries s-a --last \
                     2000 --before e9`";
    let dashed = "an ask for the entries before one says how many of the last it wants, from \
                  1 to 2000: the most is `mycelium --realm work entries s-a --last 2000 \
                  --before ID`";
    let followed = "an ask for the entries before one follows nothing: what is written next \
                    comes after it; that page, unfollowed, is `mycelium --realm work entries \
                    s-a --last 5 --before e9`";
    let after = "an ask for the entries before one reads on after none: its page is counted \
                 back from that one; that page, read on after none, is `mycelium --realm work \
                 entries s-a --last 5 --before e9`";
    for (asked, why) in [
        (json!({"session": "s-a", "last": 0}), count),
        (json!({"session": "s-a", "last": 2001}), count),
        (json!({"session": "s-a", "last": -1}), count),
        (json!({"session": "s-a", "last": 4_294_967_296_u64}), count),
        (json!({"session": "s-a", "last": 5, "before": "e 1"}), id),
        (json!({"session": "s-a", "before": "e9"}), uncounted),
        (json!({"session": "s-a", "before": "-e9"}), dashed),
        (
            json!({"session": "s-a", "last": 5, "before": "e9", "follow": true}),
            followed,
        ),
        (
            json!({"session": "s-a", "last": 5, "before": "e9", "after": "e1"}),
            after,
        ),
    ] {
        let mut said = asks(dir.path(), &json!({"Entries": asked})).await;
        assert_eq!(next(&mut said).await, json!({"Err": why}), "{asked}");
    }
    assert_eq!(handed(dir.path()), None, "and no reader heard any of them");
}

// A session the record shows on another machine is asked of that
// machine: where no link reaches it the ask is refused, naming
// where it runs and why it went to no link, and this machine's
// reader is not asked of it.
#[tokio::test]
async fn a_session_on_a_machine_no_link_reaches_is_refused_naming_where() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let store = Memory::default();
    let _node = skiff_keeping(dir.path(), &store);
    // Once the node has started, as a link carries it, since a session
    // of a machine no link claims as the node starts is let go.
    let at = jiff::Timestamp::now().to_string();
    let far = json!({"session": "s-far", "addresses": ["FARAWY"], "groups": [],
                     "busy": true, "state": "working", "at": at});
    store
        .put_presence("s-far", "tern", &far)
        .expect("tern's session is kept");
    listed(socket_in(dir.path()), "s-far").await;

    let mut said = asks(dir.path(), &entries_of("s-far")).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "that session runs on tern: no link reaches tern now"}),
    );
    assert_eq!(handed(dir.path()), None, "and no reader heard its ask");
}

// A node given no reader says so, naming the flag that gives one.
#[tokio::test]
async fn a_node_given_no_reader_of_entries_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let _node = skiff(dir.path());

    let mut said = asks(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "this machine's node was given no reader of entries (--entries-with)"}),
    );
}

// A few are read at once and the next is refused at once, saying
// the count, never held to wait; once an asker hangs up its turn
// is another's.
#[tokio::test]
async fn a_fifth_ask_at_once_is_refused_at_once_saying_the_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "sleep 30");
    let _node = skiff(dir.path());

    let mut held = Vec::new();
    for _ in 0..4 {
        let mut said = asks(dir.path(), &entries_of("s-a")).await;
        let first = next(&mut said).await;
        assert!(first["Ok"].get("Entering").is_some(), "{first}");
        held.push(said);
    }
    let mut said = asks(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "4 asks for a session's entries are being answered here already, the \
                       most at once: ask again once one has ended"}),
        "the fifth is refused while four are answered"
    );

    drop(held.pop());
    // Nothing tells an asker when a turn is free, so it asks again
    // every few milliseconds until it is answered.
    let taken = async {
        loop {
            let mut said = asks(dir.path(), &entries_of("s-a")).await;
            if next(&mut said).await["Ok"].get("Entering").is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("a turn an asker let go is taken by the next");
}

// An asker that hangs up ends the reader and all it started: a
// process the reader left going in its group is gone soon after.
#[tokio::test]
async fn an_asker_that_hangs_up_ends_the_reader_and_all_it_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let left = dir.path().join("left");
    let then = format!("sleep 300 & echo $! > '{}'; wait", left.display());
    reader_saying(dir.path(), &entry("e1", 5), &then);
    let _node = skiff(dir.path());

    let mut said = asks(dir.path(), &entries_of("s-a")).await;
    let first = next(&mut said).await;
    assert!(first["Ok"].get("Entering").is_some(), "{first}");
    let piece = next(&mut said).await;
    assert!(piece.get("Out").is_some(), "{piece}");
    let started = async {
        loop {
            let pid = fs::read_to_string(&left).unwrap_or_default();
            if let Ok(pid) = pid.trim().parse::<i32>() {
                break rustix::process::Pid::from_raw(pid).expect("a process's number");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let started = tokio::time::timeout(PATIENCE, started)
        .await
        .expect("the reader says what it started");
    drop(said);

    let gone = async {
        while rustix::process::test_kill_process(started).is_ok() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, gone)
        .await
        .expect("what the reader started is ended with it");
}

// An asker that takes nothing more of its answer slows the reader
// and, a while past the time an ask is answered for, is hung up on
// with no last line: its turn is another's whether or not it ever
// reads on. Held for as long as its asker stayed, four such turns
// had every ask after them refused.
#[tokio::test]
async fn an_asker_that_reads_nothing_more_is_hung_up_on_and_its_turn_is_anothers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A line of more than a connection and the pieces that wait
    // hold between them.
    reader_saying(dir.path(), &entry("e1", 4 * 1024 * 1024), "sleep 30");
    let _node = skiff(dir.path());
    let mut held = Vec::new();
    for _ in 0..4 {
        let mut said = entering(dir.path(), &entries_of("s-a")).await;
        // The line is on its way, a piece of it read.
        let piece = next(&mut said).await;
        assert!(piece.get("Out").is_some(), "{piece}");
        held.push(said);
    }

    passes(entries::LONGEST * 2).await;

    let taken = async {
        loop {
            let mut said = asks(dir.path(), &entries_of("s-a")).await;
            if next(&mut said).await["Ok"].get("Entering").is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("a turn whose asker reads nothing is taken by the next");
    let mut said = held.pop().expect("an asker that read nothing more");
    let left = async {
        while let Ok(Some(line)) = said.next_line().await {
            // The line it was hung up on within reads as none.
            let line = serde_json::from_str::<Value>(&line).unwrap_or_default();
            assert!(line.is_null() || line.get("Out").is_some(), "{line}");
        }
    };
    tokio::time::timeout(PATIENCE, left)
        .await
        .expect("the asker is hung up on, with no last line");
}

/// Skiff's node over `dir` with no socket served, asked by this
/// process as the person's own login, begun at 4242 by the
/// kernel's word, as a connection's own end would name it.
pub(super) fn skiff_unserved(dir: &Path) -> Shared<Memory> {
    let socket = socket_in(dir);
    let given = given_beside(&socket, None, None);
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (mut shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), socket.clone()),
        given,
        to_dial,
    );
    asks_as_the_person(&socket);
    began(&socket, 4242);
    let asker = std::process::id().cast_signed();
    shared.client = Some(asker);
    shared.client_started = start_taken(asker, &shared.processes, "client");
    shared
}

/// A connection's two ends, the node's own holding no more: what
/// its asker was answered before and left unread fills it to the
/// last byte, so not even a short line is written to it.
fn held_full() -> (UnixStream, std::os::unix::net::UnixStream) {
    use std::io::Write;
    let (mut answering, asking) =
        std::os::unix::net::UnixStream::pair().expect("a connection's two ends");
    (answering.set_nonblocking(true)).expect("it is written to without waiting");
    let unread = vec![b' '; PIECE_MOST];
    let mut filled = 0;
    for piece in [&unread[..], &unread[..1]] {
        while let Ok(wrote) = answering.write(piece) {
            filled += wrote;
        }
    }
    assert!(filled > 0, "the connection took what its asker left unread");
    let answering = UnixStream::from_std(answering).expect("the node's end of it");
    (answering, asking)
}

// A node answers every ask a connection makes, so an asker that
// left what it was answered before unread, until its connection
// held no more, and then asks for entries is written not even the
// line that says they are read here. It is hung up on as any asker
// that takes nothing: held for as long as it stayed, with a reader
// that had more to say than waits, its turn was nobody's.
#[tokio::test]
async fn an_asker_that_never_takes_its_first_line_is_hung_up_on_and_its_turn_is_anothers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 4 * 1024 * 1024), "sleep 30");
    let shared = skiff_unserved(dir.path());
    let (answering, asking) = held_full();
    let (reading, writing) = answering.into_split();
    let lines = BufReader::new(reading).lines();
    let asked = crate::wire::Entries {
        session: "s-a".to_owned(),
        after: None,
        follow: false,
        last: None,
        before: None,
        lean: false,
    };
    let turns = Arc::clone(&shared.entering.here);
    let answered = tokio::spawn(async move {
        entries::hand_on(&shared, asked, lines, writing).await;
    });
    let taken = async {
        while turns.available_permits() == entries::HERE_AT_ONCE {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("the ask takes a turn");

    passes(entries::LONGEST * 2).await;

    tokio::time::timeout(PATIENCE, answered)
        .await
        .expect("an asker that never took its first line is hung up on")
        .expect("the answer ends without a panic");
    let free = async {
        while turns.available_permits() < entries::HERE_AT_ONCE {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, free)
        .await
        .expect("the turn of an asker that took nothing is another's");
    drop(asking);
}

// A refusal is one line of an answer too. An asker refused whose
// connection holds no more is hung up on as any that takes
// nothing: it held no turn, but the node wrote to it for as long
// as it stayed.
#[tokio::test]
async fn an_asker_refused_that_takes_nothing_is_hung_up_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Given no reader, so it refuses the ask.
    let shared = skiff_unserved(dir.path());
    let (answering, asking) = held_full();
    let (reading, writing) = answering.into_split();
    let lines = BufReader::new(reading).lines();
    let asked = crate::wire::Entries {
        session: "s-a".to_owned(),
        after: None,
        follow: false,
        last: None,
        before: None,
        lean: false,
    };
    let answered = tokio::spawn(async move {
        entries::hand_on(&shared, asked, lines, writing).await;
    });
    // Nothing tells a case that the refusal is being written, so
    // the time passes again until it has passed since then: counted,
    // since a wait bounded by the clock would end as the clock is
    // set on.
    let mut passed = 0;
    while !answered.is_finished() {
        assert!(
            passed < 500,
            "an asker refused that takes nothing is hung up on"
        );
        passed += 1;
        passes(entries::LONGEST * 2).await;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(asking);
}

// A reader the node ends at its time is cut after the last entry it
// said whole, in a line that says to ask again after it; one that
// had said no entry by then failed, and the log says so and names
// no session.
#[tokio::test]
async fn a_reader_past_its_time_is_cut_after_the_last_entry_it_said_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e1", 5), entry("e2", 5));
    reader_saying(dir.path(), &lines, "printf '{\"type\":\"ent'; sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, &lines).await,
        lines,
        "each whole line is said as it comes"
    );
    passes(entries::LONGEST).await;
    let (more, ended) = rest(&mut said).await;
    assert_eq!(more, "", "nothing of the line unended is said");
    assert_eq!(ended["Cut"]["after"], json!("e2"), "{ended}");
    let why = ended["Cut"]["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("an ask for entries is answered for ")
            && why.ends_with(" seconds at most: ask again after this entry"),
        "{ended}"
    );
}

#[tokio::test]
async fn a_reader_past_its_time_that_said_no_entry_failed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, header).await,
        header,
        "the line that is no entry is said"
    );
    passes(entries::LONGEST).await;
    let (more, ended) = rest(&mut said).await;
    assert_eq!(more, "", "and nothing more");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("an ask for entries is answered for ")
            && why.ends_with(" seconds at most, and the reader had said no entry whole"),
        "{ended}"
    );
    assert!(said_its_reader_failed(), "the log says a reader failed");
}

// A reader that says more than one ask is answered is ended at the
// first entry that reaches the most, its line whole, and the asker
// is told which entry to ask again after. A line longer than a
// piece carries comes over more than one.
#[tokio::test]
async fn a_reader_that_says_past_the_most_is_cut_at_the_entry_that_reaches_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    let each = 100 * 1024;
    let entries: Vec<String> = (1..=5).map(|nth| entry(&format!("e{nth}"), each)).collect();
    reader_saying(dir.path(), &format!("{header}{}", entries.concat()), "true");
    let _node = skiff(dir.path());

    let (said, ended) = entered(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        said,
        format!("{header}{}", entries[..3].concat()),
        "the lines up to the entry that reached the most, each whole"
    );
    assert_eq!(ended["Cut"]["after"], json!("e3"), "{ended}");
    let why = ended["Cut"]["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("an ask for entries is answered ")
            && why.ends_with(" bytes at most: ask again after this entry"),
        "{ended}"
    );
}

// A reader that ends badly is said to have, in the node's words
// and its log, and what it wrote last and ended no line with is
// said to nobody.
#[tokio::test]
async fn a_reader_that_ends_badly_failed_and_what_it_ended_no_line_with_is_unsaid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "printf half; exit 3");
    let _node = skiff(dir.path());

    let (said, ended) = entered(dir.path(), &entries_of("s-a")).await;
    assert_eq!(said, lines, "the whole line alone");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(why.ends_with(" ended as exit status: 3"), "{ended}");
    assert!(said_its_reader_failed(), "the log says a reader failed");
}
