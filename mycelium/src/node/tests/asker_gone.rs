//! A start whose asker hung up before anything began it.
//!
//! The shell ends a start's asker after half a minute and then
//! starts a holder of its own, so a node that still began that
//! start, as a slow node does in the first minute after a boot,
//! would leave two programs on one session's log. The node looks
//! at the asker's end of the connection once more, last of all
//! before a holder is begun here or the start is asked of another
//! machine, and begins nothing for one that hung up. One
//! that only ended its own saying still reads, so it is begun and
//! answered; and one asked under a name is begun all the same, since
//! its asker may ask again under that name and is answered the one
//! that landed.
//!
//! Each asker here writes its ask whole and hangs up before this
//! thread, the node's too, runs anything else, so the node reads an
//! ask whose asker is gone already, however the machine is loaded.
//! Each but the last hangs up only once the node has read what its
//! store held as it started, which a node says by listing its
//! sessions ([`store_read`]; the played link lists them as it
//! opens): while that read runs the node lets such an ask go before
//! it looks at what it asks, and books nothing for it, a start
//! asked under a name among them. The last case holds that much:
//! its asker hangs up while the read is held ([`read_for_long`])
//! and asks again once it is over. Each hangs up by ending both its
//! ways on the socket itself ([`hung_up`]), since letting its end
//! go is a hang-up only once every copy of that end is gone, and a
//! program another test's thread starts holds one from its fork
//! until its exec.
//!
//! These cases are Linux's alone, as the line that mounts this file
//! says: each needs its gone asker read as the person's shell, and
//! of an asker wholly gone a Mac's kernel names no process, so a
//! node there judges it the strictest where it asked too late
//! (`asker_untold` pins that bound on every machine).

use super::before_the_read::{LET_GO, logged, read_for_long};
use super::*;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;

/// Skiff's node on `socket`, run until what is answered first is
/// dropped, holding each start by a holder that lands it at once and
/// writes a line for each it began in the file answered second. Its
/// asker is this process, read as the person's shell.
fn skiff_holding(dir: &Path, socket: &Path) -> (impl Sized, PathBuf) {
    skiff_holding_on(&Memory::default(), dir, socket)
}

/// Skiff's node as [`skiff_holding`] runs it, on `store`.
fn skiff_holding_on(store: &Memory, dir: &Path, socket: &Path) -> (impl Sized + use<>, PathBuf) {
    let (holder, began_in, gate) = gated_holder(dir);
    fs::write(&gate, "").expect("each start may land at once");
    let holds = Starter {
        program: holder,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    };
    let running = node(store, "skiff", Vec::<Piped>::new(), Some(holds), socket);
    asks_as_person(socket);
    (running, began_in)
}

/// Waits until the node at `socket` has read what its store held as
/// it started, by asking for its sessions, which it lists only once
/// that read is over. The read runs on a thread of its own, which a
/// loaded machine may begin after an ask is in, and an ask whose
/// asker hangs up while it runs is let go with nothing booked: so a
/// case that reads the book for a gone asker's start has the read
/// over first, and waits on no clock for it.
async fn store_read(socket: &Path) {
    let listed = ask(socket.to_owned(), Request::Sessions).await;
    assert!(
        matches!(listed, Ok(Response::Sessions(_))),
        "the node lists its sessions once its store is read: {listed:?}"
    );
}

/// Asks the node at `socket` for `request` on a connection of its
/// own, a line as a client writes it, and answers that connection
/// with nothing read from it.
async fn said_to(socket: &Path, request: &Request) -> UnixStream {
    let mut asking = UnixStream::connect(socket)
        .await
        .expect("the node's socket is open");
    let mut line = serde_json::to_vec(request).expect("a request is JSON");
    line.push(b'\n');
    asking
        .write_all(&line)
        .await
        .expect("the ask is written whole");
    asking
}

/// Hangs `asking` up whole, as an asker that ended does: both its
/// ways end on the socket itself, and then its end is let go.
/// Letting the end go alone is told to the node's end only once no
/// copy of it is left anywhere, and a child of this process holds a
/// copy of every end from its fork until its exec: beside tests
/// that start programs the node then looks, at times, before the
/// hang-up is whole and begins the start (4 of 240 runs of this
/// file beside `hold::holder`, `hold::start` and `run::tests`, none
/// of 1440 alone). What ends on the socket waits for no copy.
fn hung_up(asking: UnixStream) {
    let asking = asking
        .into_std()
        .expect("its end is taken from the runtime");
    asking
        .shutdown(std::net::Shutdown::Both)
        .expect("both its ways end");
}

