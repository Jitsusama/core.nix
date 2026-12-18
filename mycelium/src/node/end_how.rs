//! How the hold a session ended in ended, for the record of every
//! end ([`super::ended::every`]).
//!
//! Until 11 December 2026 an end said that its session ended and
//! when, and nothing of how: one whose program fell over read as one
//! its person closed. The holder keeps how each hold ended for a
//! week ([`crate::hold::outcome`]), so at each look that keeps the
//! ends the node gives each end noted with no how the outcome of the
//! hold it knows the session last stood in, and says which way it
//! knew that hold:
//!
//! - its place, where this machine's sessions run as another account than
//!   the node's and it keeps places ([`super::ended::seats`]);
//! - the hold it last saw the session running in as its own, where
//!   sessions have no places ([`super::ended::lost`]), which a node started
//!   since doesn't know;
//! - where it knows neither, the newest hold begun before the end
//!   was noted whose command takes the session up
//!   ([`crate::hold::turn::resumes`]): a command is what its starter
//!   typed, so this is the weakest and is asked last.
//!
//! Where it knows the hold, that hold's outcome is the only one
//! taken, and none is where that outcome isn't kept: its hold lives
//! yet, or ended longer ago than outcomes are kept. A conversation a
//! host runs ended in no hold of its own, so nothing is said of how
//! one ended, whichever hold its presence or a command names. What
//! an end says once it keeps, and it is asked of no more.
//!
//! An end no outcome is found for is asked of at every look for a
//! week, so a look reads each kept outcome's command once, the
//! first time an end needs it, however many ends ask
//! ([`taken_up`]).

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use super::Shared;
use super::ended::every::Ending;
use super::ended::every::how::{self, COMMAND, SEAT, SEEN};
use crate::hold::outcome::Outcome;
use crate::hold::turn;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Gives each end kept with no how the one this node knows of
    /// it among `over`, the outcomes kept here, once the look at
    /// `now` has kept the ends as `looked` says: whether anything
    /// told of the ends moved, by that look or by a how given, and
    /// how the file's writing went. Nothing is given after a look
    /// that couldn't write, which the next look tries again.
    pub(super) fn hows_kept(
        &self,
        looked: io::Result<bool>,
        (sessions, over): (&[Session], &[Outcome]),
        now: jiff::Timestamp,
    ) -> (bool, io::Result<()>) {
        let moved = match looked {
            Ok(moved) => moved,
            Err(error) => return (false, Err(error)),
        };
        let hosted: HashSet<&str> = (sessions.iter())
            .filter(|one| one.machine == self.machine)
            .filter(|one| {
                let host = one.presence.get("hosted");
                host.is_some_and(serde_json::Value::is_object)
            })
            .map(|one| one.id.as_str())
            .collect();
        let named = OnceCell::new();
        let how = |session: &str, since: jiff::Timestamp| {
            (!hosted.contains(session))
                .then(|| self.how_of(session, since, (over, &named)))
                .flatten()
        };
        let (given, written) = self.ends.take_hows(now, &how);
        (moved || given, written)
    }

    /// How the hold `session` ended in did, by the outcomes `over`,
    /// its end noted at `since`; none where no outcome among them is
    /// that hold's. `named` is [`taken_up`] of them, made here the
    /// first time it is needed.
    fn how_of<'a>(
        &self,
        session: &str,
        since: jiff::Timestamp,
        (over, named): (&'a [Outcome], &OnceCell<HashMap<String, Vec<&'a Outcome>>>),
    ) -> Option<Ending> {
        // Each says who asked its end, where this node kept that.
        let of = |its: &Outcome, from| Ending::of(its, from).asked_by(&self.held, its);
        if self.launches_as.is_some() {
            if let Some((hold, hosted)) = self.in_holds.hold_of(session) {
                let its = over.iter().find(|outcome| outcome.id == hold);
                return its.filter(|_| !hosted).map(|its| of(its, SEAT));
            }
        } else {
            let holds = self.lost.held_in(session);
            if !holds.is_empty() {
                let own = |outcome: &&Outcome| holds.contains(&(outcome.id.clone(), true));
                return how::newest(over.iter().filter(own)).map(|its| of(its, SEEN));
            }
        }
        let before = |outcome: &&Outcome| {
            (outcome.since.parse::<jiff::Timestamp>()).is_ok_and(|began| began <= since)
        };
        let takes_up = |outcome: &&Outcome| turn::resumes(&outcome.command, session);
        let may = named.get_or_init(|| taken_up(over)).get(session)?;
        how::newest(may.iter().copied().filter(takes_up).filter(before)).map(|its| of(its, COMMAND))
    }
}

/// The outcomes among `over` under each word their commands may take
/// a session up by: each word a command names a session by, the name
/// of the file each such word may be the path of, and each id that
/// name may end in. Every session a command takes up
/// ([`turn::resumes`]) is among its words here, and a word may be
/// here that takes nothing up, so what is found under one is asked
/// of again by that.
fn taken_up(over: &[Outcome]) -> HashMap<String, Vec<&Outcome>> {
    let mut under: HashMap<String, Vec<&Outcome>> = HashMap::new();
    for outcome in over {
        let stems = (turn::words_named(&outcome.command).into_iter())
            .filter_map(|word| Some(Path::new(&word).file_stem()?.to_str()?.to_owned()));
        let words: HashSet<String> = (turn::sessions_named(&outcome.command).into_iter())
            .chain(stems)
            .collect();
        for word in words {
            under.entry(word).or_default().push(outcome);
        }
    }
    under
}
