//! Where a session's `at` and its name are read, each told by its
//! letters, and each file that reads one named with what it reads it
//! for.

use super::{mods_for_tests_alone, names, outside_its_tests, sources_that_run, src, uncommented};

/// The letters a key `"at"` is read, taken out or told apart by.
const KEYED_AT: &[&str] = &[
    "[\"at\"]",
    "get(\"at\")",
    "remove(\"at\")",
    "pointer(\"/at\")",
    "== \"at\"",
];

/// Whether `line` reads or sets a field `at` or a key `"at"`: the
/// letters `.at` where no longer name and no call goes on from them
/// and no range ends in them, or the key by one of [`KEYED_AT`], or
/// the field bound or laid in a `Session {` on that line. Told by its
/// letters, so one set, and one in a string, is taken as one read.
fn reads_an_at(line: &str) -> bool {
    let goes_on = |next: char| next.is_ascii_alphanumeric() || next == '_' || next == '(';
    let field = line.match_indices(".at").any(|(found, letters)| {
        !line[..found].ends_with('.') && !line[found + letters.len()..].starts_with(goes_on)
    });
    let keyed = KEYED_AT.iter().any(|letters| line.contains(letters));
    let bound = line.split_once("Session {").is_some_and(|(_, fields)| {
        fields.split([',', '{', '}']).any(|field| {
            let field = field.trim();
            field == "at" || field.starts_with("at:")
        })
    });
    field || keyed || bound
}

// Held as they read, so a change to either is seen: a call, a longer
// name and the end of a range read no `at`, and a name that only
// holds a session's letters names none. Our council (000138): each
// rule is held past its first find on a line, a write and a string
// are taken on purpose, and what the letters miss is held as missed.
#[test]
fn a_read_of_an_at_and_the_name_of_a_session_are_told_by_their_letters() {
    let reads = [
        "one.at.parse()",
        "    .at",
        "went_on(&one.at, now)",
        "body[\"at\"]",
        "said.get(\"at\")",
        "shared.at(one.at)",
        "one.at = one.at.max(gone);",
        "steer[\"at\"] = at.into();",
        "fields.remove(\"at\");",
        "presence.pointer(\"/at\")",
        "said.iter().all(|(word, says)| word == \"at\" || kept.get(word) == Some(says))",
        "let Session { at, machine, .. } = session;",
        "Some(Session { id, at: now.to_string() })",
        "file.with_file_name(\".at.new\")",
    ];
    for line in reads {
        assert!(reads_an_at(line), "an `at` is read: {line}");
    }
    let reads_none = [
        "shared.at(path)",
        "one.attach()",
        "line.at_most",
        "words[..at]",
        "let at = now;",
        "Session { id, machine, state }",
    ];
    for line in reads_none {
        assert!(!reads_an_at(line), "no `at` is read: {line}");
    }
    let missed = [
        "            at,",
        "self.sessions.get(&session.id) != Some(&session)",
        "seat.spoke.unwrap_or(seat.since)",
    ];
    for line in missed {
        assert!(
            !reads_an_at(line),
            "missed, and said so above the lists: a field bound on a line of its own, a \
             whole session held against another, the time handed on under another name: \
             {line}"
        );
    }
    assert!(
        names("fn of(session: &Session) {}", "Session"),
        "a session is named"
    );
    assert!(
        names(
            "use crate::record::{Session, State as SessionState};",
            "Session"
        ),
        "and named though a longer name comes first or last on its line"
    );
    assert!(
        !names(
            "SessionEnded, a_Session, Sessions, FarSession, parentSession",
            "Session"
        ),
        "a longer name names none"
    );
}

/// Whether `text`, a source, names a `Session` or a `Presence` and
/// reads an `at` ([`reads_an_at`]), in what runs outside its tests.
fn reads_a_sessions_at(text: &str) -> bool {
    let code = uncommented(&outside_its_tests(text));
    (names(&code, "Session") || names(&code, "Presence")) && code.lines().any(reads_an_at)
}

