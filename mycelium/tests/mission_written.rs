//! What the socket's page says of a mission's bounds, read against
//! what a node keeps.
//!
//! The page says a mission's bounds as numbers laid by hand beside the
//! judging a node holds a presence to: either moved alone, every other
//! test passing, has a harness written to the page say a mission its
//! node keeps none of. So the node is asked what it keeps, each side
//! of each bound, and the page is held to say those numbers. The most
//! a sprout's seed holds is read here too, of the same page. It calls
//! only what the crate makes public, as `written.rs` does, and is a
//! program of its own since that file is full: one more case takes
//! it past the most lines a code file holds.

use std::path::Path;
use std::sync::Arc;

/// The page that says a presence's `mission`, under the crate's folder.
const PAGE: &str = "protocol/the-socket.md";

/// The page as it reads. It wraps its lines, so a run of spaces of any
/// kind counts as one.
fn page() -> String {
    let written = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .unwrap_or_else(|error| panic!("{PAGE} can't be read: {error}"));
    written.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a node keeps, as it was said, a mission whose two lines
/// are `line` bytes each and whose count of changes is `changes`.
fn kept(line: usize, changes: u64) -> bool {
    keeps(&"a".repeat(line), &"b".repeat(line), changes)
}

/// Whether a node keeps, as it was said, a mission whose purpose is
/// `purpose`, which ends when `when` says and whose count of changes
/// is `changes`.
fn keeps(purpose: &str, when: &str, changes: u64) -> bool {
    let mission = serde_json::json!({
        "purpose": purpose,
        "end": {"when": when},
        "by": "cell",
        "at": "2026-12-12T15:56:00.000Z",
        "changes": changes,
    });
    let presence = mycelium::store::Presence {
        session: "written-mission".to_owned(),
        body: Arc::new(serde_json::json!({
            "session": "written-mission", "addresses": ["WREN01"],
            "at": "2026-12-12T15:58:00Z", "mission": mission,
        })),
        elsewhere: None,
        lives: true,
        unreachable_since: None,
    };
    let read = mycelium::mesh::session(&presence, "skiff").expect("a presence reads");
    let said = serde_json::to_value(read).expect("a record is said");
    said.get("mission") == Some(&mission)
}

#[test]
fn what_is_written_of_a_missions_bounds_is_what_the_node_keeps() {
    assert!(kept(1, 0), "a node keeps a mission in its shape");
    let line = (1..=4096)
        .take_while(|bytes| kept(*bytes, 0))
        .last()
        .expect("a line of one byte is kept");
    // Each bit from the top that a count kept may have, kept.
    let changes = (0..u64::BITS).rev().fold(0, |most, bit| {
        let more = most | (1_u64 << bit);
        if kept(1, more) { more } else { most }
    });
    let page = page();
    for written in [
        format!("one line of at most {line} bytes of UTF-8"),
        format!("a whole number from 0 to {changes}"),
    ] {
        assert_eq!(
            page.matches(&written).count(),
            1,
            "{PAGE} says once: {written}"
        );
    }
}

/// The characters `said` names, as the page names one, `U+` and its
/// number in hex, and a run of them, two such joined by `to`: each as
/// the first and the last of its run.
fn named(said: &str) -> Vec<(u32, u32)> {
    let point = |word: &str| {
        let word = word.trim_matches(|held: char| !held.is_ascii_alphanumeric() && held != '+');
        let hex = word.strip_prefix("U+")?;
        u32::from_str_radix(hex, 16).ok()
    };
    let words: Vec<&str> = said.split(' ').collect();
    let mut runs = Vec::new();
    let mut at = 0;
    while at < words.len() {
        if let Some(first) = point(words[at]) {
            let joined = words.get(at + 1) == Some(&"to");
            let last = (words.get(at + 2).copied().filter(|_| joined)).and_then(point);
            runs.push((first, last.unwrap_or(first)));
            at += if last.is_some() { 2 } else { 0 };
        }
        at += 1;
    }
    runs
}

/// The words that name each kind of character a line may not hold,
/// as the page says them and as a node's refusal ends, in the order a
/// node says them.
const KINDS: [&str; 4] = [
    "a direction-turning character",
    "a tag character",
    "an unseen character",
    "a format character",
];

/// The way a node says a mission fails whose purpose is `purpose` and
/// which ends when `when` says, and none where it keeps it.
fn fault(purpose: &str, when: &str) -> Option<&'static str> {
    let mission = serde_json::json!({
        "purpose": purpose,
        "end": {"when": when},
        "by": "cell",
        "at": "2026-12-12T15:56:00.000Z",
        "changes": 0,
    });
    mycelium::mesh::mission::read(&mission).err()
}

