//! What PROTOCOL.md says of the node's own words and limits, read
//! against what the crate holds.
//!
//! A test that reads PROTOCOL.md against the crate lives here: it
//! calls only what the crate makes public, and a check a merge waits
//! for runs this file, `mission_written.rs` and `idle_written.rs`
//! from the one source that holds the pages (nix/checks.nix), so a
//! head of pages alone builds that check and no other that runs a
//! test. The library's own tests are left for main: a test of the
//! library's that read the document would let a head that changed
//! the document or the value alone merge green and stand red at main.

mod frames_written;
use std::path::Path;

use mycelium::feed::{Desked, Fed, Ground, Item, Named, Reason};
use mycelium::link::too_old;
use mycelium::node::recall_bounds::{
    ID_LONGEST, LINE_LONGEST, LINES_MOST, SESSIONS_MOST, TEXT_MOST, WAITS_LONGEST, WAITS_UNSAID,
    WORD_LONGEST, WORDS_MOST,
};
use mycelium::node::{CORES_TAKEN_NOW, Processes, entries_bounds};
use mycelium::receptor::Source;
use mycelium::run::fed;
use mycelium::share::exchange::{
    LARGEST_FILE, MOST_BYTES, MOST_FILES, WORKER_LARGEST, kept_from_a_keeper,
};
use mycelium::stop_kept::{CARRIED_FROM, Ended, MAKES_ROOM_AT, MOST_RECORDS, NO_ID, Record};

/// The line of PROTOCOL.md that its list of pages follows.
const PAGES_FOLLOW: &str = "Its pages, one for each subject, read in this order:";
/// The page of a link's frames, which `frames_written` reads: a program's own file names its pages.
const LINK_PAGE: &str = "protocol/a-link.md";

/// PROTOCOL.md as it reads: its opening, then each page under
/// protocol/ in the order its list names them, read when the test runs
/// so a page added to the list is read without a word here. The
/// document wraps its lines, so a run of spaces of any kind counts
/// as one.
fn protocol() -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| {
        std::fs::read_to_string(folder.join(name))
            .unwrap_or_else(|error| panic!("{name} can't be read: {error}"))
    };
    let head = read("PROTOCOL.md");
    let (opening, list) = head
        .split_once(PAGES_FOLLOW)
        .unwrap_or_else(|| panic!("PROTOCOL.md has no line «{PAGES_FOLLOW}»"));
    let pages = pages_of(list).unwrap_or_else(|unread| panic!("{unread}"));
    assert!(
        pages.len() > 1,
        "PROTOCOL.md's list names its pages, each `- [Title](protocol/PAGE.md)`: {list}"
    );
    let mut written = opening.to_owned();
    for page in pages {
        written.push_str(&read(page));
    }
    written.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The pages `list` names, in its order. A line that opens as a
/// page's does and names none would leave its page unread and every
/// case that looks for its words red for another reason, so the
/// reading stops there, naming the line.
fn pages_of(list: &str) -> Result<Vec<&str>, String> {
    list.lines()
        .filter_map(|line| Some((line, line.trim_start().strip_prefix("- [")?)))
        .map(|(line, named)| {
            (named.split_once("]("))
                .and_then(|(_, rest)| rest.trim_end().strip_suffix(')'))
                .ok_or_else(|| {
                    format!("PROTOCOL.md's list names a page, `- [Title](PAGE)`, on: {line}")
                })
        })
        .collect()
}

// The real list names a page on each of its lines, so only a list
// made here reaches the refusal.
#[test]
fn a_line_of_the_list_that_names_no_page_stops_the_reading_and_is_named() {
    let named = "- [A Link](protocol/a-link.md)\n  wrapped words\n";
    assert_eq!(
        pages_of(named),
        Ok(vec!["protocol/a-link.md"]),
        "wanted the one page a whole line names, and nothing of a line that opens as no page's"
    );
    let unnamed = "- [The Socket] protocol/the-socket.md";
    assert_eq!(
        pages_of(&format!("{named}{unnamed}\n")),
        Err(format!(
            "PROTOCOL.md's list names a page, `- [Title](PAGE)`, on: {unnamed}"
        )),
        "wanted the reading stopped at the line that names no page, naming it"
    );
}

