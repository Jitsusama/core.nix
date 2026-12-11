//! The line of a hold, kept the moment a session is found in it.
//!
//! Until 11 December 2026 a hold's line was kept at the minute's
//! look alone ([`Shared::keep_holds`]). A session begun inside the
//! minute before its machine went down so had none, and the node
//! that begins each session again after a boot never brought it
//! back and said nothing of it: a boot test powered a machine off
//! some 25 seconds after its sessions began, and its node began
//! none of them (a lead's row of that day).
//!
//! So the judgement that finds a session of this machine standing
//! in a hold the judgement before didn't find it in, or a hold
//! lying here that lay here at none before, keeps the lines of the
//! holds sessions stand in then ([`Shared::keep_seated`]), by the
//! seating the look itself keeps them by ([`Shared::seat_holds`]):
//! one session in a hold, or the one session a hold's command
//! resumes that no hold seats ([`Shared::resumed_alone`]). It rides
//! the judgement the store's own change brought and waits on no
//! clock. A judgement that finds every seat and hold as they stood,
//! or fewer, writes nothing and reads no line.
//!
//! It keeps a line only of a session no other line names. One an
//! older line names, as a session found in a newer hold than the
//! one its line is of, keeps that line alone until the look, which
//! lays the new one and, where the older hold lies here no more,
//! takes the old away in the same pass; where it still lies both
//! lines stand from that look, as before this. A line whose hold
//! ended and that no look has taken yet names its session too. Two
//! lines of an earlier boot that name one session begin neither
//! after a boot ([`Shared::kept_twice`]), so a judgement that laid
//! the second would lose, to a boot before the look, a session the
//! one line brings back.
//!
//! The minute's look stays as the sweep. It alone takes a line
//! away or marks its hold's end, and it mends what a judgement
//! missed: a line that couldn't be written then, which no later
//! judgement tries again, the line of a session found in another
//! hold, and what a line says besides its seat (an address, a
//! quest, a fence), which moves no judgement to keep it.
//!
//! One keeps lines at a time ([`Seats::keeping`]), the look or a
//! judgement: a line is written under one other name before it
//! takes its own, and two writing one hold's would each find the
//! other's file there.
//!
//! KNOWN: a session says nothing until its program has read its
//! log, and a hold nobody stands in is seated only by a session
//! that stands. So a hold begun and not yet named by a presence
//! has no line, and a boot in those seconds brings back only a
//! session an older line still names.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::comes_back::{Kept, Line, flags, hosted};
use super::{Shared, made_again, ran_in, stands, views};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

/// What a judgement found that a line is kept by: each session of
/// this machine that stands and no host runs, with the hold it
/// stands in, and each hold lying here.
#[derive(Debug, Default)]
struct Found {
    seats: BTreeSet<(String, Option<String>)>,
    holds: BTreeSet<String>,
}

/// What the judgement before this one found, and the one turn at
/// keeping lines.
#[derive(Debug, Default)]
pub(super) struct Seats {
    last: Mutex<Found>,
    keeping: Mutex<()>,
}

impl Seats {
    /// Whether `found` holds a seat or a hold the judgement before
    /// lacked; `found` is the one before from here on either way.
    fn anew(&self, found: Found) -> bool {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let anew = !found.seats.is_subset(&last.seats) || !found.holds.is_subset(&last.holds);
        *last = found;
        anew
    }

    /// The one turn at keeping lines, held until it is dropped.
    pub(super) fn keeping(&self) -> MutexGuard<'_, ()> {
        self.keeping.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<S: Store> Shared<S> {
    /// Keeps the line of each hold here a session stands in, where
    /// the judgement just set found a seat or a hold among `lying`
    /// that the one before lacked, as this file opens by saying;
    /// nothing is read or written otherwise. The log says once
    /// what keeps a line from being kept, as at a look. What it
    /// gives: a session found in a hold comes back after a boot
    /// that falls before the minute's look.
    pub(super) fn keep_seated(&self, lying: &[hold::Held]) {
        let inner = self.lock();
        let seats = (inner.state.each_session())
            .filter(|one| one.machine == self.machine && stands(one) && !hosted(one))
            .map(|one| (one.id.clone(), one.held.clone()))
            .collect();
        let holds = lying.iter().map(|hold| hold.id.clone()).collect();
        if !self.kept_seats.anew(Found { seats, holds }) {
            return;
        }
        let sessions = inner.state.sessions();
        drop(inner);
        let _keeping = self.kept_seats.keeping();
        let Some((folder, boot, kept)) = self.lines_read() else {
            return;
        };
        let mut kept: HashMap<String, Line> =
            (kept.into_iter().map(|line| (line.id.clone(), line))).collect();
        // By the lines as they were read: a session another hold's
        // line names keeps that one alone until the look.
        let named: Vec<(String, String)> = (kept.values())
            .map(|line| (line.session.clone(), line.id.clone()))
            .collect();
        let unnamed = |hold: &hold::Held, seat: &Session| {
            let named = named
                .iter()
                .filter(|(session, _)| session == easing::id(seat));
            named.into_iter().all(|(_, id)| *id == hold.id)
        };
        self.seat_where(&folder, &boot, &sessions, &mut kept, unnamed);
    }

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
        self.seat_where(lines, boot, sessions, kept, |_, _| true)
    }

    /// Seats the holds as [`Self::seat_holds`] does and answers the
    /// same, keeping the line of a hold only where `keeps` says so
    /// of it and the session seated in it.
    fn seat_where(
        &self,
        lines: &Kept,
        boot: &str,
        sessions: &[Session],
        kept: &mut HashMap<String, Line>,
        keeps: impl Fn(&hold::Held, &Session) -> bool,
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
            if !keeps(hold, seat) {
                continue;
            }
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
