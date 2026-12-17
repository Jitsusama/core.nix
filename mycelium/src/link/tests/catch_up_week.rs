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
//! A minute's keep reads the week only where no catch-up read it in
//! the ten minutes before, and between two such readings reads from
//! an hour before the last. So a case that wants the week read lets
//! ten minutes of keeps pass, and one case holds what a keep between
//! reads: a line laid with no watch told, sent half an hour before,
//! crosses at the next keep, and one sent two hours before with the
//! week's next reading.
//!
//! And how far back the first catch-up reads on a link to a machine
//! linked at no time before, which reaches back to nothing: to one
//! that is no worker it takes nothing said before the link, and to
//! a worker what a session come to live there is owed. That case
//! lays its lines by the helpers of the answers' cases in
//! `ahead_unsaid.rs`.

use super::ahead_unsaid::{ago, among, answered, skiff_with_an_asker};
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

/// Waits until `store` holds the message `id`, which no watch told
/// of and which was sent long before, so only a keep that reads the
/// week sends it: ten minutes of keeps and two more at the most.
async fn crossed_with_the_week(store: &Memory, id: &str) {
    let mut changes = store.changes().expect("a memory store tells its changes");
    let waited = tokio::time::timeout(12 * KEEP_EVERY, async {
        while store.message(id).is_none() {
            changes.changes.recv().await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the line sent long before that no watch told of crossed at no keep of twelve"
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
// catch-up that reads the week could send it, and the one that
// sends the line laid beside it, stamped two hours inside the week,
// reads the older first, as ids go: the week is held from both
// sides.
#[tokio::test(start_paused = true)]
async fn a_catch_up_reads_no_line_sent_over_a_week_before_it() {
    let (skiff, kestrel, _link) = stood_an_hour().await;

    let old = recent(millis(REACH) - MINUTE, "E1EV6B", 0);
    let inside = recent(millis(REACH) - 2 * millis(HOUR), "E1EV6B", 3);
    missed(&skiff, &old);
    missed(&skiff, &inside);

    crossed_with_the_week(&kestrel, &inside).await;
    assert_eq!(
        kestrel.message(&old),
        None,
        "a line sent over a week before the catch-up that read it crossed"
    );
}

// A keep that reads the week lists it and looks up each id of it,
// on every link of a node, so one keep in ten minutes does and the
// keeps between read from an hour before it. What shows which a
// keep read is what it sends of lines no watch told of. The first,
// sent two hours before, crosses only with a reading of the week,
// so the keep after it is one between. Three are laid then: one
// sent two hours before, one sent half an hour before and one sent
// now. The keep that sends the last sends the second with it and
// leaves the first. Once ten minutes have passed since the week
// was read, the next keep reads it again whatever came between, so
// the first goes at that keep.
#[tokio::test(start_paused = true)]
async fn a_keep_between_two_readings_of_the_week_reads_from_an_hour_before_the_last() {
    let (skiff, kestrel, _link) = stood_an_hour().await;
    let read_with_the_week = recent(2 * millis(HOUR), "E1EV6B", 0);
    missed(&skiff, &read_with_the_week);
    crossed_with_the_week(&kestrel, &read_with_the_week).await;

    let long_before = recent(2 * millis(HOUR), "E1EV6B", 1);
    let near = recent(millis(HOUR) / 2, "E1EV6B", 2);
    let young = recent(0, "E1EV6B", 3);
    missed(&skiff, &long_before);
    missed(&skiff, &near);
    missed(&skiff, &young);

    crossed_at_a_keep(&kestrel, &young).await;
    assert!(
        kestrel.message(&near).is_some(),
        "a line sent half an hour before didn't cross at the keep after its laying"
    );
    assert_eq!(
        kestrel.message(&long_before),
        None,
        "a line sent two hours before crossed at a keep a minute after one that read the week"
    );
    tokio::time::advance(10 * KEEP_EVERY).await;
    crossed_at_a_keep(&kestrel, &long_before).await;
}

// What shows a forgetting: a line skiff sent, and so noted, is told
// of again by its watch once a catch-up that reads the week has
// come, which a line sent two hours before that no watch told of
// crosses with. Noted still, it is
// let be. Forgotten, it is judged anew and goes again, so kestrel,
// which holds it, is asked to keep it a second time. Both go as
// they are first told of, which the count of what kestrel was asked
// to keep holds. Two are then told of again, each in a round of its
// own that a line told behind it closes, since they go in the order
// they were told: the one sent two hours inside the week is let be,
// and the one sent over a week before goes again, which notes it
// again. Told of once more with no keep between, it is let be: its
// going again noted it. Then two keeps more that read the week
// come, and each brings kestrel nothing but the line that marks it:
// a catch-up reads no line so old, its id noted or not. Told of
// once more after them it goes a third time, so the id its going
// again noted was forgotten again at a keep since.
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
    let with_the_week = recent(2 * millis(HOUR), "E1EV6B", 1);
    missed(&skiff, &with_the_week);
    crossed_with_the_week(&kestrel, &with_the_week).await;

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
    let hours = 2 * millis(HOUR);
    let marks = [recent(hours, "E1EV6B", 5), recent(hours, "E1EV6B", 6)];
    for mark in &marks {
        missed(&skiff, mark);
        crossed_with_the_week(&kestrel, mark).await;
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

/// A link from skiff to tern, a worker skiff has linked at no time
/// before, that has said its hello, an empty Have and a session of
/// its own, lane-9, which says no name a case asks of; with what
/// skiff said over it until it had said its machine. Skiff takes
/// tern's frames in turn and its first catch-up answers the Have,
/// so once skiff holds lane-9 that catch-up has run.
async fn skiff_linked_to_a_new_worker(
    skiff: &Memory,
) -> (WriteHalf<DuplexStream>, FarLines, Vec<Frame>) {
    let as_a_worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), as_a_worker, None);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let opening = [
        Frame::Hello(realm("tern").hello()),
        have,
        reached_by("lane-9", &["9BY5T0"]),
    ];
    says(&mut far_writing, &opening).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let holds_terns = |store: &Memory| {
        let held = store.presences();
        held.iter()
            .any(|one| one.elsewhere.as_deref() == Some("tern"))
    };
    until(skiff, holds_terns).await;
    (far_writing, lines, heard)
}

// A session is carried to a worker made for it as often as to one
// that stood, and is owed there what it answered and what was said
// to it. The link to a worker linked at no time before reaches back
// to nothing, and its first catch-up takes, of what was said before
// it, what names peers alone: an answer of the two hours a question
// waits, and any other line of the hour one is held. The answer of
// 119 minutes and the lines said half an hour before to the session
// and to its own group go once tern's lane says the name, and none
// before it. The answer of 121 minutes and the line said to the
// session 61 minutes before go at no time. Nor do those of five
// minutes before that name a group, alone or beside the session,
// name what can't be judged beside it, or name nobody, though the
// last is an answer: each is talk from before tern was linked.
#[tokio::test]
async fn a_first_catch_up_to_a_new_worker_takes_what_a_session_come_there_is_owed() {
    let skiff = skiff_with_an_asker();
    let (answer, old_answer) = (ago(119, 0), ago(121, 1));
    answered(&skiff, &answer, true);
    answered(&skiff, &old_answer, true);
    let (theirs, old_theirs, talk) = (ago(30, 2), ago(61, 3), ago(5, 4));
    said(&skiff, &theirs, "@7ARV2T");
    said(&skiff, &old_theirs, "@7ARV2T");
    said(&skiff, &talk, "#nobody");
    let (own, beside, to_nobody) = (ago(30, 8), ago(5, 9), ago(5, 10));
    said(&skiff, &own, "#peer/7arv2t");
    let both = json!({"id": beside, "to": ["@7ARV2T", "#nobody"], "text": "for both"});
    skiff.send_here(&beside, both);
    let mut none = json!({"id": to_nobody, "from": "7ARV2T", "to": [], "re": "asked"});
    none["text"] = json!("done");
    skiff.send_here(&to_nobody, none);
    let unjudged = ago(5, 11);
    let either = json!({"id": unjudged, "to": ["@7ARV2T", "nobody"], "text": "for either"});
    skiff.send_here(&unjudged, either);
    let (mut far_writing, mut lines, mut early) = skiff_linked_to_a_new_worker(&skiff).await;
    let marker = ago(0, 5);
    said(&skiff, &marker, "#nobody");
    early.extend(heard_until(&mut lines, |frame| message_of(frame, &marker)).await);
    let all = [
        &answer,
        &theirs,
        &own,
        &old_answer,
        &old_theirs,
        &talk,
        &beside,
        &to_nobody,
        &unjudged,
    ];
    assert_eq!(
        all.map(|id| among(&early, id)),
        [false; 9],
        "one said before the link went ahead of the session that says the name: {early:?}"
    );

    let terns = ago(0, 6);
    let says_the_name = [reached_by("lane-1", &["7ARV2T"]), signed(&terns, "7ARV2T")];
    says(&mut far_writing, &says_the_name).await;
    until(&skiff, |store| store.message(&terns).is_some()).await;
    let after = ago(0, 7);
    said(&skiff, &after, "#nobody");
    let went = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
    assert_eq!(
        all.map(|id| among(&went, id)),
        [true, true, true, false, false, false, false, false, false],
        "the answer of 119 minutes and the two lines of thirty go behind the session, and \
         not the answer of 121, the line of 61, or one that names a group, nobody or what \
         can't be judged: {went:?}"
    );
}

// A worker's first link may end before a catch-up of its own, as
// one taken over or dropped as it opens does, and its machine is
// linked from then: the link after reaches ten minutes back from
// where the first was last heard, and its first catch-up reads no
// two hours. What a session come there is owed is owed all the
// same, so the first link names it in the record it leaves and the
// next judges each as a word it is handed. Tern says its hello and
// leaves, which fails skiff's link as it opens or ends it at its
// first reading, as the two fall: the record names the two lines
// either way. Over the link after, the answer of ninety minutes and
// the line said to the session half an hour before go once tern's
// lane says the name, and none before it; the line of half an hour
// before that names a group goes at no time.
#[tokio::test]
async fn a_new_workers_first_link_ended_before_its_catch_up_leaves_the_next_what_is_owed() {
    let skiff = skiff_with_an_asker();
    let (answer, theirs, talk) = (ago(90, 0), ago(30, 1), ago(30, 2));
    answered(&skiff, &answer, true);
    said(&skiff, &theirs, "@7ARV2T");
    said(&skiff, &talk, "#nobody");
    let as_a_worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (first, far_reading, mut far_writing) = skiff_over(skiff.clone(), as_a_worker, None);
    let mut lines = BufReader::new(far_reading).lines();
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Hello(_))).await;
    drop((lines, far_writing));
    let ended = tokio::time::timeout(PATIENCE, first).await;
    assert!(
        matches!(ended, Ok(Ok(_))),
        "the first link ends once tern leaves it, failed or not: {ended:?}"
    );
    assert!(
        skiff.linked_until("tern").is_some(),
        "the first link, ended before a catch-up of its own, left tern linked"
    );
    let all = [&answer, &theirs, &talk];
    let handed = skiff.held_back("tern", 0);
    assert_eq!(
        all.map(|id| handed.contains(id)),
        [true, true, false],
        "the first link's record names the answer and the line for the session, and not \
         the line that names a group: {handed:?} of {ended:?}"
    );

    let (mut far_writing, mut lines, mut early) = skiff_linked_to_a_new_worker(&skiff).await;
    let marker = ago(0, 3);
    said(&skiff, &marker, "#nobody");
    early.extend(heard_until(&mut lines, |frame| message_of(frame, &marker)).await);
    assert_eq!(
        all.map(|id| among(&early, id)),
        [false; 3],
        "one said before the first link went ahead of the session that says the name: {early:?}"
    );

    let terns = ago(0, 4);
    let says_the_name = [reached_by("lane-1", &["7ARV2T"]), signed(&terns, "7ARV2T")];
    says(&mut far_writing, &says_the_name).await;
    until(&skiff, |store| store.message(&terns).is_some()).await;
    let after = ago(0, 5);
    said(&skiff, &after, "#nobody");
    let went = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
    assert_eq!(
        all.map(|id| among(&went, id)),
        [true, true, false],
        "the answer of ninety minutes and the line of thirty for the session go behind it, \
         over the link after the one that ended before its catch-up, and not the line of \
         thirty that names a group: {went:?}"
    );
}
