//! What the other end says of a session after word that its node
//! went or answers again, an end or a Have, and what becomes of
//! the hold that word left.

use super::*;

/// Tern's Have that names each of `living` as living.
fn have_naming(living: &[&str]) -> Frame {
    Frame::Have {
        messages: Vec::new(),
        living: Some(living.iter().map(|&session| session.to_owned()).collect()),
    }
}

/// The lines since `before` of how many sessions a node's answer
/// gave their minute.
fn answers_said(before: usize) -> Vec<String> {
    said_past(before, "tern says its node answers it again")
}

/// What the line of a node's answer ends with where `held`
/// sessions have their minute.
fn gives_a_minute_to(held: usize) -> String {
    format!(
        "the {held} sessions it has said nothing of since have 60 s to say their presence, \
         and each that says none is let go then"
    )
}

// A session a Have left unnamed, whose held end word that the node
// went took back, is still one the link keeps: its end, said
// after, is held the 20 s any end said is at a home node, and not
// carried out as it comes.
#[tokio::test(start_paused = true)]
async fn an_end_said_of_a_session_an_away_took_from_a_haves_hold_is_held_as_any_end_said_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;
    says(&mut tern_writing, &[away(now(), &[])]).await;
    its_end_said_is_carried_out_as_any(
        &skiff,
        &mut tern_writing,
        "out the minute its Have's hold had",
    )
    .await;
}

// At an end that holds no end the other says, an end said is
// carried out as it comes, and the end its node's answer held for
// that session is settled with it: nothing of the session is held
// on, so the line of how the sessions fared waits on it no longer.
#[tokio::test(start_paused = true)]
async fn an_end_said_inside_a_backs_minute_settles_its_hold_at_an_end_that_holds_no_end_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (false, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    let since = now();
    says(&mut tern_writing, &[away(since, &["lane01", "lane02"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    says(&mut tern_writing, &[ends("lane01")]).await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    says(&mut tern_writing, &[present("lane02")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY * 2, "sentinel").await;
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        matches!(&fared[..], [line] if line.contains(
            "saying nothing of 2 sessions it kept present as it went: 1 said their \
             presence again, the last "
        ) && line.ends_with(" ms on, so they stand, and 1 were let go")),
        "the line of how they fared, both settled inside two looks: {fared:?}"
    );
}

// An end said while the node is away is the other end's word of
// its session since, so the session is named no more: the node's
// answer gives its minute to the rest alone, at a home node's end
// of a worker's link and at any other end alike.
#[tokio::test(start_paused = true)]
async fn a_back_holds_no_end_for_a_session_whose_end_was_said_while_its_node_was_away() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let before = crate::lines::said().len();
        let (_link, mut tern_writing, since) =
            gone_having_said(&skiff, kept, &["lane01", "lane02"]).await;
        says(&mut tern_writing, &[ends("lane01")]).await;
        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
        let answers = answers_said(before);
        assert!(
            matches!(&answers[..], [line] if line.ends_with(&gives_a_minute_to(1))),
            "the line of a node that answers, one of its two sessions said ended (a \
             worker's link: {worker}): {answers:?}"
        );
    }
}

// A Have that leaves a session out inside the minute its node's
// answer gave it says nothing its node's going didn't: the session
// has what is left of that minute to say its presence, no less
// and no more, at a home node's end of a worker's link and at any other
// end alike, where a Have lets go at once of each session it
// leaves out.
#[tokio::test(start_paused = true)]
async fn a_have_that_leaves_out_a_session_inside_its_backs_minute_leaves_it_that_minute() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let (_link, mut tern_writing, since) = gone_having_said(&skiff, kept, &["lane01"]).await;
        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        let held_from = tokio::time::Instant::now();
        passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
        says(&mut tern_writing, &[have_naming_none()]).await;
        let nearly = (HELD / 2).saturating_sub(LOOK_EVERY);
        passes(&skiff, &mut tern_writing, nearly, "sentinel").await;
        assert!(
            standing(&skiff, "lane01"),
            "it was let go inside its minute by a Have that left it out (a worker's link: \
             {worker}): {:?}",
            skiff.gone()
        );
        time_passes(LOOK_EVERY * 3).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
        let took = held_from.elapsed();
        assert!(
            took < HELD + LOOK_EVERY * 4,
            "it is let go at a look after its minute (a worker's link: {worker}): {took:?}"
        );
    }
}

