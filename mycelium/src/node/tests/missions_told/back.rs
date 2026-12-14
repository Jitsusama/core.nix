//! A session that comes back: what it takes up of what the log was
//! told of it, and what it takes no place for.
//!
//! The ten minutes a session's line anew waits are counted from the
//! last line said of it, whichever way that told; and a session back
//! with its mission kept is looked at by nothing here, so it takes
//! none of the 1,024 places of those told of.

use super::*;

// The ten minutes are counted from the last line said of a session,
// not the first: one told a second way nine minutes after its first
// and back a minute later is inside ten minutes of its last line,
// and says nothing of the first way either.
#[tokio::test(start_paused = true)]
async fn a_sessions_ten_minutes_are_counted_from_the_last_line_said_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    stands(&store, "s-reef", &two_keys());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    assert_eq!(told_since(before), [line_of("s-reef", ENDS)], "told once");
    let minute = TEN_MINUTES / 10;
    tokio::time::advance(minute * 9).await;
    stands(&store, "s-reef", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", BY)],
        "nine minutes on it fails another way, which is said"
    );
    leaves(&store, "s-reef");
    assert_eq!(judged(&skiff), [""; 0], "a presence that goes says nothing");
    tokio::time::advance(minute).await;
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "back failing the first way ten minutes from that way's line and one from its last, \
         it says nothing"
    );
    leaves(&store, "s-reef");
    assert_eq!(judged(&skiff), [""; 0], "gone again");
    tokio::time::advance(minute * 9).await;
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "back ten minutes from its last line, it is told of anew"
    );
}

// A session that left and is back inside its ten minutes with its
// mission kept fails in no way, so it takes no place: 1,024 such
// back leave the table empty, and the next that fails is told of.
// For 1,024 to have left inside ten minutes, 512 fail and leave
// first and 1,024 a minute on, and those are back nine minutes
// later, ten from the first lines.
//
// The node hands its table only a session listed with no mission,
// so this case holds with that table taking a session up before or
// after it reads the mission: it would fail only were a session
// with its mission kept handed to the table too, which no case
// here can lay without that fault in the node.
#[tokio::test(start_paused = true)]
async fn sessions_back_with_their_missions_kept_take_no_place_among_those_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    for n in 0..512 {
        stands(&store, &format!("wave{n:04}"), &two_keys());
    }
    assert_eq!(judged(&skiff).len(), 512, "512 that fail are told of");
    for n in 0..512 {
        leaves(&store, &format!("wave{n:04}"));
    }
    assert_eq!(judged(&skiff), [""; 0], "each goes and says nothing");
    tokio::time::advance(TEN_MINUTES / 10).await;
    for n in 0..1024 {
        stands(&store, &flood(n), &two_keys());
    }
    assert_eq!(
        judged(&skiff),
        [held_back(1024)],
        "1,024 more fail a minute on, each held back"
    );
    for n in 0..1024 {
        leaves(&store, &flood(n));
    }
    assert_eq!(judged(&skiff), [""; 0], "and each goes, saying nothing");
    tokio::time::advance(TEN_MINUTES / 10 * 9).await;
    for n in 0..1024 {
        stands(&store, &flood(n), &whole());
    }
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "1,024 sessions back nine minutes on with their missions kept say nothing"
    );
    assert_eq!(
        (
            listed_with(&skiff, &flood(0)),
            listed_with(&skiff, &flood(1023))
        ),
        (Some(whole()), Some(whole())),
        "each listed with its mission"
    );
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "and they took no place: the next that fails is told of, the table not full"
    );
}
