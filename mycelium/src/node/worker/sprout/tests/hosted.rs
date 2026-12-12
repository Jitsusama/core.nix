//! What a sprout's line keeps of its asking where the asking
//! session is a conversation a pi host holds. Such a one runs in
//! no hold, so no holder counts its terminals: each join of it
//! here says its own at the node's own socket, and the node's
//! count of those stands where a hold's count would, while one
//! stands. Held to Linux, as every case that reads a start kept
//! at that socket.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use super::typed::{DROPPED, asks_as, at_its_own_socket, kept_of, sprout_here};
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

/// A join of `conversation`, hosted on `on`, asked of the node at
/// `socket` by this process as the person's own login's: its
/// connection, which a join that stands keeps open, and the line
/// the node answered it.
async fn asks_to_join(
    dir: &Path,
    socket: &Path,
    on: &str,
    conversation: &str,
) -> (UnixStream, String) {
    asks_as(dir, "Name:\tmycelium\nPPid:\t1\n");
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
    (stream, answer.trim_end().to_owned())
}

/// A join of `conversation`, hosted on skiff itself, as
/// [`asks_to_join`] asks one: its connection, once the node has
/// answered it joined.
async fn joins(dir: &Path, socket: &Path, conversation: &str) -> UnixStream {
    let (stream, answer) = asks_to_join(dir, socket, "skiff", conversation).await;
    assert_eq!(answer, r#"{"Ok":"Joined"}"#, "it is joined");
    stream
}

/// What `asked` answers once the node has let go of a join that
/// hung up. A node lets go of one only as it reads its connection
/// closed, so the same is asked anew, told how many askings came
/// before, until one answers `Ok`. One that says what it saw
/// instead is asked again, and the last of those is said as
/// `never` should the node not let go: the one bound on every such
/// wait here.
async fn once_a_join_left<T, F>(never: &str, mut asked: impl FnMut(usize) -> F) -> T
where
    F: Future<Output = Result<T, String>>,
{
    let began = Instant::now();
    let mut before = 0;
    loop {
        match asked(before).await {
            Ok(answered) => return answered,
            Err(saw) => assert!(began.elapsed() < Duration::from_secs(20), "{never}: {saw}"),
        }
        before += 1;
    }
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
// many stand, while one does.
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
    drop((join, other));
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
    let (folder, at, word) = (dir.path(), socket.as_path(), &typed);
    let (line, logged) = once_a_join_left("the join never left", |nth| async move {
        let change = format!("harbour#{}", 13 + nth);
        let before = crate::lines::said().len();
        let line = kept_of(at, sprout_here(folder, &change, word)).await;
        if line["asked"]["joined"] == 1 {
            return Err(line.to_string());
        }
        Ok((line, crate::lines::said().split_off(before)))
    })
    .await;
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

// The count is of each join that stands, not whether one does: two
// windows on a conversation are two, and one of them closing leaves
// one, with what was typed kept as it was. A node that let go of a
// conversation's every join as one left would say nothing of an
// asker the person still views.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_counts_each_join_of_its_conversation_that_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let first = joins(dir.path(), &socket, "c-01h1").await;
    let second = joins(dir.path(), &socket, "c-01h1").await;
    asks_as_its_hosts(dir.path());
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    assert_eq!(line["asked"]["joined"], 2, "both joins stand: {line}");

    // One hangs up, and the node lets go of it once it has read
    // that: each sprout after is read anew, until one counts it no
    // longer.
    drop(first);
    let (folder, at, word) = (dir.path(), socket.as_path(), &typed);
    let line = once_a_join_left("the join never left", |nth| async move {
        let change = format!("harbour#{}", 13 + nth);
        let line = kept_of(at, sprout_here(folder, &change, word)).await;
        if line["asked"]["joined"] == 2 {
            return Err(line.to_string());
        }
        Ok(line)
    })
    .await;
    assert_eq!(line["asked"]["joined"], 1, "the other stands: {line}");
    assert_eq!(line["asked"]["typed"], typed, "and its word: {line}");
    drop(second);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A join said here of a conversation another machine's host holds
// is counted by nothing here: this node's count is of the
// conversations hosted on its own machine, and the same host's
// name and conversation's id on another machine are another
// conversation. Counted, a window on tern's would keep the typed
// word of skiff's asker nobody here views.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_join_of_a_conversation_hosted_on_another_machine_counts_nothing_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let (elsewhere, answer) = asks_to_join(dir.path(), &socket, "tern", "c-01h1").await;
    assert_eq!(answer, r#"{"Ok":"Joined"}"#, "it is joined");
    asks_as_its_hosts(dir.path());
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "no count, no word: {line}");
    let told = logged.iter().filter(|line| **line == IN_NO_HOLD).count();
    assert_eq!(told, 1, "said once of one in no hold: {logged:?}");
    drop(elsewhere);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The count while a join stands is the node's own, and what was
// typed beside it is the asking session's word, kept only of a
// process its pi started itself. Of one the node can't tell from a
// fenced command the word is dropped, the count kept, and the log
// names the asker as the page does: by its hosted session, at the
// node's own socket.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_askers_typed_word_is_dropped_by_its_name_where_it_may_be_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let join = joins(dir.path(), &socket, "c-01h1").await;
    asks_as(
        dir.path(),
        &format!("Name:\tmycelium\nPPid:\t{HOST}\nNoNewPrivs:\t1\n"),
    );
    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"]["joined"], 1, "its one join stands: {line}");
    assert_eq!(line["asked"]["typed"], Value::Null, "no word kept: {line}");
    let dropped =
        format!("the asker of the hosted session 01h1, at the node's own socket, {DROPPED}");
    let told = logged.iter().filter(|line| **line == dropped).count();
    assert_eq!(told, 1, "said once, by its name: {logged:?}");
    drop(join);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A node keeps the windows of 256 joins at most, and refuses one
// more in words, so a login that never hangs up can't grow what
// the node holds without bound. A join that leaves makes room for
// the next: the bound is on those that stand, not on those ever
// said. This process holds a connection for each, so it is given
// all the files it may have first, as the node gives itself: that
// moves the limit of the whole test program, for every case run in
// it after, and only ever upward.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_join_past_the_most_a_node_keeps_is_refused_in_words_until_one_leaves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    crate::open_files::raise().expect("this process may open all the files it may have");
    let most = crate::node::joins::MOST;

    let mut standing = Vec::new();
    for nth in 0..most {
        standing.push(joins(dir.path(), &socket, &format!("c-{nth}")).await);
    }
    let refused = r#"{"Err":"this node keeps the windows of 256 joins at most, and 256 stand"}"#;
    let (_, answer) = asks_to_join(dir.path(), &socket, "skiff", "c-over").await;
    assert_eq!(answer, refused, "one past the most is refused in words");

    // One hangs up, and the node lets go of it once it has read
    // that: the join is asked again until it is taken.
    standing.pop();
    let (folder, at) = (dir.path(), socket.as_path());
    let taken = once_a_join_left("no join left to make room", |_| async move {
        let (stream, answer) = asks_to_join(folder, at, "skiff", "c-over").await;
        if answer == r#"{"Ok":"Joined"}"# {
            return Ok(stream);
        }
        assert_eq!(answer, refused, "refused in those words until then");
        Err(answer)
    })
    .await;
    drop((taken, standing));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
