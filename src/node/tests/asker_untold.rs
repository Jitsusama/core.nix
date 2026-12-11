//! A start whose asker the node is told nothing of.
//!
//! A node judges who asks by what its kernel says of the process at
//! the other end of the connection. Of an asker wholly gone a Mac's
//! kernel says nothing, neither process nor account, where Linux
//! still says the process's number (seen on a Mac, 11 December
//! 2026: a node there read such askers as nobody, in some runs and
//! not in others, by whether it asked its kernel before the asker
//! had gone). An asker the node is told nothing of is judged the
//! strictest any is, an agent fenced strictly, and never looser,
//! so its start begins only where such an agent's would: a lead's
//! ruling of that day, that this fails closed and stays.
//!
//! The case pins that bound and no timing. Its asker writes its
//! ask whole and hangs up before the node's thread runs, as each
//! of `asker_gone` does, and the stand-in for /proc is told
//! nothing of it. So whichever way a Mac's kernel answers, and on
//! Linux, nothing tells the node who asked: either the kernel
//! names no process, or it names one the stand-in doesn't know.
//! The cases of `asker_gone` are Linux's alone, since each needs
//! its gone asker read as the person's shell, which only a kernel
//! that always tells a gone asker's number lets a stand-in say.

use super::*;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;

// The asker is gone before the node reads its ask and nothing says
// who it was: judged an agent fenced strictly, for which this
// machine declares no way to run, so no holder is begun and the
// book keeps that it was placed nowhere.
#[tokio::test]
async fn a_start_whose_asker_is_told_of_by_nothing_is_judged_the_strictest_and_begins_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (holder, began_in, gate) = gated_holder(dir.path());
    fs::write(&gate, "").expect("each start may land at once");
    let holds = Starter {
        program: holder,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    };
    let _running = node(
        &Memory::default(),
        "skiff",
        Vec::<Piped>::new(),
        Some(holds),
        &socket,
    );

    let mut asking = UnixStream::connect(&socket)
        .await
        .expect("the node's socket is open");
    let mut line = serde_json::to_vec(&once_here(None)).expect("a request is JSON");
    line.push(b'\n');
    asking
        .write_all(&line)
        .await
        .expect("the ask is written whole");
    let asking = asking
        .into_std()
        .expect("its end is taken from the runtime");
    asking
        .shutdown(std::net::Shutdown::Both)
        .expect("both its ways end");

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
    let line = tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("the start is booked as it ended");
    assert_eq!(
        line["by"],
        json!({"Agent": "strict"}),
        "its asker is judged an agent fenced strictly: {line}"
    );
    assert_eq!(began(&began_in), 0, "no holder is begun: {line}");
    assert_eq!(line["held"], Value::Null, "nor is one booked: {line}");
    assert_eq!(
        line["failed"], "nowhere",
        "the book keeps that it was placed nowhere: {line}"
    );
}