/// A change a receptor says asks its person's review.
fn item() -> Item {
    let since = "2026-11-18T06:00:00Z".parse().expect("a time");
    Item::new(
        Named::Change("jsama/tern".to_owned(), 12),
        Reason::ReviewAsked,
        since,
    )
}

/// A desk's cell fed [`item`], which `quest` claims where one is named.
fn desked(quest: Option<&str>) -> Desked {
    Desked {
        fed: Fed {
            cell: "KESTRL".to_owned(),
            item: item(),
            at: "2026-11-18T06:00:00Z".parse().expect("a time"),
        },
        session: "s-kestrl".to_owned(),
        afar: false,
        claimed_by: quest.map(str::to_owned),
        ground: Ground::Unarranged,
        starts: true,
        beside: Vec::new(),
    }
}

// PROTOCOL.md quotes the fixed words a desk's cell is fed, a copy
// kept by hand beside the code's, which nothing held to them: the
// two could part with every test passing.
#[test]
fn what_is_written_of_a_desks_words_is_what_the_node_says() {
    let protocol = protocol();
    let own = format!("{}. ", item().words(Source::Github));
    let fixed = |quest| {
        let words = desked(quest).words(Source::Github);
        let (_, below) = words.split_once('\n').expect("the ground first");
        let after = below
            .strip_prefix(&own)
            .expect("the item's own words first");
        after.to_owned()
    };
    let unclaimed = fixed(None);
    let (both, _) = unclaimed
        .split_once(" No answer is owed")
        .expect("what is owed is said last");
    let claimed = fixed(Some("ID"));
    let quoted = [
        both,
        unclaimed[both.len()..].trim_start(),
        claimed[both.len()..].trim_start(),
    ];
    for words in quoted {
        assert!(
            protocol.contains(&format!("`{words}`")),
            "PROTOCOL.md quotes: {words}"
        );
    }
}

// PROTOCOL.md said a named folder past 1 GiB or a file past 64 MiB is
// refused, while the node refuses past 4 GiB and 512 MiB: whoever
// sized a carry by what was written went by a quarter and an eighth
// of what crosses. It says what the node holds, read here against it.
#[test]
fn what_is_written_of_a_named_folders_limits_is_what_the_node_holds() {
    assert_eq!(MOST_FILES, 10_000, "written as 10,000");
    let folder = format!("more than 10,000 files or {} GiB", MOST_BYTES >> 30);
    let file = format!("a file over {} MiB", LARGEST_FILE >> 20);
    let written = format!("A folder holding {folder}, or {file}, is refused when named");
    assert!(protocol().contains(&written), "PROTOCOL.md says: {written}");
}

#[test]
fn what_is_written_of_a_workers_largest_scratch_file_is_what_the_node_holds() {
    let written = format!(
        "A worker is sent no scratch file over {} MiB",
        WORKER_LARGEST >> 20
    );
    assert!(protocol().contains(&written), "PROTOCOL.md says: {written}");
}

// The words open a run's refusal where the node sent it nowhere for
// cores taken now, and their asker reads them there and nowhere else,
// so the document quotes them as the node says them, the space that
// ends them apart. That they open the refusal is the node's own test.
#[test]
fn what_is_written_of_a_refusal_for_cores_taken_now_is_what_the_node_says() {
    let words = CORES_TAKEN_NOW.trim_end();
    assert!(
        protocol().contains(&format!("`{words}`")),
        "PROTOCOL.md quotes: {words}"
    );
}

