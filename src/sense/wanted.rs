//! The cover as a receptor asks it of its machine's node: the units of
//! its own source the node holds under the kind [`WANTED`], a record a
//! unit, naming no cell. So a receptor reads for every cell of its
//! machine and is told of none of them.
//!
//! What the node answers is checked as any outside word is: each unit
//! is read by the grammar again, and an answer holding one that is no
//! unit is refused whole, so nothing a receptor is handed to read was
//! shaped by anything but the grammar.

use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::Unit;

/// The kind a node holds the cover under.
pub const WANTED: &str = "wanted";

/// The units of `source` in the cover the node at `socket` holds, in
/// the order units sort by, giving up on any read or write taking
/// longer than `within`. None is no error: no cell senses that source.
///
/// # Errors
///
/// When `source` isn't a source's name, which is said before any node
/// is asked; when no node answers, or it holds no such kind, as a node
/// too old for it doesn't; or when it says a unit that is none.
pub fn wanted(socket: &Path, source: &str, within: Duration) -> io::Result<Vec<Unit>> {
    if !super::is_key(source) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "a source is 1 to {} lowercase letters, as `changes` is",
                super::LONGEST_SOURCE
            ),
        ));
    }
    of_source(&crate::swarm::records(socket, WANTED, within)?, source)
}

