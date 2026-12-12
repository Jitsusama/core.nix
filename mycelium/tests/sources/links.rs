//! What a link, a dial and a node's start hold to: the machine that
//! keeps copies marked by the held dial alone, the one list of words a
//! dial over ssh runs, the file of keys asked first, a device's numbers
//! read off the system's own stat, and every kind of frame named.

use super::{before_its_tests, body_of, src, uncommented, walk};

/// Each line of the crate's code, its tests apart, that says who
/// keeps copies on a link otherwise than by naming nobody or by
/// declaring the field: the file under src, then the line.
fn marks_of_copies() -> Vec<String> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    found.sort();
    // The command's own two are the word a start line says, as it
    // is parsed and as the node holds it: neither is a link's.
    let plain = [
        "keeps_copies: None,",
        "pub keeps_copies: Option<Held>,",
        "keeps_copies: bool,",
        "keeps_copies: Option<Keeper>,",
    ];
    found
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let file = path.strip_prefix(&src).expect("a file under src");
            before_its_tests(&text)
                .lines()
                .map(str::trim)
                .filter(|line| {
                    line.starts_with("keeps_copies:") || line.starts_with("pub keeps_copies")
                })
                .filter(|line| !plain.contains(line))
                .map(|line| format!("{}: {line}", file.display()))
                .collect::<Vec<_>>()
        })
        .collect()
}

// The second commit of home's half: a link is the machine's that
// keeps copies by the dial held to its file of keys and by nothing
// else, so the mark is laid in one place, beside the mark of a
// worker, and every other way in says nobody keeps copies there.
#[test]
fn a_link_is_marked_the_machines_that_keeps_copies_by_the_held_dial_alone() {
    assert_eq!(
        marks_of_copies(),
        ["link/dial.rs: keeps_copies: self.held.clone(),"],
        "one line of the crate's code lays the mark, the held dial's"
    );
    let dial = std::fs::read_to_string(src().join("link/dial.rs")).expect("the dial");
    let laid = "worker: self.held.is_some(),\n            keeps_copies: self.held.clone(),";
    assert!(
        before_its_tests(&dial).contains(laid),
        "and it lays the mark of a worker with it, by the same dial"
    );
}

// Round council-20261209T055013142-000041 (F1, F7, F12, F17): the
// test a merge waits for reads the list of words a dial over SSH
// says, so the dial must run that list and no other word, or the
// list is proved and the command isn't.
#[test]
fn a_dial_over_ssh_runs_the_one_list_of_words_and_no_other() {
    let dial = std::fs::read_to_string(src().join("link/dial.rs")).expect("the dial");
    let code = before_its_tests(&dial);
    let body = body_of(
        &code,
        "    fn spawn_through(&self, program: &str, realm: &str)",
    );
    assert!(
        body.contains("ssh.args(self.dialled(realm));"),
        "SSH is given the list: {body}"
    );
    let given = body.matches(".arg(").count() + body.matches(".args(").count();
    assert_eq!(given, 1, "and no word beside it: {body}");
}

// The same round (F4, F13, F23): a node asks whether the file of
// keys it was told of may be kept to before it does anything else,
// so none starts a dial held to a file others may write.
#[test]
fn a_node_asks_of_its_file_of_keys_before_all_else_it_does() {
    let command = std::fs::read_to_string(src().join("main.rs")).expect("the command");
    let code = before_its_tests(&command);
    let body = body_of(&code, "\nfn run_node(");
    let first = body.lines().nth(2).map(str::trim);
    assert_eq!(
        first,
        Some("node.keeper_held()?;"),
        "the first thing a node does as it runs: {body}"
    );
}

// The Mac's keeper (9 December 2026): a device read off a file's
// record as Linux types it, then asked its two numbers by calls that
// take it as the system types it, compiled on Linux and on no Mac,
// where the type is narrower; no check on Linux builds for a Mac, so
// mains went on for hours that no Mac could build. Each such call
// takes the `st_dev` of the system's own stat, whose type is the
// call's on every system. It leans on each call standing on one
// line with what it takes, as the formatter lays them.
#[test]
fn a_devices_numbers_are_read_off_the_systems_own_stat() {
    let mut sources = Vec::new();
    walk(&src(), &[], &mut sources);
    let mut reads = 0;
    for path in sources {
        let text = std::fs::read_to_string(&path).expect("a source");
        for line in uncommented(&text).lines() {
            let calls = ["fs::major(", "fs::minor("];
            if !calls.iter().any(|call| line.contains(call)) {
                continue;
            }
            reads += 1;
            assert!(
                line.contains(".st_dev)"),
                "{} asks a device's number of what is no `st_dev` of the system's own \
                 stat, which a Mac doesn't compile: {}",
                path.display(),
                line.trim()
            );
        }
    }
    assert!(
        reads >= 2,
        "the sources ask a device's numbers where a done file's holder is found; this \
         found {reads} such lines, so it looked at none"
    );
}