// The page names the characters a mission's line may not hold by
// their numbers, each under its kind, laid by hand beside the
// judging, for whoever writes a harness: one the page names that a
// node kept would be a line its reader draws turned or with words
// unseen, one a node refuses that the page doesn't name costs a
// writer a mission the page said was fine, and the kind a refusal
// names is what its writer looks for. So the page's list is held to
// the node both ways, over every character there is.
#[test]
fn what_is_written_of_the_characters_a_missions_line_refuses_is_what_the_node_refuses() {
    let page = page();
    let opens = "no character that hides or turns its line";
    let closes = "is refused with them";
    let (_, said) = page
        .split_once(opens)
        .unwrap_or_else(|| panic!("{PAGE} says: {opens}"));
    let (said, _) = said
        .split_once(closes)
        .unwrap_or_else(|| panic!("{PAGE} says, after that: {closes}"));
    let mut rest = said;
    let mut refused = std::collections::BTreeSet::new();
    for kind in KINDS {
        // The kind's name, then its characters between brackets.
        let listed = (rest.split_once(kind))
            .and_then(|(_, after)| after.split_once('('))
            .and_then(|(_, after)| after.split_once(')'));
        let (runs, after) =
            listed.unwrap_or_else(|| panic!("{PAGE} names, in the node's order: {kind} (...)"));
        rest = after;
        let runs = named(runs);
        assert!(!runs.is_empty(), "{PAGE} names the characters of {kind}");
        for point in runs.iter().flat_map(|(first, last)| *first..=*last) {
            let held = char::from_u32(point).expect("a character");
            assert!(refused.insert(held), "{PAGE} names U+{point:04X} once");
            let purpose = format!("Carry{held}the oars");
            assert_eq!(
                fault(&purpose, "the oars are stowed"),
                Some(format!("mission.purpose holds {kind}").as_str()),
                "U+{point:04X}, which {PAGE} names as {kind}, is refused so in a purpose"
            );
            assert_eq!(
                fault("Carry the oars", &format!("the oars{held}are stowed")),
                Some(format!("mission.end.when holds {kind}").as_str()),
                "and in the `when` of an end"
            );
            assert!(
                !keeps(&purpose, "the oars are stowed", 0),
                "so the record of a session saying U+{point:04X} in a purpose holds no mission"
            );
        }
    }
    assert_eq!(
        named(rest),
        [
            (0xfe00, 0xfe0f),
            (0x2800, 0x2800),
            (0xfe0f, 0xfe0f),
            (0x200d, 0x200d)
        ],
        "{PAGE} names the selectors again, a braille blank, and a selector and the joiner \
         for an emoji"
    );
    // And no other: every character the page names under no kind,
    // but a control and the two separators, which it says in words,
    // is kept, judged as lines of as many as a line holds.
    let mut shown = String::new();
    for held in '\0'..=char::MAX {
        if held.is_control() || matches!(held, '\u{2028}' | '\u{2029}') || refused.contains(&held) {
            continue;
        }
        shown.push(held);
        if shown.len() > 236 || held == char::MAX {
            assert!(
                keeps(&shown, "dusk", 0),
                "a line of characters {PAGE} names under no kind, U+{:04X} its last, is kept",
                u32::from(held)
            );
            shown.clear();
        }
    }
}

// The page says where a variation selector, which it names among
// the unseen, is kept all the same: after a character it could
// draw, as an emoji's is. A purpose written by a person or a
// harness holds such an emoji, and a line refused over one costs
// its session the purpose a person's map shows. So the page's
// sentence is held to the node in each place it names, and its
// word of an emoji drawn by a selector, of a keycap and of one
// joined by a joiner.
#[test]
fn what_is_written_of_where_a_line_keeps_a_variation_selector_is_where_the_node_keeps_one() {
    let selected = "A variation selector of U+FE00 to U+FE0F is refused only where it follows \
                    no character it could draw: at a line's start, after an ASCII character, a \
                    space or a braille blank (U+2800), or after another selector. So an emoji \
                    drawn by U+FE0F is kept, unless it is a keycap, whose digit is ASCII, and \
                    an emoji joined by U+200D is refused with them.";
    assert_eq!(
        page().matches(selected).count(),
        1,
        "{PAGE} says once: {selected}"
    );
    let unseen = Some("mission.purpose holds an unseen character");
    for held in '\u{fe00}'..='\u{fe0f}' {
        let point = u32::from(held);
        // A line's start, each character of ASCII a line may hold, two
        // spaces, a braille blank and a selector. No noncharacter is
        // among them: a line is refused for one wherever it stands, so
        // it shows nothing of the selector after it.
        let undrawn = (' '..='~')
            .map(String::from)
            .chain(["", "\u{a0}", "\u{3000}", "\u{2800}", "\u{2764}\u{fe0f}"].map(String::from));
        for before in undrawn {
            assert_eq!(
                fault(&format!("{before}{held} by dusk"), "dusk"),
                unseen,
                "U+{point:04X} after {before:?}, where {PAGE} says it draws nothing, is refused"
            );
        }
        for before in ["\u{2764}", "caf\u{e9}", "\u{1f6f6}", "潮"] {
            assert!(
                keeps(&format!("Mend the sail {before}{held} by dusk"), "dusk", 0),
                "U+{point:04X} after {before:?}, which it could draw, is kept"
            );
        }
    }
    assert!(
        !keeps("Fly the kite, \u{1f469}\u{200d}\u{1f680}", "dusk", 0),
        "an emoji joined of two by U+200D is refused"
    );
    assert!(
        !keeps("Stow oar 1\u{fe0f}\u{20e3} first", "dusk", 0),
        "and so is a keycap, its selector after a digit of ASCII"
    );
    assert!(
        keeps("Mend the sail \u{2764}\u{fe0f} and \u{1f6f6}", "dusk", 0),
        "while an emoji drawn by itself, or by its selector, is kept"
    );
}

