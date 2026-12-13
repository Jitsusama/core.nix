//! The file of the seats by either of its names: which of the two a
//! node reads, which it writes, and what it makes of one it can't read.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::node::ended::seats;

/// The file by the name a node writes, and by the name it is to have.
const EARLIER: &str = "seats-work.jsonl";
const LATER: &str = "hold-sessions-work.jsonl";

/// What the log says of a file it can't read.
const UNREAD: &str = "the seats of the holds here can't be read, so this node takes a session as a \
                      hold's only as it sees it begin there, and notes no end of any other: ";

/// A time `hours` before now.
fn ago(hours: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours)
}

/// The line a file keeps of `session` as the one `hold` is for, taken
/// as that at `since`.
fn sat(session: &str, hold: &str, since: jiff::Timestamp) -> Value {
    json!({"session": session, "hold": hold, "since": since.to_string(),
           "seen": ago(1).to_string()})
}

/// The line a file keeps of `hold` as one whose program named the
/// command it starts next.
fn marked(hold: &str) -> Value {
    json!({"named": hold, "seen": ago(1).to_string()})
}

/// Lays `lines` in `dir` as the file `name`.
fn lay(dir: &Path, name: &str, lines: &[Value]) {
    let mut said = String::new();
    for line in lines {
        said.push_str(&line.to_string());
        said.push('\n');
    }
    fs::write(dir.join(name), said).expect("the file is laid");
}

/// Whether the node that reads `file` is the first here to keep any:
/// at its first look it finds a session begun three days ago in a hold
/// begun four days ago, whose command names none, and only the first
/// takes such a one as that hold's. A look that can't be written
/// tells as much.
fn first_here(file: &Path) -> bool {
    let kept = seats::kept_in(file);
    let began = u64::try_from(ago(72).as_millisecond()).expect("after 1970");
    let session = crate::fork::new_id(began, [7; 10]);
    let (command, since) = (["pi".to_owned()], ago(96).to_string());
    let found = seats::Found {
        session: &session,
        hold: "5e551011",
        hosted: false,
        left: false,
        spoke: None,
    };
    let live = seats::Hold {
        id: "5e551011",
        command: &command,
        since: &since,
    };
    let _written = kept.look(&[found], &[live], &[], jiff::Timestamp::now());
    kept.sits(&session, "5e551011")
}

/// How many times the log said, on this thread, that a file can't be
/// read.
fn unread() -> usize {
    crate::lines::said_holding(UNREAD).len()
}

// A file by a name that is neither of the two has no other name: it is
// read alone, whatever stands beside it by either.
#[test]
fn a_file_by_neither_name_is_read_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    lay(dir.path(), "kept-work.jsonl", &[marked("aaaa0001")]);
    lay(dir.path(), EARLIER, &[marked("bbbb0002")]);
    lay(dir.path(), LATER, &[marked("cccc0003")]);
    let kept = seats::kept_in(&dir.path().join("kept-work.jsonl"));
    assert!(kept.is_marked("aaaa0001"), "what the file itself keeps");
    for beside in ["bbbb0002", "cccc0003"] {
        assert!(
            !kept.is_marked(beside),
            "{beside} is marked in a file that is no name of this one"
        );
    }
}

// Nothing by either name: no node here kept any before this one.
#[test]
fn where_nothing_stands_by_either_name_a_node_is_the_first_here() {
    for name in [EARLIER, LATER] {
        let dir = tempfile::tempdir().expect("a folder");
        assert!(
            first_here(&dir.path().join(name)),
            "a node that keeps them in {name} and finds no file"
        );
    }
}

// What a node can't read of the file it writes is as it was before the
// file had two names: it trusts no hold's command and is not the first,
// whatever the other name keeps, and the log says so in the same words.
#[test]
fn a_node_that_cant_read_the_file_it_writes_trusts_none_whatever_the_other_keeps() {
    for (name, other) in [(EARLIER, LATER), (LATER, EARLIER)] {
        let dir = tempfile::tempdir().expect("a folder");
        fs::create_dir(dir.path().join(name)).expect("a folder where the file is kept");
        lay(dir.path(), other, &[marked("aaaa0001")]);
        let before = unread();
        let kept = seats::kept_in(&dir.path().join(name));
        assert_eq!(unread(), before + 1, "the log says {name} can't be read");
        assert!(
            kept.is_marked("dddd0004"),
            "a hold no file marks is marked to a node that can't read {name}"
        );
        assert!(
            !first_here(&dir.path().join(name)),
            "a node that can't read {name} is not the first here"
        );
    }
}

// A session both names keep in a different hold, each taken at the
// same instant: nothing says which was later, so it is as the file the
// node writes says.
#[test]
fn a_session_taken_at_one_time_by_both_names_sits_as_the_file_a_node_writes_says() {
    let dir = tempfile::tempdir().expect("a folder");
    let since = ago(5);
    lay(dir.path(), EARLIER, &[sat("0193-ab", "aaaa0001", since)]);
    lay(dir.path(), LATER, &[sat("0193-ab", "bbbb0002", since)]);
    for (name, its) in [(EARLIER, "aaaa0001"), (LATER, "bbbb0002")] {
        let kept = seats::kept_in(&dir.path().join(name));
        assert!(
            kept.sits("0193-ab", its),
            "a node that writes {name} keeps it in {its}"
        );
    }
}
