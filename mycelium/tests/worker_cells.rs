//! What a session on a worker lists of every cell, as its own process
//! with no node's socket to open: `mycelium cells` asked of the worker
//! socket its node named to it, whose list past thirty folds for a
//! person unless every cell is asked for with `--all`.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod worker;

/// How many cells the stand-in holds: one past the thirty a list of
/// cells shows before it folds.
const MANY: usize = 31;

/// The address of the stand-in's `n`th cell, `CELL01` to `CELL31`, so
/// that none is read inside another.
fn address(n: usize) -> String {
    format!("CELL{n:02}")
}

/// What the stand-in's node answers a read of this machine's cells:
/// [`MANY`] sessions, each busy, and that its hold reads no further
/// than this machine.
fn answer() -> String {
    let sessions: Vec<String> = (1..=MANY)
        .map(|n| {
            let cell = address(n);
            format!(
                r#"{{"key":"session:{cell}","id":"{n:04x}","address":"{cell}","title":"Cell {n}","state":"busy","machine":"skiff","groups":[]}}"#
            )
        })
        .collect();
    format!(
        r#"{{"Ok":{{"Cells":{{"realm":"work","sessions":[{}],"machines":[{{"name":"skiff","state":"ready"}}],"alone":"its hold runs in the strict fence"}}}}}}"#,
        sessions.join(",")
    )
}

/// The one line a session with no node socket asks a worker socket
/// for this machine's cells.
const CELLS: &str = r#"{"Cells":{}}"#;

/// A worker socket in `dir` that answers a read of the cells as
/// [`answer`] says and hangs up on any other line, beside every line
/// it was asked, in the order asked.
fn worker(dir: &Path) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                kept.lock().expect("the lines asked").push(line.clone());
                if line != CELLS || writeln!(writing, "{}", answer()).is_err() {
                    break;
                }
            }
        }
    });
    (path, asked)
}

/// The cells among the stand-in's that `printed` doesn't name.
fn unlisted(printed: &str) -> Vec<String> {
    (1..=MANY)
        .map(address)
        .filter(|cell| !printed.contains(cell.as_str()))
        .collect()
}

// A read refused for a cell no cell of this machine senses by says
// `mycelium --realm work cells --all` lists each cell by its address,
// since bare `cells` folds past thirty (src/node/sensed/mod.rs). That
// call was named on a reading of the source, and no case ran it
// (KP0L6A, 11 December 2026). Run here over thirty-one cells.
#[test]
fn every_cell_of_thirty_one_is_listed_by_its_address_where_all_are_asked() {
    let dir = tempfile::tempdir().expect("a folder");
    let (worker, asked) = worker(dir.path());
    let all = worker::on_worker(dir.path(), &worker, "work", &["cells", "--all"], "");
    let listed = String::from_utf8_lossy(&all.stdout);
    assert!(all.status.success(), "it is answered: {all:?}");
    assert_eq!(
        *asked.lock().expect("the lines asked"),
        [CELLS],
        "it asks the worker socket this machine's cells, once"
    );
    assert_eq!(
        unlisted(&listed),
        Vec::<String>::new(),
        "each cell is listed by its address, none folded: {listed}"
    );
    let folded = worker::on_worker(dir.path(), &worker, "work", &["cells"], "");
    let shown = String::from_utf8_lossy(&folded.stdout);
    assert!(folded.status.success(), "it is answered: {folded:?}");
    assert!(
        !unlisted(&shown).is_empty(),
        "asked without --all, thirty-one fold: {shown}"
    );
    assert!(
        shown.contains("see every one with: mycelium --realm work cells --all"),
        "and the fold names the call that lists them all: {shown}"
    );
    assert_eq!(
        *asked.lock().expect("the lines asked"),
        [CELLS, CELLS],
        "asked again, it asks the same line once more"
    );
}
