//! A link let in while the millisecond past its machine's last drop
//! is ahead of the clock by less than a keep: it is let in at that
//! millisecond, so it reads as standing while it does, and its own
//! drop is marked no earlier than it was let in, so it reads as
//! dropped once it has.
//!
//! A drop is marked by the clock of the machine that marks it, and
//! the next link is let in by the same clock. Where that clock was
//! set back between the two, the drop's mark is ahead of the link
//! let in after it, and the link read as dropped while it stood: a
//! worker machine's clock has been found stepped back by three
//! seconds, and a link drops and is let in again inside that. The
//! first cases here lay wren's last drop half a minute ahead, as a
//! clock set back half a minute leaves it: within the keep
//! ([`KEEP_EVERY`]) a link is let in past a drop by. The rest hand
//! the search, and the marking of a drop, their clock, and pin the
//! keep's edge to the millisecond: a link is let in the millisecond
//! past its last drop where that millisecond is less than a keep
//! ahead of the clock and at the clock's time otherwise, and its
//! drop is marked when it was let in where that is less than a keep
//! ahead of the drop's own time and at that time otherwise.
//!
//! And a node killed, or stopped, with a link let in ahead still
//! up: its sweep, inside the lead, marks the machine out of reach by
//! the clock, so each of its sessions is told on by a stub.

use super::*;

/// How far ahead of the clock wren's last drop is marked, in
/// milliseconds: half a keep, past any time a case here takes
/// between marking it and letting wren's link in.
const AHEAD: i64 = 30 * 1_000;

/// A store whose last drop of a link with wren is marked [`AHEAD`]
/// of the clock, and the time of that mark. One before it is marked
/// ahead of the clock too, and one behind it, so the last is told
/// from the first found.
fn dropped_ahead() -> (Memory, i64) {
    let store = Memory::default();
    let dropped = now() + AHEAD;
    for at in [dropped - 2 * AHEAD, dropped - AHEAD / 3, dropped] {
        store.mark_ended("wren", at).expect("a drop marked");
    }
    (store, dropped)
}

#[test]
fn a_link_let_in_behind_its_machines_last_drop_is_let_in_just_past_it() {
    let (store, dropped) = dropped_ahead();
    admitted(&store, "wren", false).expect("a memory store admits");
    assert_eq!(
        store.admitted_at("wren"),
        Some(dropped + 1),
        "wren's link was let in while its last drop is marked at {dropped}, ahead of \
         the clock, so it is let in a millisecond past that drop and not at the clock's time"
    );
    assert!(
        link_stands(&store, "wren"),
        "the link just let in with wren stands, though its last drop is marked ahead \
         of the clock"
    );
}

// A machine's first link keeps from when it is linked and from when
// lines are owed it, and a later link reaches back to those: laid
// ahead of the clock with the letting in, they would leave what was
// said inside the lead owed to no link after. The letting in is
// asserted first, so the two marks are read of a link that was let
// in ahead: only the letting in goes past the drop.
#[test]
fn a_machines_first_link_let_in_past_a_drop_ahead_is_linked_and_owed_lines_by_the_clock() {
    let (store, dropped) = dropped_ahead();
    let before = now();
    admitted(&store, "wren", false).expect("a memory store admits");
    let by_the_clock = before..=now();
    assert_eq!(
        store.admitted_at("wren"),
        Some(dropped + 1),
        "wren's first link was let in while its last drop is marked at {dropped}, \
         ahead of the clock, so it is let in a millisecond past that drop"
    );
    let marks = [
        ("linked", store.linked_until("wren")),
        ("owed each line", store.told_whole_until("wren")),
    ];
    for (what, from) in marks {
        assert!(
            from.is_some_and(|from| by_the_clock.contains(&from)),
            "wren's first link was let in ahead of the clock, past a drop marked ahead \
             of it, and wren is kept as {what} from {from:?}, which is not the clock's \
             time, {by_the_clock:?}: a later link reaches back no further than that"
        );
    }
}