// My own faults laid in the case below, and our council on it
// (000138): a read after a file's tests passed unseen, a tests module
// that says its visibility was read as code, and nothing held that a
// comment and a test are left out.
#[test]
fn a_sessions_at_is_read_in_what_runs_on_either_side_of_a_files_tests() {
    let read = "    one.at.parse().ok()";
    let tests = |opening: &str| format!("#[cfg(test)]\n{opening}\n{read}\n}}");
    let named = "use crate::record::Session;";
    let whole = |parts: &[&str]| parts.join("\n");
    assert!(
        reads_a_sessions_at(&whole(&[named, read])),
        "read in code that names a session"
    );
    assert!(
        reads_a_sessions_at(&whole(&["use crate::store::Presence;", read])),
        "or a presence"
    );
    assert!(
        !reads_a_sessions_at(&whole(&["use crate::record::Lost;", read])),
        "and not where neither is named"
    );
    assert!(
        !reads_a_sessions_at(&whole(&[named, "    // one.at.parse().ok()"])),
        "a comment reads none"
    );
    assert!(
        !reads_a_sessions_at(&whole(&["// A Session's time.", read])),
        "nor names one"
    );
    for opening in [
        "mod tests {",
        "pub(super) mod tests {",
        "pub(crate) mod tests {",
    ] {
        assert!(
            !reads_a_sessions_at(&whole(&[named, &tests(opening)])),
            "a file's tests read none: {opening}"
        );
        assert!(
            reads_a_sessions_at(&whole(&[named, &tests(opening), read])),
            "the code after them does: {opening}"
        );
    }
    assert!(
        reads_a_sessions_at(&whole(&[
            named,
            "mod mac {",
            "    mod tests {",
            read,
            "    }",
            "}"
        ])),
        "a tests module nested in code is read as code, as its file's own is not"
    );
    assert_eq!(
        mods_for_tests_alone(
            "#[cfg(test)]\nmod stand_in;\n    #[cfg(test)]\n    pub mod memory;\nmod held;\n\
             #[cfg(test)]\nmod tests {\n#[cfg(test)]\nuse std::fs;"
        ),
        ["stand_in", "memory"],
        "a module in a file of its own under the line, whatever its visibility, and no other"
    );
}

/// The files outside the tests that read when a session's presence
/// says it was written, its `at`, each with what it reads it for. Where
/// the session is another machine's that time is the far machine's
/// word, held back as long as the link's note says (src/link/paced.rs),
/// so PROTOCOL.md lists what is read by it, and our councils have
/// found that list short. A build with `Session::at` named anew
/// refused sixteen files of the library, each named here. It is read
/// off a presence's body too, by the worker's seats, the node and the
/// store, and off the loss it was laid on, by the notice of one (our
/// council, 000138). Which list a file is on, and what its words say,
/// is its writer's and a reader's to judge: nothing here holds it.
const READS_A_SESSIONS_AT: &[(&str, &str)] = &[
    (
        "carry/easing.rs",
        "whether a parked lane was written since the boot a look names",
    ),
    (
        "health.rs",
        "whether a presence left saying it runs was written within a day",
    ),
    (
        "link/presence/told/parks.rs",
        "whether a park of this machine's own that names no wake was written within the \
         hold it parked in, which has ended",
    ),
    (
        "mesh.rs",
        "lays it on the session from what its presence says",
    ),
    (
        "node/begun_died.rs",
        "whether a session of this machine's, begun again in a hold that ended, was \
         written since that begin",
    ),
    (
        "node/ended/asked.rs",
        "an end is the one asked of while its time is the same",
    ),
    (
        "node/ended/every.rs",
        "how long a session that left for another machine may say nothing here",
    ),
    (
        "node/ended/goings.rs",
        "dates a going at a node's first look, and knows one going from the next",
    ),
    (
        "node/ended/finding.rs",
        "the time a cell is told a lane lost elsewhere was last written, off the loss",
    ),
    (
        "node/ended/lost.rs",
        "which of two words was written later, the mark a loss elsewhere is told once \
         by, and the word a going on is kept and found by",
    ),
    (
        "node/ended/mod.rs",
        "whether an end is too old or ahead to tell, and the time its record keeps",
    ),
    (
        "node/feeding.rs",
        "which parked session at a desk was written last",
    ),
    (
        "node/idle.rs",
        "the one mark of a lane's idleness where it says no other",
    ),
    (
        "node/judged_apart.rs",
        "when a presence was written, set in what the last judgement kept of its session \
         where only words for a viewer moved; nothing is judged by it",
    ),
    (
        "node/mod.rs",
        "when a session spoke last, what a going and a leaving are dated by, when it was \
         heard, and how lately a presence a host here woke was written",
    ),
    ("node/network.rs", "when an address was last heard"),
    (
        "node/session_made.rs",
        "when a session was heard, as the record made of it says",
    ),
    (
        "node/standing.rs",
        "whether a session elsewhere was written since this machine booted",
    ),
    ("node/team.rs", "when a team's members were last heard"),
    (
        "node/tree_again.rs",
        "whether a session of this machine's, begun again in its tree, was written \
         since that begin",
    ),
    (
        "node/turns.rs",
        "whether a session was heard from since its turn began",
    ),
    (
        "node/worker/rouse/session_judged.rs",
        "which end under a name was written last, and what it left",
    ),
    (
        "state.rs",
        "which of two sessions under one id was written last",
    ),
    (
        "store/folders.rs",
        "whether a far presence said again is written or its file only touched, which \
         of its file's time and the one its machine last said is laid over it, and \
         whether a presence a host woke was woken since the boot",
    ),
];

