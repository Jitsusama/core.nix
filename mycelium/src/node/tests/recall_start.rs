//! The tests of a recall whose asker's start the node read none of as
//! it took the connection up: what the asker is told, what the node's
//! log says where the read was the node's own to fail, and that only
//! a new connection is read afresh.

use super::recalled::{Node, began, line, reader_saying, recalls, seeks, skiff, socket_in};
use super::*;

/// What a recall is refused with on a connection whose asker's start
/// was never read.
const UNREAD: &str = "when the process that asked began wasn't read as its connection was \
                      taken up, so it can't be told from one that took its number: connect \
                      again, and where the node's own read failed its log says why";

/// What opens the log's line of a start the node's own read failed
/// at, as a client of the node's socket is taken up.
fn unread_opens() -> String {
    let pid = std::process::id();
    format!("when process {pid}, a client just taken up, began wasn't read, so ")
}

/// That line whole, with the error a read of `stat` ends in.
fn unread_line(stat: &Path) -> String {
    let error = fs::read(stat).expect_err("no read reads it");
    format!(
        "{}on this connection what is held to its process is refused or weighed as no \
         link's end, and the person's places and sprout are judged on this node's disk: \
         {error}; said once an hour for each socket and error",
        unread_opens()
    )
}

/// What the log says of `unsaid` more starts unread as process
/// `pid`'s was, each a `taken` taken up, the last of them `last`.
fn owed_line(unsaid: u64, taken: &str, pid: u32, last: &[u32]) -> String {
    let last: Vec<String> = last.iter().map(ToString::to_string).collect();
    format!(
        "{unsaid} more, each a {taken} just taken up, began unread as process {pid} did, in \
         the hour after that was said, and went unsaid; the last of them by process: {}",
        last.join(", ")
    )
}

/// The lines of `said` that tell of a start unread, a first or a
/// count.
fn unread_told(said: &[String]) -> Vec<&String> {
    (said.iter())
        .filter(|line| line.contains("began wasn't read") || line.contains("began unread"))
        .collect()
}

/// A stand-in for /proc in `dir`, as a node reads its processes.
fn procs_in(dir: &Path) -> Processes {
    let procs = dir.join("proc");
    fs::create_dir_all(&procs).expect("a folder of processes");
    Processes::Folder(procs)
}

/// Process `pid` of `processes` with a stat that is a folder, which
/// no read reads, and its path.
fn unread_stat(processes: &Processes, pid: u32) -> PathBuf {
    let Processes::Folder(procs) = processes else {
        panic!("a folder of processes");
    };
    let stat = procs.join(pid.to_string()).join("stat");
    fs::create_dir_all(&stat).expect("a stat that is a folder");
    stat
}

/// Lets what the clock woke run.
async fn settled() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

/// The lines of `said` that open as a start the node's own read
/// failed at does.
fn unread_in(said: &[String]) -> Vec<&String> {
    let opens = unread_opens();
    (said.iter())
        .filter(|line| line.starts_with(&opens))
        .collect()
}

/// Skiff's node in `dir`, its reader answering one line of `s-a`, and
/// where it listens.
async fn skiff_read(dir: &Path) -> (Node, PathBuf) {
    let said = json!({"recalled": [{"id": "s-a", "lines": [line(4, "the tide turns")],
                                    "older": 0}], "unread": []});
    reader_saying(dir, &said.to_string());
    let (_client, node) = skiff(dir).await;
    (node, socket_in(dir))
}

/// The asker's stat in the stand-in for /proc beside `socket`.
fn stat_of(socket: &Path) -> PathBuf {
    let asker = procs_of(socket).join(std::process::id().to_string());
    asker.join("stat")
}

// One the node read no start of as it took its connection up is told
// so, its start unread still or read since, and told to connect
// again, which is all that reads it afresh: the words said that
// connecting again mends it, which a node still short of files
// makes false (our council on the unread start, 9 December 2026).
#[tokio::test]
async fn a_recall_whose_askers_start_was_never_read_is_told_to_connect_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;

    for reads_now in [false, true] {
        if reads_now {
            began(&socket, 4242);
        }
        let refused = recalls(&mut late, json!([seeks("s-a")])).await;
        assert_eq!(
            refused["error"],
            json!({"code": "refused", "message": UNREAD}),
            "one whose start was never read is refused, read now or not: {reads_now}"
        );
    }
    assert!(
        !dir.path().join("skiff").join("asked").exists(),
        "and the reader is handed nothing for either"
    );

    let mut again = Speaking::greeted(&socket).await;
    let answered = recalls(&mut again, json!([seeks("s-a")])).await;
    assert_eq!(
        answered["unread"],
        json!([]),
        "a connection made again, its asker's start read, is answered: {answered}"
    );
}