/// Wren as a machine that stands ready, as its record is kept.
fn wren_ready() -> Machine {
    let mut wren = crate::placement::tests::machine("wren", "linux", 32, &[]);
    wren.state = Readiness::Ready;
    wren
}

#[test]
fn a_machine_let_in_past_a_drop_ahead_is_named_as_one_whose_link_stands() {
    let (store, _dropped) = dropped_ahead();
    store.put_machine(&wren_ready()).expect("a machine kept");
    admitted(&store, "wren", false).expect("a memory store admits");
    assert_eq!(
        links_standing(&store, "skiff", now()),
        ["wren"],
        "wren's link was let in while its last drop is marked ahead of the clock, and \
         has not dropped, so wren is named as a machine whose link stands"
    );
}

#[test]
fn a_link_let_in_past_a_drop_ahead_marks_its_own_drop_where_it_fails_before_its_end() {
    let (store, _dropped) = dropped_ahead();
    admitted(&store, "wren", false).expect("a memory store admits");
    drop(leaving::Owed::to(&store, "wren", Housed::InItsNode));
    assert_eq!(
        store.endings("wren", 0),
        4,
        "the link let in with wren failed before its end was made, with wren's claim \
         free, so its drop is marked beside the three marked before it"
    );
    assert!(
        !link_stands(&store, "wren"),
        "the link let in past a drop ahead of the clock has dropped, so none stands: \
         its own drop is marked no earlier than it was let in"
    );
}

#[test]
fn a_link_let_in_past_a_drop_ahead_reads_as_dropped_once_its_node_ends_it() {
    let (store, _dropped) = dropped_ahead();
    store.put_machine(&wren_ready()).expect("a machine kept");
    admitted(&store, "wren", false).expect("a memory store admits");
    assert!(
        link_stands(&store, "wren"),
        "the link just let in with wren stands, though its last drop is marked ahead \
         of the clock, before its node ends it"
    );
    store::ended_unmarked(&store, "wren", now());
    assert!(
        !link_stands(&store, "wren"),
        "wren's node ended the link let in past a drop ahead of the clock before the \
         link marked its own drop, so none stands: the drop the node marks for it is \
         no earlier than the link was let in"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_let_in_behind_a_drop_ahead_stands_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _dropped) = dropped_ahead();
    skiff.put_machine(&wren_ready()).expect("a machine kept");
    let (ended, _heard, writing) = skiff_linking(&skiff, (dir.path(), true), SIBLING).await;
    assert!(
        link_stands(&skiff, "wren"),
        "wren's link is let in and has not ended, so it stands, though wren's last \
         drop is marked ahead of the clock"
    );
    assert!(
        let_in_by_word(&skiff, "wren"),
        "wren's link was let in on its hello's word alone, past a drop marked ahead of \
         the clock, so it reads as let in by word still: that mark is laid when the \
         link was let in and not at the clock's time, behind it"
    );
    assert_eq!(
        links_standing(&skiff, "tern", now()),
        [""; 0],
        "so wren, whose name no key proved, is named to nobody as a machine whose \
         link stands"
    );
    drop(writing);
    assert!(
        ended.await.is_ok(),
        "the link ran and ended as wren hung up"
    );
    assert!(
        !link_stands(&skiff, "wren"),
        "wren's link ended, so none stands: the drop it marked as it left is no \
         earlier than it was let in"
    );
}

/// A keep, in milliseconds: a link is let in less than this far
/// ahead of the clock, and a drop is marked when its link was let in
/// where that is less than this far ahead of the drop's own time.
fn keep() -> i64 {
    i64::try_from(KEEP_EVERY.as_millis()).expect("a keep is said in milliseconds")
}

/// A time for the cases that hand the search its clock, in
/// milliseconds since the epoch: `admitted` reads the machine's
/// clock, which no case can hold still at the edge of a keep.
const FROM: i64 = 1_800_000_000_000;

