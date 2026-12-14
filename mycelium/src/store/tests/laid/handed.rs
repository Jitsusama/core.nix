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
//!
//! What is handed is held to no day, as it was: the judge writes a
//! since handed an hour past the day, with nothing laid, as handed,
//! with a seen handed and with none, and a seen handed an hour past
//! the day as handed beside a since that stands with no seen.
//!
//! And at a start's sweep, a since three days ahead beside a seen
//! an hour later, with the machine's last link kept at that since:
//! the since keeps its date and the seen is written as the link,
//! as it was.
//!
//! The since a sweep marks from, `swept_since`, asked of the fake
//! at a clock of 1,000,000,000: the clock where no last link is
//! kept, or one is kept from the clock to a millisecond under a
//! keep ahead of it, as a letting in or as the link's own mark;
//! that link where it is kept earlier, or a keep or more ahead; the
//! clock where the link's own mark is kept a day back and its
//! letting in a millisecond ahead; the keep is 60,000 milliseconds.

use super::ahead::{AT, DAY, HOUR, MOST, SEEN, SINCE, judged, judged_at, laid_with, marks_of};
use super::*;
use crate::store::dropped::swept_since;
use crate::store::{memory, out_of_reach, out_of_reach_of_unclaimed};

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

// What a marker hands is its own word and is held to no day: only
// what is laid is read against the clock.
#[test]
fn what_is_handed_past_the_day_is_written_as_handed() {
    let later = MOST + HOUR;
    assert_eq!(
        judged_at(&json!({}), later, Some(SEEN), AT),
        (
            true,
            json!({"unreachableSince": later, "unreachableSeen": later})
        ),
        "a since handed, nothing laid, a seen handed"
    );
    assert_eq!(
        judged_at(&json!({}), later, None, AT),
        (true, json!({"unreachableSince": later})),
        "a since handed, nothing laid, no seen handed"
    );
    assert_eq!(
        judged_at(&json!({"unreachableSince": 5}), SINCE, Some(later), AT),
        (
            true,
            json!({"unreachableSince": 5, "unreachableSeen": later})
        ),
        "a seen handed beside a since that stands with no seen"
    );
}

// A start's sweep lays a mark's seen later than its since, the
// machine's last link. Swept again under a clock three days back,
// with that link kept, the since keeps its date and the seen is
// written as the link, as it was.
#[test]
fn a_true_marks_seen_is_written_as_its_machines_last_link_where_both_read_past_the_day() {
    let linked = now() + 3 * DAY;
    let (_dir, store, _file) = laid_with(&json!({
        "unreachableSince": linked,
        "unreachableSeen": linked + HOUR,
    }));
    (store.mark_linked("skiff", linked)).expect("its last link kept");

    out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");

    assert_eq!(marks_of(&store), (Some(linked), Some(linked)));
}

#[test]
fn a_sweep_marks_from_its_clock_where_the_last_link_reads_under_a_keep_ahead_of_it() {
    let keep = 60_000;
    for (linked, since) in [
        (None, AT),
        (Some(AT - HOUR), AT - HOUR),
        (Some(AT - 1), AT - 1),
        (Some(AT), AT),
        (Some(AT + 1), AT),
        (Some(AT + keep - 1), AT),
        (Some(AT + keep), AT + keep),
        (Some(AT + DAY), AT + DAY),
    ] {
        for let_in in [true, false] {
            let store = memory::Memory::default();
            match linked {
                Some(at) if let_in => store.mark_admitted("skiff", at).expect("let in"),
                Some(at) => store.mark_linked("skiff", at).expect("its link marked"),
                None => {}
            }
            assert_eq!(
                swept_since(&store, "skiff", AT),
                since,
                "at a clock of {AT}, with the last link kept at {linked:?}, as a letting \
                 in: {let_in}"
            );
        }
    }
    // Both marks, as a node killed with a link up leaves them: the
    // link's own a day back and its letting in inside the lead. The
    // later is the last link, held to the clock.
    let store = memory::Memory::default();
    (store.mark_linked("skiff", AT - DAY)).expect("its link marked a day back");
    (store.mark_admitted("skiff", AT + 1)).expect("and let in a millisecond ahead");
    assert_eq!(
        swept_since(&store, "skiff", AT),
        AT,
        "at a clock of {AT}, with a link marked a day back and let in a millisecond ahead"
    );
}
