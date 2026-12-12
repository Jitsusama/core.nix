//! What a sprout's line keeps of its asking where the asking
//! session is a conversation a pi host holds. Such a one runs in
//! no hold, so no holder counts its terminals: each join of it
//! here says its own at the node's own socket, and the node's
//! count of those stands where a hold's count would. Held to
//! Linux, as every case that reads a start kept at that socket.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use super::typed::{asks_as, at_its_own_socket, kept_of, sprout_here};
use super::*;

/// The pi host's process, which runs in no hold here.
const HOST: i32 = crate::stand_in::pid(7171);

/// What the node's log says of a sprout that said what was typed,
/// asked by a process the node can place in no one hold.
const IN_NO_HOLD: &str = "a sprout at the node's own socket said what was typed, and none of it \
                          is kept: this process runs in no hold here; it goes on as one that \
                          said nothing typed";

/// The conversation `01h1` a pi host here holds, answering to
/// `7HOST1`, present in `store` as its host says it: owned by that
/// host's process, a pi no hold's program started, once the node at
/// `socket` lists it.
async fn hosted_here(dir: &Path, socket: &Path, store: &Memory) {
    let process = dir.join("proc").join(HOST.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(process.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    let mut said = presence("01h1", "7HOST1");
    said["owner"] = json!({"pid": HOST});
    said["hosted"] = json!({"host": "work-attended", "conversation": "c-01h1"});
    store.start_here("01h1", said, true);
    crate::node::tests::listed_as(socket.to_owned(), "01h1", |_| true).await;
}

/// Says the kernel's word of this process: one the host started by
/// itself and fenced in nothing, as a harness starts its own
/// tool's.
fn asks_as_its_hosts(dir: &Path) {
    asks_as(
        dir,
        &format!("Name:\tmycelium\nPPid:\t{HOST}\nNoNewPrivs:\t0\n"),
    );
}

/// A join of `conversation`, hosted on skiff itself, said to the
/// node at `socket` by this process as the person's own login's:
/// its connection, kept open while the join stands, once the node
/// has answered it joined.
async fn joins(dir: &Path, socket: &Path, conversation: &str) -> UnixStream {
    asks_as(dir, "Name:\tmycelium\nPPid:\t1\n");
    let joined = asks_to_join(socket, "skiff", conversation).await;
    joined.expect("it is joined")
}

/// Asks the node at `socket` for a join of `conversation`, hosted
/// on `on`, as whoever this process was last said to be: its
/// connection, kept open while the join stands, where the node
/// answered it joined, and what the node answered where it didn't.
async fn asks_to_join(socket: &Path, on: &str, conversation: &str) -> Result<UnixStream, String> {
    let window = json!({"terminal": "kitty", "id": "7", "within": "unix:@kitty-41",
                        "app_id": "portal-1"});
    let ask = json!({"Joined": {"on": on, "host": "work-attended",
                                "conversation": conversation, "window": window}});
    let mut stream = UnixStream::connect(socket)
        .await
        .expect("the join connects");
    let mut line = ask.to_string().into_bytes();
    line.push(b'\n');
    stream.write_all(&line).await.expect("the ask is written");
    let mut answer = String::new();
    tokio::io::BufReader::new(&mut stream)
        .read_line(&mut answer)
        .await
        .expect("the node answers");
    if answer.trim_end() == r#"{"Ok":"Joined"}"# {
        Ok(stream)
    } else {
        Err(answer)
    }
}

/// As many joins as a node keeps at once, the `nth` of them of the
/// conversation `of(nth)` hosted on `on`, each asked again until
/// the node takes it: a node that keeps them all has let go of
/// every join that stood before them.
///
/// A case that stands them keeps about 512 files open, each join's
/// two ends, and two such run side by side: past the 1024 a process
/// starts with under systemd. So this process is given all it may
/// have first, as the node gives itself, and as the hold's own
/// tests that fill every wait do.
async fn stand_in_place(socket: &Path, on: &str, of: impl Fn(usize) -> String) -> Vec<UnixStream> {
    crate::open_files::raise().expect("this process may open all the files it may have");
    let mut standing = Vec::new();
    for nth in 0..crate::node::joins::MOST {
        standing.push(stands_once_room(socket, on, &of(nth)).await);
    }
    standing
}

/// A join of `conversation`, hosted on `on`, asked again of the
/// node at `socket` until one that stood has left and the node
/// takes it.
async fn stands_once_room(socket: &Path, on: &str, conversation: &str) -> UnixStream {
    let began = Instant::now();
    loop {
        match asks_to_join(socket, on, conversation).await {
            Ok(join) => return join,
            Err(answer) => assert!(
                began.elapsed() < Duration::from_secs(20),
                "no join left to make room: {answer}"
            ),
        }
        tokio::task::yield_now().await;
    }
}

/// What the sprout a hosted `01h1` asks of the node at `socket`
/// keeps of how its conversation's joins stood.
async fn asked_of_its_hosts(dir: &Path, socket: &Path) -> Value {
    asks_as_its_hosts(dir);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let line = kept_of(socket, sprout_here(dir, "harbour#12", &typed)).await;
    line["asked"].clone()
}

// Until a join of a hosted conversation says its own, the node
// can't tell one nobody views from one viewed by a join that says
// nothing, as every join from before this is. So of a conversation
// no join here ever told it of, it keeps nothing of how it stood,
// as it kept nothing before, and says what it dropped in the
// words it had.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_keeps_nothing_of_a_conversation_no_join_ever_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    asks_as_its_hosts(dir.path());
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let told = logged.iter().filter(|line| **line == IN_NO_HOLD).count();
    assert_eq!(told, 1, "said once of one in no hold: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The person's word, 11 December 2026: a lane a cell started for a
// review he typed for waited for a second word from him. A cell
// that is a conversation a pi host holds asked as one in no hold,
// so its start said nothing of who viewed it or of what was typed
// (the node's keeper, 12 December 2026). The node counts the joins
// of such a conversation said at its own socket by the person's
// own login, and says that count where a hold's would stand: how
// many stand, and since when none does once the last has left.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_keeps_how_many_joins_of_its_conversation_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    // A join of another conversation of that host's counts nothing.
    let other = joins(dir.path(), &socket, "c-01z9").await;
    let join = joins(dir.path(), &socket, "c-01h1").await;
    asks_as_its_hosts(dir.path());
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);
    let asked = &line["asked"];
    assert_eq!(asked["by"], json!({"cell": "7HOST1"}), "{line}");
    assert_eq!(asked["joined"], 1, "the one join of it that stands: {line}");
    assert_eq!(asked["unjoined_since"], Value::Null, "{line}");
    assert_eq!(asked["typed"], typed, "what it said was typed: {line}");
    assert!(!logged.iter().any(|line| line == IN_NO_HOLD), "{logged:?}");

    // The join hangs up, and the node lets go of it once it has read
    // that: each sprout after is counted anew, until one finds none.
    drop(join);
    let began = Instant::now();
    let mut nth = 13;
    let line = loop {
        let change = format!("harbour#{nth}");
        let line = kept_of(&socket, sprout_here(dir.path(), &change, &typed)).await;
        if line["asked"]["joined"] == 0 {
            break line;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the join never left: {line}"
        );
        nth += 1;
    };
    let asked = &line["asked"];
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "since when none stood, a time: {line}"
    );
    assert_eq!(asked["typed"], typed, "beside the node's own count: {line}");
    drop(other);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our finding of 12 December 2026: once the last join here of a