/// A store whose one drop of a link with wren is marked at `at`.
fn dropped_at(at: i64) -> Memory {
    let store = Memory::default();
    store.mark_ended("wren", at).expect("a drop marked");
    store
}

/// A store that keeps wren's link as let in at `at`, no drop marked.
fn let_in_at(at: i64) -> Memory {
    let store = Memory::default();
    let marked = store.mark_admitted("wren", at);
    marked.expect("a letting in marked");
    store
}

#[test]
fn a_link_is_let_in_at_the_clocks_time_where_no_drop_is_marked_at_it_or_after() {
    assert_eq!(
        leaving::past_each_drop(&Memory::default(), "wren", FROM),
        FROM,
        "no drop of wren's link is marked, so its link is let in at the clock's time"
    );
    assert_eq!(
        leaving::past_each_drop(&dropped_at(FROM - 1), "wren", FROM),
        FROM,
        "wren's last drop is marked a millisecond behind the clock, so its link is \
         let in at the clock's time"
    );
}

#[test]
fn a_link_is_let_in_just_past_its_last_drop_where_that_is_less_than_a_keep_ahead() {
    for lead in [1, 2, 3, keep() / 2, keep() - 2, keep() - 1] {
        assert_eq!(
            leaving::past_each_drop(&dropped_at(FROM + lead - 1), "wren", FROM),
            FROM + lead,
            "the millisecond past wren's last drop is {lead} ms ahead of the clock, \
             less than a keep, so its link is let in then"
        );
    }
}

// What this costs is said as KNOWN WRONG where the search is made
// (`leaving::past_each_drop`): such a link reads as dropped while it
// stands, and no line in the log says so.
#[test]
fn a_link_is_let_in_at_the_clocks_time_where_just_past_its_last_drop_is_a_keep_ahead() {
    for lead in [keep(), keep() + 1, 2 * keep(), i64::MAX - FROM] {
        assert_eq!(
            leaving::past_each_drop(&dropped_at(FROM + lead - 1), "wren", FROM),
            FROM,
            "the millisecond past wren's last drop is {lead} ms ahead of the clock, a \
             keep or more, so its link is let in at the clock's time and not ahead of it"
        );
    }
    let store = dropped_at(now() + 2 * keep());
    let before = now();
    admitted(&store, "wren", false).expect("a memory store admits");
    let by_the_clock = before..=now();
    let let_in = store.admitted_at("wren");
    assert!(
        let_in.is_some_and(|at| by_the_clock.contains(&at)),
        "wren's link is let in behind a drop marked two keeps ahead of the clock, and \
         is kept as let in at {let_in:?}, which is not the clock's time, {by_the_clock:?}"
    );
    assert!(
        !link_stands(&store, "wren"),
        "wren's link is let in behind a drop marked two keeps ahead of the clock, so \
         it reads as dropped, as it did before a link was let in past any drop"
    );
}

// No time past the last millisecond there is can be said, so the
// search must end there too and not run past what a time can hold.
#[test]
fn a_link_let_in_at_the_last_millisecond_there_is_is_let_in_then() {
    assert_eq!(
        leaving::past_each_drop(&dropped_at(i64::MAX), "wren", i64::MAX),
        i64::MAX,
        "the clock reads the last millisecond there is and wren's last drop is \
         marked then, so no time past it can be said and its link is let in then"
    );
    assert_eq!(
        leaving::past_each_drop(&dropped_at(i64::MAX - 2), "wren", i64::MAX - 5),
        i64::MAX - 1,
        "wren's last drop is marked three ms ahead of a clock five short of the last \
         millisecond there is, so its link is let in a millisecond past that drop"
    );
    assert_eq!(
        leaving::past_each_drop(&dropped_at(i64::MAX - 1), "wren", i64::MAX - 5),
        i64::MAX,
        "wren's last drop is marked a millisecond short of the last there is, four \
         ahead of the clock, so its link is let in at the last millisecond there is"
    );
}

