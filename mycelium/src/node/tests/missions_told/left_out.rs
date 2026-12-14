//! A presence file that never reads: what the log was told of a
//! session is let go all the same, ten minutes after its presence
//! went.
//!
//! A file still there that reads as no presence, as one cut short
//! that its writer left, has every whole reading leave a file out
//! for as long as it stays, and such a reading can't say whose file
//! that was. A session it lacks is held as told of, since its file
//! may be the one, but for ten minutes and no longer, which no file
//! caught as it is written again takes: so a table that filled has
//! places again, and a session that left is told of anew when it
//! comes back. Each case lays one such file, `s-wreck`, before its
//! node starts and leaves it there.

use super::*;

/// A second short of the ten minutes, written by hand as they are.
const NEARLY: Duration = Duration::from_secs(599);

/// Lays in `store` the presence file of `s-wreck`, which no reading
/// reads: each whole reading leaves it out.
fn wrecked(store: &Memory) {
    stands(store, "s-wreck", &whole());
    store.give_up_presences(&["s-wreck"]);
}

// Two sessions are told of and leave. Each is held as told of while
// readings that leave a file out have lacked it for less than ten
// minutes, and is let go once they have for ten: the one back a
// second short says nothing, and the one back at ten minutes is told
// of anew, as a session that left and came back is.
#[tokio::test(start_paused = true)]
async fn a_session_that_left_is_let_go_ten_minutes_on_though_a_file_never_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    wrecked(&store);
    stands(&store, "s-reef", &two_keys());
    stands(&store, "s-kelp", &by_a_person());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    let once = [line_of("s-kelp", BY), line_of("s-reef", ENDS)];
    assert_eq!(told_since(before), once, "each is told of once");
    leaves(&store, "s-reef");
    leaves(&store, "s-kelp");
    assert_eq!(judged(&skiff), [""; 0], "a presence that goes says nothing");
    tokio::time::advance(NEARLY).await;
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "back a second short of ten minutes, the first was held as told of"
    );
    leaves(&store, "s-reef");
    assert_eq!(judged(&skiff), [""; 0], "and goes again");
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(judged(&skiff), [""; 0], "ten minutes on nothing is said");
    stands(&store, "s-kelp", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-kelp", BY)],
        "lacked for ten minutes, the second was let go: back, it is told of anew"
    );
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "the first, lacked for a second since it was last read, is held as told of still"
    );
    assert_eq!(
        told_since(before).len(),
        3,
        "three lines in all, and none of the file that never reads"
    );
}

// A table that filled lets go again. Of 1,024 sessions told of,
// three leave while four more go unsaid: ten minutes on their three
// places are given back, so three of the four are told of, and the
// fourth finds the table full, which the log says once more.
#[tokio::test(start_paused = true)]
async fn a_full_table_lets_go_again_ten_minutes_after_presences_went_though_a_file_never_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    wrecked(&store);
    let (skiff, told) = flooded(dir.path(), &store).await;
    assert_eq!(told.len(), 1024, "1,024 sessions are told of");
    let unsaid = ["s-jetty", "s-kelp", "s-reef", "s-tide"];
    for id in unsaid {
        stands(&store, id, &two_keys());
    }
    assert_eq!(judged(&skiff), [FULL], "four more go unsaid, said once");
    for gone in 0..3 {
        leaves(&store, &flood(gone));
    }
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "three presences go: the reading left a file out, so none is let go yet"
    );
    tokio::time::advance(NEARLY).await;
    assert_eq!(judged(&skiff), [""; 0], "nor a second short of ten minutes");
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        judged(&skiff),
        [
            line_of("s-jetty", ENDS),
            line_of("s-kelp", ENDS),
            line_of("s-reef", ENDS),
            FULL.to_owned()
        ],
        "ten minutes on three places are given back and three are told of; the fourth \
         finds the table full, which is said ten minutes from when it last was"
    );
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "and nothing more while it stays so"
    );
}
