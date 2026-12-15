//! How long a machine's sessions are held for their return: the
//! minute a home node holds each session a worker's Have left
//! unnamed, and the two minutes and two looks a stub told of a
//! session out of reach stands.

use super::*;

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
