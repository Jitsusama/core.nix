//! What an end holds of the sessions the other end's node kept
//! while that node is away, and for the minute after it answers
//! again.

use super::*;

// An end that runs apart from its node can say the sessions that
// node kept present neither living nor ended while the node
// answers it nothing, so it names them. The far end holds each out
// of reach from when the node went, by the mark every reader of
// its record goes by, and carries out no end for it, however long
// the node stays gone. One it doesn't name says its own presence,
// and stands unmarked. The mark says when this end saw it, by this
// end's clock, as a mark laid by a link its node keeps does.
#[tokio::test(start_paused = true)]
async fn the_sessions_an_away_names_are_out_of_reach_since_its_node_went_and_none_is_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;

    let since = now() - 3_000;
    says(&mut tern_writing, &[away(since, &["lane01"])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    assert_eq!(
        out_since(&skiff, "lane01"),
        Some(since),
        "since when skiff reads the session tern's away named as out of reach"
    );
    assert_eq!(
        out_since(&skiff, "lane02"),
        None,
        "the mark on a session the away didn't name"
    );
    let kept = skiff.presences();
    let seen = (kept.iter().find(|one| one.session == "lane01"))
        .and_then(|one| one.body["unreachableSeen"].as_i64());
    assert!(
        seen.is_some_and(|seen| (since + 3_000..=now()).contains(&seen)),
        "when skiff saw the mark, by its own clock, the node gone since {since}: {seen:?}"
    );
    minutes_pass(&skiff, &mut tern_writing, 5).await;
    assert!(
        standing(&skiff, "lane01") && skiff.gone().is_empty(),
        "a node five minutes gone had a session ended for it: {:?}",
        skiff.gone()
    );
}

// When its node went is the other end's word by the other end's
// clock, any number a frame holds. A mark dated ahead reads as a
// session not yet gone and one before 1970 as nothing a clock
// says, so it is read no later than this end's clock reads as the
// word comes and no earlier than 1970.
#[tokio::test(start_paused = true)]
async fn when_an_aways_node_went_is_read_no_later_than_now_and_no_earlier_than_1970() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;

    let before = now();
    says(&mut tern_writing, &[away(i64::MAX, &["lane01"])]).await;
    says(&mut tern_writing, &[away(i64::MIN, &["lane02"])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    let ahead = out_since(&skiff, "lane01");
    assert!(
        ahead.is_some_and(|since| (before..=now()).contains(&since)),
        "the mark of a node said gone at the end of time, read at {before}: {ahead:?}"
    );
    assert_eq!(
        out_since(&skiff, "lane02"),
        Some(0),
        "the mark of a node said gone before any clock"
    );
}

// A session an away named says its presence again once its node
// answers it, which carries it again: the mark goes, and the end
// its node's answer would have held for it is none, whether it
// spoke ahead of the other end's word that the node answers or
// inside the minute after.
#[tokio::test(start_paused = true)]
async fn a_session_an_away_named_that_says_its_presence_stands_unmarked_past_the_minute() {
    for after_the_back in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (true, dir.path());
        let (_end, _reading, mut tern_writing) =
            linked_having_said(&skiff, kept, &["lane01"]).await;
        let since = now() - 3_000;
        says(&mut tern_writing, &[away(since, &["lane01"])]).await;
        passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
        assert_eq!(
            out_since(&skiff, "lane01"),
            Some(since),
            "the mark the away left, ahead of the session's word"
        );

        let back = Frame::Back { at: since + 4_000 };
        if after_the_back {
            says(&mut tern_writing, std::slice::from_ref(&back)).await;
            passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
        }
        let again = with(present("lane01"), "title", json!("back"));
        says(&mut tern_writing, &[again]).await;
        until(&skiff, |store| {
            let kept = store.presences();
            (kept.iter()).any(|one| one.session == "lane01" && one.body["title"] == "back")
        })
        .await;
        assert_eq!(
            out_since(&skiff, "lane01"),
            None,
            "its mark, once it said its presence (after the back: {after_the_back})"
        );
        if !after_the_back {
            says(&mut tern_writing, &[back]).await;
        }
        minutes_pass(&skiff, &mut tern_writing, 2).await;
        assert!(
            standing(&skiff, "lane01") && skiff.gone().is_empty(),
            "having said its presence, it ended all the same (after the back: \
             {after_the_back}): {:?}",
            skiff.gone()
        );
    }
}

// One that says no presence once its node answers ended with that
// node, and reads as living for as long as it is held: a minute
// from the other end's word that the node answers, and no longer
// than the looks that carry its end out, at a home node's end of
// a worker's link and at any other end alike.
#[tokio::test(start_paused = true)]
async fn a_session_an_away_named_is_let_go_a_minute_after_the_back_and_no_sooner() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let (_link, mut tern_writing, since) = gone_having_said(&skiff, kept, &["lane01"]).await;
        minutes_pass(&skiff, &mut tern_writing, 3).await;

        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        let held_from = tokio::time::Instant::now();
        let nearly = HELD.saturating_sub(LOOK_EVERY);
        passes(&skiff, &mut tern_writing, nearly, "sentinel").await;
        assert!(
            standing(&skiff, "lane01"),
            "it was let go inside its minute (a worker's link: {worker}): {:?}",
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

// A node that answers and goes again inside the minute has said
// nothing new of its sessions, and one that had yet to say its
// presence can say it to no node that is gone: the end the answer
// held for each is taken back, whether the other end names it
// again or names only what the node kept that time, so none is
// carried out while the node is gone. The mark stays as it first
// came. The node's next answer holds each a minute from there,
// and the line of how they fared counts each once, as that answer
// found it. The log says the node went again, though inside a
// minute of its first going, as it said the answer between.
#[tokio::test(start_paused = true)]
async fn an_away_inside_the_minute_after_a_back_takes_back_each_end_that_back_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();
    let since = now() - 3_000;
    says(&mut tern_writing, &[away(since, &["lane01", "lane02"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
    says(&mut tern_writing, &[away(since + 2_000, &["lane02"])]).await;

    minutes_pass(&skiff, &mut tern_writing, 3).await;
    assert!(
        skiff.gone().is_empty(),
        "a session had its end carried out while its node was gone again: {:?}",
        skiff.gone()
    );
    assert_eq!(
        out_since(&skiff, "lane01"),
        Some(since),
        "the mark of a session whose node went twice, unnamed the second time"
    );
    says(&mut tern_writing, &[Frame::Back { at: since + 3 }]).await;
    let held_from = tokio::time::Instant::now();
    passes(&skiff, &mut tern_writing, HELD / 2, "later").await;
    assert!(
        standing(&skiff, "lane01"),
        "it was let go inside the minute its node's second answer gave it: {:?}",
        skiff.gone()
    );
    time_passes(HELD / 2 + LOOK_EVERY * 2).await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < HELD + LOOK_EVERY * 4,
        "it is let go at a look after that minute: {took:?}"
    );
    let fared = said_holding("tern's node answered it again saying nothing of ").await;
    assert!(
        fared.contains(
            "saying nothing of 2 sessions it kept present as it went: 0 said their presence \
             again, "
        ) && fared.ends_with(", so they stand, and 2 were let go"),
        "the line of how they fared, each held twice and let go once: {fared}"
    );
    let went = said_past(before, "tern says its node answers it no more, ");
    assert_eq!(
        went.len(),
        2,
        "how often the log says the node went, the second time half a minute after the \
         first and after its answer was said: {went:?}"
    );
}

// A link that ends inside the minute leaves the end its node's
// answer held to the one watch its machine has, at a home node,
// as it leaves every held end there: with no link standing at its
// time it is carried out, so a worker that never links again
// keeps no session for good. Any other end holds no end past its
// link: the session stands out of reach, as each does that a link
// leaves there, for the next link's Have to say.
#[tokio::test(start_paused = true)]
async fn a_link_ended_inside_a_backs_minute_leaves_its_ends_to_a_watch_at_a_home_node_alone() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let (end, reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
        let before = crate::lines::said().len();
        let since = now();
        says(&mut tern_writing, &[away(since, &["lane01"])]).await;
        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
        drop((reading, tern_writing));
        let _how_it_ended = end.await.expect("skiff's end of the link ran to its end");
        assert!(
            standing(&skiff, "lane01"),
            "it was let go as its link ended, half its minute on (a worker's link: \
             {worker}): {:?}",
            skiff.gone()
        );

        if worker {
            time_passes(HELD / 2 + LOOK_EVERY * 3).await;
            until(&skiff, |store| !standing(store, "lane01")).await;
        } else {
            time_passes(HELD * 3).await;
            assert!(
                standing(&skiff, "lane01") && out_since(&skiff, "lane01").is_some(),
                "an end that holds no ends let a session go with no link standing, or \
                 left it in reach: {:?}",
                skiff.gone()
            );
        }
        let left = said_past(before, "the link with tern ended inside the 60 s");
        let said = [String::from(
            "the link with tern ended inside the 60 s its node's answer gave 1 of its \
             sessions to say their presence, so no end of one is held past the link and \
             each stays out of reach until a link with tern says which live: lane01",
        )];
        let wanted: &[String] = if worker { &[] } else { &said };
        assert!(
            left.len() == wanted.len() && left.iter().zip(wanted).all(|(l, w)| l.ends_with(w)),
            "what the log says of the holds that went with the link (a worker's link: \
             {worker}): {left:?}"
        );
    }
}

// What the log says of a node gone and back: once a minute at the
// most that it went, however often the other end says so, with how
// long since and how many sessions this link keeps are held for
// it, one it names that the link doesn't keep not among them; as
// often that it answers, with how long it was away by the other
// end's own clock, which no difference between two machines'
// clocks moves, counted from its first word that it went; and,
// the last session settled, how they fared in one line, which a
// node gone and back again inside the minute after has its
// second of only as that minute ends.
#[tokio::test(start_paused = true)]
async fn the_log_says_a_node_gone_and_back_once_a_minute_and_how_its_sessions_fared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) =
        linked_having_said(&skiff, kept, &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    let since = now() - 3_000;
    let named = ["lane01", "lane02", "nobody"];
    says(&mut tern_writing, &[away(since, &named)]).await;
    says(&mut tern_writing, &[away(since - 5_000, &named)]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    let went = said_past(before, "tern says its node answers it no more, ");
    let [went] = &went[..] else {
        panic!("how often the log says tern's node went, tern having said so twice: {went:?}");
    };
    let ago = went.split(' ').find_map(|word| word.parse::<i64>().ok());
    assert!(
        ago.is_some_and(|ago| (3_000..60_000).contains(&ago)),
        "how long since the node went, said three seconds on: {went}"
    );
    assert!(
        went.ends_with(
            " ms since: the 2 sessions kept here through it that it names or had yet to say \
             again are out of reach from then, and no end of one is carried out until that \
             node answers again"
        ),
        "the line of a node gone: {went}"
    );

    says(&mut tern_writing, &[Frame::Back { at: since + 4_000 }]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 5_000 }]).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    passes(&skiff, &mut tern_writing, HELD + LOOK_EVERY * 3, "later").await;
    until(&skiff, |store| !standing(store, "lane02")).await;
    let answered = said_past(before, "tern says its node answers it again");
    assert_eq!(
        answered.len(),
        1,
        "how often the log says it answers: {answered:?}"
    );
    assert!(
        answered[0].ends_with(
            "tern says its node answers it again, 4000 ms after it went by tern's clock: the \
             2 sessions it has said nothing of since have 60 s to say their presence, and \
             each that says none is let go then"
        ),
        "the line of a node that answers: {answered:?}"
    );
    let fared = said_holding("saying nothing of 2 sessions").await;
    assert!(
        fared.contains(
            "tern's node answered it again saying nothing of 2 sessions it kept present as \
             it went: 1 said their presence again, the last "
        ) && fared.ends_with(" ms on, so they stand, and 1 were let go"),
        "the line of how they fared: {fared}"
    );

    // The node goes and answers again, more than a minute after
    // it first did each and inside a minute of that line.
    says(&mut tern_writing, &[away(now(), &["lane01"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: now() }]).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY * 2, "again").await;
    let lines = |words| said_past(before, words).len();
    assert_eq!(
        (
            lines("tern says its node answers it no more, "),
            lines("tern says its node answers it again"),
            lines("tern's node answered it again saying nothing of "),
        ),
        (2, 2, 1),
        "how often the log says it went, that it answers and how its sessions fared, \
         the node having gone twice over a minute apart"
    );
    // The return not said then is counted on, and said at the
    // look a minute after the line before.
    passes(&skiff, &mut tern_writing, HELD, "counted").await;
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        matches!(&fared[..], [_, later] if later.contains(
            "saying nothing of 1 sessions it kept present as it went: 1 said their \
             presence again, the last "
        ) && later.ends_with(" ms on, so they stand, and 0 were let go")),
        "the lines of how its sessions fared, a minute on: {fared:?}"
    );
}