/// Whether `body` names the frame `kind`, and no longer kind that
/// opens with its letters.
fn names_the_kind(body: &str, kind: &str) -> bool {
    let named = format!("Frame::{kind}");
    body.match_indices(&named)
        .any(|(at, found)| !body[at + found.len()..].starts_with(char::is_alphanumeric))
}

// The filter on what crosses a link with the machine that keeps
// copies (10 December 2026), the lead's term on its design: what
// crosses is an allow-list in the code as on the page, a kind of
// frame added later crosses neither way, and one test fails when a
// kind is laid where it would cross. The arms that answer anything
// but no are held here letter for letter and line for line, every
// kind the link has is named, and none is answered for unnamed.
// The function is found by its name and what it takes, not by who
// may call it, so a head that only widens or narrows that word
// leaves this green while what crosses holds.
#[test]
fn every_kind_of_frame_is_named_where_a_link_of_copies_asks_what_crosses_it() {
    let link = std::fs::read_to_string(src().join("link/frames/kinds.rs")).expect("the link");
    let from = link
        .find("\npub enum Frame {\n")
        .expect("the link's frames");
    let kinds: Vec<&str> = link[from..]
        .lines()
        .skip(2)
        .take_while(|line| *line != "}")
        .filter(|line| line.starts_with("    ") && !line.starts_with("     "))
        .map(str::trim)
        .filter(|line| line.starts_with(char::is_uppercase))
        .map(|line| line.split(['(', ' ', ',', '{']).next().unwrap_or_default())
        .collect();
    assert!(
        kinds.len() > 30 && kinds.contains(&"Hello") && kinds.contains(&"Carries"),
        "the link's kinds are read: {kinds:?}"
    );
    let copies = std::fs::read_to_string(src().join("link/frames/copies.rs")).expect("the rule");
    let code = before_its_tests(&copies);
    let opening = "fn crosses(frame: &Frame, side: Side, way: Way) -> bool {";
    let found: Vec<usize> = code.match_indices(opening).map(|(at, _)| at).collect();
    let [from] = found[..] else {
        panic!(
            "what crosses is opened once in the rule's code before its tests, by \
             `{opening}`; it is opened there {} times",
            found.len()
        );
    };
    let rest = &code[from..];
    let body = rest.find("\n}\n").map_or("", |to| &rest[..to]);
    assert!(
        !body.is_empty(),
        "what crosses is asked by which end this is and which way a frame goes"
    );
    let unnamed: Vec<&&str> = (kinds.iter())
        .filter(|kind| !names_the_kind(body, kind))
        .collect();
    assert!(unnamed.is_empty(), "each kind is named there: {unnamed:?}");
    assert!(
        !body.contains("_ =>"),
        "and no arm answers for a kind it does not name: {body}"
    );
    let crossing = [
        "Frame::Hello(_) | Frame::Machine(_) => true,",
        "Frame::Share(_) => matches!(side, Side::Dialled),",
        "Frame::Hypha { .. } => matches!((side, way), (Side::DialledIn, Way::Said)),",
        "Frame::Started { .. } => matches!((side, way), (Side::DialledIn, Way::Heard)),",
    ];
    // Each whole on its line, first in the one match that is all
    // the function holds: a kind laid at the front of such an arm,
    // or answered ahead of the match, fails here (our council,
    // 000071).
    let laid = crossing.map(|arm| format!("        {arm}\n")).concat();
    assert!(
        body.starts_with(&format!(
            "{opening}\n    match frame {{\n{laid}        Frame::"
        )),
        "what crosses is said by these arms and no other, ahead of the one that answers \
         no: {body}"
    );
    assert_eq!(
        body.matches("=>").count(),
        crossing.len() + 1,
        "and every other kind is in the one arm that answers no: {body}"
    );
    assert!(
        body.trim_end().ends_with("=> false,\n    }"),
        "which is the last: {body}"
    );
}

/// How often each file of the link's code, its tests apart, writes
/// a machine taken as yet to say what it declares and one held by
/// its reach, of this end's machine and then of the other's: those
/// that write either, in the order of their paths.
fn unsaid_and_held() -> Vec<(String, [usize; 4])> {
    let src = src();
    let mut found = Vec::new();
    walk(&src.join("link"), &["tests", "tests.rs"], &mut found);
    found.sort();
    let written = ["Here::Unsaid", "Here::Held", "There::Unsaid", "There::Held"];
    found
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let code = uncommented(&before_its_tests(&text));
            let counts = written.map(|name| code.matches(name).count());
            let file = path.strip_prefix(&src).expect("a file under src");
            (counts != [0; 4]).then(|| (file.display().to_string(), counts))
        })
        .collect()
}

