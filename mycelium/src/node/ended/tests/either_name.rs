//! The file of the places by either of its names: which of the two a node
//! reads, which it writes, and what it makes of one it can't read.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::node::ended::sessions_held;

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
    let kept = sessions_held::kept_in(file);
    let began = u64::try_from(ago(72).as_millisecond()).expect("after 1970");
    let session = crate::fork::new_id(began, [7; 10]);
    let (command, since) = (["pi".to_owned()], ago(96).to_string());
    let found = sessions_held::Found {
        session: &session,
        hold: "5e551011",
        hosted: false,
        left: false,
        spoke: None,
    };
    let live = sessions_held::Hold {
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
    let kept = sessions_held::kept_in(&dir.path().join("kept-work.jsonl"));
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
        let kept = sessions_held::kept_in(&dir.path().join(name));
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
        let kept = sessions_held::kept_in(&dir.path().join(name));
        assert!(
            kept.sits("0193-ab", its),
            "a node that writes {name} keeps it in {its}"
        );
    }
}

/// Each line `file` keeps, as JSON.
fn lines_of(file: &Path) -> Vec<Value> {
    let kept = fs::read_to_string(file).expect("the file is read");
    let lines = kept.lines().map(serde_json::from_str);
    lines.collect::<Result<_, _>>().expect("each line is JSON")
}

// The step back, one way: a machine run by a build that writes the
// later name is put back on this one. A hold marked meanwhile is
// marked in the later file alone, and a node that read only the file
// it writes would take that hold's command as its starter's word.
#[test]
fn a_mark_kept_by_the_later_name_is_known_to_a_node_that_writes_the_earlier() {
    let dir = tempfile::tempdir().expect("a folder");
    lay(dir.path(), LATER, &[marked("aaaa0001")]);
    for earlier in [None, Some(vec![]), Some(vec![marked("bbbb0002")])] {
        if let Some(lines) = &earlier {
            lay(dir.path(), EARLIER, lines);
        }
        let kept = sessions_held::kept_in(&dir.path().join(EARLIER));
        assert!(
            kept.is_marked("aaaa0001"),
            "the later file marks it, beside an earlier that keeps {earlier:?}"
        );
        assert!(
            !kept.is_marked("dddd0004"),
            "and a hold neither marks isn't"
        );
    }
}

// The same the other way: a build that writes the later name, run
// after one that reads and writes the earlier alone, knows each mark
// that one made.
#[test]
fn a_mark_kept_by_the_earlier_name_is_known_to_a_node_that_writes_the_later() {
    let dir = tempfile::tempdir().expect("a folder");
    lay(dir.path(), EARLIER, &[marked("aaaa0001")]);
    let alone = sessions_held::kept_in(&dir.path().join(LATER));
    assert!(
        alone.is_marked("aaaa0001"),
        "the earlier file marks it, and nothing stands by the later name"
    );
    lay(dir.path(), LATER, &[marked("bbbb0002")]);
    let kept = sessions_held::kept_in(&dir.path().join(LATER));
    for hold in ["aaaa0001", "bbbb0002"] {
        assert!(kept.is_marked(hold), "a mark in either file stands: {hold}");
    }
    assert!(
        !kept.is_marked("dddd0004"),
        "and a hold neither marks isn't"
    );
}

// A start that names a session moves it to another hold, so of two
// holds the files keep it in, the one it was taken as later is where
// it is, whichever file says so.
#[test]
fn a_session_kept_by_both_names_sits_where_it_was_taken_later() {
    for (later_in, hold) in [(EARLIER, "aaaa0001"), (LATER, "bbbb0002")] {
        let dir = tempfile::tempdir().expect("a folder");
        let since = |name| ago(if name == later_in { 2 } else { 5 });
        let earlier = sat("0193-ab", "aaaa0001", since(EARLIER));
        let later = sat("0193-ab", "bbbb0002", since(LATER));
        lay(dir.path(), EARLIER, &[earlier]);
        lay(dir.path(), LATER, &[later]);
        for name in [EARLIER, LATER] {
            let kept = sessions_held::kept_in(&dir.path().join(name));
            assert!(
                kept.sits("0193-ab", hold),
                "{later_in} took it later, so a node that writes {name} keeps it in {hold}"
            );
        }
    }
}

// A node that finds the file by its other name alone is not the first
// here to keep any: the first takes each session it finds in a hold
// as that hold's, which is nobody's to say once a node has kept them.
#[test]
fn a_node_that_finds_only_the_other_name_is_not_the_first_here() {
    for (name, other) in [(EARLIER, LATER), (LATER, EARLIER)] {
        let dir = tempfile::tempdir().expect("a folder");
        lay(dir.path(), other, &[]);
        assert!(
            !first_here(&dir.path().join(name)),
            "a node that writes {name} where a node before it wrote {other}"
        );
    }
}

// What a node writes is the whole of what it keeps, what it read by
// the other name with it, so a build that reads that file alone
// misses nothing; and the other file is neither written nor taken
// away, so a build that writes it finds it as the last such left it.
#[test]
fn a_node_writes_what_both_names_kept_and_leaves_the_other_file_as_it_was() {
    for (name, other) in [(EARLIER, LATER), (LATER, EARLIER)] {
        let dir = tempfile::tempdir().expect("a folder");
        lay(dir.path(), name, &[marked("aaaa0001")]);
        let theirs = [marked("bbbb0002"), sat("0193-ab", "bbbb0002", ago(2))];
        lay(dir.path(), other, &theirs);
        let kept = sessions_held::kept_in(&dir.path().join(name));
        kept.name("cccc0003", jiff::Timestamp::now())
            .expect("the mark is written");
        let written = lines_of(&dir.path().join(name));
        for hold in ["aaaa0001", "bbbb0002", "cccc0003"] {
            assert!(
                written.iter().any(|line| line["named"] == hold),
                "{name} keeps the mark of {hold}: {written:?}"
            );
        }
        let theirs_too = |line: &Value| line["session"] == "0193-ab" && line["hold"] == "bbbb0002";
        assert!(
            written.iter().any(theirs_too),
            "{name} keeps the session {other} kept: {written:?}"
        );
        assert_eq!(
            lines_of(&dir.path().join(other)),
            theirs,
            "{other} stands as it was"
        );
    }
}

// The file by the other name may hold a mark this node must know, so
// one that stands and can't be read is as the node's own unread: it
// trusts no hold's command and is not the first, and the log says so
// in the same words, whether or not its own file reads.
#[test]
fn a_node_that_cant_read_the_other_name_trusts_none() {
    for (name, other) in [(EARLIER, LATER), (LATER, EARLIER)] {
        for own in [None, Some(marked("aaaa0001"))] {
            let dir = tempfile::tempdir().expect("a folder");
            fs::create_dir(dir.path().join(other)).expect("a folder where the other is kept");
            if let Some(own) = &own {
                lay(dir.path(), name, std::slice::from_ref(own));
            }
            let before = unread();
            let kept = sessions_held::kept_in(&dir.path().join(name));
            assert_eq!(
                unread(),
                before + 1,
                "the log says {other} can't be read, beside a {name} that keeps {own:?}"
            );
            assert!(
                kept.is_marked("dddd0004"),
                "a hold no file marks is marked to a node that can't read {other}"
            );
            assert!(
                !first_here(&dir.path().join(name)),
                "a node that can't read {other} is not the first here"
            );
        }
    }
}
