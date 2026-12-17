//! What a sprout's line keeps of its asking where the asking
//! session is a conversation a pi host holds. Such a one runs in
//! no hold, so no holder counts its terminals: each join of it
//! here says its own at the node's own socket, and the node's
//! count of those stands where a hold's count would: how many
//! stand, and since when none does. Held to Linux, as every case
//! that reads a start kept at that socket.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use super::typed::{DROPPED, asks_as, at_its_own_socket, kept_of, sprout_here};
use super::*;

/// The pi host's process, which runs in no hold here.
pub(super) const HOST: i32 = crate::stand_in::pid(7171);

/// What the node's log says of a sprout that said what was typed,
/// asked by a process the node can place in no one hold.
const IN_NO_HOLD: &str = "a sprout at the node's own socket said what was typed, and none of it \
                          is kept: this process runs in no hold here; it goes on as one that \
                          said nothing typed";

/// The conversation `01h1` a pi host here holds, answering to
/// `7HOST1`, present in `store` as its host says it: owned by that
/// host's process, a pi no hold's program started, once the node at
/// `socket` lists it.
pub(super) async fn hosted_here(dir: &Path, socket: &Path, store: &Memory) {
    said_hosted(dir, store);
    crate::node::tests::listed_as(socket.to_owned(), "01h1", |_| true).await;
}

