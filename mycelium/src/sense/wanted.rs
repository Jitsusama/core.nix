//! The cover as a receptor asks it of its machine's node: the units of
//! its own source the node holds under the kind [`WANTED`], a record a
//! unit, naming no cell. So a receptor reads for every cell of its
//! machine and is told of none of them.
//!
//! What the node answers is checked as any outside word is: each unit
//! is read by the grammar again, and an answer holding one that is no
//! unit is refused whole, so nothing a receptor is handed to read was
//! shaped by anything but the grammar. What is handed on is the cover
//! of what the node said, so no unit comes twice whatever it said. A
//! unit beneath another is handed on beside it, since a node says one
//! where a cell wants it read by itself. An answer that holds no list
//! of records says nothing of what is wanted, and is never read as
//! none wanted.
//!
//! A receptor with no node socket, as a worker's reader is, asks the worker
//! socket its machine's node serves instead ([`wanted_on_worker`]):
//! one line asked, `{"Wanted": {}}`, and one answered, the units
//! alone, checked as the node's own socket's answer is. A refusal
//! there says nothing of what is wanted either.

use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::Unit;
use crate::wire::NO_SUCH_ASK;

/// The kind a node holds the cover under.
pub const WANTED: &str = "wanted";

/// The longest line a node behind a worker socket is read to say its
/// cover in, in bytes. That cover is its own machine's cells', each
/// holding at most [`super::MOST`] senses of [`super::LONGEST`]
/// bytes, so this holds what a thousand cells could want at their
/// most, on a machine that runs tens.
pub const LONGEST_COVER: u64 = 4 << 20;

/// `word` where it can name a source, as a unit opens with one.
///
/// # Errors
///
/// When it isn't 1 to 16 lowercase letters, saying so.
pub fn source(word: &str) -> Result<&str, String> {
    if super::is_key(word) {
        return Ok(word);
    }
    Err(format!(
        "a source is 1 to {} lowercase letters, as `changes` is",
        super::LONGEST_SOURCE
    ))
}

/// The units of `source` in the cover the node at `socket` holds, in
/// the order units sort by, giving up on any read or write taking
/// longer than `within`. None is no error: no cell senses that source.
///
/// # Errors
///
/// When `source` isn't a source's name ([`source`]), which is said
/// before any node is asked; when no node answers, or none within
/// `within`; when it holds no such kind, as a node too old for it
/// doesn't; or when its answer holds no list of records, or a unit
/// that is none.
pub fn wanted(socket: &Path, source: &str, within: Duration) -> io::Result<Vec<Unit>> {
    let source =
        self::source(source).map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))?;
    let ask = json!({"ask": "list", "kind": WANTED});
    let mut answers = crate::swarm::asked(socket, within, &[ask]).map_err(|error| {
        // A read that ran out of time says only what the system calls
        // it, which names neither the node nor the wait.
        if matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
        ) {
            let waited = format!(
                "the node at {} didn't answer within {within:?}",
                socket.display()
            );
            return io::Error::new(error.kind(), waited);
        }
        error
    })?;
    let answer = answers.remove(&1).unwrap_or_default();
    let unsaid = |why: &str| {
        io::Error::other(format!(
            "the node can't say what its cells want ({why}); it may need updating"
        ))
    };
    if !answer["error"].is_null() {
        let why = answer["error"]["message"].as_str();
        return Err(unsaid(why.unwrap_or("it refused, giving no reason")));
    }
    let records = answer["records"]
        .as_array()
        .ok_or_else(|| unsaid("its answer holds no list of records"))?;
    of_source(records, source)
}