// PROTOCOL.md quotes the one line a link says of a file kept home
// from the machine that keeps copies, a copy laid by hand beside the
// code's (our council on that line, 000045, F2, F11, F21, F28): the
// two could part with every test passing.
#[test]
fn what_is_written_of_a_file_kept_from_the_machine_that_keeps_copies_is_what_the_node_says() {
    let said = kept_from_a_keeper("NAME", "QUEST", "FILE");
    assert!(
        protocol().contains(&format!("`{said}`")),
        "PROTOCOL.md quotes: {said}"
    );
}

// Council 000191 (F6): what an asker hears of an end too old to be
// asked a build by a room beside it is written whole, each machine
// as the document names it. Until the change after main's 871st the
// link's own tests read the document for the second, and nothing
// held the first or the ending the third takes where the end
// dialled.
#[test]
fn what_is_written_of_an_end_too_old_to_be_asked_a_build_is_what_the_end_says() {
    let written = protocol();
    let no_brake = too_old::hands_on_no_brake("MACHINE");
    assert!(
        written.contains(&format!("`{no_brake}`")),
        "PROTOCOL.md quotes: {no_brake}"
    );
    let dialled = too_old::says_no_hold("HERE", "MACHINE", true);
    assert!(
        written.contains(&format!("`{dialled}`")),
        "PROTOCOL.md quotes: {dialled}"
    );
    let ending = "or again once MACHINE's node runs a newer build";
    let dialling = too_old::says_no_hold("HERE", "MACHINE", false);
    assert!(
        dialling.ends_with(ending) && written.contains(&format!("`{ending}`")),
        "PROTOCOL.md quotes how it ends where the end dialled: {dialling}"
    );
    // The document writes the second whole and the third's ending
    // alone, so the two say the same up to it (council 000027, F3).
    let opening = |said: &str| said.split("or again once").next().map(str::to_owned);
    assert_eq!(
        opening(&dialling),
        opening(&dialled),
        "and the two differ in how they end alone"
    );
}

// Council 000191 (F6): what a node answers a build asked by name of
// a machine whose link is too old to be handed one, as written.
#[test]
fn what_is_written_of_a_link_too_old_to_be_handed_a_build_by_name_is_what_the_node_says() {
    let by_name = too_old::handed_none_by_name("<machine>");
    assert!(
        protocol().contains(&format!("`{by_name}`")),
        "PROTOCOL.md quotes: {by_name}"
    );
}

// PROTOCOL.md says a recall's bounds as numbers laid by hand beside
// the constants an ask is refused by, and its caller is written to
// the document: either moved alone, every test passing, has a caller
// refused an ask the document says is taken, or cut one the node
// takes. Each sentence stands once in the document, which is asked
// here: a second copy written of another ask's field would let the
// recall's own move alone.
#[test]
fn what_is_written_of_a_recalls_bounds_is_what_the_node_holds() {
    let protocol = protocol();
    let words = format!(
        "1 to {WORDS_MOST} a session together, each a printable line of 1 to {WORD_LONGEST} \
         characters"
    );
    let written = [
        format!("`sessions` names 1 to {SESSIONS_MOST} of them, each once"),
        format!("an `id` of letters, digits, `-` and `_`, {ID_LONGEST} at most"),
        words,
        format!("of each session, 1 to {LINES_MOST}, and {LINES_MOST} unsaid"),
        format!("1 to {WAITS_LONGEST} milliseconds, and {WAITS_UNSAID} unsaid"),
        format!("one printable line of {LINE_LONGEST} characters at most"),
    ];
    for written in written {
        assert_eq!(
            protocol.matches(&written).count(),
            1,
            "PROTOCOL.md says once: {written}"
        );
    }
    assert_eq!(TEXT_MOST, 1 << 20, "written as a mebibyte");
    assert!(
        protocol.contains("A machine's answer holds a mebibyte of text at most"),
        "PROTOCOL.md says a machine's answer holds a mebibyte"
    );
}

