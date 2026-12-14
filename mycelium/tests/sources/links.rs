//! What a link, a dial and a node's start hold to: the machine that
//! keeps copies marked by the held dial alone, the one list of words a
//! dial over ssh runs, the file of keys asked first, a device's numbers
//! read off the system's own stat, every kind of frame named, and each
//! named by its own name where a link tallies it.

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

/// The names of the functions each `impl` of what an end takes
/// each machine for gives, under the link's code, its tests apart,
/// in the order of their files and then their own: each line of
/// one at a function's depth that opens one, whatever is written
/// before its `fn`.
fn homed_gives() -> Vec<String> {
    let mut found = Vec::new();
    walk(&src().join("link"), &["tests", "tests.rs"], &mut found);
    found.sort();
    let of_a_function = |line: &str| {
        let opens = line.strip_prefix("    ")?;
        if opens.starts_with([' ', '/']) {
            return None;
        }
        let (_, named) = opens.split_once("fn ")?;
        Some(named.split(['(', '<']).next()?.to_owned())
    };
    let mut gives = Vec::new();
    for path in &found {
        let text = std::fs::read_to_string(path).expect("a source");
        let code = before_its_tests(&text);
        for (from, _) in code.match_indices("\nimpl Homed {") {
            let rest = &code[from..];
            let to = rest.find("\n}\n").unwrap_or(rest.len());
            gives.extend(rest[..to].lines().filter_map(of_a_function));
        }
    }
    gives
}

/// Each line under the link's code, its tests apart, that opens an
/// `impl` of what an end takes each machine for, by whatever path
/// it names the type, with its file.
fn impls_of_homed() -> Vec<String> {
    let src = src();
    let mut found = Vec::new();
    walk(&src.join("link"), &["tests", "tests.rs"], &mut found);
    found.sort();
    let mut impls = Vec::new();
    for path in &found {
        let text = std::fs::read_to_string(path).expect("a source");
        let code = before_its_tests(&text);
        let file = path.strip_prefix(&src).expect("a file under src");
        let opens = |line: &&str| {
            let of = line.trim_end().trim_end_matches('{').trim_end();
            line.starts_with("impl") && (of.ends_with(" Homed") || of.ends_with("::Homed"))
        };
        for line in code.lines().filter(opens) {
            impls.push(format!("{}: {line}", file.display()));
        }
    }
    impls
}