/// The units of `source` in the cover the node behind the worker
/// socket at `socket` holds, in the order units sort by, giving up on
/// an ask not written whole, and an answer not read whole, `within`
/// of when each began. None is no error: no cell there senses that
/// source. Its answer is read no further than [`LONGEST_COVER`], so
/// whatever answers there can't make the asker hold a line without
/// end, nor wait on one.
///
/// # Errors
///
/// When `source` isn't a source's name ([`source`]), which is said
/// before any socket is asked; when no node answers there, or none
/// within `within`, or it hangs up before its answer ends, or says
/// more in one line than a cover runs to; when it refuses, as one
/// not started to say the cover does, or one from before it took the
/// ask; or when its answer holds no list of units, or a unit that is
/// none.
pub fn wanted_on_worker(socket: &Path, source: &str, within: Duration) -> io::Result<Vec<Unit>> {
    use crate::client::{line_within, written_within};
    let source =
        self::source(source).map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))?;
    let stream = UnixStream::connect(socket).map_err(|error| {
        let nowhere = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), nowhere)
    })?;
    let mut reading = io::BufReader::new(&stream);
    let mut answered = || line_within(&stream, &mut reading, LONGEST_COVER, within);
    let line = match written_within(&stream, b"{\"Wanted\":{}}\n", within) {
        Ok(()) => answered(),
        // A node that refused the ask unread and hung up left its
        // refusal to read behind the write that broke.
        Err(broke) => match answered() {
            Ok(left) if !left.is_empty() => Ok(left),
            _ => Err(broke),
        },
    };
    let line = line.map_err(|error| {
        if error.kind() == io::ErrorKind::InvalidData {
            return io::Error::other(format!(
                "the node at {} said more than {LONGEST_COVER} bytes in one line, which is \
                     more than any cover of a room's runs to, so it was read no further",
                socket.display()
            ));
        }
        // A read that ran out of time says only what the system
        // calls it, which names neither the node nor the wait.
        if matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
        ) {
            let waited = format!(
                "the node at {} didn't answer within {within:?}",
                socket.display()
            );
            return io::Error::new(error.kind(), waited);
        }
        // The node's socket failing is never this command's
        // output failing, so it keeps no kind that reads as that.
        io::Error::other(format!(
            "the node at {} wasn't asked or didn't answer: {error}",
            socket.display()
        ))
    })?;
    let line = String::from_utf8_lossy(&line);
    // A node that went before its answer ended said nothing whole,
    // which is no answer to read and no sign of its build.
    if !line.ends_with('\n') {
        let how = if line.is_empty() {
            "before it answered"
        } else {
            "part way through its answer"
        };
        let left = format!("the node at {} hung up {how}", socket.display());
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, left));
    }
    let unsaid = |why: &str| {
        io::Error::other(format!(
            "the node can't say what its cells want ({why}); it may need updating"
        ))
    };
    let answer: Value =
        serde_json::from_str(&line).map_err(|_| unsaid("its answer is no line of JSON"))?;
    if let Some(why) = answer.get("Err") {
        let why = why.as_str().unwrap_or("it refused, giving no reason");
        if why.starts_with(NO_SUCH_ASK) {
            return Err(io::Error::other(format!(
                "the node here was started before it said what its cells want through its \
                 worker socket: restart it on this build ({why})"
            )));
        }
        return Err(io::Error::other(format!(
            "the node won't say what its cells want: {why}"
        )));
    }
    let units = answer["Ok"]["Wanted"]["units"]
        .as_array()
        .ok_or_else(|| unsaid("its answer holds no list of units"))?;
    let records: Vec<Value> = units.iter().map(|unit| json!({"unit": unit})).collect();
    of_source(&records, source)
}

/// The cover of the units of `source` among `records`, a node's of the
/// kind [`WANTED`], in the order units sort by.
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
    Ok(super::cover(&units))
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

    /// How long a case waits on its node's answer: a bound only a
    /// node that never answers reaches, so a loaded machine never does.
    const WITHIN: Duration = Duration::from_secs(30);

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
    fn what_a_node_says_is_handed_on_each_unit_once_in_the_order_units_sort_by() {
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
                "changes/git.example/jsama/skiff/9",
                "changes/git.example/jsama/tern/4",
                "changes/git.example/jsama/tern-2/4",
            ],
            "each unit once, a change beside the repository that holds it, whatever the \
             node said twice"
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