// The bounds of an ask for a session's entries are numbers laid by
// hand in the document, which an asker paces itself and sizes what
// it holds by: each moved alone, every other test passing, would
// have the document promise an answer the node cuts sooner, or a
// turn it refuses. Each stands once in the document, which says in
// a word how many pieces wait. A follow's beat and its turns, here
// and made over links, stand there the same way.
#[test]
fn what_is_written_of_an_ask_for_entries_bounds_is_what_the_node_holds() {
    let protocol = protocol();
    let counts = ["none", "one", "two", "three", "four", "five", "six"];
    let waiting = counts
        .get(mycelium::run::BACKLOG)
        .expect("a count the document says in a word");
    let written = [
        format!(
            "A node answers {} such asks at once",
            entries_bounds::HERE_AT_ONCE
        ),
        format!(
            "`{} asks for a session's entries are being answered here already",
            entries_bounds::HERE_AT_ONCE
        ),
        format!("come to {} bytes or more", entries_bounds::SAID_MOST),
        format!(
            "once it has answered for {} seconds",
            entries_bounds::LONGEST.as_secs()
        ),
        format!(
            "answer's end {} seconds past those {} is hung up on",
            entries_bounds::LAST_WITHIN.as_secs(),
            entries_bounds::LONGEST.as_secs()
        ),
        format!("printed a line past {} bytes", entries_bounds::LINE_LONGEST),
        format!("a count from 1 to {}", entries_bounds::LAST_MOST),
        format!("the base64 of {} bytes at most", mycelium::run::PIECE),
        format!("and {waiting} waiting at most"),
        format!(
            "has sent nothing for {} seconds under a follow",
            entries_bounds::QUIET_EVERY.as_secs()
        ),
        format!(
            "says it again each {} seconds in",
            entries_bounds::QUIET_EVERY.as_secs()
        ),
        format!(
            "a node answers {} at once",
            entries_bounds::FOLLOWS_HERE_AT_ONCE
        ),
        format!(
            "`{} asks to follow a session's entries are being answered here",
            entries_bounds::FOLLOWS_HERE_AT_ONCE
        ),
        format!(
            "Of those that follow it answers {} at once",
            entries_bounds::FOLLOWS_AFAR_AT_ONCE
        ),
        format!(
            "`{} asks to follow a session's entries made over links are being",
            entries_bounds::FOLLOWS_AFAR_AT_ONCE
        ),
    ];
    for written in written {
        assert_eq!(
            protocol.matches(&written).count(),
            1,
            "PROTOCOL.md says once: {written}"
        );
    }
}

/// Runs `mycelium` with `words`, at a socket nothing listens at and
/// in a home of its own, so it asks no node of the machine the
/// tests run on, whatever realm its words name.
fn ran_alone(words: &[&str]) -> std::process::Output {
    let home = tempfile::tempdir().expect("a home");
    std::process::Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("--socket")
        .arg(home.path().join("node.sock"))
        .args(words)
        .env("HOME", home.path())
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("mycelium runs")
}

/// What `mycelium entries` says on its error stream of `words`,
/// asked in the realm `REALM` with no node to ask: what it refuses
/// itself, before it asks one, less the name it says first.
fn entries_refused(words: &[&str]) -> String {
    let ran = ran_alone(&[&["--realm", "REALM", "entries"][..], words].concat());
    let said = String::from_utf8_lossy(&ran.stderr);
    let said = said.trim_end();
    said.strip_prefix("mycelium: ").unwrap_or(said).to_owned()
}