// The same council: a read of the node's own that fails, as where it
// is out of files, left the same unread start as a process that had
// gone, and nothing said so anywhere: the person was told to connect
// again and nobody learned the node was short of files. A stat that
// is a folder stands in for a read that fails.
#[tokio::test]
async fn a_start_the_nodes_own_read_failed_at_is_said_in_its_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    let stat = stat_of(&socket);
    fs::remove_file(&stat).expect("its stat is taken away");
    fs::create_dir(&stat).expect("and is a folder, which no read reads");

    let before = crate::lines::said().len();
    let mut late = Speaking::greeted(&socket).await;
    let said = crate::lines::said().split_off(before);
    assert_eq!(
        unread_in(&said),
        [&unread_line(&stat)],
        "said once as the connection is taken up, naming its process and the error its \
         read ended in: {said:?}"
    );

    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message": UNREAD}),
        "and its recall is refused, pointing at that line"
    );
    let since = crate::lines::said().split_off(before);
    assert_eq!(
        unread_in(&since).len(),
        1,
        "the ask says it no second time: {since:?}"
    );
}

// Whoever connects chooses how often, and a node short of files
// fails each read the same way: the line was said for every
// connection, so a loop of them wrote the node's log at the pace it
// connected (a council on that line, 9 December 2026). It is said
// once an hour for each socket and error, and the next says how many
// went unsaid.
#[tokio::test]
async fn a_start_unread_again_is_left_unsaid_for_an_hour_and_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    let stat = stat_of(&socket);
    fs::remove_file(&stat).expect("its stat is taken away");
    fs::create_dir(&stat).expect("and is a folder, which no read reads");

    let before = crate::lines::said().len();
    let _first = Speaking::greeted(&socket).await;
    let _second = Speaking::greeted(&socket).await;
    let _third = Speaking::greeted(&socket).await;
    let said = crate::lines::said().split_off(before);
    let first = unread_line(&stat);
    assert_eq!(
        unread_told(&said),
        [&first],
        "three connections inside the hour are one line: {said:?}"
    );

    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    tokio::time::resume();
    let _fourth = Speaking::greeted(&socket).await;
    let said = crate::lines::said().split_off(before);
    let pid = std::process::id();
    assert_eq!(
        unread_told(&said),
        [&first, &owed_line(2, "client", pid, &[pid, pid]), &first],
        "an hour on the two left unsaid are counted, and the next is said whole: {said:?}"
    );
}

// The line said what holds on the connection in one sentence for
// both sockets, which was true of neither whole: at the node's own
// the person's places and sprout are judged on the node's disk and
// nothing is refused, and at the worker's none is a link's end
// either way and a presence then stands for no hold. And its tail
// counted nought since a last line there never was (our council on
// the pace, 9 December 2026).
#[test]
fn a_start_unread_is_said_with_what_holds_at_its_socket_and_no_count_of_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = procs_in(dir.path());
    let stat = unread_stat(&processes, 41);
    let error = fs::read(&stat).expect_err("no read reads it");

    let before = crate::lines::said().len();
    assert_eq!(start_taken(41, &processes, "client"), None);
    assert_eq!(start_taken(41, &processes, "worker"), None);
    let said = crate::lines::said().split_off(before);
    let client = format!(
        "when process 41, a client just taken up, began wasn't read, so on this connection \
         what is held to its process is refused or weighed as no link's end, and the \
         person's places and sprout are judged on this node's disk: {error}; said once an \
         hour for each socket and error"
    );
    let worker = format!(
        "when process 41, a worker just taken up, began wasn't read, so on this connection \
         what is held to its process is refused, and its presence stands for no hold: \
         {error}; said once an hour for each socket and error"
    );
    assert_eq!(unread_told(&said), [&client, &worker], "{said:?}");
}