// Word that a node answers, with none before it that the node
// went, names no session: nothing is held for it, and the log
// says so.
#[tokio::test(start_paused = true)]
async fn a_back_with_no_away_before_it_holds_no_end_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
    let before = crate::lines::said().len();

    says(&mut tern_writing, &[Frame::Back { at: now() }]).await;
    minutes_pass(&skiff, &mut tern_writing, 2).await;
    assert!(
        standing(&skiff, "lane01") && skiff.gone().is_empty(),
        "a session was let go for a node that answers, never said gone: {:?}",
        skiff.gone()
    );
    let said = said_past(before, "tern says its node answers it again");
    assert!(
        matches!(&said[..], [line] if line.ends_with(
            "tern says its node answers it again, having said nothing of its going, so \
             nothing is held for it"
        )),
        "the line of a node that answers, never said gone: {said:?}"
    );
}

// A link made anew while its node is gone opens with a Have that
// names none of the node's sessions, which it can't say living,
// and a home node holds the end of each a minute for its presence.
// Word that the node is away takes each such hold back, whether
// it names the session or not: none can say its presence to a
// node that is gone, so none is ended for saying none. The node's
// answer gives each its minute.
#[tokio::test(start_paused = true)]
async fn an_away_takes_back_the_end_a_have_held_for_a_session_it_left_unnamed() {
    for named in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;
        passes(&skiff, &mut tern_writing, HELD / 2, "half").await;
        let sessions: &[&str] = if named { &["lane01"] } else { &[] };
        says(&mut tern_writing, &[away(now(), sessions)]).await;
        minutes_pass(&skiff, &mut tern_writing, 3).await;
        assert!(
            standing(&skiff, "lane01") && skiff.gone().is_empty(),
            "a session a Have left unnamed was ended while its node was away (named by \
             the away: {named}): {:?}",
            skiff.gone()
        );

        says(&mut tern_writing, &[Frame::Back { at: now() }]).await;
        let held_from = tokio::time::Instant::now();
        passes(&skiff, &mut tern_writing, HELD / 2, "later").await;
        assert!(
            standing(&skiff, "lane01"),
            "it was let go inside the minute its node's answer gave it (named by the \
             away: {named}): {:?}",
            skiff.gone()
        );
        time_passes(HELD / 2 + LOOK_EVERY * 2).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
        let took = held_from.elapsed();
        assert!(
            took < HELD + LOOK_EVERY * 4,
            "it is let go at a look after that minute (named by the away: {named}): {took:?}"
        );
    }
}

