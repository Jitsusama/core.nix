//! Where a lane a cell sprouted stands once a carry moved its
//! session, for the end and the carry its starter asks.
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
//! ([`stands_now`]): those it hears all standing in one hold, on a
//! machine that is neither the one the lane began on nor this one,
//! is the lane moved, and the end is asked of the machine and the
//! hold it is heard in. That machine's answer is kept as the end of
//! the hold asked there and of the lane as the book names it, by
//! the machine it began on and the id its sprout was answered, so
//! its cell is told the lane no more. A lane heard in another hold on the machine
//! it began on was begun again there, and that machine's node
//! follows it from the id asked by what it alone keeps; one heard
//! here is ended as this node ends its own. Each of those is a presence's own word, so it only
//! says where to ask: the machine asked ends the hold by its own
//! book and its own hearing of where the starter stands
//! ([`crate::node::Shared::arrived_started_by`]), and refuses any
//! other. Two of the start's sessions heard in two holds are
//! followed to neither, and a hold heard that is no id is no hold
//! to ask of: the end goes where the book says the lane began, as
//! it did before.

use crate::hold::is_an_id;
use crate::node::Shared;
use crate::record::{Session, State};
use crate::store::Store;

/// The machine and the hold this node hears the session of the lane
/// begun on `on` as `held` stand in now, among `sessions`, where a
/// carry moved it ([`self`]); none where the sessions the start's
/// line keeps are heard in no hold or in more than one, and where
/// the one is on the machine the lane began on or on this one.
/// The log says where its starter's ask goes in place of where it
/// began.
pub(super) fn stands_now<S: Store>(
    shared: &Shared<S>,
    sessions: &[Session],
    (on, held): (&str, &str),
) -> Option<(String, String)> {
    let start = shared.starts.started(held, on)?;
    let its = |one: &&Session| one.state != State::Ended && start.session.contains(&one.id);
    let mut heard: Vec<(&str, &str)> = (sessions.iter().filter(its))
        .filter_map(|one| Some((one.machine.as_str(), one.held.as_deref()?)))
        .collect();
    heard.sort_unstable();
    heard.dedup();
    let [(machine, there)] = heard.as_slice() else {
        return None;
    };
    if *machine == on || *machine == shared.machine || !is_an_id(there) {
        return None;
    }
    said!(
        "the lane begun on {on} as {held} is heard on {machine:?} as {there}, so what its \
         starter asks of it is asked of that machine"
    );
    Some(((*machine).to_owned(), (*there).to_owned()))
}