// A Have that names a session living while its node is away is
// the other end's word of it since, so it is named no more: the
// node's answer holds no end for it, and it stands past the minute
// that answer gives the rest. It stays marked out of reach, as
// only its presence brings it back in reach.
#[tokio::test(start_paused = true)]
async fn a_have_that_names_living_a_session_an_away_named_has_no_end_held_for_it_at_the_back() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let before = crate::lines::said().len();
        let (_link, mut tern_writing, since) =
            gone_having_said(&skiff, kept, &["lane01", "lane02"]).await;
        says(&mut tern_writing, &[have_naming(&["lane01"])]).await;
        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
        let answers = answers_said(before);
        assert!(
            matches!(&answers[..], [line] if line.ends_with(&gives_a_minute_to(1))),
            "the line of a node that answers, one of its two sessions named living since \
             (a worker's link: {worker}): {answers:?}"
        );
        minutes_pass(&skiff, &mut tern_writing, 2).await;
        assert!(
            standing(&skiff, "lane01") && !standing(&skiff, "lane02"),
            "which stand two minutes on, lane01 named living and lane02 never said (a \
             worker's link: {worker}): {:?}",
            skiff.gone()
        );
        assert_eq!(
            out_since(&skiff, "lane01"),
            Some(since),
            "the mark of a session a Have named living, which only its presence clears \
             (a worker's link: {worker})"
        );
    }
}

// A link that ends inside the minute says how the sessions its
// node's answer found unsaid fared till then, though a line of how
// they fared at its answer before was said inside the last minute:
// those that said their presence, and how many were still held.
#[tokio::test(start_paused = true)]
async fn a_link_ended_inside_a_backs_minute_says_how_its_sessions_fared_till_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (end, reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    let since = now();
    let both = ["lane01", "lane02"];
    says(&mut tern_writing, &[away(since, &both)]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    says(&mut tern_writing, &[present("lane01"), present("lane02")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    says(&mut tern_writing, &[away(since + 2, &both)]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 3 }]).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "later").await;
    drop((reading, tern_writing));
    let _how_it_ended = end.await.expect("skiff's end of the link ran to its end");
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        matches!(&fared[..], [first, last] if first.contains(
            "saying nothing of 2 sessions it kept present as it went: 2 said their \
             presence again, the last "
        ) && last.contains(
            "saying nothing of 2 sessions it kept present as it went: 1 said their \
             presence again, the last "
        ) && last.ends_with(
            " ms on, so they stand, and 0 were let go, and 1 were still held as the link ended"
        )),
        "the lines of how they fared, the last said as the link ended: {fared:?}"
    );
}

// The line of how the sessions a node's answer found unsaid fared
// counts one whose hold word that the node went again took back,
// as held on, the rest being settled as that word comes.
#[tokio::test(start_paused = true)]
async fn the_line_of_a_nodes_answer_counts_a_session_its_next_going_holds_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    let since = now();
    says(&mut tern_writing, &[away(since, &["lane01", "lane02"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    says(&mut tern_writing, &[away(since + 2, &[])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "later").await;
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        matches!(&fared[..], [line] if line.contains(
            "saying nothing of 2 sessions it kept present as it went: 1 said their \
             presence again, the last "
        ) && line.ends_with(
            " ms on, so they stand, and 0 were let go, and 1 were held on as its node went"
        )),
        "the line of how they fared, said as the node went again: {fared:?}"
    );
}

// A session whose hold word that the node went took back is held
// anew by the node's next answer and counted as it then fares,
// once: a line held back past that answer, one of how they fared
// having been said inside the last minute, counts it as held on
// no more. The log says the node went twice and no more: its
// third going follows an answer the log wasn't told of.
#[tokio::test(start_paused = true)]
async fn a_session_a_nodes_next_answer_holds_anew_is_counted_once_in_the_line_held_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    let since = now();
    let both = ["lane01", "lane02"];
    says(&mut tern_writing, &[away(since, &both)]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    says(&mut tern_writing, &[present("lane01"), present("lane02")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "first").await;
    says(&mut tern_writing, &[away(since + 2, &both)]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 3 }]).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    says(&mut tern_writing, &[away(since + 4, &[])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 5 }]).await;
    says(&mut tern_writing, &[present("lane02")]).await;
    passes(&skiff, &mut tern_writing, HELD + LOOK_EVERY, "minute").await;
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        matches!(&fared[..], [_, last] if last.contains(
            "saying nothing of 2 sessions it kept present as it went: 2 said their \
             presence again, the last "
        ) && last.ends_with(" ms on, so they stand, and 0 were let go")),
        "the lines of how they fared, the last a minute after the first: {fared:?}"
    );
    let went = said_past(before, "tern says its node answers it no more, ");
    assert_eq!(
        went.len(),
        2,
        "how often the log says the node went, three times inside a minute, the answer \
         before its second going said and the one before its third not: {went:?}"
    );
}