// The line of how the sessions a Have left out fared says all it
// left out: one whose hold word of the node's going took back is
// counted in it as held on, and the line is said as that word
// comes, the last of the Have's holds being settled by it.
#[tokio::test(start_paused = true)]
async fn the_line_of_what_a_have_left_out_counts_a_session_an_away_holds_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01", "lane02"]).await;
    let before = crate::lines::said().len();

    says(&mut tern_writing, &[present("lane01")]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    says(&mut tern_writing, &[away(now(), &[])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "later").await;
    let fared = said_past(before, "tern's Have left out ");
    assert!(
        matches!(&fared[..], [line] if line.contains(
            "tern's Have left out 2 sessions it had: 1 said their presence again, the last "
        ) && line.ends_with(
            " ms on, so they stand, and 0 were let go, and 1 were held on as its node went"
        )),
        "the line of what the Have left out, an away having come: {fared:?}"
    );
}

// A Have said while the node is away can say a session the away
// named neither living nor ended, so one that leaves it out lets
// nothing of it go and holds no end for it, at a home node's end
// of a worker's link and at any other end alike: it stands, out
// of reach, until the node answers.
#[tokio::test(start_paused = true)]
async fn a_have_that_leaves_out_a_session_an_away_named_lets_nothing_of_it_go() {
    for worker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kept = (worker, dir.path());
        let (_end, _reading, mut tern_writing) =
            linked_having_said(&skiff, kept, &["lane01"]).await;
        let since = now() - 3_000;
        says(&mut tern_writing, &[away(since, &["lane01"])]).await;
        says(&mut tern_writing, &[have_naming_none()]).await;
        minutes_pass(&skiff, &mut tern_writing, 3).await;
        assert!(
            standing(&skiff, "lane01") && skiff.gone().is_empty(),
            "a session an away named was let go by a Have that left it out (a worker's \
             link: {worker}): {:?}",
            skiff.gone()
        );
        assert_eq!(
            out_since(&skiff, "lane01"),
            Some(since),
            "its mark, the Have said (a worker's link: {worker})"
        );

        says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
        passes(&skiff, &mut tern_writing, HELD / 2, "later").await;
        time_passes(HELD / 2 + LOOK_EVERY * 2).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
    }
}