/// The newest line of the book of starts beside `socket`, once it
/// keeps one: how the one start asked there ended, which the node
/// writes as it ends and not before.
async fn booked(socket: &Path) -> Value {
    let book = socket.with_file_name("starts.jsonl");
    let kept = async {
        loop {
            let lines = fs::read_to_string(&book).unwrap_or_default();
            let last = lines.lines().last().map(serde_json::from_str::<Value>);
            if let Some(Ok(line)) = last {
                break line;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("the start is booked as it ended")
}

/// Whether the node's log on this thread says a start began nothing
/// for an asker that hung up.
fn said_its_asker_hung_up() -> bool {
    crate::lines::said()
        .iter()
        .any(|line| line.contains("its asker hung up before anything began it"))
}

// The row itself: the asker is gone before the node reads its ask,
// so no holder is begun, the book keeps why, and the log says it.
#[tokio::test]
async fn a_start_whose_asker_hung_up_before_it_began_begins_no_holder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_running, began_in) = skiff_holding(dir.path(), &socket);
    store_read(&socket).await;

    hung_up(said_to(&socket, &once_here(None)).await);

    let line = booked(&socket).await;
    assert_eq!(began(&began_in), 0, "no holder is begun: {line}");
    assert_eq!(line["held"], Value::Null, "nor is one booked: {line}");
    let why = line["refused"].as_str().unwrap_or_default();
    assert!(
        why.contains("its asker hung up before anything began it"),
        "the book keeps why nothing began: {line}"
    );
    assert!(
        said_its_asker_hung_up(),
        "and the log says it: {:?}",
        crate::lines::said()
    );
}

// A start that would go to another machine is not asked of it: the
// book keeps the same why, where a start sent would be kept as
// tern's silence, or as begun there. Kept as refused each time, as
// a start that began nothing is, so it spends none of the limits.
#[tokio::test]
async fn a_start_whose_asker_hung_up_is_asked_of_no_other_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::linked_to(&Memory::default(), &socket).await;
    let Request::Start(mut asked) = once_here(None) else {
        panic!("a start is asked");
    };
    asked.work.needs.push(Need::Machine("tern".to_owned()));

    hung_up(said_to(&socket, &Request::Start(asked)).await);

    let line = booked(&socket).await;
    let why = line["refused"].as_str().unwrap_or_default();
    assert!(
        why.contains("its asker hung up before anything began it"),
        "the book keeps why nothing was asked of tern: {line}"
    );
    // Whatever skiff said to tern before the book was written is
    // read by now, and none of it is the start.
    let sent = async {
        loop {
            let line = tern.lines.next_line().await.expect("skiff is read");
            let line = line.expect("skiff's link stands");
            if let Ok(link::Frame::Start { start, .. }) = serde_json::from_str(&line) {
                break start;
            }
        }
    };
    let sent = tokio::time::timeout(Duration::from_millis(200), sent).await;
    assert!(sent.is_err(), "tern is asked for no start: {sent:?}");
}

/// What the node answers on `asking`, the next line read there.
async fn answered_on(asking: UnixStream) -> Answer {
    let mut lines = BufReader::new(asking).lines();
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("the node answers in time")
        .expect("its answer is read")
        .expect("it answers before it hangs up");
    serde_json::from_str(&line).expect("an answer")
}

// An asker that only ended its own saying still reads what it is
// answered, so it has not hung up: begun and answered, as it was.
#[tokio::test]
async fn a_start_whose_asker_only_ended_its_saying_is_begun_and_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_running, began_in) = skiff_holding(dir.path(), &socket);

    let mut asking = said_to(&socket, &once_here(None)).await;
    asking.shutdown().await.expect("its saying ends");

    let answer = answered_on(asking).await;
    assert!(
        matches!(answer, Answer::Ok(Response::Started(_))),
        "it is answered its start: {answer:?}"
    );
    assert_eq!(began(&began_in), 1, "one holder is begun");
    assert!(
        !said_its_asker_hung_up(),
        "and the log says no hang-up: {:?}",
        crate::lines::said()
    );
}

// A start asked under a name is begun though its asker hung up: the
// asker asks again under that name, and is answered the one that
// landed with nothing begun a second time.
#[tokio::test]
async fn a_start_asked_under_a_name_is_begun_though_its_asker_hung_up() {
    const NAME: &str = "01J-asked-once";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_running, began_in) = skiff_holding(dir.path(), &socket);
    store_read(&socket).await;

    hung_up(said_to(&socket, &once_here(Some(NAME))).await);

    let line = booked(&socket).await;
    let held = line["held"].as_str().unwrap_or_default().to_owned();
    assert!(!held.is_empty(), "it is begun and booked as held: {line}");
    let again = ask(socket.clone(), once_here(Some(NAME))).await;
    assert_eq!(held_by(&again), held, "asked again, it is that one");
    assert_eq!(began(&began_in), 1, "and one holder is begun in all");
}

// While the node still reads what its store held as it started, a
// start asked under a name is let go as any ask is then, where its
// asker hung up: nothing is begun and the book keeps no line of it.
// Its asker's next ask under the name, once the read is over, begins
// it, and one more is answered that same start.
#[tokio::test]
async fn a_named_start_let_go_in_the_stores_read_is_begun_by_its_askers_next_ask() {
    const NAME: &str = "01J-asked-in-the-read";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (store, held) = read_for_long();
    let (_running, began_in) = skiff_holding_on(&store, dir.path(), &socket);
    let before = crate::lines::said().len();

    hung_up(said_to(&socket, &once_here(Some(NAME))).await);

    logged(before, LET_GO).await;
    assert_eq!(
        began(&began_in),
        0,
        "wanted no holder begun for an ask let go while the store is read"
    );
    let book = fs::read_to_string(socket.with_file_name("starts.jsonl")).unwrap_or_default();
    assert_eq!(book, "", "wanted no line booked for an ask let go");
    held.let_go();
    let next = held_by(&ask(socket.clone(), once_here(Some(NAME))).await);
    assert_eq!(
        began(&began_in),
        1,
        "wanted its asker's next ask under the name to begin it"
    );
    let again = held_by(&ask(socket.clone(), once_here(Some(NAME))).await);
    assert_eq!(again, next, "wanted one more ask answered that same start");
    assert_eq!(
        began(&began_in),
        1,
        "wanted one holder begun in all, however often it is asked"
    );
}
