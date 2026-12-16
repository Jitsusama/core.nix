//! What the node before this one left of the sessions it held,
//! waited on as this node starts and taken up where none comes
//! back, so the judge counts them.
//!
//! A close is kept in the memory of the node that saw it
//! ([`Closed`]), and a session still connected as its node ends
//! hangs up on nobody. So a node that started held nothing of a
//! hold whose program ran on with nothing presenting in it: on 16
//! December 2026 a machine took a new build 40 seconds after such a
//! close, its node began again a second and a half after the
//! judgement was due, and the stall ran 110 seconds with no word.
//!
//! What the node before did leave is the presence it wrote: its own
//! word that it presented the session ([`BY_NODE`]), and the hold
//! the session's process ran in, by its wake. So as this node
//! starts it notes each such presence whose hold lies here and is
//! neither parked nor asked to end, and counts from that first
//! sight of its hold running. It writes nothing then: a node begins
//! again under every session of its machine and hears from each
//! within seconds, and until one presents it reads as it did before
//! this, ended, which a line owed it waits on
//! ([`super::super::rouse`]). One whose session presents, or in
//! whose hold another does, or whose hold parks or ends, is waited
//! on no more, and nothing was said of it.
//!
//! Where nothing presents for
//! [`super::judge::NOT_PRESENTING_AFTER`], the presence is taken up
//! as one kept for a parked hold is by its mark
//! ([`Holdings::take_up_kept`]): said again as this process's own,
//! it stands as one whose connection closed at that first sight
//! ([`Closed::unseen`]), so the look that takes it up judges it and
//! tells of it, as of a close this node saw. From there it is any
//! presence that stands: its session takes it over as it presents,
//! and its hold ending or parking lets it go. Whether the node
//! before saw a close or ended with the session connected reads the
//! same here, and is counted the same.
//!
//! Only its judgement is told. This node never saw the session hang
//! up, nor which of a hold's sessions was the one its program
//! starts again, so of one let go as another presents, or as its
//! hold parks, it tells nobody: either notice says a time the
//! session hung up at.
//!
//! They are looked for once a run of the node, at its first look
//! that reads every presence and finds none of them another's
//! still: one whose writer lives is the node before's, on its way
//! out, and is looked at again at the next look, as is what a
//! reading that came up short left out.
//!
//! Known. A stall the node before judged and told is judged and
//! told again by this one, 45 seconds from its start: what was told
//! is kept in a node's memory alone. A session's link tries a node
//! that went again after 1, 3, 7, 15 and 31 seconds and then each
//! 30, so one that finds this node later than 45 seconds from its
//! start is told of, and the word taken back as it presents. One
//! taken up reads as running from then, so a line that landed for
//! it while no node ran counts as taken 30 seconds on, as of any
//! presence that stands, where one yet to present is owed it five
//! minutes. A hold started in a fence in which nothing ever
//! presented leaves no presence, so the node that starts still
//! counts nothing of it ([`Holdings::sees_unnamed`]).

use std::collections::HashSet;

use serde_json::Value;

use super::super::stands::{read_all, this_boots, wakes};
use super::super::{BY_NODE, Holdings, by_node, holding};
use super::Closed;
use super::judge::Counted;
use crate::node::Shared;
use crate::store::{Presence, Store};

/// A presence the node before this one left for a hold that runs,
/// counted from this node's first sight of it.
struct Left {
    session: String,
    wake: String,
    counted: Counted,
}

/// What the judge keeps of the presences the node before left.
#[derive(Default)]
pub(super) struct Before {
    /// Whether they were looked for, which is done once a run.
    looked: bool,
    /// Each found in whose hold nothing has presented since.
    left: Vec<Left>,
}

impl Before {
    /// The count of each still waited on, by its hold's wake.
    pub(super) fn counts(&self) -> impl Iterator<Item = (String, Counted)> + '_ {
        (self.left.iter()).map(|one| (one.wake.clone(), one.counted))
    }
}

/// The wake of the hold `one` names, where it is a presence the
/// node before this one may have left standing for a hold among
/// `living`: this machine's, kept by a node as its own in this
/// boot, and saying neither an end nor a park, which is its hold's
/// program's to wake or a mark's to take up.
fn left<'a>(one: &'a Presence, living: &HashSet<String>) -> Option<&'a str> {
    let body = &one.body;
    let said = |field: &str| body.get(field).and_then(Value::as_str);
    let kept = one.elsewhere.is_none()
        && body.get(BY_NODE) == Some(&Value::Bool(true))
        && body.get("ended").is_none_or(Value::is_null)
        && said("state") != Some("parked")
        && this_boots(body);
    said("wake").filter(|wake| kept && living.contains(*wake))
}

