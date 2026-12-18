//! A session with no screen of pi's, opened as its record.
//!
//! A session may be started with no screen of pi's: its host holds
//! it and pi draws nothing, since the window is what he reads it
//! in. Such a session has no screen to join. Joined by the node's
//! words on its own machine it is an empty hold, and from any other
//! machine its host refuses the join. So its cell is opened by the
//! program that writes its record (`src/bin/portal-record.rs`), run
//! in the cell's place as the words that join any other cell are:
//! the page follows the session's log, and every key that moves
//! over a cell's screen moves over it.
//!
//! Which sessions are so is said by the session itself, in its
//! presence (`presence.hosted.drawsNothing`), which reaches every
//! node's record of it, on its machine or another. A presence is
//! its session's own word, so it is read as the one value `true`
//! and decides only how the window shows that session: one that
//! said so falsely is read as its record, and one that didn't say
//! it is joined as ever. A session that ended, or one the node says
//! it can't reach, is told as the join tells it.
//!
//! The words are the window's own for a record (`:Record`), the
//! same rows kept, so a window knows a cell it joined so by its
//! words alone (`window/recording.rs`).

use std::path::Path;

use serde_json::Value;

/// The program that writes a session's record, as it's named beside
/// the portal's own.
pub const PROGRAM: &str = "portal-record";

/// The rows a record's screen keeps once they've scrolled off its
/// top, ten times a cell's: a long session's record ran to forty
/// thousand rows at a hundred and thirty-nine squares. A row is
/// held only once it's written, so a short record costs no more
/// for it.
pub const KEPT: usize = 100_000;

/// The words that run the program that writes a record, before the
/// session's id. The program is the one beside the portal's own, as
/// the two are installed, so the record is read by the code the
/// window was built with, whatever his path names. It is named the
/// socket of the node the window's cells are read from, to ask for
/// a session whose log isn't on this machine: a socket whose path
/// is no text can't be named in words, and none is. It is told the
/// rows its screen keeps, to cut a longer record by.
pub fn program(socket: &Path) -> Vec<String> {
    let beside = std::env::current_exe().ok().and_then(|portal| {
        let program = portal.with_file_name(PROGRAM);
        program.to_str().map(str::to_owned)
    });
    let mut program = vec![beside.unwrap_or_else(|| PROGRAM.to_owned())];
    program.extend(["--keeps".to_owned(), KEPT.to_string()]);
    if let Some(socket) = socket.to_str() {
        program.extend(["--socket".to_owned(), socket.to_owned()]);
    }
    program
}

