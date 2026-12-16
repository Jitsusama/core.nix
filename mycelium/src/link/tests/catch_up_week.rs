//! How far back a catch-up reads on a link that has stood a while,
//! and what the link forgets behind it.
//!
//! A link reads from its reach, a week before it began at the most,
//! and until 12 December 2026 every catch-up of its life read from
//! there: the week was the link's and not the catch-up's. So where
//! the reach was the whole week, a catch-up read lines sent over a
//! week before it, by as long as its link had stood, and the link
//! let go of no id it had noted until it ended. A catch-up reads no
//! line sent over a week before itself, and the link forgets each
//! id it noted that is so old.
//!
//! Each case has its link stand an hour before it lays a line, which
//! the runtime's clock, paused, leaps: every keep of that hour comes
//! and finds nothing to send. A line stamped a minute inside the
//! week before the wall clock's now is then inside the link's reach,
//! since the link began before it, and over a week before any
//! catch-up to come by as long as the link has stood, less that
//! minute. One stamped two hours inside is within the week of each
//! catch-up a case waits for.
//!
//! And how far back the first catch-up reads on a link to a machine
//! linked at no time before, which reaches back to nothing: to one
//! that is no worker it takes nothing said before the link.

use super::*;

/// An hour, which each case has its link stand before it lays a
/// line.
const HOUR: Duration = Duration::from_secs(60 * 60);

/// A minute, in the milliseconds an id is stamped in.
const MINUTE: i64 = 60_000;