/// The files that name a `Session` and read an `at`, by
/// [`reads_a_sessions_at`], where by a reader's eye the `at` is
/// another record's, such as a message's, a carry's, an outcome's, a
/// turn's or a steer's, or is only set. The same build refused none
/// of them in the library; the command, which that build never
/// reached, was read by eye.
const READS_ANOTHERS_AT: &[&str] = &[
    "balance/mod.rs",
    "carry/ease.rs",
    "carry/kept.rs",
    "carry/sleep.rs",
    "carry/through.rs",
    "link/mod.rs",
    "main.rs",
    "networks/made.rs",
    "networks/mod.rs",
    "node/arrival.rs",
    "node/asked_carry.rs",
    "node/begins_again.rs",
    "node/carried/back.rs",
    "node/carried/failed.rs",
    "node/carried/kept.rs",
    "node/carried/order_stands.rs",
    "node/comes_back.rs",
    "node/document/cells.rs",
    "node/document/open.rs",
    "node/ended/gone.rs",
    "node/joins.rs",
    "node/marks/own.rs",
    "node/proved.rs",
    "node/regrown.rs",
    "node/secret_asks.rs",
    "node/seen_on.rs",
    "node/sensing.rs",
    "node/starts.rs",
    "node/stuck.rs",
    "node/tie/mod.rs",
    "node/worker/own/marks.rs",
    "node/worker/unsaid.rs",
    "node/worker/unsaid/notice.rs",
    "node/worker/unsaid/web.rs",
    "node/woven.rs",
    "store/folders/gone.rs",
    "swarm/steers.rs",
    "wake.rs",
];

// A lead's ruling of 10 December 2026: the places that read a
// session's `at` are listed, and a new one fails until it is named
// here. Read by the letters alone, so it sees a file, not a line, and
// holds less than its name says (our council, 000138). Unseen go: a
// new read in a file named already, the node's and the link's own
// among them; one in a file that writes neither `Session` nor `Presence`;
// a field bound on a line of its own; a whole session held against
// another; and the time handed on under another name, as a seat's
// `spoke` is. The command is read too.
#[test]
fn a_file_that_reads_a_sessions_at_is_named_here_with_what_it_reads_it_for() {
    let src = src();
    let reads: Vec<String> = sources_that_run(&src)
        .into_iter()
        .filter(|path| reads_a_sessions_at(&std::fs::read_to_string(path).expect("a source")))
        .map(|path| {
            let under = path.strip_prefix(&src).expect("a source under src");
            under.display().to_string()
        })
        .collect();
    let mut named: Vec<&str> = (READS_A_SESSIONS_AT.iter())
        .map(|(file, _)| *file)
        .chain(READS_ANOTHERS_AT.iter().copied())
        .collect();
    let unnamed: Vec<&String> = (reads.iter())
        .filter(|file| !named.contains(&file.as_str()))
        .collect();
    assert!(
        unnamed.is_empty(),
        "these newly name a session or a presence and read an `at`, on neither list: \
         {unnamed:#?}. Name each in READS_A_SESSIONS_AT with what it reads it for where \
         the `at` is a session's or its presence's, which PROTOCOL.md then lists where \
         the session may be another machine's; in READS_ANOTHERS_AT where it is not"
    );
    let gone: Vec<&&str> = (named.iter())
        .filter(|file| !reads.iter().any(|read| read == **file))
        .collect();
    assert!(
        gone.is_empty(),
        "these are named and read none now, or have moved: {gone:#?}. Take each off its \
         list, or name it by its new path"
    );
    let listed = named.len();
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), listed, "a file is named once, on one list");
    for (file, why) in READS_A_SESSIONS_AT {
        assert!(
            !why.trim().is_empty(),
            "{file} says what it reads the time for"
        );
    }
}