// The document says each refusal of a page out of shape whole, by
// the names it gives a session and an entry, and the command says
// them of an ask so named in the words a node holds: so the three
// can't part unseen.
#[test]
fn what_is_written_of_a_page_out_of_shape_is_what_the_command_refuses_it_in() {
    let protocol = protocol();
    let shapes: [&[&str]; 5] = [
        &["SESSION", "--last", "0"],
        &["SESSION", "--last", "50", "--before", "no id"],
        &["SESSION", "--before", "ID"],
        &["SESSION", "--last", "50", "--before", "ID", "--follow"],
        &["SESSION", "--last", "50", "--before", "ID", "--after", "ID"],
    ];
    for words in shapes {
        let refused = entries_refused(words);
        assert_eq!(
            protocol.matches(&refused).count(),
            1,
            "PROTOCOL.md says once what {words:?} is refused in: {refused}"
        );
    }
}

// A refusal that names a command is held by running it, not by a
// reader's eye: the words inside its backticks are typed back as
// they stand, an entry's id said where `ID` does, and the command
// refuses none of them for its shape. No node listens where it
// asks, so none is answered, and none ends as one asked wrongly;
// none follows, which would ask until a node came. Among them: a
// count out of range each way, a name that is no id before and
// after, one that opens with `-`, and each word a page before an
// entry is refused for.
#[test]
fn the_command_a_page_out_of_shape_is_refused_with_is_refused_for_its_shape_no_more() {
    let shapes: [&[&str]; 9] = [
        &["s-a", "--last", "0"],
        &["s-a", "--last", "2001", "--lean"],
        &["s-a", "--last", "5", "--before", "no id"],
        &["s-a", "--after", "no id"],
        &["s-a", "--after", "no id", "--last", "5", "--before", "e9"],
        &["s-a", "--before", "e9"],
        &["s-a", "--before=-e9"],
        &["s-a", "--last", "5", "--before", "e9", "--follow"],
        &["s-a", "--last", "5", "--before", "e9", "--after", "e1"],
    ];
    for words in shapes {
        let refused = entries_refused(words);
        let mut said = refused.split('`');
        let (Some(_), Some(named), Some(""), None) =
            (said.next(), said.next(), said.next(), said.next())
        else {
            panic!("{words:?} is refused by naming one command, last: {refused}");
        };
        let typed: Vec<&str> = named
            .split(' ')
            .map(|word| if word == "ID" { "e9" } else { word })
            .collect();
        let Some((&"mycelium", typed)) = typed.split_first() else {
            panic!("{words:?} is refused by naming this command: {named}");
        };
        assert_eq!(
            typed.get(..3),
            Some(&["--realm", "REALM", "entries"][..]),
            "{words:?} names the realm it was asked in: {named}"
        );

        let ran = ran_alone(typed);

        let answered = String::from_utf8_lossy(&ran.stderr);
        let for_shape = ["an ask for the", "is named by its id"];
        assert!(
            ran.status.code() != Some(64) && !for_shape.iter().any(|said| answered.contains(said)),
            "`{named}`, typed back, is refused for its shape no more: {answered}"
        );
        assert!(ran.stdout.is_empty(), "and no node answered it: {named}");
    }
}

// How many asks for entries made over links a node answers at once
// is a number laid by hand in the document too, which the end of a
// link that asks paces itself by, and the refusal past it says it.
#[test]
fn what_is_written_of_entries_asked_over_links_at_once_is_said_once() {
    let protocol = protocol();
    for written in [
        "Of such asks made over links a node answers 4 at once",
        "`4 asks for a session's entries made over links are being answered",
    ] {
        assert_eq!(
            protocol.matches(written).count(),
            1,
            "PROTOCOL.md says once: {written}"
        );
    }
}

