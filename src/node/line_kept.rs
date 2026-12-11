//! The seating of holds: which session a hold's line is kept of.
//!
//! A line is kept for a hold one session of this machine stands in,
//! and for a hold nobody stands in whose command resumes the one
//! session no hold seats, as the file of the lines itself says
//! ([`super::comes_back`]). What makes that line stands here, beside
//! the look that keeps it and takes it away.

use std::collections::{HashMap, HashSet};

use super::comes_back::{Kept, Line, flags, hosted};
use super::{Shared, made_again, ran_in, stands, views};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Keeps the line of each hold here one of `sessions` stands in,
    /// where it differs from the one in `kept`; the holds so seated.
    /// A hold two sessions stand in is no one's seat, and keeps what
    /// it had, and a session a host runs seats none.
    pub(super) fn seat_holds(
        &self,
        lines: &Kept,
        boot: &str,
        sessions: &[Session],
        kept: &mut HashMap<String, Line>,
    ) -> HashSet<String> {
        let here = |hold: &hold::Held| {
            let mut in_it = (sessions.iter())
                .filter(|one| one.machine == self.machine && stands(one) && !hosted(one))
                .filter(|one| one.held.as_deref() == Some(hold.id.as_str()));
            in_it.next().filter(|_| in_it.next().is_none())
        };
        let lying = hold::held(&self.held);
        let mut seated = HashSet::new();
        for hold in &lying {
            let seat = here(hold).or_else(|| self.resumed_alone(hold, &lying, sessions));
            let Some(seat) = seat else {
                continue;
            };
            seated.insert(hold.id.clone());
            let line = self.line_of(boot, hold, seat, kept.get(&hold.id));
            if kept.get(&hold.id) == Some(&line) {
                continue;
            }
            self.keep_line(lines, &line);
            kept.insert(hold.id.clone(), line);
        }
        seated
    }

    /// The session `hold` runs though nothing seats it there, among
    /// the holds `lying` here and `sessions`: nobody of this machine stands in
    /// that hold, it is no view of a host's session, its command
    /// names exactly one session of this machine that stands in no
    /// hold and no host runs, by the very word and never by one
    /// that only ends in its id ([`hold::turn::names`]), and no
    /// other hold nobody stands in names that session too.
    /// A hold another session stands in runs that one, whatever its
    /// command says, and a session two empty holds resume is
    /// neither's, since two lines of one session begin it by neither.
    ///
    /// What it gives: a session a shell runs, which the node can
    /// seat by neither its process nor a wake file, still comes
    /// back after a boot.
    fn resumed_alone<'a>(
        &self,
        hold: &hold::Held,
        lying: &[hold::Held],
        sessions: &'a [Session],
    ) -> Option<&'a Session> {
        let stands_here = |one: &&Session| one.machine == self.machine && stands(one);
        let empty = |hold: &hold::Held| {
            !(sessions.iter().filter(stands_here))
                .any(|one| one.held.as_deref() == Some(hold.id.as_str()))
        };
        let resumes =
            |hold: &hold::Held, one: &Session| hold::turn::names(&hold.command, easing::id(one));
        if !empty(hold) || views(hold) {
            return None;
        }
        let mut named = (sessions.iter().filter(stands_here))
            .filter(|one| one.held.is_none() && !hosted(one) && resumes(hold, one));
        let one = named.next().filter(|_| named.next().is_none())?;
        let twice =
            (lying.iter()).any(|other| other.id != hold.id && empty(other) && resumes(other, one));
        (!twice).then_some(one)
    }

    /// The line of `hold`, seen in `boot` with `seat` standing in it,
    /// given the line kept of it `before`, if any: the fence it ran
    /// in never loosens, and the model's words stay as they were,
    /// while the same session stands there.
    fn line_of(
        &self,
        boot: &str,
        hold: &hold::Held,
        seat: &Session,
        before: Option<&Line>,
    ) -> Line {
        let session = easing::id(seat).to_owned();
        let before = before.filter(|line| line.session == session);
        // One it says that this build can't read is taken as strict.
        let said = (seat.presence.get("fence"))
            .map(|kind| serde_json::from_value::<Kind>(kind.clone()).unwrap_or(Kind::Strict));
        let known = [
            said,
            hold::fenced_in(&self.held, &hold.id),
            before.and_then(|line| line.ran),
        ];
        let ran = match self.fences.strictest(&session) {
            Ok(seen) => Some(known.into_iter().flatten().fold(seen, Kind::max)),
            Err(_) => known.into_iter().flatten().max(),
        };
        let named = flags(&hold::turn::words(&hold.command));
        let (tree, treeless) = self.tree_kept_of(hold, before);
        let flags = match before {
            Some(line) if named.is_empty() => line.flags.clone(),
            _ => named,
        };
        Line {
            id: hold.id.clone(),
            boot: boot.to_owned(),
            since: hold.since.clone(),
            folder: hold.folder.clone(),
            cwd: ran_in(seat),
            parked: hold.parked,
            session,
            address: seat.address.clone(),
            quest: seat.quest.clone(),
            ran,
            flags,
            ended: None,
            again: None,
            // What this process learned, asked once a folder on a
            // thread no look waits on; until then, the kept word.
            stood: made_again::stands(&hold.folder).or(before.and_then(|line| line.stood)),
            tree,
            uncut: None,
            treeless,
        }
    }
}
