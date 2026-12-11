//! What a marking makes of a mark that reads ahead of the clock
//! where its marker hands no seen: the cases `ahead.rs` has no
//! room for, by its helpers.
//!
//! The judge itself, `marks_out_of_reach`, at a clock of
//! 1,000,000,000, handed a since an hour before it and no seen: a
//! seen a millisecond past the day, and one at the greatest
//! number, beside a since that stands and what earlier runs saw,
//! is left as laid, the whole unchanged.
//!
//! And each store, holding a since two hours old beside a seen two
//! days ahead, asked by `out_of_reach` with a since an hour before
//! the clock and no seen, as a link running apart from its node
//! asks: the folders leave the file byte for byte, and the fake
//! leaves both marks as they were.

use super::ahead::{DAY, HOUR, MOST, judged, laid_with, marks_of};
use super::*;
use crate::store::{memory, out_of_reach};

// A link running apart from its node hands no seen, and the seen it
// meets beside a since that stands is the node's to judge at its
// next sweep: it is left as laid, as it was before the day's hold.
#[test]
fn a_seen_past_the_day_is_left_as_laid_where_no_seen_is_handed() {
    for seen in [MOST + 1, i64::MAX] {
        let laid = json!({"unreachableSince": 5, "unreachableSeen": seen,
                          "unreachableSeenFor": 77});
        assert_eq!(
            judged(&laid, None),
            (false, laid.clone()),
            "a seen of {seen}"
        );
    }
}

#[test]
fn each_store_leaves_a_seen_two_days_ahead_as_laid_with_no_seen_handed() {
    let (since, ahead) = (now() - 2 * HOUR, now() + 2 * DAY);
    let (_dir, folders, file) =
        laid_with(&json!({"unreachableSince": since, "unreachableSeen": ahead}));
    let laid = fs::read(&file).expect("as laid");
    let left = now();
    out_of_reach(&folders, "skiff", left - HOUR, None, left);
    assert_eq!(
        marks_of(&folders),
        (Some(since), Some(ahead)),
        "the folders"
    );
    assert_eq!(fs::read(&file).expect("still there"), laid, "byte for byte");

    let fake = memory::Memory::default();
    let said = json!({"session": "stray", "addresses": ["LONE01"], "groups": [],
                      "state": "listening"});
    fake.put_presence("stray", "skiff", &said).expect("kept");
    (fake.mark_unreachable("stray", "skiff", since, Some(ahead), i64::MAX))
        .expect("marked by hand, with a seen two days ahead");
    let left = now();
    out_of_reach(&fake, "skiff", left - HOUR, None, left);
    assert_eq!(marks_of(&fake), (Some(since), Some(ahead)), "the fake");
}
