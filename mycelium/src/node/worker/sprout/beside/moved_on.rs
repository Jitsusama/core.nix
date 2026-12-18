//! Where a lane a cell sprouted stands once a carry moved its
//! session, for the end and the carry its starter asks and for the
//! read that tells the cell its lanes.
//!
//! A cell ends a lane by the id its sprout was answered, and this
//! node's book says which machine that hold began on. The lane's
//! session doesn't stay there: its machine is emptied and the
//! session carried to another, where it stands in a hold this book
//! kept no start of, and the machine it left holds nothing as the id
//! asked, or is stopped and answers nothing.
//!
//! The book's line of the start keeps the sessions that named its
//! hold ([`crate::node::starts::Kept::session`]), so this node
//! finds the lane by what it hears of them
//! ([`heard`]): those it hears all standing in one hold, on a
//! machine that is neither the one the lane began on nor this one,
//! is the lane moved, and the end is asked of the machine and the
//! hold it is heard in ([`stands_now`]). That machine's answer is
//! kept as the end of the hold asked there and of the lane as the
//! book names it, by the machine it began on and the id its sprout
//! was answered, so its cell is told the lane no more. An end that
//! went to the link to that machine unanswered is kept as asked of
//! both the same way ([`asks_end`]), so the cell is told when it
//! was asked whether or not the lane is heard there still. Until it
//! ends the cell is told the lane on the machine it is heard on,
//! with the address of the one session listed in the hold heard
//! there ([`super::super::lanes`]). A lane heard in another hold on
//! the machine it began on was begun again there, and that
//! machine's node follows it from the id asked by what it alone
//! keeps; one heard here is ended as this node ends its own. Each
//! of those is a presence's own word, so it only says where to ask:
//! the machine asked ends the hold by its own book and its own
//! hearing of where the starter stands
//! ([`crate::node::Shared::arrived_started_by`]), and refuses any
//! other. Two of the start's sessions heard in two holds are
//! followed to neither, and a hold heard that is no id is no hold
//! to ask of: the end goes where the book says the lane began, as
//! it did before.

use crate::hold::end::Asker;
use crate::hold::is_an_id;
use crate::node::Shared;
use crate::node::ended::Unended;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::Response;

/// The machine and the hold the lane begun on `on` is heard in now
/// among `sessions`, where a carry moved it ([`self`]), by the
/// sessions `kept` its start's line keeps as naming its hold; none
/// where they are heard in no hold or in more than one, and where
/// the one is on the machine the lane began on or on `here`, this
/// one. It says nothing in the log.
pub(in crate::node::worker::sprout) fn heard<'a>(
    sessions: &'a [Session],
    kept: &[String],
    on: &str,
    here: &str,
) -> Option<(&'a str, &'a str)> {
    let its = |one: &&Session| one.state != State::Ended && kept.contains(&one.id);
    let mut heard: Vec<(&str, &str)> = (sessions.iter().filter(its))
        .filter_map(|one| Some((one.machine.as_str(), one.held.as_deref()?)))
        .collect();
    heard.sort_unstable();
    heard.dedup();
    let [(machine, there)] = heard.as_slice() else {
        return None;
    };
    let moved = *machine != on && *machine != here && is_an_id(there);
    moved.then_some((*machine, *there))
}

/// The machine and the hold this node hears the session of the lane
/// begun on `on` as `held` stand in now, among `sessions`, where a
/// carry moved it ([`heard`]). The log says where its starter's ask
/// goes in place of where it began.
pub(super) fn stands_now<S: Store>(
    shared: &Shared<S>,
    sessions: &[Session],
    (on, held): (&str, &str),
) -> Option<(String, String)> {
    let start = shared.starts.started(held, on)?;
    let (machine, there) = heard(sessions, &start.session, on, &shared.machine)?;
    said!(
        "the lane begun on {on} as {held} is heard on {machine:?} as {there}, so what its \
         starter asks of it is asked of that machine"
    );
    Some((machine.to_owned(), there.to_owned()))
}

/// Asks `on` to end the hold `ends` for `by`, as
/// [`Shared::ask_end`] does. Where that is the hold a carry moved a
/// lane to, the lane begun on `began` as `held`, and the end went
/// to the link unanswered, the asking is kept of the lane as the
/// book names it too: the hold asked is one the book names nothing
/// of, so the cell would else be told that lane with no word that
/// its end was asked once it is heard there no more.
pub(super) async fn asks_end<S: Store>(
    shared: &Shared<S>,
    (on, ends): (&str, &str),
    (began, held): (Option<&str>, &str),
    by: Asker,
) -> Result<Response, Unended> {
    let asked = jiff::Timestamp::now();
    let answered = shared.ask_end(on, ends, by).await;
    if let (Err(Unended::Unanswered(unsent)), Some(began)) = (&answered, began)
        && unsent.sent
    {
        shared.lost.asked_end(began, held, asked);
    }
    answered
}
