//! How long a machine's sessions are held for their return: the
//! minute a home node holds each session a worker's Have left
//! unnamed, and the two minutes and two looks a stub told of a
//! session out of reach stands.

use super::*;

/// How long a session a Have left unnamed has to say its presence.
const HELD: Duration = Duration::from_secs(60);

/// Tern's link to skiff, a home node, opened anew with a Have that
/// names none of the sessions `left` that its link before said and
/// left standing as it ended.
async fn opened_naming_none_of(
    skiff: &Memory,
    dir: &std::path::Path,
    left: &[&str],
) -> WriteHalf<DuplexStream> {
    let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir);
    says(&mut tern_writing, &opening("tern")).await;
    for session in left {
        says(&mut tern_writing, &[present(session)]).await;
        until(skiff, |store| standing(store, session)).await;
    }
    drop((tern_reading, tern_writing));
    let _ = tern_end.await;
    let (_tern_end, _tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir);
    says(&mut tern_writing, &opening("tern")).await;
    tern_writing
}

// A session tries its node's socket again 1, 3, 7, 15 and 31 s
// after it went and every 30 s from then, so one whose node
// listens again just past a try says its presence 30 s on. A
// hold shorter than that try ends it at home, to begin again as
// new; held a minute, it stands.
#[tokio::test(start_paused = true)]
async fn a_session_a_have_left_unnamed_stands_where_it_says_its_presence_half_a_minute_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;

    let next_try = Duration::from_secs(30);
    passes(&skiff, &mut tern_writing, next_try, "sentinel").await;
    assert!(
        standing(&skiff, "lane01"),
        "it was let go before its next try at its node's socket: {:?}",
        skiff.gone()
    );
    says(
        &mut tern_writing,
        &[with(present("lane01"), "title", json!("back"))],
    )
    .await;
    until(&skiff, |store| {
        (store.presences().iter()).any(|one| one.session == "lane01" && one.body["title"] == "back")
    })
    .await;
    passes(&skiff, &mut tern_writing, HELD, "later").await;
    assert!(
        standing(&skiff, "lane01"),
        "having said its presence again, it stands past the hold: {:?}",
        skiff.gone()
    );
    assert!(
        !skiff.gone().iter().any(|one| one.session == "lane01"),
        "it never ended at home on the way: {:?}",
        skiff.gone()
    );
}

// One that never says its presence again ended with its node, and
// reads as living for as long as it is held: a minute, and no
// longer than the looks that carry its end out.
#[tokio::test(start_paused = true)]
async fn a_session_a_have_left_unnamed_is_let_go_a_minute_on_and_no_sooner() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;
    let held_from = tokio::time::Instant::now();

    let nearly = HELD.saturating_sub(LOOK_EVERY);
    passes(&skiff, &mut tern_writing, nearly, "sentinel").await;
    assert!(
        standing(&skiff, "lane01"),
        "it was let go inside its minute: {:?}",
        skiff.gone()
    );
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < HELD + LOOK_EVERY * 3,
        "it is let go at a look after its minute: {took:?}"
    );
}

// A return past the hold is the measure the hold is sized by, so
// the line that says one says the hold it outlasted, the minute
// of a session a Have left unnamed, and how far past that minute
// the return came.
#[tokio::test(start_paused = true)]
async fn a_return_past_a_haves_hold_is_said_against_the_minute_it_was_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;

    passes(&skiff, &mut tern_writing, HELD, "sentinel").await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    until(&skiff, |store| standing(store, "lane01")).await;
    let line = said_holding("so it went and came back").await;
    let numbers: Vec<u128> = (line.split(' '))
        .filter_map(|word| word.parse().ok())
        .collect();
    let [took, past, held] = numbers[..] else {
        panic!("how long it took, how far past its hold, and the hold: {line}");
    };
    assert_eq!(
        u128::from(HELD.as_secs()),
        held,
        "the hold it outlasted is the minute a Have's is: {line}"
    );
    assert_eq!(
        took.checked_sub(HELD.as_millis()),
        Some(past),
        "how far past its minute it came back: {line}"
    );
}