// A return past the minute is the measure the minute is sized by,
// so the line that says one says what held the end, the minute it
// outlasted, and how far past that minute the return came.
#[tokio::test(start_paused = true)]
async fn a_return_past_a_backs_minute_is_said_against_the_minute_it_was_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
    let since = now();
    says(&mut tern_writing, &[away(since, &["lane01"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    passes(&skiff, &mut tern_writing, HELD + LOOK_EVERY * 3, "sentinel").await;
    until(&skiff, |store| !standing(store, "lane01")).await;

    says(&mut tern_writing, &[present("lane01")]).await;
    until(&skiff, |store| standing(store, "lane01")).await;
    let line = said_holding("so it went and came back").await;
    assert!(
        line.contains(
            "tern's node answered it again saying nothing of lane01, which said its presence "
        ),
        "what held the end it outlasted: {line}"
    );
    let numbers: Vec<u128> = (line.split(' '))
        .filter_map(|word| word.parse().ok())
        .collect();
    let [took, past, held] = numbers[..] else {
        panic!("how long it took, how far past its minute, and the minute: {line}");
    };
    assert_eq!(
        (
            u128::from(HELD.as_secs()),
            took.checked_sub(HELD.as_millis())
        ),
        (held, Some(past)),
        "the minute it outlasted, and how far past it the return came: {line}"
    );
}

// Word of a node away or back whose body this end can't read is
// one no ask waits on. A link ended for it would be made again
// and ended again by the same word, so it is let go and the link
// stands, carrying all else, and the log says each kind once.
#[tokio::test(start_paused = true)]
async fn word_of_a_node_away_or_back_that_cant_be_read_is_let_go_and_the_link_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
    let before = crate::lines::said().len();

    // One whose words are of the wrong kind, one with no body's
    // shape, and one that leaves a word out, the first and the
    // last naming a session the link keeps.
    let unread = [
        r#"{"Away":{"since":"soon","sessions":["lane01"]}}"#,
        r#"{"Back":7}"#,
        r#"{"Away":{"sessions":["lane01"]}}"#,
        "",
    ]
    .join("\n");
    (tern_writing.write_all(unread.as_bytes()).await).expect("the far end speaks");
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    assert_eq!(
        out_since(&skiff, "lane01"),
        None,
        "the mark on a session of a link that said three such words"
    );
    let said = said_past(before, "whose body this node can't read");
    let [away, back] = &said[..] else {
        panic!("a line for each kind, two of the three being one kind: {said:?}");
    };
    assert!(
        away.ends_with(
            "\"tern\" sent a frame \"Away\" whose body this node can't read; nothing waits on \
             one, so each such is let go and the link stands, and what it says of its node \
             is not acted on"
        ) && back.contains("\"tern\" sent a frame \"Back\" whose body"),
        "the two lines: {said:?}"
    );
}

// An away is the other end's word of its own node's sessions, so
// it moves nothing of one its link doesn't keep: another machine's
// session it names, and a name no session has, stand as they
// stood through the away, the answer and the minute after.
#[tokio::test(start_paused = true)]
async fn an_away_moves_nothing_of_a_session_its_link_doesnt_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff.start_elsewhere("far01", "kestrel", json!({"session": "far01"}));
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;
    let before = crate::lines::said().len();

    let since = now();
    says(&mut tern_writing, &[away(since, &["far01", "nobody"])]).await;
    says(&mut tern_writing, &[Frame::Back { at: since + 1 }]).await;
    minutes_pass(&skiff, &mut tern_writing, 2).await;
    assert_eq!(
        (out_since(&skiff, "far01"), out_since(&skiff, "lane01")),
        (None, None),
        "the marks on kestrel's session, which tern named, and on tern's own, which it didn't"
    );
    assert!(
        through(&skiff, "far01", "kestrel") && skiff.gone().is_empty(),
        "kestrel's session, or one of tern's, ended for tern's word: {:?}",
        skiff.gone()
    );
    let fared = said_past(before, "tern's node answered it again saying nothing of ");
    assert!(
        fared.is_empty(),
        "an end was held for a session tern's link doesn't keep, and said so: {fared:?}"
    );
}

// A session an away named whose end the other end says after all
// is ended by that word, held the 20 s any such word is at a home
// node and no longer: the away keeps no end from being said.
#[tokio::test(start_paused = true)]
async fn an_end_said_of_a_session_an_away_named_is_carried_out_as_any_end_said_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let kept = (true, dir.path());
    let (_end, _reading, mut tern_writing) = linked_having_said(&skiff, kept, &["lane01"]).await;

    says(&mut tern_writing, &[away(now(), &["lane01"])]).await;
    its_end_said_is_carried_out_as_any(&skiff, &mut tern_writing, "on its node's answer").await;
}