/// The units of `source` among `records`, a node's of the kind
/// [`WANTED`], in the order units sort by.
fn of_source(records: &[Value], source: &str) -> io::Result<Vec<Unit>> {
    // Every record is read before the source is looked at: a node that
    // says one unit wrongly speaks another grammar, and isn't believed
    // about the rest. Why a unit is none never says the unit back.
    let mut units = records
        .iter()
        .map(|record| {
            let said = record["unit"].as_str().ok_or("a record names no unit")?;
            Unit::parse(said)
        })
        .collect::<Result<Vec<Unit>, String>>()
        .map_err(|why| {
            io::Error::other(format!(
                "the node said a wanted unit that is none ({why}); it may need updating"
            ))
        })?;
    units.retain(|unit| unit.source() == source);
    units.sort_unstable();
    units.dedup();
    Ok(units)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread::JoinHandle;

    use serde_json::json;

    use super::*;

    /// A record of the cover as a node holds it.
    fn record(unit: &str) -> Value {
        json!({"key": format!("wanted:{unit}"), "kind": WANTED, "heard": 7, "unit": unit})
    }

    /// Each of `units` as it is written.
    fn written(units: &[Unit]) -> Vec<String> {
        units.iter().map(ToString::to_string).collect()
    }

    /// A node's socket in a folder of its own that answers its one
    /// client's first ask with `answer`, and hands back each line that
    /// client wrote.
    fn node_answering(answer: Value) -> (tempfile::TempDir, PathBuf, JoinHandle<Vec<Value>>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let listening = UnixListener::bind(&socket).expect("it binds");
        let answering = std::thread::spawn(move || {
            let (stream, _) = listening.accept().expect("a client comes");
            let mut reading = BufReader::new(&stream);
            let mut asked = Vec::new();
            // A hello, then the one ask.
            for _ in 0..2 {
                let mut line = String::new();
                reading.read_line(&mut line).expect("it asks");
                asked.push(serde_json::from_str(&line).expect("a JSON line"));
            }
            (&stream)
                .write_all(format!("{answer}\n").as_bytes())
                .expect("it is answered");
            asked
        });
        (dir, socket, answering)
    }

    const WITHIN: Duration = Duration::from_secs(10);

    #[test]
    fn a_receptor_is_told_its_own_sources_units_in_their_order() {
        let records = [
            record("changes/git.example/jsama/tern/4"),
            record("refs/git.example/jsama/tern"),
            record("changes/git.example/jsama/skiff"),
            record("changesets/git.example/jsama/tern"),
        ];
        assert_eq!(
            written(&of_source(&records, "changes").expect("each is a unit")),
            [
                "changes/git.example/jsama/skiff",
                "changes/git.example/jsama/tern/4"
            ],
            "its source's alone, by whole name, sorted"
        );
        assert_eq!(
            written(&of_source(&records, "talk").expect("each is a unit")),
            Vec::<String>::new(),
            "a source no cell senses has none, which is no error"
        );
    }

    #[test]
    fn an_answer_holding_a_unit_that_is_none_is_refused_whole() {
        for unsound in [
            json!({"unit": "changes/git.example/../tern"}),
            json!({"unit": "changes/git.example/jsama/tern --force"}),
            json!({"unit": 4}),
            json!({"heard": 7}),
        ] {
            let records = [record("changes/git.example/jsama/tern/4"), unsound.clone()];
            let error = of_source(&records, "changes").expect_err("one is no unit");
            assert!(
                error.to_string().contains("may need updating"),
                "{unsound} is refused, saying what to do: {error}"
            );
            // Whatever source is asked: a node that says one unit wrongly
            // isn't believed about the rest.
            of_source(&records, "refs").expect_err("one is no unit, whichever source is asked");
        }
    }

    #[test]
    fn the_cover_is_asked_of_the_node_as_its_own_kind() {
        let answer = json!({"id": 1, "records": [
            record("changes/git.example/jsama/tern/4"),
            record("refs/git.example/jsama/tern"),
        ]});
        let (_dir, socket, answering) = node_answering(answer);
        let units = wanted(&socket, "changes", WITHIN).expect("the node answers");
        assert_eq!(written(&units), ["changes/git.example/jsama/tern/4"]);
        let asked = answering.join().expect("the node's run");
        assert_eq!(
            asked[1],
            json!({"id": 1, "ask": "list", "kind": "wanted"}),
            "one ask, of the cover's kind, naming no source: what it holds names no cell"
        );
    }

    #[test]
    fn a_node_too_old_to_hold_the_cover_is_said_to_need_updating() {
        // As a node refuses a kind it doesn't hold (`daemon::refused`).
        let answer = json!({"id": 1, "error": {
            "code": "unknown-kind",
            "message": "this node holds no \"wanted\"",
        }});
        let (_dir, socket, answering) = node_answering(answer);
        let error = wanted(&socket, "changes", WITHIN).expect_err("it holds no such kind");
        answering.join().expect("the node's run");
        assert!(
            error.to_string().contains("this node holds no")
                && error.to_string().contains("may need updating"),
            "the node's reason and what to do: {error}"
        );
    }

    #[test]
    fn an_answer_that_holds_no_records_is_never_an_empty_cover() {
        for unsound in [
            json!({"id": 1}),
            json!({"id": 1, "records": "none"}),
            json!({"id": 1, "records": {"unit": "changes/git.example/jsama/tern"}}),
            json!({"id": 1, "error": {"code": "refused"}}),
            json!({"id": 1, "error": "refused", "records": []}),
        ] {
            let (_dir, socket, answering) = node_answering(unsound.clone());
            let error = wanted(&socket, "changes", WITHIN).expect_err("it says no records");
            answering.join().expect("the node's run");
            assert!(
                error.to_string().contains("may need updating"),
                "{unsound} says nothing of what is wanted: {error}"
            );
        }
    }

    #[test]
    fn what_a_node_says_is_cut_to_its_cover_in_the_order_units_sort_by() {
        // Units sort by their parts: as text, `tern-2/4` would come
        // before `tern/4`.
        let records = [
            record("changes/git.example/jsama/tern-2/4"),
            record("changes/git.example/jsama/tern/4"),
            record("changes/git.example/jsama/skiff/9"),
            record("changes/git.example/jsama/tern/4"),
            record("changes/git.example/jsama/skiff"),
        ];
        assert_eq!(
            written(&of_source(&records, "changes").expect("each is a unit")),
            [
                "changes/git.example/jsama/skiff",
                "changes/git.example/jsama/tern/4",
                "changes/git.example/jsama/tern-2/4",
            ],
            "each unit once, none that another holds, whatever the node said"
        );
    }

    #[test]
    fn a_node_that_doesnt_answer_in_time_is_named_with_the_wait() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        // It takes the connection and says nothing.
        let _listening = UnixListener::bind(&socket).expect("it binds");
        let within = Duration::from_millis(200);
        let error = wanted(&socket, "changes", within).expect_err("nothing is answered");
        assert!(
            error.to_string().contains("didn't answer within 200ms")
                && error.to_string().contains("node.sock"),
            "which node, and how long it was waited on: {error}"
        );
    }

    #[test]
    fn a_word_that_is_no_source_is_refused_before_any_node_is_asked() {
        let nowhere = Path::new("/nonexistent/node.sock");
        for unsound in [
            "",
            "Changes",
            "changes/git.example",
            "pull-requests",
            "aaaaaaaaaaaaaaaaa",
        ] {
            let error = wanted(nowhere, unsound, WITHIN).expect_err("no source");
            assert_eq!(
                error.kind(),
                io::ErrorKind::InvalidInput,
                "{unsound:?} is asked wrongly, and no socket was tried: {error}"
            );
        }
        let error = wanted(nowhere, "changes", WITHIN).expect_err("no node is there");
        assert_ne!(
            error.kind(),
            io::ErrorKind::InvalidInput,
            "a source asked of no node fails as a run does: {error}"
        );
    }
}