// A presence held back to be judged, as while the presences held
// go unread, owes no proof of a carry where its session is one word
// that the node went names: the session is the worker's own
// already. So it is kept as the reading comes back, which clears
// its mark, and it stands past the minute its node's answer gives.
#[tokio::test(start_paused = true)]
async fn a_presence_held_back_of_a_session_an_away_names_is_kept_with_no_proof_of_a_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff
        .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
        .expect("skiff's carries told");
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
    let before = crate::lines::said().len();

    let since = now();
    says(&mut tern_writing, &[away(since, &["lane01"])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    assert_eq!(
        out_since(&skiff, "lane01"),
        Some(since),
        "the mark of a session its node's going names"
    );
    // What the mark has this link read to send is read first: a
    // reading made to say presence ends the link where it fails,
    // and the one that judges the presence is the one that fails.
    tokio::time::sleep(2 * paced::PACE).await;
    skiff.fail_readings(true);
    says(&mut tern_writing, &[present("lane01")]).await;
    let held_back = "held back until it can be judged";
    tokio::time::timeout(PATIENCE, async {
        while said_past(before, held_back).is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("lane01's presence is held back while the presences held go unread");
    skiff.fail_readings(false);
    until(&skiff, |store| out_since(store, "lane01").is_none()).await;
    let dropped = said_past(before, "didn't carry to it");
    assert!(
        dropped.is_empty(),
        "a presence of a session the node's going names was asked a carry: {dropped:?}"
    );
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    passes(&skiff, &mut tern_writing, HELD + LOOK_EVERY * 2, "later").await;
    assert!(
        standing(&skiff, "lane01"),
        "it was let go, its presence said and kept ahead of its node's answer: {:?}",
        skiff.gone()
    );
}

// An end said inside the minute a node's answer gave its session
// is the other end's own word of it, so word that the node went
// again takes it back no more, though it names the session: the
// end is carried out as the hold it came into runs out, the minute
// from the node's answer, and no sooner.
#[tokio::test(start_paused = true)]
async fn an_end_said_inside_a_backs_minute_stands_through_an_away_that_names_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;

    let since = now();
    says(&mut tern_writing, &[away(since, &["lane01"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    let held_from = tokio::time::Instant::now();
    says(&mut tern_writing, &[ends("lane01")]).await;
    says(&mut tern_writing, &[away(since + 2, &["lane01"])]).await;
    passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
    assert!(
        standing(&skiff, "lane01"),
        "its end, said, was carried out ahead of the hold it came into: {:?}",
        skiff.gone()
    );
    time_passes(HELD / 2 + LOOK_EVERY * 2).await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < HELD + LOOK_EVERY * 4,
        "its end, said, waited on a node said gone again: {took:?}"
    );
}

// An end the other end said stands whatever it says of its node
// after: word that the node went, naming that session, neither
// marks it out of reach nor keeps its end from being carried out
// 20 s from the word, the node's answer or not.
#[tokio::test(start_paused = true)]
async fn an_away_that_names_a_session_whose_end_was_said_moves_nothing_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;

    says(&mut tern_writing, &[ends("lane01")]).await;
    let held_from = tokio::time::Instant::now();
    let since = now() - 3_000;
    says(&mut tern_writing, &[away(since, &["lane01"])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    assert_eq!(
        out_since(&skiff, "lane01"),
        None,
        "the mark on a session whose end was said ahead of the away that names it"
    );
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    let nearly = ENDS_AFTER.saturating_sub(LOOK_EVERY * 3);
    passes(&skiff, &mut tern_writing, nearly, "later").await;
    assert!(
        standing(&skiff, "lane01"),
        "its end, said, was carried out inside the 20 s such a word is held: {:?}",
        skiff.gone()
    );
    time_passes(LOOK_EVERY * 4).await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < ENDS_AFTER + LOOK_EVERY * 4,
        "its end, said, waited on the node's answer or its minute: {took:?}"
    );
}

// A Have that names a session living inside the minute its node's
// answer gave it is the other end's word that it lives: the end
// held for it is taken back, and it stands past that minute, at a
// home node's end of a worker's link and at any other end alike.
#[tokio::test(start_paused = true)]
async fn a_have_that_names_a_session_living_inside_its_backs_minute_keeps_it_past_the_minute() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let (_link, mut tern_writing, since) = gone_having_said(&skiff, kept, &["lane01"]).await;
        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        says(&mut tern_writing, &[have_naming(&["lane01"])]).await;
        minutes_pass(&skiff, &mut tern_writing, 2).await;
        assert!(
            standing(&skiff, "lane01") && skiff.gone().is_empty(),
            "named living by a Have inside its minute, it was let go all the same (a \
             worker's link: {worker}): {:?}",
            skiff.gone()
        );
    }
}