/// The same conversation, said in `store` and listed by no node
/// yet: as one stands that a host held before a node began.
pub(super) fn said_hosted(dir: &Path, store: &Memory) {
    let process = dir.join("proc").join(HOST.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(process.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    let mut said = presence("01h1", "7HOST1");
    said["owner"] = json!({"pid": HOST});
    said["hosted"] = json!({"host": "work-attended", "conversation": "c-01h1"});
    store.start_here("01h1", said, true);
}

/// Says the kernel's word of this process: one the host started by
/// itself and fenced in nothing, as a harness starts its own
/// tool's.
pub(super) fn asks_as_its_hosts(dir: &Path) {
    asks_as(
        dir,
        &format!("Name:\tmycelium\nPPid:\t{HOST}\nNoNewPrivs:\t0\n"),
    );
}

/// A join of `conversation`, hosted on `on`, asked of the node at
/// `socket` by this process as the person's own login's: its
/// connection, which a join that stands keeps open, and the line
/// the node answered it.
pub(super) async fn asks_to_join(
    dir: &Path,
    socket: &Path,
    on: &str,
    conversation: &str,
) -> (UnixStream, String) {
    asks_as(dir, "Name:\tmycelium\nPPid:\t1\n");
    asks_join(socket, on, conversation).await
}

/// The same join, asked by this process as whatever the kernel's
/// word of it says now.
pub(super) async fn asks_join(socket: &Path, on: &str, conversation: &str) -> (UnixStream, String) {
    let ask = json!({"Joined": {"on": on, "host": "work-attended",
                                "conversation": conversation, "window": window()}});
    asked(socket, &ask).await
}

/// The window each join here says it is in.
pub(super) fn window() -> Value {
    json!({"terminal": "kitty", "id": "7", "within": "unix:@kitty-41", "app_id": "portal-1"})
}

/// `ask` as this process asks it of the node at `socket`: its
/// connection and the line the node answered it.
pub(super) async fn asked(socket: &Path, ask: &Value) -> (UnixStream, String) {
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
pub(super) async fn joins(dir: &Path, socket: &Path, conversation: &str) -> UnixStream {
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
pub(super) async fn once_a_join_left<T, F>(never: &str, mut asked: impl FnMut(usize) -> F) -> T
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

/// What a hosted `01h1`'s sprout is kept as at the node at `socket`,
/// and what that node's log said as it was asked, once a join of
/// its conversation has come, been counted while it stood, and
/// gone. The node lets go of a join once it has read that it hung
/// up: each sprout after is read anew, until one counts it no
/// longer.
pub(super) async fn once_its_join_left(
    dir: &Path,
    socket: &Path,
    typed: &Value,
) -> (Value, Vec<String>) {
    let viewing = joins(dir, socket, "c-01h1").await;
    asks_as_its_hosts(dir);
    let line = kept_of(socket, sprout_here(dir, "harbour#12", typed)).await;
    assert_eq!(line["asked"]["joined"], 1, "its one join stands: {line}");
    drop(viewing);
    once_a_join_left("the join never left", |nth| async move {
        let change = format!("harbour#{}", 13 + nth);
        let before = crate::lines::said().len();
        let line = kept_of(socket, sprout_here(dir, &change, typed)).await;
        if line["asked"]["joined"] == 1 {
            return Err(line.to_string());
        }
        Ok((line, crate::lines::said().split_off(before)))
    })
    .await
}

/// As many joins as a node keeps at once, the `nth` of them of the
/// conversation `of(nth)` hosted on `on`, each asked again until
/// the node takes it: a node that keeps them all has let go of
/// every join that stood before them.
///
/// A case that stands them keeps about 512 files open, each join's
/// two ends, and two such run side by side: past the 1024 a process
/// starts with under systemd. So this process is given all it may
/// have first, as the node gives itself: that moves the limit of
/// the whole test program, for every case run in it after, and
/// only ever upward.
pub(super) async fn stand_in_place(
    dir: &Path,
    socket: &Path,
    on: &str,
    of: impl Fn(usize) -> String,
) -> Vec<UnixStream> {
    crate::open_files::raise_keeping_nothing()
        .expect("this process may open all the files it may have");
    let mut standing = Vec::new();
    for nth in 0..crate::node::joins::MOST {
        standing.push(stands_once_room(dir, socket, on, &of(nth)).await);
    }
    standing
}

/// A join of `conversation`, hosted on `on`, asked again of the
/// node at `socket` until one that stood has left and the node
/// takes it.
async fn stands_once_room(dir: &Path, socket: &Path, on: &str, conversation: &str) -> UnixStream {
    once_a_join_left("no join left to make room", |_| async move {
        let (stream, answer) = asks_to_join(dir, socket, on, conversation).await;
        if answer == r#"{"Ok":"Joined"}"# {
            return Ok(stream);
        }
        tokio::task::yield_now().await;
        Err(answer)
    })
    .await
}

/// Has a hosted `01h1` ask a sprout of the node at `socket`, which is
/// to keep that none of its conversation's joins stands and since
/// when: the node holds when its last join left still.
async fn keeps_its_last_leaving(dir: &Path, socket: &Path) {
    asks_as_its_hosts(dir);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    let line = kept_of(socket, sprout_here(dir, "harbour#12", &typed)).await;
    let asked = &line["asked"];
    assert_eq!(asked["joined"], 0, "none of it stands: {line}");
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "when its last join left is kept still: {line}"
    );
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
    drop((join, other));
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our finding of 12 December 2026: once the last join here of a
// hosted conversation had left, its sprout said `joined` 0 and
// since when, while a view of it from another machine, which
// comes through its host, said no join to this node: that 0 could
// be of a conversation the person was looking at. For as long as
// that held, the node said nothing where none stood. Such a view
// says its join here as any does (tests/viewed.rs), so none
// standing is nobody viewing it through this machine's host, and
// the node says so: `joined` 0, since when, and what was typed
// beside its count, as of a hold no terminal is joined to.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hosted_sessions_sprout_says_since_when_no_join_of_its_conversation_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    hosted_here(dir.path(), &socket, &store).await;
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    let (line, logged) = once_its_join_left(dir.path(), &socket, &typed).await;
    let asked = &line["asked"];
    assert_eq!(asked["joined"], 0, "none of it stands: {line}");
    let since = asked["unjoined_since"].as_str().unwrap_or_default();
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "since when none stood, a time: {line}"
    );
    assert_eq!(asked["typed"], typed, "beside the node's own count: {line}");
    assert!(!logged.iter().any(|line| line == IN_NO_HOLD), "{logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The node keeps when the last join left of so many conversations
// and no more, the oldest going first. A node that kept a leaving
// of every hosted join that went, those of conversations another
// machine hosts among them, which it never counts, would let as
// many of those as it keeps push out the leaving of a conversation
// here, whose sprout then kept nothing, as of one no join ever
// told of. Only a conversation hosted here leaves a time.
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
    drop(stand_in_place(dir.path(), &socket, "tern", |nth| format!("c-{nth}")).await);
    let standing = stand_in_place(dir.path(), &socket, "tern", |_| "c-9999".to_owned()).await;

    keeps_its_last_leaving(dir.path(), &socket).await;
    drop(standing);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The same of a join that leaves while others of its conversation
// stand: that is no last join's leaving, and a node that kept a
// time for it all the same would push out the oldest it kept.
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
    let each = |nth: usize| format!("c-{}", nth % (most - 1));
    drop(stand_in_place(dir.path(), &socket, "skiff", each).await);
    // One conversation's joins fill the node, standing only once
    // those have left. One of them leaves, which the next to stand
    // shows: the others of it stand still.
    let mut standing = stand_in_place(dir.path(), &socket, "skiff", |_| "c-9999".to_owned()).await;
    drop(standing.pop());
    standing.push(stands_once_room(dir.path(), &socket, "skiff", "c-9999").await);

    keeps_its_last_leaving(dir.path(), &socket).await;
    drop(standing);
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
    crate::open_files::raise_keeping_nothing()
        .expect("this process may open all the files it may have");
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
