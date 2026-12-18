//! An end a cell asks of a hold held here ends that hold alone. A
//! hold ends what it sprouted only where the person ended it, so a
//! cell that ends a hold it started leaves that hold's sprouts
//! living, whatever each is doing.
//!
//! A node runs in this, so its own sweep is what would end a sprout.
//! The case waits that sweep out by a control: the sprout of a hold
//! the person ends afterwards, which a sweep that has looked since
//! both ends must end.

use super::kept_beside::held_of;
use super::*;

/// How long the control's sprout is waited for: past the minute a
/// node looks at what is held by, should its watch miss the change.
const SWEPT_WITHIN: Duration = Duration::from_secs(150);

/// Lays in the folder of held sessions beside `socket` a hold `id`
/// whose holder runs and whose socket is a file, so an end of it
/// signals nothing and only takes its record away.
fn held(socket: &Path, id: &str) {
    let held = held_of(socket);
    fs::create_dir_all(&held).expect("the held folder");
    let keeps = json!({"id": id, "command": ["pi"], "folder": "/",
                       "holder": std::process::id(), "pid": P5151, "parked": false,
                       "since": "2026-12-07T19:00:00Z"});
    fs::write(held.join(format!("{id}.json")), keeps.to_string()).expect("its record");
    fs::write(hold::socket(&held, id), "").expect("its socket stands");
}

/// The record of the hold `id` beside `socket`.
fn record(socket: &Path, id: &str) -> PathBuf {
    held_of(socket).join(format!("{id}.json"))
}

/// A line of the book of starts: a start ASKER1 asked that landed on
/// skiff as the hold `held`, saying `sprouted_from` where it is a
/// sprout of that hold.
fn booked(held: &str, sprouted_from: Option<&str>) -> String {
    let mut line = json!({"at": jiff::Timestamp::now().as_millisecond(),
                          "by": {"Agent": "fence"}, "started_by": "ASKER1",
                          "machine": "skiff", "held": held});
    if let Some(parent) = sprouted_from {
        line["sprouted_from"] = json!(parent);
    }
    format!("{line}\n")
}

/// What skiff's node at `socket` answers an end of `held`.
async fn ends(socket: &Path, held: &str) -> Reply {
    let held = held.to_owned();
    ask(
        socket.to_owned(),
        Request::End(crate::wire::EndAsked { held, tree: None }),
    )
    .await
}

#[tokio::test]
async fn a_cells_end_of_a_hold_it_started_here_leaves_what_that_hold_sprouted_holding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_runs(&socket, true);
    let book = [
        booked("a1a1a1a1", None),
        booked("c1c1c1c1", Some("a1a1a1a1")),
        booked("b1b1b1b1", None),
        booked("d1d1d1d1", Some("b1b1b1b1")),
    ];
    fs::write(socket.with_file_name("starts.jsonl"), book.concat()).expect("a book");
    for id in ["a1a1a1a1", "c1c1c1c1", "b1b1b1b1", "d1d1d1d1"] {
        held(&socket, id);
    }
    let store = Memory::default();
    let (stop, node) = node(&store, "skiff", Vec::<Piped>::new(), None, &socket);
    store.start_here(
        "s-asker",
        json!({"session": "s-asker", "addresses": ["ASKER1"], "groups": [],
               "busy": false, "state": "listening", "fence": "strict",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": P7001, "startTicks": started_at(P7001)}}),
        true,
    );
    holds_log(&socket, P7001, "s-asker");

    asks_below(&socket, P7001);
    let cells = ends(&socket, "a1a1a1a1").await;
    assert!(
        !record(&socket, "a1a1a1a1").exists(),
        "the control: ASKER1, its starter by the book, ends a1a1a1a1: {cells:?}"
    );
    asks_as_person(&socket);
    let persons = ends(&socket, "b1b1b1b1").await;
    assert!(
        !record(&socket, "b1b1b1b1").exists(),
        "the control: the person ends b1b1b1b1: {persons:?}"
    );
    let control = record(&socket, "d1d1d1d1");
    let swept = async {
        while control.exists() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(SWEPT_WITHIN, swept)
        .await
        .expect("the control: a sweep ends the sprout of the hold the person ended");

    assert!(
        record(&socket, "c1c1c1c1").exists(),
        "c1c1c1c1 was ended with the hold it was sprouted from, which a cell ended"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}
