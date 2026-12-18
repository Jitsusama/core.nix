//! What each kind of frame bears of a session off its machine, and
//! which judge it passes.
//!
//! Nothing of a person's own leaves their machines, and a node keeps
//! sessions that are no work of its realm, so what a session wrote
//! or read may cross a link only past the one judge of what leaves
//! a machine. A frame is the only thing a link carries. Each kind
//! is classed here: it bears no such thing, or it is sent only past
//! a judge whose call its named file holds, or it passes none and
//! is a line of `tests/leaves-unjudged.txt`.
//!
//! That list only shrinks: the merge gate refuses a head whose list
//! holds a line main's lacks (`nix/counts.sh --name-raised`). So a
//! kind laid on the link later fails here until it is classed, and
//! one classed as passing no judge fails at the gate. A kind leaves
//! the list as it comes to pass the judge.
//!
//! Not held here: a field added to a kind already classed, and a
//! kind classed as bearing nothing that bears a session's words,
//! which whoever reads the change reads.

use std::collections::BTreeSet;
use std::path::Path;

use super::{before_its_tests, frame_kinds, src};

/// The list of the kinds that pass no judge, under the crate.
const UNJUDGED: &str = "tests/leaves-unjudged.txt";

/// What a kind of frame bears of a session off its machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bears {
    /// No word a session wrote or read: ids, counts, an ask's
    /// number, what a node measured or judged, or what the person
    /// laid at their own login.
    Nothing,
    /// What a session wrote or read, sent only past a judge: the
    /// file under `src` whose code holds the call, and the call.
    Judged(&'static str, &'static str),
    /// What a session wrote or read, or what a command it asked
    /// for answered, sent past no judge of what leaves a machine.
    Unjudged,
}

/// Each kind of frame, in the order the link lists them, with what
/// it bears.
const KINDS: [(&str, Bears); 62] = [
    ("Hello", Bears::Nothing),
    ("Have", Bears::Nothing),
    // A message as its sender wrote it.
    ("Message", Bears::Unjudged),
    // A session's presence: its title, what it works on, its folder.
    ("Presence", Bears::Unjudged),
    ("Patch", Bears::Unjudged),
    ("Ended", Bears::Nothing),
    ("Away", Bears::Nothing),
    ("Back", Bears::Nothing),
    // The person's own words, by a surface the taking node proved.
    ("Bidding", Bears::Nothing),
    ("Arrangement", Bears::Nothing),
    // How holds ended: each one's id, how long it ran, and the code
    // or signal it left with, as a node's book of starts keeps them.
    ("EndedHere", Bears::Nothing),
    // A quest's documents, never those of a quest kept home.
    ("Share", Bears::Judged("share/exchange.rs", "kept_home(")),
    ("Machine", Bears::Nothing),
    // The words a session is started with on the other machine.
    ("Start", Bears::Unjudged),
    ("Steer", Bears::Unjudged),
    ("Update", Bears::Nothing),
    ("Stood", Bears::Nothing),
    ("Stays", Bears::Nothing),
    ("Stops", Bears::Nothing),
    ("StartsOf", Bears::Nothing),
    ("Entries", Bears::Nothing),
    // What a session wrote, read by another machine's session past
    // the judge, or for the person by the machine that made this one.
    (
        "Entered",
        Bears::Judged("node/entries/as_session.rs", ".words_may_leave("),
    ),
    ("Unentries", Bears::Nothing),
    ("Unbegun", Bears::Nothing),
    // A session by its id or address, and who asked by theirs.
    ("Regrow", Bears::Nothing),
    ("Weigh", Bears::Unjudged),
    ("Stands", Bears::Nothing),
    ("Uses", Bears::Nothing),
    // A machine's name, a hold's id and the token a window waits by.
    ("JoinBack", Bears::Nothing),
    // An ask alone; its answer, kinds and instants, is `Started`'s.
    ("Sessions", Bears::Nothing),
    // A session's id, and the path of a tree its carry left on
    // the machine asked.
    ("Settle", Bears::Nothing),
    // A hypha's id, a session's and a fence's name, and whether a
    // landing is dropped: none of them a word a session wrote.
    ("LayAhead", Bears::Nothing),
    // A session's arrival file, which its harness wrote on the
    // machine it landed on: handed only where a carry of that
    // session to the machine asked would take nothing unshown.
    (
        "SettleLanded",
        Bears::Judged(
            "node/carried/asks_landed.rs",
            ".carry_takes_nothing_unshown(",
        ),
    ),
    // A count of hours; its answer, ids, names and times, is
    // `Started`'s.
    ("Moves", Bears::Nothing),
    // A session's id, a quest's, a fence's name, and of each tree a
    // carry would bring its path, its origin's address, its branch
    // and its head: what a harness reads off its own trees.
    ("Lands", Bears::Nothing),
    // The person's own, released at their own login.
    ("Secret", Bears::Nothing),
    ("Take", Bears::Nothing),
    // Why a program asks a carry, in its own words.
    ("Carry", Bears::Unjudged),
    ("End", Bears::Nothing),
    ("Follow", Bears::Nothing),
    // The lines a session added to a talk followed from elsewhere.
    ("Replies", Bears::Unjudged),
    // A command, what it is fed and what it answered.
    ("Run", Bears::Unjudged),
    ("Ran", Bears::Unjudged),
    ("Taken", Bears::Nothing),
    ("Unrun", Bears::Nothing),
    ("Feed", Bears::Unjudged),
    ("FeedTaken", Bears::Nothing),
    // A model call's words and its answer.
    ("Lend", Bears::Unjudged),
    ("Lent", Bears::Unjudged),
    ("Unlend", Bears::Nothing),
    // A quest, a document and who asked, as the asking cell said them.
    ("Hypha", Bears::Unjudged),
    ("Hands", Bears::Nothing),
    ("Ways", Bears::Nothing),
    ("Watched", Bears::Nothing),
    // The ids of lines a worker kept, and nothing a line says.
    ("Got", Bears::Nothing),
    // The units a machine's cells wrote in their own wants.
    ("Senses", Bears::Unjudged),
    // A need's words, who asked them and where its session runs.
    ("Chemosense", Bears::Unjudged),
    // Whatever a node answers an ask it let in.
    ("Started", Bears::Unjudged),
    ("HandedOver", Bears::Nothing),
    // The carries ordered, each with why.
    ("Carries", Bears::Unjudged),
    // A key, which no session wrote.
    ("SwearBy", Bears::Nothing),
    // A carry's machines, quest, session id and time, and a hash.
    ("Sworn", Bears::Nothing),
];