// The document said a room's node is started as one no person works
// on, twice: of who asks, and of a lend kept through a start. No
// room's is, and a node is one only where its start says so, so a
// reader took a room to refuse what it answers and to keep what it
// drops (the keeper's ruling of 9 December 2026). It says once that
// none is started so, and says neither of the two again.
#[test]
fn what_is_written_of_a_machine_is_what_tells_one_and_no_flag_none_is_started_with() {
    assert!(
        !Processes::here().is_unattended(),
        "a node is one no person works on only where its start says so"
    );
    let protocol = protocol();
    let written = [
        "No machine's node is started so yet, a worker machine's among them.",
        "A worker machine's sessions run so, but its node isn't started so yet, so a worker \
         machine's node that starts again holds nothing until it is handed again.",
    ];
    for written in written {
        assert_eq!(
            protocol.matches(written).count(),
            1,
            "PROTOCOL.md says once: {written}"
        );
    }
    for unwritten in [
        "`--unattended`, as one in a cell lent from a basin is",
        "than its node's, as a room's do",
    ] {
        assert!(
            !protocol.contains(unwritten),
            "PROTOCOL.md no longer says: {unwritten}"
        );
    }
}

// As first corrected the document said a room is never told by the
// flag, where the flag is the first of the three words that tell
// one, and that what it says of a node where no person works holds
// of a room only once its node is started so, where a relay to a
// room is weighed by the record of its maker, flag or no flag. It
// left a room as its example of a machine whose link's end is
// believed for who asked, and its words on a lend's file reading as
// a room's (our council on that change, 9 December 2026).
#[test]
fn what_is_written_of_a_machine_says_the_flag_would_tell_one_and_what_weighs_a_relay() {
    let protocol = protocol();
    for written in [
        "This flag is the first of them, and tells no worker machine while none is started \
         with it;",
        "every relay but its maker's is taken as an agent's ([A Link](a-link.md#a-link)).",
        "on a worker machine as it runs that end is believed no more than a session.",
        "A node that does hold them so writes each hand it takes whole to",
        "where another machine than its maker relays it.",
    ] {
        assert_eq!(
            protocol.matches(written).count(),
            1,
            "PROTOCOL.md says once: {written}"
        );
    }
    for unwritten in [
        "never by this flag",
        "what these pages say of a node where no person works holds",
        "where its node is started saying so, which none is yet (above)",
        "as the end SSH started is on a room",
        "Each hand such a node takes",
    ] {
        assert!(
            !protocol.contains(unwritten),
            "PROTOCOL.md no longer says: {unwritten}"
        );
    }
}

