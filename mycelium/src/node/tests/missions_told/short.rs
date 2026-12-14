//! A reading that came up short: what the log was told of a session
//! it lacks is held, however long ago that was said.
//!
//! Such a reading says nothing of a presence it leaves out, whose
//! session may stand as it did, so it lets no session go: not one
//! whose last line is ten minutes old, which would be told of anew
//! had it gone, not one that whole readings which left a file out
//! have lacked for ten minutes, and none of a full table, which goes
//! on saying no other session's while readings come up short.

use super::*;

// Two sessions are told of, and ten minutes on each is one a node
// would tell of anew had its presence gone. A reading comes up short
// of the first, then and ten minutes later, and it is held as told
// of. A whole reading leaves the second's file out, and ten minutes
// on the next that lacks it comes up short as well: it is held too,
// since only a whole reading lets a session go.
#[tokio::test(start_paused = true)]
async fn a_reading_that_came_up_short_lets_go_no_session_however_long_ago_it_was_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    stands(&store, "s-kelp", &by_a_person());
    stands(&store, "s-reef", &two_keys());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    // A judgement of a reading that refuses each of `short`, which is
    // whole where that is none: it tells the log nothing.
    let lacking = |short: &[&str], said: &str| {
        store.refuse_presences(short);
        assert_eq!(judged(&skiff), [""; 0], "{said}");
    };
    tokio::time::advance(TEN_MINUTES).await;
    lacking(&["s-reef"], "ten minutes from its line a reading lacks it");
    tokio::time::advance(TEN_MINUTES).await;
    lacking(&["s-reef"], "and so does one ten minutes later");
    lacking(&[], "read again, it is told of no more: none let it go");
    store.give_up_presences(&["s-kelp"]);
    lacking(&[], "a whole reading leaves the other's file out");
    tokio::time::advance(TEN_MINUTES).await;
    lacking(&["s-reef"], "the next to lack it, ten minutes on, is short");
    store.give_up_presences(&[]);
    lacking(&[], "each read again, neither is told of anew");
    assert_eq!(
        told_since(before),
        [line_of("s-kelp", BY), line_of("s-reef", ENDS)],
        "so the log holds the two lines it was told as the node started, and no other"
    );
}

// A full table has no place again while readings come up short: of
// 1,024 sessions told of, three are lacked by short readings alone,
// and the one that went unsaid goes unsaid still ten minutes on.
#[tokio::test(start_paused = true)]
async fn a_full_table_has_no_place_again_while_the_readings_that_lack_a_session_are_short() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, told) = flooded(dir.path(), &store).await;
    assert_eq!(told.len(), 1024, "1,024 sessions are told of");
    stands(&store, "s-jetty", &two_keys());
    assert_eq!(judged(&skiff), [FULL], "one more goes unsaid, said once");
    let (first, next, third) = (flood(0), flood(1), flood(2));
    store.refuse_presences(&[&first, &next, &third]);
    assert_eq!(judged(&skiff), [""; 0], "short of three, it lets none go");
    tokio::time::advance(TEN_MINUTES).await;
    assert_eq!(judged(&skiff), [""; 0], "nor does one ten minutes on");
    store.refuse_presences(&[]);
    assert_eq!(judged(&skiff), [""; 0], "read again, each holds its place");
}