// The count of those left unsaid was said only by the next failure
// past the hour, so a burst that stopped was never counted, or was
// counted on a line days later, and none of its processes was
// named: whoever was refused inside the hour found no line of
// theirs (the same council). The clock says the count once the
// hour is up, with the last four of them.
#[tokio::test(start_paused = true)]
async fn starts_left_unsaid_are_counted_by_the_clock_with_the_last_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = procs_in(dir.path());
    let before = crate::lines::said().len();
    for pid in 41..=47 {
        unread_stat(&processes, pid);
        let pid = i32::try_from(pid).expect("a process id");
        assert_eq!(start_taken(pid, &processes, "client"), None);
    }
    tokio::time::advance(Duration::from_secs(60 * 60 - 1)).await;
    settled().await;
    let said = crate::lines::said().split_off(before);
    assert_eq!(
        unread_told(&said).len(),
        1,
        "a second short of the hour the six are unsaid still: {said:?}"
    );

    tokio::time::advance(Duration::from_secs(1)).await;
    settled().await;
    let said = crate::lines::said().split_off(before);
    let owed = owed_line(6, "client", 41, &[44, 45, 46, 47]);
    assert_eq!(
        unread_told(&said).get(1).copied(),
        Some(&owed),
        "at the hour the clock says the six, and the last four of them: {said:?}"
    );

    unread_stat(&processes, 48);
    assert_eq!(start_taken(48, &processes, "client"), None);
    let said = crate::lines::said().split_off(before);
    let told = unread_told(&said);
    assert_eq!(told.len(), 3, "the next is said whole: {said:?}");
    assert!(
        told[2].starts_with("when process 48, a client just taken up, began wasn't read"),
        "and counts none again: {said:?}"
    );
}

// Mutants of the pace that lived on its first tests (the same
// council): a pace of a second, a key with no socket in it, and a
// key with no error in it each passed them.
#[tokio::test(start_paused = true)]
async fn a_start_unread_a_second_short_of_the_hour_is_unsaid_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = procs_in(dir.path());
    unread_stat(&processes, 41);
    let before = crate::lines::said().len();
    assert_eq!(start_taken(41, &processes, "client"), None);
    tokio::time::advance(Duration::from_secs(60 * 60 - 1)).await;
    assert_eq!(start_taken(41, &processes, "client"), None);
    let said = crate::lines::said().split_off(before);
    let opens: Vec<&String> = (said.iter())
        .filter(|line| line.starts_with("when process 41, a client just taken up"))
        .collect();
    assert_eq!(opens.len(), 1, "one line in the hour: {said:?}");
}

#[test]
fn a_start_unread_is_paced_for_each_socket_and_each_error_apart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = procs_in(dir.path());
    unread_stat(&processes, 41);
    let Processes::Folder(procs) = &processes else {
        panic!("a folder of processes");
    };
    // One whose stat is cut short: a read that ends in no number
    // of the kernel's.
    fs::create_dir_all(procs.join("42")).expect("a process");
    fs::write(procs.join("42").join("stat"), "42 (cut) S 1").expect("a stat cut short");

    let before = crate::lines::said().len();
    for _ in 0..2 {
        assert_eq!(start_taken(41, &processes, "client"), None);
        assert_eq!(start_taken(41, &processes, "worker"), None);
        assert_eq!(start_taken(42, &processes, "client"), None);
    }
    let said = crate::lines::said().split_off(before);
    let opens = |opening: &str| {
        (said.iter())
            .filter(|line| line.starts_with(opening))
            .count()
    };
    assert_eq!(
        [
            opens("when process 41, a client just taken up"),
            opens("when process 41, a worker just taken up"),
            opens("when process 42, a client just taken up"),
        ],
        [1, 1, 1],
        "each socket and each error says its own line, once: {said:?}"
    );
}

// A worker that had gone as it was taken up is no failed read, at
// the worker's socket as at the node's own.
#[test]
fn a_workers_start_gone_as_it_is_taken_up_is_not_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = procs_in(dir.path());
    let before = crate::lines::said().len();
    assert_eq!(start_taken(41, &processes, "worker"), None);
    let said = crate::lines::said().split_off(before);
    assert!(
        unread_told(&said).is_empty(),
        "a start there was none of to read is no failed read: {said:?}"
    );
}

// A process names itself, and the kernel writes the name into its
// stat as it is. A name that is no text failed the read, so such a
// process's start was unread, and since the node says a failed read
// it was said as the node's own fault, as often as the process
// connected (the same council).
#[test]
fn a_start_is_read_whatever_bytes_its_process_is_named_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let process = dir.path().join("7");
    fs::create_dir(&process).expect("its folder is made");
    let mut stat = b"7 (".to_vec();
    stat.extend([0xff, b')', b' ', 0xfe]);
    stat.extend(b") S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 4242 0 0\n");
    fs::write(process.join("stat"), stat).expect("its stat is written");

    assert_eq!(
        asker::started(dir.path(), 7),
        Some(4242),
        "the start follows the name's last bracket, whatever the name holds"
    );
}

