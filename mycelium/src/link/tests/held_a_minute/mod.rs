//! How long a machine's sessions are held for their return: the
//! minute a home node holds each session a worker's Have left
//! unnamed, the two minutes and two looks a stub told of a
//! session out of reach stands, and what an end holds of the
//! sessions the other end's node kept while that node is away,
//! and for the minute after it answers again; and, of a session
//! carried from one worker to another, whose word of it is held
//! for the other's.

use super::*;

mod away;
mod made_anew;
mod moved;
mod said_since;
mod unnamed;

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

/// Tern's link to skiff, a home node where tern is a `worker` and
/// any other end where not, over which tern has said the presence
/// of each of `sessions` and skiff keeps them.
async fn linked_having_said(
    skiff: &Memory,
    (worker, dir): (bool, &std::path::Path),
    sessions: &[&str],
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
) {
    let (end, reading, mut tern_writing) = home_over(skiff.clone(), worker, dir);
    says(&mut tern_writing, &opening("tern")).await;
    for session in sessions {
        says(&mut tern_writing, &[present(session)]).await;
        until(skiff, |store| standing(store, session)).await;
    }
    (end, reading, tern_writing)
}

/// Tern's word that its node answers it no more since `since`,
/// having kept each of `sessions` present.
fn away(since: i64, sessions: &[&str]) -> Frame {
    let sessions = sessions.iter().map(|&session| session.to_owned()).collect();
    Frame::Away { since, sessions }
}

/// A link's end and what it reads, which a case holds so that the
/// link stands for as long as the case runs.
type HeldLink = (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
);

/// Tern's link as [`linked_having_said`] makes it, over which tern
/// has then said that its node answers it no more, having kept
/// each of `sessions`: what holds the link, what tern says over,
/// and since when it said its node went, which is now.
async fn gone_having_said(
    skiff: &Memory,
    kept: (bool, &std::path::Path),
    sessions: &[&str],
) -> (HeldLink, WriteHalf<DuplexStream>, i64) {
    let (end, reading, mut tern_writing) = linked_having_said(skiff, kept, sessions).await;
    let since = now();
    says(&mut tern_writing, &[away(since, sessions)]).await;
    ((end, reading), tern_writing, since)
}

/// Tern says over `writing` that lane01 ended, and skiff carries
/// that end out as it does any end said: held the 20 s such a word
/// is held and gone within a few looks of them, where a case would
/// else have it wait `on` what holds a session longer.
async fn its_end_said_is_carried_out_as_any(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    on: &str,
) {
    says(writing, &[ends("lane01")]).await;
    let held_from = tokio::time::Instant::now();
    let nearly = ENDS_AFTER.saturating_sub(LOOK_EVERY);
    passes(skiff, writing, nearly, "sentinel").await;
    assert!(
        standing(skiff, "lane01"),
        "its end, said, was carried out inside the 20 s such a word is held: {:?}",
        skiff.gone()
    );
    time_passes(LOOK_EVERY * 3).await;
    until(skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < ENDS_AFTER + LOOK_EVERY * 4,
        "its end, said, waited {on}: {took:?}"
    );
}

/// Tern's Have that names no session as living.
fn have_naming_none() -> Frame {
    Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    }
}

/// Since when `store` reads `session` as out of reach, if it does.
fn out_since(store: &Memory, session: &str) -> Option<i64> {
    let kept = store.presences();
    let one = kept.iter().find(|one| one.session == session);
    one.and_then(|one| one.unreachable_since)
}

/// Lets `minutes` pass over the link `writing` says to, a minute
/// at a time with a session said after each, so the link hears
/// its far end all the while. Each such session is named by its
/// minute, so this is called once a store.
async fn minutes_pass(store: &Memory, writing: &mut WriteHalf<DuplexStream>, minutes: u32) {
    for minute in 0..minutes {
        passes(store, writing, HELD, &format!("minute{minute}")).await;
    }
}
