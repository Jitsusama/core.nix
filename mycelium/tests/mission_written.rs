//! What the socket's page says of a mission's bounds, read against
//! what a node keeps.
//!
//! The page says a mission's bounds as numbers laid by hand beside the
//! judging a node holds a presence to: either moved alone, every other
//! test passing, has a harness written to the page say a mission its
//! node keeps none of. So the node is asked what it keeps, each side
//! of each bound, and the page is held to say those numbers. It calls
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

// The page names the characters a mission's line may not hold by
// their numbers, laid by hand beside the judging, for whoever writes
// a harness: one the page names that a node kept would be a line its
// reader draws turned or with words unseen, and the page's word that
// an emoji joined by a joiner is refused is the one a writer most
// needs true.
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
    let runs = named(said);
    assert_eq!(
        runs,
        [
            (0x061c, 0x061c),
            (0x200e, 0x200e),
            (0x200f, 0x200f),
            (0x202a, 0x202e),
            (0x2066, 0x2069),
            (0xe0000, 0xe007f),
            (0x00ad, 0x00ad),
            (0x180e, 0x180e),
            (0x200b, 0x200d),
            (0x2060, 0x2064),
            (0xfeff, 0xfeff),
            (0x200d, 0x200d),
        ],
        "{PAGE} names each character and each run of them, the joiner again for an emoji"
    );
    for point in runs.iter().flat_map(|(first, last)| *first..=*last) {
        let held = char::from_u32(point).expect("a character");
        assert!(
            !keeps(&format!("Carry{held}the oars"), "the oars are stowed", 0),
            "U+{point:04X}, which {PAGE} names, is refused in a purpose"
        );
        assert!(
            !keeps("Carry the oars", &format!("the oars{held}are stowed"), 0),
            "and in the `when` of an end"
        );
    }
    assert!(
        !keeps("Fly the kite, \u{1f469}\u{200d}\u{1f680}", "dusk", 0),
        "an emoji joined of two by U+200D is refused"
    );
    assert!(
        keeps("Mend the sail \u{2764}\u{fe0f} and \u{1f6f6}", "dusk", 0),
        "while an emoji drawn by itself, or by its selector, is kept"
    );
}