// A lead's ruling of 12 December 2026: at each end of a link a
// machine held by its reach is taken as one not known to be a
// worker, and a case of the link's holds what an end answers of it
// beside what it answers of one yet to declare itself, at each
// thing an end is asked, by name (`answers` in
// src/link/declared_heard.rs). This holds that list to the source:
// each function of that `impl` either moves what an end takes a
// machine for or says a line, as listed here, or is asked there by
// its name. So one added and left out of both fails here, and a
// later arm that forgets a held machine can't land unasked: not by
// a function written with a word before its `fn`, and not by an
// `impl` of the type this doesn't read, since each under the
// link's code is read and listed. What matches on the two machines
// outside the type is held by each file's count, in the case below.
#[test]
fn each_thing_an_end_is_asked_of_what_it_takes_a_machine_for_is_asked_of_a_held_one() {
    const MOVES_OR_SAYS: [&str; 13] = [
        "new",
        "said",
        "kept",
        "spoke",
        "heard",
        "settle",
        "keeps_back",
        "unheard_said",
        "lets_go",
        "apart_said",
        "moved_said",
        "began_said",
        "told_few_as",
    ];
    let heard = std::fs::read_to_string(src().join("link/declared_heard.rs")).expect("its cases");
    let table = body_of(
        &heard,
        "    fn answers(here: Here, there: There, made: bool)",
    );
    let gives = homed_gives();
    let asked = |name: &str| table.contains(&format!("\"{name}\""));
    let unasked: Vec<&String> = gives
        .iter()
        .filter(|name| !MOVES_OR_SAYS.contains(&name.as_str()) && !asked(name))
        .collect();
    assert!(
        unasked.is_empty(),
        "asked of an end and of no held one, in the case's list: {unasked:?}"
    );
    let gone: Vec<&&str> = MOVES_OR_SAYS
        .iter()
        .filter(|name| !gives.iter().any(|given| given == *name))
        .collect();
    assert!(gone.is_empty(), "listed here and given no more: {gone:?}");
    assert_eq!(
        gives.len(),
        33,
        "thirty-three in all, twenty of them asked: {gives:?}"
    );
    assert_eq!(
        impls_of_homed(),
        [
            "link/mod.rs: impl Homed {",
            "link/told_few.rs: impl Homed {"
        ],
        "and the type has the two read here, each by the one way of naming it"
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
    const WRITTEN: [(&str, [usize; 4]); 7] = [
        ("link/asks/carries.rs", [1, 1, 0, 0]),
        ("link/asks/quests.rs", [1, 2, 0, 0]),
        ("link/beside.rs", [1, 1, 1, 1]),
        ("link/declared_heard.rs", [0, 1, 0, 1]),
        ("link/messages/sent/held_back.rs", [1, 1, 0, 1]),
        ("link/mod.rs", [14, 17, 5, 7]),
        ("link/told_few.rs", [0, 0, 0, 4]),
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

// The same ruling's sixth term: what a held end keeps waiting is
// bounded at each of the five places it waits, and this holds each
// bound to where it is written, so none leaves unseen. The first
// two are held by cases that drive them, the first across a
// link's end too, and the fifth by the
// case that lists the five; the ways that wait and the talks
// asked to be followed are held by the lines that bound them,
// since their files are past the length that takes a case: that
// holds each line written, and nothing of what it does. The last
// row is no wait of a held end's own: the lines a worker's end
// holds for a machine a reach holds, bounded by a count apart from
// the first place's and held by the case that drives it.
#[test]
fn each_bound_on_a_held_ends_waits_is_written_where_its_case_or_its_line_is_listed() {
    const BOUNDS: [(&str, &str); 12] = [
        (
            "link/messages/sent/held_back/tests.rs",
            "fn no_more_words_that_wait_are_read_again_a_minute_than_the_most_and_the_rest_are_set_aside(",
        ),
        (
            "link/messages/sent/held_back/tests.rs",
            "fn what_was_set_aside_while_words_waited_is_kept_for_the_next_link_as_this_one_ends(",
        ),
        (
            "link/messages/sent/held_back/tests.rs",
            "fn a_links_end_keeps_for_the_next_no_more_words_that_waited_than_a_minute_reads_again(",
        ),
        (
            "link/messages/sent/held_back/tests.rs",
            "fn a_link_that_judged_all_again_or_opened_on_what_was_kept_ends_by_the_same_bound(",
        ),
        (
            "link/ahead.rs",
            "fn what_is_owed_again_counts_toward_the_most_remembered(",
        ),
        (
            "link/ahead.rs",
            "fn a_keep_lets_go_a_line_owed_again_that_went_an_hour_ago(",
        ),
        ("link/ways_passed.rs", "if self.waiting.len() > MOST_HELD {"),
        ("link/ways_passed.rs", "self.waiting.remove(longest);"),
        (
            "link/ways_passed.rs",
            "self.waiting.retain(|(waits, _)| *waits != name);",
        ),
        ("link/mod.rs", "self.awaited_follow = Some(talks.to_vec());"),
        (
            "link/declared_heard.rs",
            "fn a_held_end_waits_at_each_of_the_five_places_one_yet_to_declare_itself_waits(",
        ),
        (
            "link/messages/sent/held_back/tests.rs",
            "async fn lines_held_for_a_hold_are_counted_apart_and_those_past_the_most_are_a_workers(",
        ),
    ];
    for (file, bound) in BOUNDS {
        let text = std::fs::read_to_string(src().join(file)).expect("a source");
        assert!(text.contains(bound), "{file} no longer writes {bound}");
    }
}

// What a link's tally counts a frame under is the name of its own
// kind, written out arm by arm, and the library's case of it makes
// a handful of frames. This reads every arm: each answers the name
// of the kind it matches, which is the tag a frame's line bears, so
// a kind added or mistyped there is caught with no frame of it made.
// A kind with no arm of its own builds only where an arm answers
// for kinds it doesn't name, and such an arm fails here.
#[test]
fn every_arm_of_a_tallys_kind_answers_the_name_of_the_kind_it_matches() {
    let tally = std::fs::read_to_string(src().join("link/frames/tally.rs")).expect("the tally");
    let opening = "pub const fn kind(frame: &Frame) -> &'static str {";
    let body = tally.split(opening).nth(1).expect("`kind` is there");
    let body = body.split("\n}\n").next().expect("`kind` ends");
    let arms: Vec<(&str, &str)> = body
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Frame::")?.split_once(" => "))
        .collect();
    assert_eq!(
        arms.len(),
        body.matches("Frame::").count(),
        "each kind `kind` matches is an arm of one line: {body}"
    );
    assert!(arms.len() > 30, "the link's kinds are read: {arms:?}");
    assert_eq!(
        body.matches(" => ").count(),
        arms.len(),
        "and no arm answers for a kind it does not name: {body}"
    );
    for (matched, named) in arms {
        let name = matched
            .split(|letter: char| !letter.is_alphanumeric())
            .next()
            .unwrap_or(matched);
        assert_eq!(
            named.trim_end_matches(','),
            format!("{name:?}"),
            "the arm of {matched} answers its kind's own name"
        );
    }
}

// What only a worker beside is let asks whether the two machines
// are siblings, which a machine held by its reach never is, and
// what an end tells a machine beside it asks an answer of its own,
// which a held machine is given. This holds each to its answer by
// the line that asks it: the six places that open something to a
// sibling ask whether the two are siblings and nothing the telling
// asks, and the telling's own answer is asked at its two places
// and no other.
#[test]
fn what_opens_to_a_worker_beside_asks_if_the_two_are_siblings_and_nothing_a_telling_asks() {
    let read = |file: &str| std::fs::read_to_string(src().join(file)).expect("a source");
    let (link, builds) = (read("link/mod.rs"), read("link/asks/builds.rs"));
    let (starting, running) = (read("link/asks/starting.rs"), read("link/asks/running.rs"));
    let opens = [
        (
            &link,
            "    fn unproved_beside(&self, why: String) -> String {",
        ),
        (
            &link,
            "    const fn hears_a_proven_sibling(&self) -> bool {",
        ),
        (&builds, "    pub(in crate::link) fn build_refused("),
        (
            &starting,
            "    pub(in crate::link) fn start_refused(&self, ask: u64) -> Refused {",
        ),
        (
            &starting,
            "    pub(in crate::link) fn asks_an_arrival(&self, start: &Start) -> bool {",
        ),
        (
            &running,
            "    pub(in crate::link) const fn asks_as_a_sibling(&self) -> bool {",
        ),
    ];
    for (text, opening) in opens {
        let body = uncommented(body_of(text, opening));
        assert!(
            body.contains("self.homed.siblings()"),
            "{opening} no longer asks whether the two are siblings: {body}"
        );
        for telling in ["told_as_beside", "tells_few", "keeps_few"] {
            assert!(
                !body.contains(telling),
                "{opening} asks {telling}, which a machine held by its reach is given: {body}"
            );
        }
    }
    let mut found = Vec::new();
    walk(&src().join("link"), &["tests", "tests.rs"], &mut found);
    let mut asked = Vec::new();
    for path in &found {
        let text = std::fs::read_to_string(path).expect("a source");
        let code = uncommented(&before_its_tests(&text));
        let file = path.strip_prefix(src()).expect("a file under src");
        for line in code
            .lines()
            .filter(|line| line.contains(".told_as_beside()"))
        {
            asked.push(format!("{}: {}", file.display(), line.trim()));
        }
    }
    asked.sort();
    assert_eq!(
        asked,
        [
            "link/mod.rs: let turned = !self.worker && self.judging.interest.is_some() != \
             self.homed.told_as_beside();",
            "link/mod.rs: } else if self.homed.told_as_beside() {",
        ],
        "what an end tells as a worker beside reads it is asked where it tells, and where it \
         tells again once that turns"
    );
}

// The link's case of a held end's refusals holds who to ask within
// the letters a node keeps of a machine's why that says to ask
// again, by a count of its own, since no case of the link's reads
// the node's. This holds that count to the node's: the letters a
// why is said in, less what stands for those cut.
#[test]
fn the_letters_a_links_case_takes_a_node_to_keep_of_a_why_are_those_the_node_keeps() {
    let read = |file: &str| std::fs::read_to_string(src().join(file)).expect("a source");
    let node = read("node/worker/hyphae/machines.rs");
    let case = read("link/tests/guards_again/taken.rs");
    let number = |text: &str, opens: &str| -> usize {
        let from = text.find(opens).expect("the line is there") + opens.len();
        let value = text[from..].split(';').next().expect("its value");
        value.trim().parse().expect("a number")
    };
    let stands_for = "...; ask again";
    assert!(
        node.contains(&format!("\nconst CUT_AGAIN: &str = \"{stands_for}\";\n")),
        "what stands for the letters a node cuts from a why that says to ask again"
    );
    assert_eq!(
        number(&case, "\nconst A_NODE_KEEPS: usize ="),
        number(&node, "\nconst WHY_SAID: usize =") - stands_for.len(),
        "the link's case counts the letters a node keeps of such a why"
    );
    assert_eq!(
        number(&case, "\nconst A_NODE_SAYS: usize ="),
        number(&node, "\nconst WHY_SAID: usize ="),
        "and those a node says one whole within"
    );
}

// A word a link was handed is set aside by no keep until a catch-up
// of that link has judged all it holds, and the cases of what an
// end holds back say so by hand. What has a catch-up say it is a
// whole end kept a minute, so the call is held here at the source:
// once the catch-up has sent or held each word it judges, and not
// where that sending failed, nor where the link opens on a machine
// yet to say anything of itself, which leaves in hand what it was
// handed.
#[test]
fn a_catch_up_that_judged_all_held_has_each_handed_word_read_as_any_from_then_on() {
    let sent = src().join("link/messages/sent/catching_up.rs");
    let catching_up = std::fs::read_to_string(sent).expect("the catch-up");
    let opening = "    pub(in crate::link) async fn send_reached_or_held(";
    let body = uncommented(body_of(&catching_up, opening));
    assert!(
        body.contains(
            "self.send_messages(ids, writing, true).await?;\n        \
             if !self.opens_unheard() {\n            \
             self.held_back.caught_up();\n        }\n"
        ),
        "a catch-up no longer says it judged all held, once it has: {body}"
    );
}
