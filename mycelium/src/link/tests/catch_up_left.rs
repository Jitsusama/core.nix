//! What the wait under a catch-up's cases refuses, a line a
//! catch-up leaves where two sessions answer to one address, and
//! the record a link leaves that ends before a catch-up of its own.
//!
//! Our council on the cases of what a catch-up leaves (000020, 11
//! December 2026) found that no case held either refusal of the
//! wait they share, `heard_until_noted`, and that none held, since
//! one was made to tell an id alone, that a line under an address
//! is left where one of the two that answer to it ended and the
//! other stands. These cases lay their lines by the helpers of the
//! catch-up's cases in the end's own file, and stand here since
//! that file may not grow.

use super::*;

// Our council 000020 (F6), 11 December 2026: no case held what
// the wait under these cases refuses, so with its count's
// assert gone each passed. Of the five lines three go and two
// are left: a wait for four of them runs out, and its red says
// how many went beside how many were waited for. A line counted
// as often as it went is held by neither case here, since none
// of these lines goes twice (council 000022).
#[tokio::test(start_paused = true)]
#[should_panic(expected = "3 of the 5 watched went, 4 waited for, with each of the 2 left")]
async fn a_catch_ups_wait_for_more_lines_than_go_says_how_many_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join(SIBLING.machine);
    let _never = caught_up(&kept, SIBLING, (4, &[1, 3])).await;
}

// And the other refusal: a line that goes is noted as no end's
// by another way, so a wait told it was left runs out and its
// red names it, with as many gone as were waited for.
#[tokio::test(start_paused = true)]
#[should_panic(expected = "as wren's by another way; 3 of the 5 watched went, 3 waited for")]
async fn a_catch_ups_wait_for_a_line_it_left_that_went_names_it_never_noted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join(SIBLING.machine);
    let _never = caught_up(&kept, SIBLING, (3, &[0])).await;
}

// U30BT9's row (80d6df0d) and our council 000020 (F2, F10, F14,
// F24), 11 December 2026: the case of a session ended and long
// out of reach, in the end's own file, held this until it was
// made to tell an id alone, and then no case did. The two that
// answer to an address are both of a machine long out of reach,
// one saying it ended and one standing. The one that stands
// holds the address by its own word, however long this machine
// has seen its machine gone ([`holds_by_its_word`]), and the
// one that ended beside it takes nothing from that: the line
// under the address is left, as the one under the id is.
#[tokio::test(start_paused = true)]
async fn a_catch_up_leaves_a_line_a_session_long_gone_holds_beside_one_that_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for far in [SIBLING, HOME] {
        let (skiff, said) = skiff_holding_one_ended_beside("lane-e2", "lane-e1");
        store::out_of_reach(&skiff, "gull", now() - 20 * 60_000, None, i64::MAX);
        // What the case stands on, held before anything is said
        // and again once the link has said what it says: each
        // of gull's two by whether it says it ended, is long
        // out of reach, and holds the address against a
        // worker's word here and by its own word.
        let gulls = || -> Vec<(String, [bool; 4])> {
            (skiff.presences().into_iter())
                .filter(|one| one.elsewhere.as_deref() == Some("gull"))
                .map(|one| {
                    let read = [
                        says_ended(&one.body),
                        long_gone(&one, now()),
                        holds_name(&one, "EBB3D1", now()),
                        holds_by_its_word(&one, "EBB3D1"),
                    ];
                    (one.session, read)
                })
                .collect()
        };
        let paired = [
            ("lane-e1".to_owned(), [true, true, false, false]),
            ("lane-e2".to_owned(), [false, true, false, true]),
        ];
        assert_eq!(
            gulls(),
            paired,
            "{}: gull's two aren't read here as one that ended and one that stands, \
             both long out of reach, the address held by the word of the one that \
             stands alone",
            far.machine
        );
        let kept = dir.path().join(far.machine);
        let (_end, mut lines, _writing) = skiff_linking(&skiff, (&kept, true), far).await;
        let until = (1, far.machine, &[1, 2][..]);
        let went = went_until_left(&skiff, &mut lines, &said, until).await;
        assert_eq!(
            went,
            [0],
            "{}: its own goes, once, and neither the line under the address gull's \
             standing session holds nor the one under the id of the one that ended",
            far.machine
        );
        assert_eq!(
            gulls(),
            paired,
            "{}: gull's two are read so no more once the link has said what it says",
            far.machine
        );
    }
}

// A link's record names each word the last link held back or let
// go within the week, thousands on a busy machine, and a link that
// opens on it holds each to be judged. One that ends in order
// before its first catch-up, as one taken over or dropped as it
// opens does, has judged none and moved none: it leaves the record
// as it stood, each word named, and says none let go.
#[tokio::test]
async fn a_link_that_ends_before_its_first_catch_up_leaves_the_record_it_opened_on_whole() {
    let skiff = Memory::default();
    let handed: BTreeSet<String> = (0..10_000)
        .map(|n| recent(2 * 3_600_000, "TIDE01", n))
        .collect();
    skiff
        .keep_held_back("tern", &handed, 0)
        .expect("a memory store keeps");
    let (skiff_end, far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    let mut lines = BufReader::new(far_reading).lines();
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Hello(_))).await;
    drop((lines, far_writing));

    let ended = tokio::time::timeout(PATIENCE, skiff_end).await;
    assert!(
        matches!(ended, Ok(Ok(_))),
        "the link ends as tern leaves it: {ended:?}"
    );
    assert_eq!(
        skiff.held_back("tern", 0),
        handed,
        "the record names each word it named as the link opened"
    );
    assert_eq!(
        crate::lines::said_holding("let go"),
        Vec::<String>::new(),
        "and the end says none let go"
    );
}