// What tells a process that had gone from a read that failed, each
// by the read's own answer: one gone is none, and a stat that holds
// no start is a failed read in words of its own, which the log then
// says. Nothing asked either of the read itself.
#[test]
fn a_stat_with_no_start_is_a_failed_read_and_a_process_gone_is_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let process = dir.path().join("7");
    let read = || asker::start(dir.path(), 7);
    assert!(matches!(read(), Ok(None)), "no such process");
    fs::create_dir(&process).expect("its folder is made");
    assert!(matches!(read(), Ok(None)), "one whose stat has gone");

    let stat = process.join("stat");
    fs::write(&stat, "7 (mycelium) S 1\n").expect("a stat cut short");
    let short = read().expect_err("a stat that holds no start");
    assert_eq!(
        short.to_string(),
        "its stat holds no start where one is looked for"
    );
    assert_eq!(
        short.raw_os_error(),
        None,
        "which is no error of the kernel's"
    );

    let bracketed = "7 (a) 1 2 3) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 4242 0 0\n";
    fs::write(&stat, bracketed).expect("a name that holds a bracket");
    assert!(
        matches!(read(), Ok(Some(4242))),
        "read past the last bracket"
    );

    fs::remove_file(&stat).expect("its stat is taken away");
    fs::create_dir(&stat).expect("and is a folder, which no read reads");
    let failed = read().expect_err("a read that failed");
    assert!(
        failed.raw_os_error().is_some(),
        "the kernel's own: {failed}"
    );
}

// The unread words are said only once both judgements have passed:
// said ahead of them, an agent's process on such a connection would
// be told to connect again, which mends nothing for it.
#[tokio::test]
async fn an_agents_process_whose_start_was_never_read_is_refused_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;

    asks_below(&socket, P7003);
    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message":
            "this asks from mycelium-pi-f3d9.scope, an agent's, so it can't recall what \
             sessions wrote: only the person's own login does"}),
        "an agent is refused as one, its start read or not"
    );
}

// That pin reaches the first judgement alone. The second catches a
// fenced session's command that left its pi's line, which stands in
// the person's own unit and differs from his shell only in the marks
// a fence leaves: it too is refused as what it is, not told to
// connect again.
#[tokio::test]
async fn a_fenced_process_in_the_persons_unit_whose_start_was_never_read_is_refused_as_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;

    asks_as_the_person(&socket);
    let asker = procs_of(&socket).join(std::process::id().to_string());
    fs::write(
        asker.join("status"),
        "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n",
    )
    .expect("its status is written");
    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message":
            "this asker, judged a strictly fenced agent, can't recall what sessions wrote: \
             only the person's own login does"}),
        "one the second judgement refuses is refused as it, its start read or not"
    );
}

// A process that had gone as its connection was taken up is no fault
// of the node's, and a client that leaves early is an everyday thing:
// the log says nothing of its start.
#[tokio::test]
async fn a_start_gone_as_its_connection_was_taken_up_is_not_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff_read(dir.path()).await;
    fs::remove_file(stat_of(&socket)).expect("its stat is taken away");

    let before = crate::lines::said().len();
    let mut late = Speaking::greeted(&socket).await;
    let refused = recalls(&mut late, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"]["code"],
        json!("refused"),
        "its recall is refused: {refused}"
    );
    let said = crate::lines::said().split_off(before);
    assert!(
        unread_in(&said).is_empty(),
        "a start there was none of to read is no failed read: {said:?}"
    );
}

// A connection the kernel names no process of is refused before any
// start is weighed, in the first judgement's words: there is no
// number to hold a start to, and connecting again changes nothing.
#[tokio::test]
async fn a_recall_the_kernel_names_no_process_of_is_refused_in_the_first_judgements_words() {
    let mut shared = listening_here(&[]);
    (shared.client, shared.client_started) = (None, None);

    let refused = shared
        .recall(&json!({"sessions": [seeks("s-a")]}))
        .await
        .expect_err("nothing names who asks");
    assert_eq!(
        refused,
        "nothing names the process that asks, so it can't recall what sessions wrote: only \
         the person's own login does"
    );
}
