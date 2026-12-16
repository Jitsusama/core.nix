//! What a start counts as an entry that reads as no bidding: one
//! that doesn't read, and never one that read and that another by
//! its change and person, bid later, stands in place of.

use super::*;

// Two biddings by one change and person both read, and the later
// stands. The start counted the other with those that read as no
// bidding, so the log said an entry was unreadable that wasn't.
#[test]
fn an_entry_one_bid_later_stands_in_place_of_is_not_counted_as_one_that_doesnt_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let earlier = bid(TIDE, Mode::Post, now - SignedDuration::from_secs(1));
    let later = bid(TIDE, Mode::Show, now);
    let kept = holding(dir.path(), &[earlier, later]);
    assert_eq!(
        of(&kept, TIDE, now).map(|bid| bid.mode),
        Some(Mode::Show),
        "the later bid isn't the one held"
    );
    let logged = crate::lines::said_holding("read as no bidding");
    assert!(
        logged.is_empty(),
        "two that read were said as unread: {logged:?}"
    );
}

#[test]
fn the_log_counts_the_entry_that_doesnt_read_and_not_the_one_another_stands_in_place_of() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let earlier = bid(TIDE, Mode::Post, now - SignedDuration::from_secs(1));
    let later = bid(TIDE, Mode::Show, now);
    let said = json!([earlier, 7, later]);
    fs::write(dir.path().join("biddings.json"), said.to_string()).expect("a file");
    let kept = biddings(dir.path());
    assert_eq!(
        of(&kept, TIDE, now).map(|bid| bid.mode),
        Some(Mode::Show),
        "the later bid isn't the one held"
    );
    let logged = crate::lines::said_holding("read as no bidding");
    assert_eq!(logged.len(), 1, "the log doesn't say so once: {logged:?}");
    let line = logged.first().map_or("", String::as_str);
    assert!(
        line.contains("holds 1 entries"),
        "the log counts other than the one that doesn't read: {logged:?}"
    );
}
