//! The pace of the lines that tell why a mission is not kept: 512 in
//! any ten minutes, whatever sessions they are of.
//!
//! The ten minutes a session's line anew waits are its id's, and an
//! id is its writer's to pick, as is how many it writes under. So
//! the lines themselves are counted: one past 512 in ten minutes is
//! held back, its session keeping its place, and the log is told how
//! many were, once in ten minutes, each counted in one such line. A
//! line held back is said once it may be where its session's
//! presence stands and fails that way still, the one held back
//! longest first, whatever ids sort before its session's; of a
//! session that left first the count is all the log holds.

use super::*;
use std::ops::Range;

/// Stands in `store` each of the floods `of`, its mission's end
/// holding two keys.
fn fail(store: &Memory, of: Range<usize>) {
    for n in of {
        stands(store, &flood(n), &two_keys());
    }
}

/// Has each of the floods `of` end and its presence be let go.
fn leave(store: &Memory, of: Range<usize>) {
    for n in of {
        leaves(store, &flood(n));
    }
}

/// The line the log is told of each of the floods `of`, in their
/// order.
fn whys(of: Range<usize>) -> Vec<String> {
    of.map(|n| line_of(&flood(n), ENDS)).collect()
}

// Two floods of 1,024 sessions take turns standing, two minutes
// apart, each the 1,024 the node forgot to hold the other: five
// turns buy the 512 lines of the first and one count, and ten
// minutes on 512 more and the count of what was held back since.
#[tokio::test(start_paused = true)]
async fn sessions_under_many_ids_that_take_turns_buy_512_lines_in_ten_minutes_and_a_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    let before = crate::lines::said_holding(UNKEPT).len();
    let lines = |from: usize| -> Vec<String> {
        (from..from + 512)
            .map(|n| line_of(&flood(n), ENDS))
            .collect()
    };
    for turn in 0..5 {
        let (stand, leave) = if turn % 2 == 0 { (0, 1024) } else { (1024, 0) };
        for n in 0..1024 {
            if turn > 0 {
                leaves(&store, &flood(leave + n));
            }
            stands(&store, &flood(stand + n), &two_keys());
        }
        let told = judged(&skiff);
        if turn == 0 {
            let mut first = lines(0);
            first.push(held_back(512));
            assert_eq!(
                told, first,
                "of 1,024 that fail at once 512 are told of and 512 held back, said last"
            );
        } else {
            assert_eq!(
                told, [""; 0],
                "turn {turn}: 1,024 under other ids buy no line inside the ten minutes"
            );
        }
        tokio::time::advance(TEN_MINUTES / 5).await;
    }
    assert_eq!(
        told_since(before).len(),
        513,
        "513 lines in ten minutes of 5,120 presences that failed"
    );
    let mut next = lines(0);
    next.push(held_back(4096));
    assert_eq!(
        judged(&skiff),
        next,
        "ten minutes on 512 of those that stand are told of, and the log is told once more \
         how many were held back: 1,024 a turn for four turns"
    );
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "and nothing more inside ten minutes"
    );
}

// What a session that fails while lines are held back leaves in the
// log: a count at the least. Each line held back is counted once,
// in the line that says so at once or in the next, ten minutes from
// the last; one whose session stands is said once the log may be
// told a line; and of one whose session left first, the count is
// all.
#[tokio::test(start_paused = true)]
async fn a_line_held_back_is_counted_once_and_said_once_it_may_be_where_its_session_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    for n in 0..512 {
        stands(&store, &flood(n), &two_keys());
    }
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    assert_eq!(
        told_since(before).len(),
        512,
        "512 sessions are told of, as many as ten minutes hold, and none is held back"
    );
    let minute = TEN_MINUTES / 10;
    tokio::time::advance(minute).await;
    stands(&store, "s-reef", &two_keys());
    stands(&store, "s-kelp", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [held_back(2)],
        "two more fail a minute on: neither is told of, and the log is told at once that \
         two lines are held back"
    );
    leaves(&store, "s-kelp");
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "one leaves and the other is written again: nothing, and nothing counted twice"
    );
    tokio::time::advance(minute).await;
    stands(&store, "s-tide", &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "a third fails: held back, unsaid");
    leaves(&store, "s-tide");
    assert_eq!(judged(&skiff), [""; 0], "and leaves");
    tokio::time::advance(minute * 8).await;
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "ten minutes from the first lines the one that stands still is told of, and \
         neither that left"
    );
    tokio::time::advance(minute).await;
    assert_eq!(
        judged(&skiff),
        [held_back(1)],
        "ten minutes from the last count the third is counted, which is all the log holds \
         of it"
    );
    assert_eq!(judged(&skiff), [""; 0], "and nothing more");
}

// The pace gives its lines to the whys held back longest, whatever
// ids they are under. A writer fails 513 sessions under fresh ids
// that sort first every five minutes, each lot leaving as the next
// stands: one more than ten minutes' lines at every reading. Two
// sessions under ids that sort last fail beside them, one as the
// first lot does and one five minutes on. Ten minutes on the first
// line said is the first's and the second the other's, the one held
// back longer before the one whose id sorts first, and the writer's
// fresh ids have the lines that are left.
#[tokio::test(start_paused = true)]
async fn a_why_held_back_longest_is_said_first_whatever_ids_sort_before_its_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    fail(&store, 0..513);
    stands(&store, "s-reef", &two_keys());
    let mut told = whys(0..512);
    told.push(held_back(2));
    assert_eq!(
        judged(&skiff),
        told,
        "of 513 that sort first and one that sorts last, the first 512 are told of"
    );
    tokio::time::advance(TEN_MINUTES / 2).await;
    leave(&store, 0..513);
    fail(&store, 513..1026);
    stands(&store, "s-kelp", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "five minutes on 513 under fresh ids and one session more buy no line"
    );
    tokio::time::advance(TEN_MINUTES / 2).await;
    leave(&store, 513..1026);
    fail(&store, 1026..1539);
    let mut told = vec![line_of("s-reef", ENDS), line_of("s-kelp", BY)];
    told.extend(whys(1026..1536));
    told.push(held_back(517));
    assert_eq!(
        judged(&skiff),
        told,
        "ten minutes on the line held back longest is said first and the one held back five \
         minutes next, and 510 of the 513 fresh ids that sort before both have the rest"
    );
}