/// The kinds the list names, a kind a line, its notes and empty
/// lines apart.
fn listed() -> Vec<String> {
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join(UNJUDGED);
    let text = std::fs::read_to_string(&list).expect("the list of kinds that pass no judge");
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(str::to_owned)
        .collect()
}

// A link carries frames and nothing else, so a new road by which a
// session's words leave a machine is a new kind of frame, or a new
// field of one. Every kind the link has is classed, each once and
// in the link's own order, and none is classed that the link lacks:
// a kind laid later fails here until its writer says what it bears.
#[test]
fn every_kind_of_frame_is_classed_by_what_it_bears_of_a_session() {
    let classed: Vec<&str> = KINDS.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        frame_kinds(),
        classed,
        "the link's kinds, against those classed here: class a new one by what it bears, \
         and as passing no judge only where its head says why to whoever reads who may \
         do what"
    );
}

// A kind classed as judged is no word of this file's alone: the
// file it names holds the judge's call in its code, its tests
// apart, so a judge taken off the road fails here.
#[test]
fn a_kind_sent_only_past_a_judge_names_the_file_that_asks_it() {
    let judged: Vec<(&str, &str, &str)> = (KINDS.iter())
        .filter_map(|(kind, bears)| match bears {
            Bears::Judged(file, call) => Some((*kind, *file, *call)),
            _ => None,
        })
        .collect();
    assert!(
        judged.iter().any(|(kind, ..)| *kind == "Entered"),
        "the read across a link is judged: {judged:?}"
    );
    for (kind, file, call) in judged {
        let text = std::fs::read_to_string(src().join(file));
        let code = before_its_tests(&text.unwrap_or_default());
        assert!(
            code.contains(call),
            "{kind} is classed as sent only past `{call}`, which {file}'s code holds no more"
        );
    }
}

// The kinds that pass no judge are exactly the list's lines, each
// once: one classed so and not listed fails here, and one listed
// that main's list lacks fails at the merge gate, so the kinds a
// session's words leave by unjudged only grow fewer.
#[test]
fn the_kinds_that_pass_no_judge_are_the_lines_of_the_list_that_only_shrinks() {
    let unjudged: Vec<&str> = (KINDS.iter())
        .filter(|(_, bears)| *bears == Bears::Unjudged)
        .map(|(kind, _)| *kind)
        .collect();
    let listed = listed();
    assert_eq!(
        listed, unjudged,
        "{UNJUDGED}'s lines, against the kinds classed here as passing no judge, in the \
         link's order"
    );
    let once: BTreeSet<&String> = listed.iter().collect();
    assert_eq!(once.len(), listed.len(), "each is listed once: {listed:?}");
}