// PROTOCOL.md's row on a start's `none_joined` quotes the word and
// its one value as a start's line says them, and says one left out
// says nothing. Who may say the word is the node's own tests'; this
// holds the row to the line, a copy written by hand beside the
// crate's (our council on the word, 000101, F3, F11 and F18): the
// two could part with every test passing.
#[test]
fn what_is_written_of_none_joined_is_what_a_starts_line_says() {
    let written = r#"may say `"none_joined": true`"#;
    assert!(protocol().contains(written), "PROTOCOL.md says: {written}");
    let read = |line: &str| {
        let start: mycelium::wire::Start = serde_json::from_str(line).expect("a start");
        let said = serde_json::to_value(&start).expect("a start is JSON");
        (start.none_joined.said(), said.get("none_joined").cloned())
    };
    assert_eq!(
        read(r#"{"work":{},"command":["/none"],"none_joined":true}"#),
        (true, Some(serde_json::Value::Bool(true))),
        "the word is read and said as it is written"
    );
    let written = "One left out says nothing: a node older than `none_joined` relays an arrival \
                   without it";
    assert!(protocol().contains(written), "PROTOCOL.md says: {written}");
    assert_eq!(
        read(r#"{"work":{},"command":["/none"]}"#),
        (false, None),
        "one left out says nothing and is left out"
    );
}

// The tool that hears the person's stops is written from this
// document: it reads each ending's status, asks again on some and
// falls back to its older road on others. A status that moved in the
// crate alone would have it ask for ever where it should fall back.
#[test]
fn what_is_written_of_how_a_stops_record_ends_and_is_bounded_is_what_the_crate_holds() {
    let protocol = protocol();
    let why = String::new;
    let ways = [
        Ended::Kept,
        Ended::Dropped,
        Ended::Unreached { why: why() },
        Ended::Unknown { why: why() },
        Ended::Refused { why: why() },
        Ended::Unasked { why: why() },
        Ended::NotItsMaker { why: why() },
        Ended::NoFolder,
        Ended::TooOld { why: why() },
    ];
    for ended in &ways {
        let row = format!("| `{}` | {} |", ended.word(), ended.status());
        assert!(protocol.contains(&row), "the table of endings says {row}");
    }
    let [
        _,
        _,
        unreached,
        unknown,
        refused,
        unasked,
        not_its_maker,
        no_folder,
        too_old,
    ] = ways.map(|ended| ended.status());
    let (bytes, id) = (Record::MOST_BYTES, NO_ID);
    let named = id
        .strip_prefix("a stop's id is ")
        .and_then(|rule| rule.strip_suffix(", and this one isn't"))
        .expect("the rule, between what opens and closes its refusal");
    for said in [
        format!(
            "On {not_its_maker}, {no_folder}, {too_old} and {unasked} nothing on this road \
             will keep the record however often it is asked, so what asks falls back to the \
             road it had before, a command run on that machine as the person's"
        ),
        format!("A client from before the ask ends {unasked} too"),
        "Where this machine's own node can't be asked the command says none of these: it \
         prints no word and fails as every command of the client does"
            .to_owned(),
        format!(
            "on {unreached} and {unknown} it asks again, and on {refused} it says why and asks \
             no more"
        ),
        format!("A record is at most {bytes} bytes as it crosses"),
        format!(
            "a folder that holds {MAKES_ROOM_AT} records or more, every `.json` there counted, \
             the resumed with the standing, grows no further by the resumed"
        ),
        format!("It is `refused` only at {MOST_RECORDS} records with none resumed"),
        format!("and keeps {MOST_RECORDS} at most: a record dropped there makes room"),
        format!("so it is {named}"),
        format!("and adds `{CARRIED_FROM}`, the machine that had it kept"),
        "A worker machine that links after a stop was said is told of it at that asker's \
         next look, and holds nothing until then"
            .to_owned(),
    ] {
        assert!(protocol.contains(&said), "PROTOCOL.md says: {said}");
    }
}

/// What `mycelium attach --host` says on its error stream, less the
/// name it says first, of a viewer's features set to `list`: run in a
/// home of its own whose pi host is a socket that hangs up on
/// whatever joins it, so an attach that asked it anything ends there
/// in other words than a refusal's.
fn features_refused(list: &str) -> String {
    // A socket's path holds a hundred bytes or so and a host's lies
    // some 30 below its home, so under a temporary folder longer than
    // this the home is made in `/tmp` instead, as tests/joined.rs does.
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    let home = tempfile::tempdir_in(within).expect("a home");
    let hosts = home.path().join("r").join("pi-host");
    std::fs::create_dir_all(&hosts).expect("the hosts' folder");
    let host = std::os::unix::net::UnixListener::bind(hosts.join("work-attended.sock"))
        .expect("a host's socket");
    std::thread::spawn(move || host.incoming().for_each(drop));
    let ran = std::process::Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "attach", "--host", "work-attended"])
        .args(["--session", "s1"])
        .stdin(std::process::Stdio::null())
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env("MYCELIUM_VIEWER_FEATURES", list)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_GONE")
        .env_remove("MYCELIUM_REACHED")
        .env_remove("JOURNAL_STREAM")
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    let said = said.trim_end();
    said.strip_prefix("mycelium: ").unwrap_or(said).to_owned()
}

