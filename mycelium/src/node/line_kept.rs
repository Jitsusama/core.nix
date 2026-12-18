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
//! holds sessions stand in then ([`Shared::keep_sessions_lines`]), by the
//! seating the look itself keeps them by ([`Shared::session_holds`]):
//! one session in a hold, or the one session a hold's command
//! resumes that no hold places ([`Shared::resumed_alone`]). It rides the
//! judgement the store's own change brought and waits on no clock. A
//! judgement that finds every place and hold as they stood, or fewer,
//! writes nothing and reads no line.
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
//! hold, and what a line says besides its place (an address, a quest, a
//! fence), which moves no judgement to keep it.
//!
//! One keeps lines at a time ([`JudgedBefore::keeping`]), the look or a
//! judgement: a line is written under one other name before it
//! takes its own, and two writing one hold's would each find the
//! other's file there.
//!
//! A session says nothing until its program has read its log, and
//! a hold nobody stands in is seated only by a session that
//! stands. So a hold begun and not yet named by a presence has no
//! line of its own for those seconds. The look that begins
//! sessions again once let a line go where a hold here resumed
//! its session already, a hand's start or a shell's, and for those
//! seconds no line named the session: a second boot then lost it
//! with no word, and where a shell begins every session before the
//! node looks, that was every session. So that look lays the
//! hold's own line first, of the old line and the hold's record
//! ([`Shared::taken_over`]), and the new line names the one it took
//! over. A boot between the laying and the taking leaves both, and
//! the look after it takes the named one away and begins the
//! session by the newer ([`Shared::taken_by_newer`]), where two
//! lines that name no other begin it by neither.
//!
//! KNOWN: a hold whose command names a session no line names has
//! no line until that session stands, and a boot in those seconds
//! brings back nothing of it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::comes_back::{Kept, Line, flags, hosted, maker};
use super::{Shared, claims, made_again, moved_on, ran_in, stands, starts, views};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

/// A line that a hold here was to take over and that couldn't be
/// kept, so the line it was to take stands.
#[derive(Debug)]
pub(super) struct Unkept;

/// The line among `ended` that took `line` over, by what it says:
/// it keeps the same session, names `line` as the one it took
/// ([`Shared::taken_over`]) and isn't named back by it, and it is
/// this node's account's alone to write ([`Kept::own`]). Two that
/// each name the other tell nothing of which is the session's.
///
/// What it gives: a line another account could have written takes
/// no line of the node's away by naming it, and begins no session
/// in that line's place.
pub(super) fn taker_of<'a>(kept: &Kept, line: &Line, ended: &'a [Line]) -> Option<&'a Line> {
    ended.iter().find(|other| {
        other.session == line.session
            && other.took.as_deref() == Some(line.id.as_str())
            && line.took.as_deref() != Some(other.id.as_str())
            && kept.own(&other.id)
    })
}

/// The holds among `ended`, lines an earlier boot left, that each
/// keep `session` as theirs and that none of the others took over
/// ([`taker_of`]), least first. A line's session is what the
/// session in its hold said of itself, so two or more are one
/// session and one that took its name, and nothing here tells
/// which.
///
/// What it gives: the look that begins neither, and the row that
/// says a hand begins it, read one rule.
pub(super) fn keepers_of<'a>(kept: &Kept, session: &str, ended: &'a [Line]) -> Vec<&'a str> {
    let mut holds: Vec<&str> = (ended.iter())
        .filter(|other| other.session == session)
        .filter(|other| taker_of(kept, other, ended).is_none())
        .map(|other| other.id.as_str())
        .collect();
    holds.sort_unstable();
    holds
}

/// What a judgement found that a line is kept by: each session of
/// this machine that stands and no host runs, with the hold it
/// stands in, and each hold lying here.
#[derive(Debug, Default)]
struct Found {
    present: BTreeSet<(String, Option<String>)>,
    holds: BTreeSet<String>,
}

/// What the judgement before this one found, and the one turn at
/// keeping lines.
#[derive(Debug, Default)]
pub(super) struct JudgedBefore {
    last: Mutex<Found>,
    keeping: Mutex<()>,
}

