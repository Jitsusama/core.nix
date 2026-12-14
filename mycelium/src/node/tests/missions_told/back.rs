//! A session that comes back: what it takes up of what the log was
//! told of it.
//!
//! The ten minutes a session's line anew waits are counted from the
//! last line said of it, whichever way that told. One back with its
//! mission kept has no case here: a node hands what keeps the lines
//! only a session listed with no mission, so none could fail on it.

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