// Which hold a session has stays as it first came: a word that
// one a Have left unnamed ended, said inside its minute, neither
// cuts the minute to the 20 s such a word is held nor begins it
// again.
#[tokio::test(start_paused = true)]
async fn a_word_that_a_session_a_have_left_unnamed_ended_moves_nothing_of_its_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;
    let held_from = tokio::time::Instant::now();

    let said_at = Duration::from_secs(10);
    passes(&skiff, &mut tern_writing, said_at, "sentinel").await;
    says(&mut tern_writing, &[ends("lane01")]).await;
    let nearly = HELD.saturating_sub(said_at).saturating_sub(LOOK_EVERY);
    passes(&skiff, &mut tern_writing, nearly, "later").await;
    assert!(
        standing(&skiff, "lane01"),
        "its end, said, cut its minute short: {:?}",
        skiff.gone()
    );
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < HELD + LOOK_EVERY * 3,
        "its end, said, began its minute again: {took:?}"
    );
}

/// What tern, no worker, is told of wren's one session by a store
/// that marked wren out of reach at `since`.
fn told_with_wren_out_of_reach(since: i64) -> stubs::Told {
    let store = Memory::default();
    store.mark_worker("wren", true);
    let said = json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": [],
                      "state": "idle", "at": 1});
    store.start_elsewhere("wren01", "wren", said);
    store::out_of_reach(&store, "wren", since, None, i64::MAX);
    stubs::told(
        &store.presences(),
        "tern",
        false,
        |it| it == "wren",
        |_| true,
    )
}

// A link that drops says nothing of whether its machine's sessions
// still run, so a stub told of one stands a while: a minute for a
// link with the machine to come back, the minute a home node then
// holds each session that link's Have leaves unnamed, and two
// looks, so the stub never ends before the record it is a stub of.
// It is counted from the mark: the time it lapses at is told with
// it, to the millisecond.
#[test]
fn a_stub_of_a_session_out_of_reach_stands_two_minutes_and_two_looks_from_its_mark() {
    let stands = i64::try_from((HELD * 2 + LOOK_EVERY * 2).as_millis()).expect("two minutes");

    let since = now() - 10_000;
    let told = told_with_wren_out_of_reach(since);
    assert!(
        told.stubs.contains_key("wren01"),
        "a stub of a session ten seconds out of reach is told: {told:?}"
    );
    assert_eq!(
        told.lapses,
        Some(since + stands),
        "its stub stands two minutes and two looks from the mark"
    );

    let told = told_with_wren_out_of_reach(now() - stands);
    assert!(
        !told.stubs.contains_key("wren01"),
        "no stub is told past the last moment its session's record could go: {told:?}"
    );
}

// The wait is sized by the longest that one making anew of the
// first worker's link holds its record. Wren's word comes 24 s
// before tern says the session ended; tern's link drops a second
// short of the 20 s that end is held, and the next, which stands
// at the end's time, opens with a Have that leaves the session
// out and so holds it a minute from there. Wren's word waits all
// of that out and is kept as tern's record goes.
#[tokio::test(start_paused = true)]
async fn another_workers_word_waits_out_an_end_said_late_and_held_again_by_a_link_made_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut tern_writing, &opening("tern")).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    until(&skiff, |store| standing(store, "lane01")).await;
    let (_wren_end, _wren_reading, mut wren_writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut wren_writing, &opening("wren")).await;
    says(&mut wren_writing, &[present("lane01"), present("wrens")]).await;
    until(&skiff, |store| standing(store, "wrens")).await;

    passes(&skiff, &mut tern_writing, Duration::from_secs(24), "terns").await;
    says(&mut tern_writing, &[ends("lane01")]).await;
    passes(&skiff, &mut tern_writing, Duration::from_secs(19), "terns2").await;
    drop((tern_reading, tern_writing));
    let _ = tern_end.await;
    let (_tern_end, _tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut tern_writing, &opening("tern")).await;

    let nearly = HELD.saturating_sub(LOOK_EVERY);
    passes(&skiff, &mut wren_writing, nearly, "wrens2").await;
    assert!(
        through(&skiff, "lane01", "tern"),
        "tern's record of it went inside the minute its Have held it"
    );
    passes(&skiff, &mut wren_writing, LOOK_EVERY * 4, "wrens3").await;
    assert!(
        through(&skiff, "lane01", "wren"),
        "wren's word of it was let go before tern's record went"
    );
    let let_go: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("wren spoke for lane01") && line.contains("isn't taken"))
        .collect();
    assert_eq!(
        let_go,
        Vec::<String>::new(),
        "no line says wren's word of it was let go"
    );
}