impl Holdings {
    /// Waits on each presence the node before this one left for a
    /// hold that runs ([`left`]), noted as this node starts, until
    /// its session presents, another does in its hold, or that hold
    /// parks or ends; and stands a connection for each whose count
    /// is over, which the look that called this then judges. A
    /// folder of holds that can't be read says nothing of which
    /// run, so nothing is noted, let go or taken up by it.
    pub(in crate::node::worker) fn take_up_left<S: Store>(&self, shared: &Shared<S>) {
        if !crate::hold::can_be_read(&shared.held) {
            return;
        }
        let (living, _) = wakes(&shared.held);
        if !self.lock().judge.before.looked {
            self.notes_left(shared, &living);
        }
        let over: Vec<Left> = {
            let mut held = self.lock();
            let held = &mut *held;
            let holds = |one: &Left| {
                (held.connections.values()).any(|other| {
                    (other.holding.as_ref()).is_some_and(|its| {
                        its.session == one.session
                            || (!other.stands && other.wake.as_deref() == Some(one.wake.as_str()))
                    })
                })
            };
            let waited = std::mem::take(&mut held.judge.before.left);
            let waited = waited.into_iter();
            let waited = waited.filter(|one| living.contains(&one.wake) && !holds(one));
            let (over, waits): (Vec<Left>, Vec<Left>) = waited.partition(|one| one.counted.over());
            held.judge.before.left = waits;
            over
        };
        if over.is_empty() {
            return;
        }
        let reading = shared.store.reading();
        for one in over {
            let found = (reading.presences.iter())
                .find(|other| other.elsewhere.is_none() && other.session == one.session);
            match found {
                Some(found) if !found.lives && left(found, &living) == Some(one.wake.as_str()) => {
                    self.stands_left(shared, found, &one);
                }
                // A reading that came up short says nothing of it.
                None if !read_all(&reading) => self.lock().judge.before.left.push(one),
                _ => {}
            }
        }
    }

    /// Notes each presence the node before this one left for a hold
    /// among `living` that no connection here holds, to be counted
    /// from now: once a run, at the first look that leaves none to
    /// look at again.
    fn notes_left<S: Store>(&self, shared: &Shared<S>, living: &HashSet<String>) {
        let reading = shared.store.reading();
        let mut again = !read_all(&reading);
        let mut held = self.lock();
        let held = &mut *held;
        for one in &reading.presences {
            let Some(wake) = left(one, living) else {
                continue;
            };
            let holds = |session: &str| {
                (held.connections.values())
                    .any(|other| (other.holding.as_ref()).is_some_and(|its| its.session == session))
            };
            let noted = (held.judge.before.left.iter()).any(|left| left.session == one.session);
            if noted || holds(&one.session) {
                continue;
            }
            if one.lives {
                again = true;
                continue;
            }
            held.judge.before.left.push(Left {
                session: one.session.clone(),
                wake: wake.to_owned(),
                counted: Counted::now(),
            });
        }
        held.judge.before.looked = !again;
    }

    /// Stands a connection for `one`, whose count is over and whose
    /// presence `found` the store still holds as the node before
    /// left it: said again as this process's own, it is this node's
    /// to judge and to let go.
    fn stands_left<S: Store>(&self, shared: &Shared<S>, found: &Presence, one: &Left) {
        let session = one.session.as_str();
        let Ok((holding, _)) = holding::judged(&found.body) else {
            return;
        };
        let body = by_node(Value::clone(&found.body));
        if let Err(error) = shared.store.put_own_presence(session, &body) {
            said!(
                "the presence the node before this one left of {session} for a hold that \
                 still runs isn't taken up: {error}"
            );
            return;
        }
        let id = self.open((0, None));
        if let Some(connection) = self.lock().connections.get_mut(&id) {
            connection.holding = Some(holding);
            connection.wake = Some(one.wake.clone());
            connection.stands = true;
            connection.closed = Some(Closed::unseen(Some(one.counted)));
        }
        said!(
            "a worker's presence of {session}, left by the node before this one, stands \
             again: nothing has presented in the hold it ran in since this node started"
        );
    }
}