/// What `store` counts of wren's drops at `at` or after and past
/// `at`: one and none where its one drop is marked at `at`.
fn drops_from(store: &Memory, at: i64) -> (usize, usize) {
    (store.endings("wren", at), store.endings("wren", at + 1))
}

#[test]
fn a_drop_is_marked_at_its_own_time_where_its_link_was_let_in_no_later() {
    for let_in in [Some(FROM - 5_000), Some(FROM), None] {
        let store = let_in.map_or_else(Memory::default, let_in_at);
        store::mark_dropped(&store, "wren", FROM).expect("a drop marked");
        assert_eq!(
            drops_from(&store, FROM),
            (1, 0),
            "wren's link, let in at {let_in:?}, dropped at {FROM}, no earlier than it \
             was let in, so its drop is marked when it dropped and not when it was let in"
        );
    }
}

#[test]
fn a_drop_is_marked_when_its_link_was_let_in_where_that_is_less_than_a_keep_ahead() {
    for ahead in [1, keep() / 2, keep() - 1] {
        let store = let_in_at(FROM + ahead);
        store::mark_dropped(&store, "wren", FROM).expect("a drop marked");
        assert_eq!(
            drops_from(&store, FROM + ahead),
            (1, 0),
            "wren's link was let in {ahead} ms ahead of the time it dropped at, less \
             than a keep, so its drop is marked when it was let in and no earlier"
        );
    }
}

// The search lets a link in at the last millisecond there is, so a
// drop is held to a letting in there too, and no bound of it runs
// past what a time can hold.
#[test]
fn a_drop_is_marked_at_the_last_millisecond_there_is_where_its_link_was_let_in_then() {
    let store = let_in_at(i64::MAX);
    store::mark_dropped(&store, "wren", i64::MAX - 5).expect("a drop marked");
    assert_eq!(
        store.endings("wren", i64::MAX),
        1,
        "wren's link was let in at the last millisecond there is, five ahead of the \
         time it dropped at, so its drop is marked then and no earlier"
    );
}

// A link let in that far ahead was let in before the clock was set
// back a keep or more: a drop marked there would have each link
// after it read as dropped while it stood.
#[test]
fn a_drop_is_marked_at_its_own_time_where_its_link_was_let_in_a_keep_ahead_or_more() {
    for ahead in [keep(), keep() + 1, 2 * keep(), i64::MAX - FROM] {
        let store = let_in_at(FROM + ahead);
        store::mark_dropped(&store, "wren", FROM).expect("a drop marked");
        assert_eq!(
            drops_from(&store, FROM),
            (1, 0),
            "wren's link was let in {ahead} ms ahead of the time it dropped at, a keep \
             or more, so its drop is marked when it dropped and not that far ahead"
        );
        assert_eq!(
            leaving::past_each_drop(&store, "wren", FROM),
            FROM + 1,
            "wren's link dropped at the clock's time though it was let in {ahead} ms \
             ahead, so the next link is let in just past that drop"
        );
    }
}