// A session carried from tern to wren comes up on wren while
// tern's record of it stands, so wren's word of it waits for that
// record to go. Where tern's link is made anew around the carry,
// its Have holds the session its minute, and wren's word waits
// that minute out: let go inside it, the session would be held
// through nobody, since an idle session says its presence once.
#[tokio::test(start_paused = true)]
async fn another_workers_word_of_a_session_a_have_left_unnamed_is_kept_as_its_hold_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_wren_end, _wren_reading, mut wren_writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut wren_writing, &opening("wren")).await;
    says(&mut wren_writing, &[present("wrens")]).await;
    until(&skiff, |store| standing(store, "wrens")).await;
    let _tern_writing = opened_naming_none_of(&skiff, dir.path(), &["lane01"]).await;

    says(&mut wren_writing, &[present("lane01")]).await;
    passes(&skiff, &mut wren_writing, HELD, "wrens2").await;
    until(&skiff, |store| through(store, "lane01", "wren")).await;
    let let_go: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("wren spoke for lane01") && line.contains("isn't taken"))
        .collect();
    assert_eq!(
        let_go,
        Vec::<String>::new(),
        "wren's word of it is kept, and no line says it was let go"
    );
}

// No end keeps what a presence says its node holds its session
// stuck on: one that bears it is kept as one that says none, its
// body gaining no key by it and the store told no such word.
#[tokio::test(start_paused = true)]
async fn a_presence_that_says_its_session_stuck_is_kept_as_one_that_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, _reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut tern_writing, &opening("tern")).await;
    says(&mut tern_writing, &[present("lane01")]).await;
    let stuck = json!({"Presence": {
        "session": "lane02",
        "body": {"session": "lane02"},
        "stuck": {"why": "its turn ended on a question", "since": 1_000, "by": "node"},
    }});
    let mut line = stuck.to_string();
    line.push('\n');
    (tern_writing.write_all(line.as_bytes()).await).expect("the far end speaks");
    until(&skiff, |store| standing(store, "lane02")).await;

    let kept = skiff.presences();
    let fields = |session: &str| -> Vec<String> {
        let one = (kept.iter().find(|one| one.session == session)).expect("the session stands");
        let body = one
            .body
            .as_object()
            .expect("a presence's body is an object");
        body.keys().cloned().collect()
    };
    assert_eq!(
        fields("lane02"),
        fields("lane01"),
        "the keys of the body skiff keeps of the one said stuck, and of the one said \
         without: {kept:?}"
    );
    let reading = skiff.reading();
    assert!(
        !reading.stuck.contains_key("lane02"),
        "what skiff's store reads the session stuck on: {:?}",
        reading.stuck
    );
}

// An end is owed word that the other end's node is away, or back,
// only where its hello says `away`, and this build's says it reads
// neither. Such a word sent all the same is let go: the session it
// names stands as it stood, with no mark that it is out of reach,
// and the log says so once a link, however many come, by what the
// kind that came first says: no look that falls due after marks
// the session, and the link's end says no line more.
#[tokio::test(start_paused = true)]
async fn word_of_a_node_away_sent_to_an_end_that_reads_none_is_let_go_and_said_once() {
    let away = json!({"Away": {"since": 1_000, "sessions": ["lane01"]}});
    let back = json!({"Back": {"at": 2_000}});
    for (words, kind, clause) in [
        ([&away, &back, &away], "Away", "answers it no more"),
        ([&back, &away, &back], "Back", "answers it again"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (end, reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[present("lane01")]).await;
        until(&skiff, |store| standing(store, "lane01")).await;

        let before = crate::lines::said().len();
        for word in words {
            let mut line = word.to_string();
            line.push('\n');
            (tern_writing.write_all(line.as_bytes()).await).expect("the far end speaks");
        }
        passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;

        let kept = skiff.presences();
        let lane = (kept.iter().find(|one| one.session == "lane01")).expect("lane01 stands");
        assert_eq!(
            lane.unreachable_since,
            None,
            "the mark on the session an away named, {kind} having come first: {:?}",
            skiff.gone()
        );
        drop((reading, tern_writing));
        let _ = end.await;
        let said = said_past(before, "tern sent a frame");
        assert_eq!(
            said.len(),
            1,
            "how often skiff's log says it let such a word go, three having come: {said:?}"
        );
        let wanted = format!(
            "tern sent a frame {kind}, which says its node {clause}, and skiff's hello said \
             it reads no such frame: this one is let go, as is each Away or Back after it, \
             and no session of tern's is held out of reach for it. What mends it is tern's \
             end taking a build that sends neither to an end whose hello says no `away`, \
             which is for whoever keeps tern to bring about."
        );
        assert!(
            said[0].ends_with(&wanted),
            "skiff's line, {kind} having come first: {said:?}"
        );
    }
}