// hosted conversation had left, its sprout said `joined` 0 and
// since when. A view of it from another machine comes through its
// host and says no join to this node, so that 0 was of a
// conversation the person may have been looking at, and whoever
// judged by it took the session for one nobody attends. A count of
// none is no count the node can make: where no join of it stands,
// the node keeps nothing of how its asker stood, and says what it
// dropped in the words it says of a conversation no join ever told
// it of.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_keeps_nothing_once_no_join_of_its_conversation_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let join = joins(dir.path(), &socket, "c-01h1").await;
    asks_as_its_hosts(dir.path());
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    assert_eq!(line["asked"]["joined"], 1, "its one join stands: {line}");

    // The join hangs up, and the node lets go of it once it has read
    // that: each sprout after is read anew, until one counts it no
    // longer.
    drop(join);
    let began = Instant::now();
    let mut nth = 13;
    let (line, logged) = loop {
        let change = format!("harbour#{nth}");
        let before = crate::lines::said().len();
        let line = kept_of(&socket, sprout_here(dir.path(), &change, &typed)).await;
        if line["asked"]["joined"] != 1 {
            break (line, crate::lines::said().split_off(before));
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the join never left: {line}"
        );
        nth += 1;
    };
    assert_eq!(
        line["asked"],
        Value::Null,
        "no join of it stands here, which tells nothing of a view through its host from \
         another machine: no count, and no word beside one: {line}"
    );
    let told = logged.iter().filter(|line| **line == IN_NO_HOLD).count();
    assert_eq!(told, 1, "said once, as of one in no hold: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The node keeps when the last join left of so many conversations
// and no more, the oldest going first. It kept a leaving of every
// hosted join that went, those of conversations another machine
// hosts among them, which it never counts: as many of those as it
// keeps pushed out the leaving of a conversation here, whose
// sprout then kept nothing, as of one no join ever told of (a
// read of the change that brought the count, 12 December 2026).
// Only a conversation hosted here leaves a time.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_conversations_leaving_outlasts_the_joins_of_conversations_hosted_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;

    // Its one join leaves. As many joins as the node keeps, each of
    // a conversation tern hosts, stand only once it has, and then
    // leave; as many again stand only once those have.
    drop(joins(dir.path(), &socket, "c-01h1").await);
    drop(stand_in_place(&socket, "tern", |nth| format!("c-{nth}")).await);
    let standing = stand_in_place(&socket, "tern", |_| "c-9999".to_owned()).await;

    let asked = asked_of_its_hosts(dir.path(), &socket).await;
    assert_eq!(asked["joined"], 0, "none of it stands: {asked}");
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "when its last join left is kept still: {asked}"
    );
    drop(standing);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The same of a join that leaves while others of its conversation
// stand: that is no last join's leaving, and the node kept a time
// for it all the same, which pushed out the oldest it kept.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_conversations_leaving_outlasts_a_join_gone_while_others_of_its_own_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;

    // Its one join leaves first. Then the last joins leave of one
    // fewer conversations here than the node keeps leavings of: as
    // many joins as it keeps, two of them of one conversation. So
    // the node keeps as many leavings as it may, the oldest its own.
    drop(joins(dir.path(), &socket, "c-01h1").await);
    let most = crate::node::joins::MOST;
    drop(stand_in_place(&socket, "skiff", |nth| format!("c-{}", nth % (most - 1))).await);
    // One conversation's joins fill the node, standing only once
    // those have left. One of them leaves, which the next to stand
    // shows: the others of it stand still.
    let mut standing = stand_in_place(&socket, "skiff", |_| "c-9999".to_owned()).await;
    drop(standing.pop());
    standing.push(stands_once_room(&socket, "skiff", "c-9999").await);

    let asked = asked_of_its_hosts(dir.path(), &socket).await;
    assert_eq!(asked["joined"], 0, "none of it stands: {asked}");
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "when its last join left is kept still: {asked}"
    );
    drop(standing);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
