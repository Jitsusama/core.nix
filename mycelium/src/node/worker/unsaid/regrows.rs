//! The node's own regrow of a session its judge found not presenting,
//! asked once that session's program is shown to stand still.
//!
//! The judge says a hold's program runs with nothing presenting in
//! it ([`super::judge`]), and says no more: a pi that reads a long
//! log is so too, and ending it would lose a start that was about to
//! come. What tells the two apart is what the program does. One that
//! stands at a question on a terminal nobody has uses no processor:
//! measured, a pi so standing took 0.35 s of it to reach the
//! question and none in the 75 s after. One that is
//! starting reads and runs.
//!
//! So from the judgement the node counts the processor time of the
//! hold's program and of every process below it, as the kernel keeps
//! it ([`used_now`]), at each look it makes. Where that has moved by no
//! more than [`STILL_MOST`] over [`STILL_FOR`], the program is not
//! starting, and the node asks the regrow any cell could
//! ([`Shared::regrow`]), naming the hold it judged, so one that holds
//! the session no longer is ended by nothing. Where it keeps moving,
//! or is another program by then, the count begins again from each
//! move, and no bound ends it: the node ends no hold whose program
//! uses the processor, whichever of the judge's two bounds judged it
//! ([`super::works`]). A machine whose kernel says no such time, as
//! one with no `/proc`, shows nothing still, so there no node regrows
//! anything of itself.
//!
//! It is asked once a judgement, and nothing asks again: a regrow
//! refused, as of a session that ended itself or one regrown three
//! times within the hour, is said in the log and left there. What is
//! watched is forgotten as its session's record says it is not
//! presenting no more, so a hold that presents, parks or ends is
//! watched no longer.
//!
//! Known. A hold a terminal is joined to is regrown as any other: a
//! window left open on a session is no word that someone reads it.

use std::collections::HashMap;
use std::path::Path;

use tokio::time::Instant;

use super::super::Holdings;
use super::works::{STILL_FOR, STILL_MOST, used_now};
use crate::node::Shared;
use crate::node::regrown::Asks;
use crate::store::Store;

/// A session the judge found not presenting, watched until its
/// regrow is asked.
struct Watched {
    session: String,
    /// When its hold's program was last seen to move, which program
    /// that was and what it had used by then.
    used: Option<(Instant, u32, u64)>,
    asked: bool,
}

impl Watched {
    /// Why its regrow is asked now, where it is: its program, by its
    /// number, has `used` this much by now, as far as the kernel
    /// says.
    fn due(&mut self, used: Option<(u32, u64)>) -> Option<String> {
        let now = Instant::now();
        if self.asked {
            return None;
        }
        let still = (self.used.zip(used)).filter(|((_, program, was), (now, is))| {
            program == now && is.abs_diff(*was) <= STILL_MOST
        });
        let Some(((since, _, was), (_, is))) = still else {
            self.used = used.map(|(program, is)| (now, program, is));
            return None;
        };
        let over = now.duration_since(since);
        if over < STILL_FOR {
            return None;
        }
        self.asked = true;
        Some(format!(
            "its program used {} clock ticks of processor in the last {} s, so it is \
             starting nothing",
            is.abs_diff(was),
            over.as_secs()
        ))
    }

    /// When it is next looked at: once its program has stood still
    /// for [`STILL_FOR`], where a count of that runs.
    fn next(&self) -> Option<Instant> {
        let (since, ..) = self.used.filter(|_| !self.asked)?;
        Some(since + STILL_FOR)
    }
}

/// Each session the judge found not presenting whose regrow the node
/// may ask, by its hold's wake.
#[derive(Default)]
pub(in crate::node::worker) struct Regrows {
    watched: HashMap<String, Watched>,
}

impl Regrows {
    /// When the earliest of them is next looked at.
    pub(super) fn next(&self) -> Option<Instant> {
        self.watched.values().filter_map(Watched::next).min()
    }
}

impl Holdings {
    /// Watches each session the judge says is not presenting, as a
    /// look is made, and asks the regrow of each whose program is
    /// shown not to be starting, as this file opens by saying.
    /// Nothing is read of the kernel where none is watched.
    pub(in crate::node::worker) fn regrows_still<S: Store>(&self, shared: &Shared<S>) {
        let said: Vec<(String, String)> = (self.lock().connections.values())
            .filter(|one| one.stands)
            .filter(|one| one.closed.is_some_and(|closed| closed.found().is_some()))
            .filter_map(|one| Some((one.wake.clone()?, one.holding.as_ref()?.session.clone())))
            .collect();
        if said.is_empty() {
            self.lock().judge.regrows.watched.clear();
            return;
        }
        let used = used_now(shared);
        let seen: Vec<_> = (said.into_iter())
            .map(|(wake, session)| {
                let used = used(&wake);
                (wake, session, used)
            })
            .collect();
        let due: Vec<(String, String, String)> = {
            let mut held = self.lock();
            let watched = &mut held.judge.regrows.watched;
            watched.retain(|wake, one| {
                (seen.iter()).any(|(lies, session, _)| lies == wake && *session == one.session)
            });
            (seen.into_iter())
                .filter_map(|(wake, session, used)| {
                    let one = watched.entry(wake.clone()).or_insert_with(|| Watched {
                        session: session.clone(),
                        used: None,
                        asked: false,
                    });
                    Some((wake, session, one.due(used)?))
                })
                .collect()
        };
        for (wake, session, why) in due {
            let Some(held) = (Path::new(&wake).file_stem())
                .and_then(std::ffi::OsStr::to_str)
                .map(str::to_owned)
            else {
                continue;
            };
            asks(shared, session, held, &why);
        }
    }
}

/// Asks the regrow of `session`, judged not presenting in the hold
/// `held`, as this node itself, for `why`, and says in the log what
/// came of it where it came to nothing: the regrow says one that
/// was made.
fn asks<S: Store>(shared: &Shared<S>, session: String, held: String, why: &str) {
    let shown = session.escape_debug().to_string();
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        said!("this node regrows {shown} of none of its own: nothing runs to ask it in");
        return;
    };
    said!("this node asks the regrow of {shown}, not presenting in the hold {held}: {why}");
    let shared = shared.clone();
    runtime.spawn(async move {
        if let Err(refused) = shared.regrow(&session, Some(&held), Asks::Node).await {
            said!("this node's own regrow of {shown} came to nothing: {refused}");
        }
    });
}
