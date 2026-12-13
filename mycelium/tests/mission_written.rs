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
    let mission = serde_json::json!({
        "purpose": "a".repeat(line),
        "end": {"when": "b".repeat(line)},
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