// A lead's ruling of 12 December 2026: at an end of a link a machine
// held by its reach is written wherever one yet to say what it
// declares is, and nowhere a worker stands without it, but for the
// places the ruling lists, where it closes. The type can't hold
// that: an arm naming one and not the other compiles. So each
// file's count of both is held here, and an arm added for either
// fails this until whoever adds it has looked at the other, and at
// the case that asks every answer of both
// (`a_machine_held_by_its_reach_is_asked_and_answered_as_one_not_
// known_to_be_a_worker` in src/link/declared_heard.rs). A held one
// is written twice more for each end in src/link/mod.rs, where the
// end marks that a machine left its hold, which one yet to declare
// has none of. And a word that waits on what a machine is known for
// is held back by the count that bounds such a wait, where the
// catch-up holds it.
#[test]
fn a_held_machine_is_written_where_one_yet_to_declare_is_and_its_words_wait_by_the_count() {
    const WRITTEN: [(&str, [usize; 4]); 6] = [
        ("link/asks/carries.rs", [1, 1, 0, 0]),
        ("link/asks/quests.rs", [1, 2, 0, 0]),
        ("link/beside.rs", [1, 1, 1, 1]),
        ("link/declared_heard.rs", [0, 1, 0, 1]),
        ("link/messages/sent/held_back.rs", [1, 1, 0, 1]),
        ("link/mod.rs", [14, 17, 5, 7]),
    ];
    let written: Vec<(String, [usize; 4])> = WRITTEN
        .iter()
        .map(|(file, counts)| ((*file).to_owned(), *counts))
        .collect();
    assert_eq!(
        unsaid_and_held(),
        written,
        "this end's machine yet to declare and held, then the other's, a file"
    );
    let sent = src().join("link/messages/sent/catching_up.rs");
    let catching_up = std::fs::read_to_string(sent).expect("the catch-up");
    let waits = body_of(&catching_up, "                Passing::Unsettled => {");
    let waits = waits
        .split("\n                }\n")
        .next()
        .unwrap_or_default();
    assert!(
        uncommented(waits).contains("self.held_back.wait(id);"),
        "what waits is held by the count: {waits}"
    );
}

// A hand fault lived on 12 December 2026: the case of what is kept
// for the next link drives what an end holds back, and nothing
// failed where the end's own keep, as its link ends, held nothing
// again. A whole end of a link ending is what would drive it, so
// the keep's two calls are held here at the source, before what it
// keeps is read: what was set aside while words waited is held
// again where the link is ending, and at any other keep what waits
// is said.
#[test]
fn what_was_set_aside_is_held_again_as_a_link_ends_and_what_waits_is_said_at_a_keep() {
    let held_back = src().join("link/messages/sent/held_back.rs");
    let held_back = std::fs::read_to_string(held_back).expect("what an end holds back");
    let opening = "    pub(in crate::link) fn keep_held_back(&mut self, ending: bool) {";
    let keep = uncommented(body_of(&held_back, opening));
    let at_its_end = keep.find(
        "        if ending {\n            self.say_what_is_let_go();\n        } else {\n\
         \x20           self.say_what_waits();\n        }\n",
    );
    let kept = keep.find("self.held_back.to_keep()");
    assert!(
        at_its_end.is_some() && at_its_end < kept,
        "an ending keep holds again what was set aside, another says what waits, and \
         either then reads what to keep: {keep}"
    );
    let let_go = body_of(&held_back, "    fn say_what_is_let_go(&mut self) {");
    assert!(
        uncommented(let_go).contains(
            "let let_go = self.held_back.held_again_at_its_end();\n        if let_go > 0 {"
        ),
        "which holds them again, and says how many it lets go where it lets any: {let_go}"
    );
}

// The same lead, the same day: no refusal lands unread. What a held
// end says of a carry ordered back to it is written where only a
// whole end makes it, in a file near the length that takes no more,
// so its two closing sentences are held here at the source: what no
// order of the carry works until, with how often that is asked, and
// who to ask where no answer comes, before what became of the
// sessions.
#[test]
fn a_held_ends_refusal_of_a_carry_ordered_back_ends_by_what_it_waits_on_and_who_to_ask() {
    let carries = src().join("link/asks/carries.rs");
    let carries = std::fs::read_to_string(carries).expect("the carries an end asks");
    let arm = carries
        .split("            Here::Held => Some(format!(")
        .nth(1);
    let arm = arm.and_then(|arm| arm.split("            )),").next());
    let said: String = arm
        .unwrap_or_default()
        .split("\\\n")
        .map(str::trim_start)
        .collect();
    let closes = "No order of this carry works until {here}'s node answers, which this end asks \
                  of it at each keep of the link until an answer comes; where none comes, ask \
                  whoever started {here}'s node. {runs_on}\"";
    assert!(
        said.trim_end().ends_with(closes),
        "a held end's arm: {said}"
    );
}