// The search and the marking of a drop meet here to the millisecond:
// the furthest ahead a link is let in is the furthest ahead a drop
// is held to its letting in. A machine is named as standing a
// millisecond further ahead than that, so the naming is no tighter.
#[test]
fn a_link_let_in_as_far_ahead_as_one_is_stands_named_and_reads_as_dropped_once_gone() {
    let store = dropped_at(FROM + keep() - 2);
    store.put_machine(&wren_ready()).expect("a machine kept");
    let let_in = leaving::past_each_drop(&store, "wren", FROM);
    assert_eq!(
        let_in,
        FROM + keep() - 1,
        "the millisecond past wren's last drop is a millisecond less than a keep \
         ahead of the clock, the furthest a link is let in ahead, so its link is let \
         in then"
    );
    let marked = store.mark_admitted("wren", let_in);
    marked.expect("a letting in marked");
    assert_eq!(
        links_standing(&store, "skiff", FROM),
        ["wren"],
        "wren's link is let in the furthest ahead of the clock a link is, and has \
         not dropped, so wren is named as a machine whose link stands"
    );
    store::mark_dropped(&store, "wren", FROM).expect("a drop marked");
    assert!(
        !link_stands(&store, "wren"),
        "wren's link, let in the furthest ahead of the clock a link is, dropped in \
         the millisecond it was let in, so none stands: its drop is marked when it \
         was let in"
    );
    assert_eq!(
        leaving::past_each_drop(&store, "wren", FROM),
        FROM,
        "KNOWN WRONG, pinned as it stands: wren's link, let in the furthest ahead a \
         link is, dropped, and the next is let in before the clock has moved a \
         millisecond, so just past that drop is a keep ahead and it is let in at the \
         clock's time, behind the drop"
    );
    assert_eq!(
        leaving::past_each_drop(&store, "wren", FROM + 1),
        let_in + 1,
        "wren's link, let in the furthest ahead a link is, dropped, and its drop is \
         marked when it was let in, so the next link, a millisecond later by the \
         clock, is let in just past that drop"
    );
}

#[test]
fn a_link_that_drops_and_is_let_in_again_behind_a_drop_ahead_stands_each_time() {
    let (store, dropped) = dropped_ahead();
    for round in 1..=3 {
        admitted(&store, "wren", false).expect("a memory store admits");
        assert_eq!(
            store.admitted_at("wren"),
            Some(dropped + round),
            "wren's link is let in, in round {round}, behind a drop marked at \
             {dropped}, ahead of the clock, each link before it having dropped, so it \
             is let in a millisecond past the drop of the link before it"
        );
        assert!(
            link_stands(&store, "wren"),
            "wren's link, let in in round {round} behind a drop marked ahead of the \
             clock, has not dropped, so it stands"
        );
        store::mark_dropped(&store, "wren", now()).expect("a drop marked");
        assert!(
            !link_stands(&store, "wren"),
            "wren's link, let in in round {round} behind a drop marked ahead of the \
             clock, has dropped, so none stands"
        );
    }
}

// A mark out of reach dated more than a look ahead of the clock
// holds no stub, so a machine swept out of reach from a letting in
// that leads the clock would have each of its sessions told as
// ended wherever a stub of it was told, for the rest of the lead.
#[test]
fn a_node_begun_or_stopped_inside_a_links_lead_still_tells_a_stub_of_its_machines_session() {
    let told = |store: &Memory, before: bool| {
        let held = store.presences();
        let told = stubs::told(&held, "tern", false, |it| it == "wren", |_| before);
        told.stubs.contains_key("wren01")
    };
    for stops in [false, true] {
        let (store, dropped) = dropped_ahead();
        admitted(&store, "wren", false).expect("a memory store admits");
        assert_eq!(
            store.admitted_at("wren"),
            Some(dropped + 1),
            "wren's link is let in past its last drop, marked at {dropped}, ahead of the clock"
        );
        let said = json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": [],
                          "state": "idle", "at": 1});
        store.start_elsewhere("wren01", "wren", said);
        assert!(
            told(&store, false),
            "tern is told wren's session while wren's link stands"
        );

        let began = now();
        if stops {
            // A stop hands when its run began, an hour back here.
            let run = began - 60 * 60 * 1_000;
            store::stop_seeing_out_of_reach(&store, run, began).expect("swept as a stop sweeps");
        } else {
            store::out_of_reach_of_unclaimed(&store, began).expect("swept as a start sweeps");
        }

        let marked = store.presences()[0].unreachable_since;
        assert!(
            marked.is_some(),
            "the sweep, at a stop: {stops}, marks wren out of reach"
        );
        assert!(
            told(&store, true),
            "wren's link was let in ahead of the clock and its node swept inside that lead, \
             at a stop: {stops}, marking wren's session out of reach since {marked:?} at a \
             clock of {began}: tern is told no stub of the session, so hears it end"
        );
    }
}