/// Waits until `store` holds the message `id`, which no watch told
/// of, so only a keep's catch-up sends it: two keeps at the most.
async fn crossed_at_a_keep(store: &Memory, id: &str) {
    let mut changes = store.changes().expect("a memory store tells its changes");
    let waited = tokio::time::timeout(2 * KEEP_EVERY, async {
        while store.message(id).is_none() {
            changes.changes.recv().await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the line no watch told of didn't cross at the next keep"
    );
}

/// Skiff's store and kestrel's, apart for two weeks, so the reach
/// of the link that joins them is the week before it began, and
/// that link's two ends once it has stood an hour, a first line
/// having crossed it.
async fn stood_an_hour() -> (Memory, Memory, impl Sized) {
    let skiff = Memory::default();
    let kestrel = Memory::default();
    apart_since(&skiff, &kestrel, 2 * millis(REACH));
    let link = linked(&skiff, &kestrel, 1 << 16);
    let first = recent(0, "WCJQSG", 0);
    said(&skiff, &first, "@20KSI7");
    until(&kestrel, |store| store.message(&first).is_some()).await;
    tokio::time::sleep(HOUR).await;
    (skiff, kestrel, link)
}

/// Lays `id` in `store` with no watch told of it, so only a keep's
/// catch-up could send it.
fn missed(store: &Memory, id: &str) {
    store.miss(id, json!({"id": id, "to": ["@CIJMZQ"], "text": "missed"}));
}

// Apart for two weeks, so the link's reach is the week before it
// began. Once it has stood an hour, a line stamped a minute inside
// the week before now is inside the link's reach and over a week
// before any catch-up to come. No watch tells of it, so only a
// catch-up could send it, and the one that sends the line laid
// beside it reads the older first, as ids go. A third, stamped two
// hours inside the week, crosses: the week is held from both sides.
#[tokio::test(start_paused = true)]
async fn a_catch_up_reads_no_line_sent_over_a_week_before_it() {
    let (skiff, kestrel, _link) = stood_an_hour().await;

    let old = recent(millis(REACH) - MINUTE, "E1EV6B", 0);
    let inside = recent(millis(REACH) - 2 * millis(HOUR), "E1EV6B", 3);
    let young = recent(0, "E1EV6B", 1);
    missed(&skiff, &old);
    missed(&skiff, &inside);
    missed(&skiff, &young);

    crossed_at_a_keep(&kestrel, &young).await;
    assert_eq!(
        kestrel.message(&old),
        None,
        "a line sent over a week before the catch-up that read it crossed"
    );
    assert!(
        kestrel.message(&inside).is_some(),
        "a line sent two hours inside the week before the catch-up that read it didn't cross"
    );
}

// What shows a forgetting: a line skiff sent, and so noted, is told
// of again by its watch once a catch-up has come. Noted still, it is
// let be. Forgotten, it is judged anew and goes again, so kestrel,
// which holds it, is asked to keep it a second time. Both go as
// they are first told of, which the count of what kestrel was asked
// to keep holds. Two are then told of again, each in a round of its
// own that a line told behind it closes, since they go in the order
// they were told: the one sent two hours inside the week is let be,
// and the one sent over a week before goes again, which notes it
// again. Told of once more with no keep between, it is let be: its
// going again noted it. Then two keeps more come, and each brings
// kestrel nothing but the line that marks it: a catch-up reads no
// line so old, its id noted or not. Told of once more after them it
// goes a third time, so the id its going again noted was forgotten
// again at a keep since.
#[tokio::test(start_paused = true)]
async fn a_link_forgets_an_id_it_noted_once_sent_over_a_week_before() {
    let (skiff, kestrel, _link) = stood_an_hour().await;

    let old = recent(millis(REACH) - MINUTE, "E1EV6B", 0);
    let inside = recent(millis(REACH) - 2 * millis(HOUR), "E1EV6B", 3);
    let asked = kestrel.messages_put();
    said(&skiff, &old, "@CIJMZQ");
    said(&skiff, &inside, "@CIJMZQ");
    // Both, whichever went first: a keep that comes in the instant
    // they are told of sends the one inside the week ahead.
    until(&kestrel, |store| {
        store.message(&old).is_some() && store.message(&inside).is_some()
    })
    .await;
    assert_eq!(
        kestrel.messages_put() - asked,
        2,
        "how many lines kestrel was asked to keep as skiff was first told of two: the one \
         sent over a week before the keeps to come, and the one sent two hours inside the week"
    );
    let young = recent(0, "E1EV6B", 1);
    missed(&skiff, &young);
    crossed_at_a_keep(&kestrel, &young).await;

    let asked = kestrel.messages_put();
    said(&skiff, &inside, "@CIJMZQ");
    let after_inside = recent(0, "E1EV6B", 2);
    said(&skiff, &after_inside, "@CIJMZQ");
    until(&kestrel, |store| store.message(&after_inside).is_some()).await;
    assert_eq!(
        kestrel.messages_put() - asked,
        1,
        "how many lines kestrel was asked to keep: the one told behind, and not the one \
         skiff noted two hours inside the week and was told of again"
    );

    let asked = kestrel.messages_put();
    said(&skiff, &old, "@CIJMZQ");
    let after_old = recent(0, "E1EV6B", 4);
    said(&skiff, &after_old, "@CIJMZQ");
    until(&kestrel, |store| store.message(&after_old).is_some()).await;
    assert_eq!(
        kestrel.messages_put() - asked,
        2,
        "how many lines kestrel was asked to keep: the one told behind, and the one skiff \
         noted over a week before and was told of again"
    );

    let asked = kestrel.messages_put();
    said(&skiff, &old, "@CIJMZQ");
    let after_noted = recent(0, "E1EV6B", 8);
    said(&skiff, &after_noted, "@CIJMZQ");
    until(&kestrel, |store| store.message(&after_noted).is_some()).await;
    assert_eq!(
        kestrel.messages_put() - asked,
        1,
        "how many lines kestrel was asked to keep: the one told behind, and not the one \
         skiff noted again as it went again and was told of once more with no keep between"
    );

    let asked = kestrel.messages_put();
    let marks = [recent(0, "E1EV6B", 5), recent(0, "E1EV6B", 6)];
    for mark in &marks {
        missed(&skiff, mark);
        crossed_at_a_keep(&kestrel, mark).await;
    }
    assert_eq!(
        kestrel.messages_put() - asked,
        2,
        "how many lines kestrel was asked to keep by the two keeps after: the one that \
         marks each, and not the one sent over a week before"
    );

    let asked = kestrel.messages_put();
    said(&skiff, &old, "@CIJMZQ");
    let after_marks = recent(0, "E1EV6B", 7);
    said(&skiff, &after_marks, "@CIJMZQ");
    until(&kestrel, |store| store.message(&after_marks).is_some()).await;
    assert_eq!(
        kestrel.messages_put() - asked,
        2,
        "how many lines kestrel was asked to keep: the one told behind, and the one skiff \
         noted again as it went again and was told of once more, two keeps on"
    );
}

// A machine that is no worker, linked at no time before, is sent
// nothing said before the link: every session there would take talk
// it was never part of as new. That holds of a line for a peer as
// of one for a group: one said to a peer half an hour before
// stays, and the one said to that peer after the link crosses.
// Kestrel says what it has ahead of its sessions, and skiff's first
// catch-up answers that: once skiff holds kestrel's session, that
// catch-up has run, and what it took is ahead of the line after.
#[tokio::test]
async fn a_first_catch_up_to_a_machine_that_is_no_worker_takes_nothing_said_before_the_link() {
    let skiff = Memory::default();
    let kestrel = Memory::default();
    let before = recent(30 * MINUTE, "WCJQSG", 0);
    said(&skiff, &before, "@CIJMZQ");

    kestrel.start_here("walgit", json!({"session": "walgit"}), true);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&skiff, |store| !store.presences().is_empty()).await;
    let after = recent(0, "WCJQSG", 1);
    said(&skiff, &after, "@CIJMZQ");
    until(&kestrel, |store| store.message(&after).is_some()).await;
    assert_eq!(
        kestrel.message(&before),
        None,
        "a line for a peer from before the machines linked stays"
    );
}
