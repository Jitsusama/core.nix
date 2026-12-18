use terminal_kit::Pen;
use terminal_kit::layout::Room;

use super::*;

#[test]
fn a_locks_history_is_a_table_newest_first_by_its_own_clock() {
    let entries = [
        Entry {
            at: Some("2026-01-02T03:04:05".to_owned()),
            what: "lock allowed".to_owned(),
            how: Some("bluetooth"),
            who: Some("owner".to_owned()),
        },
        Entry {
            at: None,
            what: "unlocked".to_owned(),
            how: Some("by hand"),
            who: None,
        },
    ];
    let page = said("Front Door", &entries, &Pen::plain(), Room::Unbounded);
    let lines: Vec<&str> = page.lines().collect();
    assert!(
        lines[0].contains("by its own clock, newest first"),
        "it says whose clock: {page}"
    );
    let allowed = lines
        .iter()
        .position(|line| line.contains("2026-01-02 03:04:05"));
    let by_hand = lines.iter().position(|line| line.contains("no time"));
    assert!(
        allowed < by_hand && by_hand.is_some(),
        "newest first, each with its time: {page}"
    );
    for word in ["lock allowed", "bluetooth", "owner", "unlocked", "by hand"] {
        assert!(page.contains(word), "it says {word}: {page}");
    }
}

#[test]
fn an_empty_history_says_so() {
    let page = said("Front Door", &[], &Pen::plain(), Room::Unbounded);
    assert!(page.contains("Front Door's history is empty."), "{page}");
}