impl JudgedBefore {
    /// Whether `found` holds a place or a hold the judgement before lacked;
    /// `found` is the one before from here on either way.
    fn anew(&self, found: Found) -> bool {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let anew = !found.present.is_subset(&last.present) || !found.holds.is_subset(&last.holds);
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
    /// the judgement just set found a place or a hold among `lying` that
    /// the one before lacked, as this file opens by saying; nothing is read
    /// or written otherwise. The log says once what keeps a line from being
    /// kept, as at a look. What it gives: a session found in a hold comes
    /// back after a boot that falls before the minute's look.
    pub(super) fn keep_sessions_lines(&self, lying: &[hold::Held]) {
        let inner = self.lock();
        let present = (inner.state.each_session())
            .filter(|one| one.machine == self.machine && stands(one) && !hosted(one))
            .map(|one| (one.id.clone(), one.held.clone()))
            .collect();
        let holds = lying.iter().map(|hold| hold.id.clone()).collect();
        if !self.kept_sessions.anew(Found { present, holds }) {
            return;
        }
        let sessions = inner.state.sessions();
        drop(inner);
        let _keeping = self.kept_sessions.keeping();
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
        let unnamed = |hold: &hold::Held, there: &Session| {
            let named = named
                .iter()
                .filter(|(session, _)| session == easing::id(there));
            named.into_iter().all(|(_, id)| *id == hold.id)
        };
        self.session_where(&folder, &boot, &sessions, &mut kept, unnamed);
    }

    /// The hold here that resumes the session of `line` already,
    /// which an earlier boot ended and which hasn't `left` by a
    /// carry, once that hold's own line is kept: read by its command
    /// as a start relayed here reads the holds
    /// ([`hold::turn::resumes`]), a hand's own start of it since the
    /// boot, or a shell's, whose pi says no presence until it has
    /// read its log. A hold whose pi moved on to another session
    /// among `sessions` holds it no more ([`moved_on`]). The holds
    /// are read anew for each line, since each start before it took
    /// a while.
    ///
    /// The hold's line is laid of `line` and the hold's record
    /// ([`Self::line_taking`]), written whole before `line` is
    /// taken away by whoever asked, and only where none is kept of
    /// that hold yet. Nothing is laid from a line another account
    /// could have written ([`Kept::own`]), which is let go as it
    /// was before this. What it gives: the session is named by a
    /// line at every instant, so a boot before its pi says a
    /// presence still brings it back.
    ///
    /// # Errors
    ///
    /// When the hold's line can't be kept, which the log says once:
    /// `line` stands, and the look after tries again. And when the
    /// kept lines can't be listed, which each look says for itself:
    /// whether that hold has a line can't be told, so none is
    /// written over what may stand there, and `line` stands.
    pub(super) fn taken_over(
        &self,
        kept: &Kept,
        boot: &str,
        line: &Line,
        left: bool,
        sessions: &[Session],
    ) -> Result<Option<String>, Unkept> {
        let resumes = |held: &hold::Held| {
            hold::turn::resumes(&held.command, &line.session)
                && !moved_on(held, &line.session, sessions, &self.machine)
        };
        let held = (!left).then(|| hold::held(&self.held).into_iter().find(resumes));
        let Some(held) = held.flatten() else {
            return Ok(None);
        };
        let _keeping = self.kept_sessions.keeping();
        let Ok(lines) = kept.lines() else {
            return Err(Unkept);
        };
        if !kept.own(&line.id) || lines.iter().any(|one| one.id == held.id) {
            return Ok(Some(held.id));
        }
        match kept.keep(&self.line_taking(boot, &held, line)) {
            Ok(()) => Ok(Some(held.id)),
            Err(error) => {
                let unkept = format!(
                    "the line of the hold {}, which resumes {} here already, can't be kept: \
                     {error}; the line of the hold {} stands until it can, so one line names \
                     that session",
                    held.id.escape_debug(),
                    line.session.escape_debug(),
                    line.id
                );
                if self.unreadable.first(&unkept) {
                    said!("{unkept}");
                }
                Err(Unkept)
            }
        }
    }

    /// The line of `hold`, seen in `boot` resuming the session of
    /// the line `old` an earlier boot left, before that session
    /// stands there: the hold's own id, start, folder and tree, the
    /// old line's session, address, quest and the folder it said it
    /// ran in, the strictest fence either says, the model's words
    /// the hold's command names or else the old line's, and the
    /// hold of `old` as the one whose line it took over. It keeps
    /// the starter and the maker the old line said, until the book
    /// names one of this hold, and that nobody attends the session
    /// where the old line or the book's line of this hold says so.
    fn line_taking(&self, boot: &str, hold: &hold::Held, old: &Line) -> Line {
        let known = [hold::fenced_in(&self.held, &hold.id), old.ran];
        let ran = match self.fences.strictest(&old.session) {
            Ok(seen) => Some(known.into_iter().flatten().fold(seen, Kind::max)),
            Err(_) => known.into_iter().flatten().max(),
        };
        let named = flags(&hold::turn::words(&hold.command));
        let (tree, treeless) = self.tree_kept_of(hold, None);
        Line {
            id: hold.id.clone(),
            boot: boot.to_owned(),
            since: hold.since.clone(),
            folder: hold.folder.clone(),
            cwd: old.cwd.clone(),
            parked: hold.parked,
            session: old.session.clone(),
            address: old.address.clone(),
            quest: old.quest.clone(),
            ran,
            flags: if named.is_empty() {
                old.flags.clone()
            } else {
                named
            },
            ended: None,
            again: None,
            stood: made_again::stands(&hold.folder),
            tree,
            uncut: None,
            treeless,
            took: Some(old.id.clone()),
            starter: old.starter.clone(),
            made_by: old.made_by.clone(),
            // Either's word: the old line's of the session, or the
            // book's of the hold that resumes it.
            unattended: old.unattended || self.kept_unattended(&hold.id),
            rehearsal: (old.rehearsal.said() || self.kept_a_rehearsal(&hold.id)).into(),
        }
    }

    /// Whether another line among `ended`, those an earlier boot
    /// left, took the line `line` over ([`taker_of`]): a boot fell
    /// between the laying of that one and the taking of this. This
    /// one is then taken away here, what its hold held kept first,
    /// and the log says so.
    ///
    /// What it gives: the session is begun once, by the newer
    /// line, where two lines that name no other begin it by
    /// neither.
    pub(super) fn taken_by_newer(&self, kept: &Kept, line: &Line, ended: &[Line]) -> bool {
        let Some(newer) = taker_of(kept, line, ended) else {
            return false;
        };
        self.held_here_before(kept, line);
        let why = format!("the line of the hold {} took it over", newer.id);
        self.forget(kept, line, &why);
        true
    }

    /// Keeps the line of each hold here one of `sessions` stands in,
    /// where it differs from the one in `kept`; the holds so placed. A hold
    /// two sessions stand in is no one's place, and keeps what it had, and
    /// a session a host runs places none.
    pub(super) fn session_holds(
        &self,
        lines: &Kept,
        boot: &str,
        sessions: &[Session],
        kept: &mut HashMap<String, Line>,
    ) -> HashSet<String> {
        self.session_where(lines, boot, sessions, kept, |_, _| true)
    }

    /// Places the holds as [`Self::session_holds`] does and answers the
    /// same, keeping the line of a hold only where `keeps` says so of it
    /// and the session placed in it.
    fn session_where(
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
        // Read once for all the holds, under the book's own lock.
        let starters = self.starts.starters().but_shared(claims(sessions));
        let named = self.starts.named().but_shared(claims(sessions));
        let mut stood_in = HashSet::new();
        for hold in &lying {
            let session = here(hold).or_else(|| self.resumed_alone(hold, &lying, sessions));
            let Some(session) = session else {
                continue;
            };
            stood_in.insert(hold.id.clone());
            if !keeps(hold, session) {
                continue;
            }
            let booked = (
                starters.of(&self.machine, &hold.id),
                named.of(&self.machine, &hold.id),
            );
            let line = self.line_of(boot, hold, session, kept.get(&hold.id), booked);
            if kept.get(&hold.id) == Some(&line) {
                continue;
            }
            self.keep_line(lines, &line);
            kept.insert(hold.id.clone(), line);
        }
        stood_in
    }

    /// The session `hold` runs though nothing places it there, among the
    /// holds `lying` here and `sessions`: nobody of this machine stands in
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
    /// place by neither its process nor a wake file, still comes back after
    /// a boot.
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

    /// The line of `hold`, seen in `boot` with `one` standing in it,
    /// given the line kept of it `before`, if any: the fence it ran
    /// in never loosens, and the model's words stay as they were,
    /// while the same session stands there. Its starter is
    /// `starter`, the cell the node's book names as starting that
    /// hold, held to the holds one session claims as a carry's line
    /// reads it, and where the book names none the one the line
    /// before said; never what the place's presence says of itself. Who
    /// asked for its cell is who `naming`, what the book names of that
    /// hold, held to the same holds, says, kept as its starter is
    /// ([`maker::kept`]). Nobody attends it where the book's line of that
    /// hold or the line before says so.
    fn line_of(
        &self,
        boot: &str,
        hold: &hold::Held,
        one: &Session,
        before: Option<&Line>,
        (starter, naming): (Option<&str>, Option<&starts::Naming>),
    ) -> Line {
        let session = easing::id(one).to_owned();
        let before = before.filter(|line| line.session == session);
        // One it says that this build can't read is taken as strict.
        let said = (one.presence.get("fence"))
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
            cwd: ran_in(one),
            parked: hold.parked,
            session,
            address: one.address.clone(),
            quest: one.quest.clone(),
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
            took: before.and_then(|line| line.took.clone()),
            starter: (starter.map(str::to_owned))
                .or_else(|| before.and_then(|line| line.starter.clone())),
            made_by: maker::kept(naming, before),
            unattended: self.kept_unattended(&hold.id)
                || before.is_some_and(|line| line.unattended),
            rehearsal: (self.kept_a_rehearsal(&hold.id)
                || before.is_some_and(|line| line.rehearsal.said()))
            .into(),
        }
    }
}