// A viewer that wraps an attach is written from this document: it
// sets the variable by the name and the bounds said here, and reads
// the refusal said here where it got them wrong. So the refusal is
// read from the command as it runs, a ninth name and a name of 33
// bytes each refused in it, and the page is held to quote it whole
// beside the bounds it says in its own words.
#[test]
fn what_is_written_of_a_viewers_features_is_what_an_attach_refuses_a_list_by() {
    let protocol = protocol();
    let refused = features_refused("a,b,c,d,e,f,g,h,i");
    assert_eq!(
        features_refused(&"x".repeat(33)),
        refused,
        "a name too long and a name too many are refused in the same words"
    );
    assert!(
        refused.starts_with("MYCELIUM_VIEWER_FEATURES is no list"),
        "an attach refuses the list by its variable's name: {refused}"
    );
    for said in [
        format!("whose words are `{refused}`"),
        "`edit`, `suspend` and `direct`, which it judges of its own terminal".to_owned(),
        "`MYCELIUM_VIEWER_FEATURES`, a comma list of names that cross in those `features`"
            .to_owned(),
        "8 names at most, each 1 to 32 ASCII lowercase letters, digits and dashes, and none \
         of attach's three"
            .to_owned(),
    ] {
        assert!(protocol.contains(&said), "PROTOCOL.md says: {said}");
    }
}

// A host told one feature twice would have to choose what two of it
// mean, and a viewer that said it so got its list wrong. So a name
// said twice is refused as a ninth name is, in the same words, which
// say it, and the page says it beside the other bounds.
#[test]
fn what_is_written_of_a_viewers_name_said_twice_is_what_an_attach_refuses_it_by() {
    let protocol = protocol();
    let refused = features_refused("status,wide,status");
    assert_eq!(
        refused,
        features_refused("a,b,c,d,e,f,g,h,i"),
        "a name said twice and a name too many are refused in the same words"
    );
    assert!(
        refused.contains("none said twice"),
        "and the words say a name goes once: {refused}"
    );
    for said in [
        format!("whose words are `{refused}`"),
        "and no name said twice".to_owned(),
    ] {
        assert!(protocol.contains(&said), "PROTOCOL.md says: {said}");
    }
}

// A program that reads a session's share reads the word beside its
// sentence, and is written from the page. So the page names each of
// the three words a node says (src/node/tests/shares_quest/how.rs
// holds a node to them) where it tells the answer, before it tells
// the sentence, and the letters a reader that knows no word falls
// back to (tests/share_read.rs holds each sentence to them, with
// the space before them that follows the id).
#[test]
fn what_is_written_of_a_sessions_share_names_each_word_its_answer_says() {
    let protocol = protocol();
    let answer = r#"`{"Ok": {"Shared": {"quest", "said", "how"}}}`"#;
    let (_, after) = protocol
        .split_once(answer)
        .unwrap_or_else(|| panic!("no page tells a session's share's answer as {answer}"));
    let sentence = "Of one shared by the ask the sentence says";
    let (tells, _) = after
        .split_once(sentence)
        .unwrap_or_else(|| panic!("no page goes on, after that answer: {sentence}"));
    for said in [
        "`now` says the quest was shared by this ask",
        "`already`, that it was shared here before the ask in its own right",
        "`above`, that it was shared here before the ask only as a quest above another",
        "which beside any word holds `is shared here` after the quest's id",
    ] {
        assert!(
            tells.contains(said),
            "PROTOCOL.md says, where it tells the answer: {said}"
        );
    }
}

// What a fed run's asker reads of a link another machine dialled that
// an older build runs says whose act mends it, and whoever keeps a
// machine goes by the page's copy: the two are laid by hand apart.
#[test]
fn what_is_written_of_a_fed_run_for_a_link_an_older_build_runs_is_what_the_node_says() {
    let said = fed::afar(fed::FROM_AN_OLDER_LINK.to_owned(), ("<machine>", "<here>"));
    let quoted = said
        .strip_suffix(mycelium::acts::TELLS)
        .map(str::trim_end)
        .expect("it ends with who to tell");
    assert!(
        protocol().contains(&format!("`{quoted}` and who to tell")),
        "PROTOCOL.md quotes, and then says who is told: {quoted}"
    );
}