// A reader of `uses` is written to the page, and the node says the
// bytes a session's log holds by a key the page names by hand: a key
// said and unwritten is one no reader looks for. So a list's word of
// it is read as the crate reads it and said as it says it, and the
// page is held to name the key that comes back in a paragraph that
// says `uses`. It is of no mission, and stands here as the case
// below.
#[test]
fn what_is_written_of_a_sessions_log_names_the_key_the_node_says() {
    let said = serde_json::json!({
        "at": "2026-12-16T21:00:00Z", "since": "2026-12-07T19:00:00Z",
        "log_bytes": 70_001,
    });
    let read: mycelium::hold::uses::Uses =
        serde_json::from_value(said.clone()).expect("what a list says a hold uses reads");
    let says = serde_json::to_value(&read).expect("and is said");
    assert_eq!(
        says["log_bytes"], said["log_bytes"],
        "its log's bytes: {says}"
    );

    let written = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .unwrap_or_else(|error| panic!("{PAGE} can't be read: {error}"));
    assert!(
        (written.split("\n\n"))
            .any(|paragraph| paragraph.contains("`log_bytes`") && paragraph.contains("`uses`")),
        "{PAGE} names `log_bytes` in a paragraph that says `uses`"
    );
}

// A reader of `uses` is written to the page, and the node says
// what a session's work trees hold by a key the page names by hand:
// a key said and unwritten is one no reader looks for. So a list's
// word of it is read as the crate reads it and said as it says it,
// and the page is held to name the key and each word of it in a
// paragraph that says `uses`. It is of no mission, and stands here
// as the case below.
#[test]
fn what_is_written_of_a_sessions_work_trees_names_the_key_the_node_says() {
    let said = serde_json::json!({
        "at": "2026-12-16T21:00:00Z", "since": "2026-12-07T19:00:00Z",
        "trees": {"at": "2026-12-16T03:00:00Z", "bytes": 70_001, "whole": false},
    });
    let read: mycelium::hold::uses::Uses =
        serde_json::from_value(said.clone()).expect("what a list says a hold uses reads");
    let says = serde_json::to_value(&read).expect("and is said");
    assert_eq!(says["trees"], said["trees"], "its trees: {says}");

    let written = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .unwrap_or_else(|error| panic!("{PAGE} can't be read: {error}"));
    let names = |paragraph: &str| {
        let words = ["`uses`", "`trees`", "\"at\"", "\"bytes\"", "\"whole\""];
        words.iter().all(|word| paragraph.contains(word))
    };
    assert!(
        written.split("\n\n").any(names),
        "{PAGE} names `trees` and each word of it in a paragraph that says `uses`"
    );
}

/// The socket's page of a worker socket, which says the most a seed
/// holds beside what that socket takes of a sprout's words.
const WORKERS: &str = "protocol/the-socket/the-worker-socket.md";

/// The most UTF-16 units of words a sprout's seed holds, as the crate
/// sends one: each bit from the top that a seed sent may have, kept.
fn seed_most() -> usize {
    (0..=20).rev().fold(0, |most, bit| {
        let more = most | (1_usize << bit);
        let seed = mycelium::sprout::Seed::Words("a".repeat(more));
        let sent = mycelium::sprout::seeded(&seed, None, None, "sprout-1").data;
        if sent.is_some() { more } else { most }
    })
}

// The node's log makes its sentence of a seed left out from the most
// a seed holds, and the socket's pages say that number by hand: one
// moved alone has a page say a seed holds what it doesn't, every
// other test passing. So the crate is asked the longest words it
// sends a seed for, and each page is held to write that number, and
// no other, before every «UTF-16 units» it says. It is of no mission,
// and stands here since it is of this page and `written.rs` is full.
#[test]
fn what_is_written_of_the_most_a_sprouts_seed_holds_is_what_the_node_sends() {
    let most = seed_most().to_string();
    for (written, times) in [(PAGE, 2), (WORKERS, 1)] {
        let read = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(written))
            .unwrap_or_else(|error| panic!("{written} can't be read: {error}"));
        let words: Vec<&str> = read.split_whitespace().collect();
        let said: Vec<&str> = words
            .windows(3)
            .filter(|run| run[1] == "UTF-16" && run[2].starts_with("units"))
            .map(|run| run[0])
            .collect();

        assert_eq!(
            said,
            vec![most.as_str(); times],
            "{written} says {most} UTF-16 units {times} times, and no other number of them"
        );
    }
}
