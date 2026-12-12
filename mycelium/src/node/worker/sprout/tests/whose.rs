//! Whose the hold a sprout is asked from at the node's own socket
//! is, where the reading of `typed.rs` fell short: a hold two
//! sessions' pis run beside in, and one whose session changes
//! between the reading of how it stood and the count of the start.
//! Held to Linux, as every case that reads a start kept at that
//! socket.

use super::typed::{asks_as, at_its_own_socket, kept_of, not_its_alone, sprout_here, stands};
use super::*;

/// Says in the stand-in for `/proc` under `dir` that `pid` is a pi
/// the hold's program, `4242`, started.
fn a_pi_below(dir: &Path, pid: i32) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    fs::write(
        process.join("status"),
        format!("Name:\tpi\nPPid:\t{P4242}\n"),
    )
    .expect("its status is written");
}

/// The status the kernel keeps of a process the pi `pid` started by
/// itself and fenced in nothing.
fn a_tool_of(pid: i32) -> String {
    format!("Name:\tmycelium\nPPid:\t{pid}\nNoNewPrivs:\t0\n")
}

// Only the sessions owned on the asker's own line were counted, so
// a hold two sessions' pis ran beside in, below one program, read
// as the asker's session's alone: its start kept the hold's
// terminals and what it said was typed, though they are as much
// the other's (found by a read of the change that brought the
// count, 11 December 2026). Every session owned in the hold is
// counted, wherever in it, and the log says how many of them are
// on the asker's line.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_keeps_nothing_of_a_hold_two_sessions_run_beside_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});

    // Two pis the hold's program started, each a session's own, and
    // the program no session's: this process is a tool of the first.
    let (first, second) = (crate::stand_in::pid(6262), crate::stand_in::pid(6363));
    a_pi_below(dir.path(), first);
    a_pi_below(dir.path(), second);
    let mut said = presence("01b2", "7WRKR1");
    said["owner"] = json!({"pid": first});
    store.start_here("01b2", said, true);
    let mut said = presence("01c3", "7BESIDE");
    said["owner"] = json!({"pid": second});
    store.start_here("01c3", said, true);
    crate::node::tests::listed_as(socket.clone(), "01c3", |_| true).await;
    asks_as(dir.path(), &a_tool_of(first));

    let before = crate::lines::said().len();
    let line = kept_of(&socket, sprout_here(dir.path(), "harbour#12", &typed)).await;
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "two beside each other: {line}");
    let told = not_its_alone(2, 1);
    let said = logged.iter().filter(|line| **line == told).count();
    assert_eq!(said, 1, "said once of two beside each other: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// How a hold stood was read on one reading of the sessions standing
// here and the start counted on a later one, with reads of the disk
// between, so a session that came to stand in between was charged
// the start and credited with the terminals and the typed word of
// the one the hold was read for (found by the same read). What was
// read is kept only of a start that counts toward the cell it was
// read for, and the log says what was dropped. The sprout is held
// between the two readings here by a pipe where the machine's
// declaring is read, which the node reads off its serving thread
// once the sessions are read and before the start is counted.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_whose_cell_changes_before_its_start_is_counted_keeps_nothing_of_how_it_stood() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = at_its_own_socket(dir.path(), &socket, &store).await;
    stands(dir.path(), 1, None);
    let typed = json!({"line": "7e".repeat(32), "at": 1_795_000_000_000_i64,
                       "changes": ["harbour#12"]});
    // A pi the hold's pi started, no session's yet, whose tool asks:
    // it asks as the hold's own session, the nearest owned above it.
    let below = crate::stand_in::pid(6161);
    a_pi_below(dir.path(), below);
    asks_as(dir.path(), &a_tool_of(below));
    let declared = socket.with_file_name("declared.json");
    let whole = fs::read(&declared).expect("what the machine declares");
    let aside = declared.with_file_name("declared.json.aside");
    fs::write(&aside, &whole).expect("it is written aside");
    fs::remove_file(&declared).expect("it is taken away");
    let made = std::process::Command::new("mkfifo")
        .arg(&declared)
        .status()
        .expect("mkfifo ran");
    assert!(made.success(), "mkfifo made no pipe: {made}");

    let before = crate::lines::said().len();
    let asking = tokio::spawn({
        let (socket, sprout) = (
            socket.clone(),
            sprout_here(dir.path(), "harbour#12", &typed),
        );
        async move { kept_of(&socket, sprout).await }
    });
    // Opened once the node reads it: the sessions are read by then.
    let pipe = tokio::task::spawn_blocking({
        let declared = declared.clone();
        move || fs::OpenOptions::new().write(true).open(declared)
    });
    let mut pipe = pipe.await.expect("the open's run").expect("the pipe opens");
    // Whatever reads the declaring after reads it as it was.
    fs::rename(&aside, &declared).expect("it is put back");
    let mut said = presence("01c3", "7BELOW");
    said["owner"] = json!({"pid": below});
    store.start_here("01c3", said, true);
    crate::node::tests::listed_as(socket.clone(), "01c3", |_| true).await;
    pipe.write_all(&whole).expect("the sprout reads on");
    drop(pipe);
    let line = asking.await.expect("the ask's run");
    let logged = crate::lines::said().split_off(before);

    assert_eq!(line["asked"], Value::Null, "another's by its count: {line}");
    let told = "a sprout at the node's own socket was read as asked by the cell 7WRKR1 where \
                the node read how its asker stood, and its start counts toward the cell \
                7BELOW: the sessions standing here changed between the two readings, so \
                nothing is kept of how its asker stood, nor of what it said was typed";
    let said = logged.iter().filter(|line| *line == told).count();
    assert_eq!(said, 1, "said once of the change between: {logged:?}");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
