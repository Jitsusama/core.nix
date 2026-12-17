//! The end a fetch reached: the process a pinned key's `bulk` ask
//! started, whose stream opened by asking it to send. It sends as
//! the sending end does ([`Sending`]), over the key's stream, and
//! the end that dialled lands.
//!
//! A machine that can't be dialled can't be sent to, as a person's
//! own machine can't by the workers a provider lent it: it dials
//! them and fetches. What a key may be sent so is what a send would
//! have sent it and nothing more: the parts a done file in this
//! machine's own handover names, and only where the carry that
//! wrote it is marked as going to the machine the key proved
//! ([`goes_to`]). A carry is marked so by its node, once its judge
//! of what leaves a machine let it be made, so a fetch passes that
//! judge and no rule of its own. Whatever is unlike is refused in
//! one sentence, which tells the asker nothing of what is held.

use std::io;

use tokio::io::{AsyncRead, AsyncWrite};

use super::going::goes_to;
use super::ground::{Folder, Ground};
use super::lines::{self, Fetch, Served};
use super::refusals;
use super::sending::{Over, Sending};
use crate::carry::through::short_host;

/// Serves the fetch `from` asked, the machine a pinned key proved,
/// over its stream: sends each part on `writing` as the answers on
/// `reading` ask for it, until all lie landed there, one is given
/// up, or the stream ends.
///
/// # Errors
///
/// When the refusal of a fetch can't be written. A stream that ends
/// midway is no error: the next fetch goes on from what is staged
/// where it lands.
pub(super) async fn serve(
    ground: &impl Ground,
    from: &str,
    fetch: &Fetch,
    reading: impl AsyncRead + Unpin,
    mut writing: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let Some(mut sending) = going(ground, from, fetch) else {
        let here = short_host(ground.here());
        let why = refusals::no_carry_going(here, from, &fetch.session);
        return lines::write(&mut writing, &Served::Refused(why)).await;
    };
    said!(
        "{from} fetches the parts of {} of {} over a bulk stream",
        fetch.session,
        fetch.quest
    );
    if sending.over(reading, &mut writing, || {}).await == Over::Refused
        && let Some(why) = sending.refused()
    {
        // Said in case the words are this end's own, so the end
        // that fetched knows why no more comes. One that refused
        // the part itself has ended its stream, and reads nothing.
        let _ = lines::write(&mut writing, &Served::Refused(why)).await;
    }
    Ok(())
}

/// What `fetch` is served, asked by `from`: the parts of its session
/// that this machine's own done file names, where the carry that
/// wrote it is marked as going to `from`. None where anything is
/// unlike.
fn going(ground: &impl Ground, from: &str, fetch: &Fetch) -> Option<Sending> {
    if !fetch.shaped() {
        return None;
    }
    let here = short_host(ground.here());
    let scratch = Folder::at(ground.scratch()).ok()?;
    let quest = scratch.within(&fetch.quest).ok()?;
    if !goes_to(&quest, here, &fetch.session, from) {
        return None;
    }
    Sending::of(ground, from, &fetch.quest, &fetch.session).ok()
}