/// The words that open the session `session`, of id `id`, as its
/// record, read from the node at `socket`: where it says it has no
/// screen of pi's and runs still. None for any other, which is
/// joined, and for an id that is none or would pass for a flag.
pub fn opens(session: &Value, socket: &Path, id: &str) -> Option<Vec<String>> {
    let unscreened = session["presence"]["hosted"]["drawsNothing"] == true;
    let state = session["state"].as_str().unwrap_or_default();
    let runs = !matches!(state, "ended" | "unreachable");
    let named = !id.is_empty() && !id.starts_with('-');
    (unscreened && runs && named).then(|| {
        let mut words = program(socket);
        words.push(id.to_owned());
        words
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use serde_json::json;

    use super::*;
    use crate::cells::{Cell, Standing};
    use crate::node::Node;
    use crate::reach::Reach;

    const SOCKET: &str = "/run/user/1000/mycelium/home.sock";

    /// A session a host holds, whose presence says `draws` of what
    /// it draws.
    fn hosted(draws: &Value) -> Value {
        json!({"here": true, "state": "idle", "host": "h1", "conversation": "c1",
            "presence": {"hosted": {"host": "h1", "conversation": "c1",
                "drawsNothing": draws}}})
    }

    fn opened(session: &Value) -> Option<Vec<String>> {
        opens(session, Path::new(SOCKET), "s1")
    }

    #[test]
    fn the_program_is_named_the_socket_of_the_window_s_own_node() {
        let program = program(Path::new(SOCKET));
        assert!(program[0].ends_with(PROGRAM), "the program: {program:?}");
        let keeps = KEPT.to_string();
        let told = ["--keeps", keeps.as_str(), "--socket", SOCKET];
        assert_eq!(program[1..], told, "its rows and its node's socket");
        // A path that is no text can't be a word of the program's.
        let odd = Path::new(OsStr::from_bytes(b"/run/\xff.sock"));
        assert_eq!(super::program(odd).len(), 3, "no socket named");
    }

    #[test]
    fn a_session_that_says_it_has_no_screen_of_pi_s_opens_as_its_record() {
        let words = opened(&hosted(&json!(true))).expect("it opens as its record");
        let mut record = program(Path::new(SOCKET));
        record.push("s1".to_owned());
        assert_eq!(words, record, "the record's program, then its id");
        // On another machine too, with or without the node's words.
        let mut far = hosted(&json!(true));
        far["here"] = json!(false);
        far["attach"] = json!(["ssh", "kestrel", "pi", "attach"]);
        assert_eq!(opened(&far), Some(record), "one on another machine");
    }

    #[test]
    fn only_the_one_word_of_a_running_session_opens_it_as_its_record() {
        // A presence is its session's own word: any other value
        // says nothing, as does one that says nothing of it.
        for other in [json!("none"), json!(1), json!(false), Value::Null] {
            let joined = opened(&hosted(&other));
            assert_eq!(joined, None, "one that says {other} is a record");
        }
        let unsaid = json!({"here": true, "state": "idle", "presence": {"hosted": true}});
        assert_eq!(opened(&unsaid), None, "one whose host is no record");
        // One that ended or can't be reached is told as a join is.
        for state in ["ended", "unreachable"] {
            let mut gone = hosted(&json!(true));
            gone["state"] = json!(state);
            assert_eq!(opened(&gone), None, "one {state} is a record");
        }
        // And an id is the program's last word, never a flag of it.
        let said = hosted(&json!(true));
        for id in ["", "--notes", "-s1"] {
            let flagged = opens(&said, Path::new(SOCKET), id);
            assert_eq!(flagged, None, "the id {id:?} is run");
        }
    }

    /// A node's answer that it holds one session on kestrel, which
    /// says it has no screen of pi's and comes with words to join.
    const UNSCREENED: &str = concat!(
        r#"{"id":2,"records":[{"here":false,"machine":"kestrel","state":"idle","#,
        r#""attach":["ssh","kestrel","pi","attach"],"#,
        r#""presence":{"hosted":{"host":"h1","conversation":"c1","drawsNothing":true}}}]}"#
    );

    /// The same session, saying nothing of what it draws.
    const SCREENED: &str = concat!(
        r#"{"id":2,"records":[{"here":false,"machine":"kestrel","state":"idle","#,
        r#""attach":["ssh","kestrel","pi","attach"],"#,
        r#""presence":{"hosted":{"host":"h1","conversation":"c1"}}}]}"#
    );

    /// The cell of that one session, asking nothing of him.
    fn tern() -> Cell {
        Cell {
            address: "TERN01".to_owned(),
            name: "Marking the Channel".to_owned(),
            session: "s1".to_owned(),
            standing: Standing::Quiet,
            quest: String::new(),
        }
    }

    #[test]
    fn a_join_asked_of_the_node_opens_such_a_session_as_its_record() {
        // Each asks a node standing in that answers once: the join
        // of one cell, and the join of one of several asked in a row.
        let reach = |test: &str, answer| {
            let (folder, _asked) = crate::node::keyed::tests::node(test, Some(answer));
            let socket = folder.0.join("node");
            let node = Node {
                socket,
                realm: None,
            };
            (folder, Reach { node, socket: None })
        };
        let record = |reach: &Reach| {
            let mut record = program(&reach.node.socket);
            record.push("s1".to_owned());
            record
        };
        let (_kept, alone) = reach("unscreened-words", UNSCREENED);
        let words = alone.words(&tern()).expect("it opens");
        assert_eq!(words, record(&alone), "the join of one cell");
        let (_kept, several) = reach("unscreened-joins", UNSCREENED);
        let answered = several.joins(&tern()).expect("the node answered");
        assert_eq!(answered, Ok(record(&several)), "one of several");
        // One that says nothing of it is joined by the node's words.
        let node = ["ssh", "kestrel", "pi", "attach"].map(str::to_owned);
        let (_kept, alone) = reach("screened-words", SCREENED);
        let words = alone.words(&tern()).expect("it joins");
        assert_eq!(words, node, "the join of one cell with a screen");
        let (_kept, several) = reach("screened-joins", SCREENED);
        let answered = several.joins(&tern()).expect("the node answered");
        assert_eq!(answered, Ok(node.to_vec()), "one of several with a screen");
    }
}
