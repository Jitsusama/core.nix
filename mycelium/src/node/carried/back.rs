//! A session brought back here after its carry failed: whether it
//! stands here, the start that brings it back and the fence, folder
//! and words that start is asked with.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::super::{
    BACK_WITHIN, ForWhom, HELD_HERE_WITHIN, JUDGED_WITHIN, Owned, Shared, Vouched, answered,
    begins_again, declaring_at_least, names_a_folder, session_runs_in, stands,
};
use super::whys::{HELD_ELSEWHERE, started_from, unstarted, word_gone};
use crate::carry::{easing, ground, through};
use crate::hold;
use crate::hold::start;
use crate::placement::{DeclaredFence, Need, Work};
use crate::record::Session;
use crate::store::Store;
use crate::wire::{Answer, By, Request, Response, Start, Started};

/// Why a session wasn't brought back here ([`Shared::back_here`]).
/// What it gives: where the limits pacing agents refused its start,
/// whoever asked reads when they let it beside the refusal, and need
/// not read it out of the words.
pub(in crate::node) struct Unbrought {
    /// Why, as it is said to whoever answers for the session.
    pub(in crate::node) why: String,
    /// When the limits pacing agents' starts let its start, in
    /// milliseconds since 1970, where it was they that refused it.
    pub(in crate::node) room: Option<i64>,
    /// Whether the node asked its start, which was refused. The
    /// node asks it again where the stop or the limits pacing agents
    /// refused it, and else nobody does.
    pub(in crate::node) asked: bool,
    /// Whether the node found no sign that the word it left was run
    /// on: the word stands no more, taken back by the node or found
    /// gone, and its done file still stands. A done file gone is
    /// what a harness leaves as it opens the session's log, so
    /// there its own holder ran it on the word, unseen. That rests
    /// on the harness, which nothing here reads: one that sets the
    /// done file aside after the node looked, or never, ran the
    /// session and is taken for none.
    pub(in crate::node) unrun: bool,
}

impl From<String> for Unbrought {
    fn from(why: String) -> Self {
        Self {
            why,
            room: None,
            asked: false,
            unrun: false,
        }
    }
}

impl<S: Store> Shared<S> {
    /// Whether the session `id` runs here, or waits parked to run
    /// again, as the sessions were last judged, and the hold here whose
    /// command names it, where one does ([`hold::turn::resumes`]), as
    /// the folder of holds says now.
    pub(in crate::node) fn stands_here(&self, id: &str) -> (bool, Option<String>) {
        let runs = self
            .lock()
            .state
            .sessions()
            .iter()
            .any(|one| one.machine == self.machine && easing::id(one) == id && stands(one));
        let held = hold::held(&self.held)
            .into_iter()
            .find(|held| hold::turn::resumes(&held.command, id))
            .map(|held| held.id);
        (runs, held)
    }

    /// How the session `id` stands here ([`Self::stands_here`]) once
    /// `until` holds of whether it runs and whether a hold names it,
    /// looked at every half second, or once [`BACK_WITHIN`] has passed.
    ///
    /// The sessions are judged anew as the wait starts and once more
    /// before a look made since is believed, never at each look: a
    /// judgement reads every session here, some five hundred where a
    /// person works, and a look between reads them as last judged,
    /// which a session's own end or start moves (8 December 2026).
    /// A hold is read from its folder at each look.
    ///
    /// # Errors
    ///
    /// Where the sessions weren't judged anew in time, so whether it
    /// runs is unknown, never taken for not running.
    pub(in crate::node) async fn waits_here(
        &self,
        id: &str,
        until: impl Fn(bool, bool) -> bool,
    ) -> Result<(bool, Option<String>), String> {
        let ends = tokio::time::Instant::now() + BACK_WITHIN;
        let mut judged = self.judged_anew(JUDGED_WITHIN).await;
        loop {
            let (runs, held) = self.stands_here(id);
            if until(runs, held.is_some()) || tokio::time::Instant::now() >= ends {
                if judged {
                    return Ok((runs, held));
                }
                if !self.judged_anew(JUDGED_WITHIN).await {
                    return Err(format!(
                        "the sessions on {} weren't judged again within {} s, so whether \
                         it still runs can't be told and nothing is started",
                        self.machine,
                        JUDGED_WITHIN.as_secs()
                    ));
                }
                judged = true;
                continue;
            }
            judged = false;
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    /// Brings the session `id`, ended here for a carry that failed with
    /// nothing started where it went, back here, and answers the start
    /// it made, or none where the session's own holder took it back.
    ///
    /// The window it ran in may be held yet by the harness's join of
    /// it, whose hold names it: on the word left in its handover that
    /// join gives the window back to the session, or ends. So it waits
    /// up to [`BACK_WITHIN`] for the session to run here again or for
    /// no hold here to name it. Running, it is started by nobody.
    /// Named by no hold, it is started from its log as who asked its
    /// carry may ([`Self::back_start`]), judged, counted and placed as
    /// that start is from any asker. Named by a hold yet, nothing is
    /// started and nothing tried again, since a second pi on it would
    /// write over the first: why says that hold. Through that wait
    /// and until its start is answered it keeps `under`, the hold a
    /// carry gathers and starts under ([`through::held`]), which its
    /// word was written under ([`Self::say_failed`]), so a carry made
    /// meanwhile takes neither the done file nor the word, and the
    /// word, its looks at the handover and that start are one act.
    /// Given none, since it couldn't be asked for then, it waits
    /// without, as a carry goes on without, and asks again once the
    /// wait is over, the log saying where it still can't: held by a
    /// carry by then, the session is that carry's to start where it
    /// goes, nothing is started here and the word is taken back.
    /// Under the hold, or without, it looks once
    /// more for what a carry made meanwhile may have done, a
    /// person's own among them: seen on another machine as the
    /// sessions were last judged, or its done file started from or
    /// gone, it may run where that start went, nothing is started
    /// here, and the word is taken back ([`Self::unsay_failed`]). And
    /// where the word itself is gone, a carry took it once it held
    /// the done file, so nothing is started here either
    /// ([`word_gone`]).
    ///
    /// A session that runs here again, by this start or its own
    /// holder's, has its done file marked ([`Self::marked_back`]),
    /// which keeps a carry of all that rests from it while its log
    /// opens ([`through::BACK_OPENS_WITHIN`]): the harness sets the
    /// done file aside as it does, which nothing here reads, and
    /// where it doesn't in that time the done file is a carry's
    /// again. One its own holder took back is marked under the hold
    /// and only where the word still answers the done file that
    /// stands ([`through::failed_answers`]). Like
    /// [`Self::failed_unstarted`] it waits for a hold it asks for
    /// where it runs, on the blocking task its carry ran on.
    pub(in crate::node) async fn back_here(
        &self,
        id: &str,
        handover: &Path,
        under: Option<fs::File>,
    ) -> Result<Option<Started>, Unbrought> {
        let again = |within| {
            under.map_or_else(
                || through::held(handover, id, within),
                |held| Ok(Some(held)),
            )
        };
        match self.waits_here(id, |runs, held| runs || !held).await? {
            (true, _) => {
                // Marked under the hold, and only where the word still
                // answers the done file that stands: one the session
                // wrote afresh for a carry it was told since is that
                // carry's, and one a carry holds went with its word
                // (council 000007 of 9 December 2026).
                let held = again(through::HELD_ASKED);
                if let Err(error) = &held {
                    Self::unheld_said(handover, id, error);
                }
                if !matches!(held, Ok(None)) && through::failed_answers(handover, id) {
                    self.marked_back(handover, id);
                }
                return Ok(None);
            }
            (false, Some(hold)) => {
                let why = format!(
                    "the hold {hold} on {} still names it {} s on, so nothing is started; \
                     `mycelium holds {hold} end` ends that hold",
                    self.machine,
                    BACK_WITHIN.as_secs()
                );
                return Err(why.into());
            }
            (false, None) => {}
        }
        // What it looks at and the start it asks are one act, under
        // the hold a carry gathers and starts under: the one its word
        // was written under, or one asked for now where that wasn't.
        let held = match again(HELD_HERE_WITHIN) {
            Ok(None) if self.left_to_holder(handover, id) => {
                let why = format!("{HELD_ELSEWHERE} by now, {}", unstarted(&self.machine));
                return Err(Self::unsay_failed(handover, id, why));
            }
            Ok(held) => held,
            Err(error) => {
                Self::unheld_said(handover, id, &error);
                None
            }
        };
        if let Some(machine) = self.runs_on().get(id).filter(|on| **on != self.machine) {
            let here = &self.machine;
            let why = format!("it is seen on {machine} by now, so nothing is started on {here}");
            return Err(Self::unsay_failed(handover, id, why));
        }
        if !through::unstarted_in(handover).iter().any(|one| one == id) {
            return Err(Self::unsay_failed(
                handover,
                id,
                started_from(&self.machine),
            ));
        }
        if !through::failed_stands(handover, id) {
            return Err(Unbrought {
                unrun: true,
                ..word_gone(&self.machine).into()
            });
        }
        let start = self.back_start(id);
        let kept = start.folder.clone();
        let started = match (self.back_asked(id, start.clone()).await, kept) {
            (Err(not), Some(kept)) if start::lacks_folder(&not.why, &self.machine, &kept) => {
                said!(
                    "{} has no folder {kept:?}, which the carry's line of the session \
                     \"{}\" keeps as where it ran, so it is brought back at home, where its \
                     agent may ask of nobody whether to fork it",
                    self.machine,
                    id.escape_debug()
                );
                let at_home = Start {
                    folder: None,
                    ..start
                };
                self.back_asked(id, at_home).await?
            }
            (started, _) => started?,
        };
        // Before the hold goes: its done file rests as one nothing has
        // started from, which a carry of all that rests would start
        // where it goes while the session's log opens here.
        self.marked_back(handover, id);
        drop(held);
        Ok(Some(started))
    }

    /// Asks this node for `start`, the one that brings the session
    /// `id` back ([`Self::back_start`]), booked as its own bringing
    /// back, and answers what it started or why nothing was, with
    /// when the limits pacing agents let it where it was they that
    /// refused it ([`Self::admitted`]).
    async fn back_asked(&self, id: &str, start: Start) -> Result<Started, Unbrought> {
        let mut asking = self.asking_in(start.work.fence);
        let back = Arc::new(self.failed_left(id, &start.command));
        asking.brings_back = Some(back.clone());
        let why = match answered(&asking, Ok(Request::Start(start))).await {
            Answer::Ok(Response::Started(started)) => return Ok(*started),
            Answer::Ok(other) => format!("its start was answered {other:?}"),
            Answer::Err(why) => why,
            Answer::Refused(refused) => refused.why,
        };
        let room = back.paced.get().copied();
        Err(Unbrought {
            why,
            room,
            asked: true,
            unrun: false,
        })
    }

    /// Takes back the word [`Self::say_failed`] left in `handover` for
    /// the session `id`, once this node finds it may run where another
    /// start went: left standing, it would still answer the session's
    /// done file and open its log here beside that start (council
    /// 000005 of 8 December 2026). The log says which it did. It
    /// answers that nothing is started for `why`, and whether it
    /// found no sign that the word was run on
    /// ([`Unbrought::unrun`]): a word that couldn't be taken back
    /// still stands to be run on, and a done file that is gone was
    /// set aside by a harness that opened the session's log on the
    /// word inside this node's wait, whatever else is found by then.
    /// The done file is looked at after the word is taken away, since
    /// nothing opens a log on a word that is gone: a harness that
    /// took the word before and sets the done file aside after
    /// that look is still missed.
    fn unsay_failed(handover: &Path, id: &str, why: String) -> Unbrought {
        let shown = id.escape_debug();
        let of = std::collections::BTreeSet::from([id]);
        let unsaid = match through::forget_failed(handover, &of) {
            Ok(gone) if gone.is_empty() => true,
            Ok(_) => {
                said!(
                    "took back the word that the carry of {shown} failed with nothing \
                     started, left in {}, since it may run where another start went",
                    handover.display()
                );
                true
            }
            Err(error) => {
                said!(
                    "the word that the carry of {shown} failed with nothing started \
                     couldn't be taken back, so its log may open here though it may run \
                     where another start went: {error}"
                );
                false
            }
        };
        let done = handover.join(format!("{id}{}", through::DONE));
        let aside = fs::symlink_metadata(done).is_err();
        Unbrought {
            unrun: unsaid && !aside,
            ..why.into()
        }
    }

    /// The start that brings the session `id` back here after its
    /// carry failed with nothing started where it went: the agent this
    /// machine declares for the realm, `pi` where it declares none,
    /// given `--session` and the id and nothing more, as pi's bare
    /// resume is ([`starts::reopens`]), here alone. The harness's join
    /// of a carried session starts none, since the holder of a window
    /// would start it outside the fence it ran in, so this is its only
    /// start: it declares at least the fence the session ran in here
    /// ([`Self::back_in`]), strict where none can be read. A machine
    /// that can't run that fence starts nothing, never one looser
    /// ([`Self::asking_in`]). It begins in the folder the session ran
    /// in here, where its carry's line keeps one
    /// ([`Self::back_folder`]). It is no new seat, as a session a
    /// boot took is none: the session stood here until its carry
    /// closed it. So the start tolerates every mark this machine
    /// declares to keep new work off itself
    /// ([`begins_again::marks`]), read as the start is made. Until
    /// 10 December 2026 it tolerated none, so a machine so marked,
    /// as a room about to be swapped is, refused it, and a carry
    /// from there that failed before any start left its session
    /// closed and running nowhere. It says nobody attends the session
    /// where its carry's line says so
    /// ([`Self::back_unattended`]): its hold here is gone, and the
    /// book's line of it may be.
    pub(in crate::node) fn back_start(&self, id: &str) -> Start {
        let mut start = self.reopening(id, self.back_in(id), self.back_folder(id));
        start.work.tolerates = begins_again::marks(&self.measure());
        start.unattended = self.back_unattended(id).into();
        start
    }

    /// The start that reopens the session `id` here and does nothing
    /// more: `pi`, by that plain word on every machine, given
    /// `--session` and the id, as pi's bare resume is
    /// ([`starts::reopens`]), so each judge of a start reads it as it
    /// reads a room's; its holder is given the program this machine
    /// declares for the realm in that word's place
    /// ([`Self::as_declared`]). Until 10 December 2026 it was asked by
    /// the declared program, which those judges read as no pi of the
    /// person's where it is a path in the store or another name, as
    /// on the person's laptop: no session there was begun again after
    /// a boot. It is here alone, declaring at
    /// least the fence `ran`, in `folder` where that names one
    /// ([`names_a_folder`]). It is what brings a session back after
    /// a failed carry ([`Self::back_start`]) and what begins one
    /// again after a boot ([`Self::begin_kept_again`]). It says
    /// nothing of whether anybody attends the session: each of those
    /// two says that of the record it reads the session's last hold
    /// from, a carry's line or the line kept of what comes back.
    pub(in crate::node) fn reopening(
        &self,
        id: &str,
        ran: crate::declared::Kind,
        folder: Option<PathBuf>,
    ) -> Start {
        Start {
            title: None,
            owner: None,
            work: Work {
                needs: vec![Need::Machine(self.machine.clone())],
                prefers: Vec::new(),
                tolerates: Vec::new(),
                may_wait: false,
                lasts: None,
                fence: declaring_at_least(None, Some(ran)),
            },
            folder: folder.and_then(names_a_folder),
            strict: false,
            command: vec!["pi".to_owned(), "--session".to_owned(), id.to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
            arrival_kept: false.into(),
            unattended: crate::wire::Unattended::Unsaid,
            behind: false.into(),
        }
    }

    /// The words a holder is given for `command`: as they are, but
    /// where this is the node's own return of a session, the very
    /// command it asked itself ([`Self::brought_back`]), opening
    /// with the plain word `pi`. There that word gives way to the
    /// program this machine declares for the realm, read from the
    /// declaration the node was started with, which no asker and
    /// no session writes.
    ///
    /// What it gives: a session comes back by the program its
    /// machine starts sessions with, judged on the way as `pi`.
    pub(in crate::node) fn as_declared(&self, command: &[String]) -> Vec<String> {
        let own = (self.brings_back.as_deref()).is_some_and(|back| back.command == command);
        match command {
            [program, rest @ ..] if own && program == "pi" => std::iter::once(self.agent())
                .chain(rest.iter().cloned())
                .collect(),
            _ => command.to_vec(),
        }
    }

    /// The folder `session` ran in here as its newest carry from
    /// here was told, which the start that brings it back begins in:
    /// what that carry's line keeps as `folder`, a full path as it is
    /// and one under home as one within it, as a presence's is read
    /// ([`ran_in`]). A start that reopens a session ended here is
    /// pinned to the folder its presence says
    /// ([`Self::reopen_there`]), but one that left by a carry is
    /// kept as no such session, so its start named none and began at
    /// home. pi runs a session in the folder it was made in, and of
    /// one opened from another it asks whether to fork it: on 10
    /// December 2026 a cell its node brought back stood at that
    /// question for six minutes, seen by nobody and hearing nothing,
    /// until a hand started it in its own folder. None where the
    /// line keeps none, as one kept before that day, or keeps no
    /// folder's name ([`names_a_folder`]); the start then begins at
    /// home, as before. One whose folder is gone by the return is
    /// refused, since a start that resumes a session in a folder it
    /// names is held to that folder ([`resumes_where_it_names`]), so
    /// [`Self::back_here`] asks it once more naming none and says so
    /// in the log. What it gives: a session brought back opens
    /// where it left, hears what its node asks it, and goes on.
    fn back_folder(&self, session: &str) -> Option<PathBuf> {
        let newest = self
            .carries_looked_at()
            .into_iter()
            .find(|kept| kept.said("session") == session && kept.said("from") == self.machine)?;
        names_a_folder(PathBuf::from(newest.line.get("folder")?.as_str()?))
    }

    /// The fence `session` ran in here as its newest carry from here
    /// was told, which the start that brings it back declares at
    /// least: what that carry's line keeps as `ran`, raised by what
    /// the session was seen in or claims since, as
    /// [`Self::arrives_in`] raises what was told. The line's `fence`
    /// is no word of it: that is what its arrival where it went would
    /// declare, raised to a booked room's floor and to the agent fence
    /// where no person works, so by it a person's unfenced session
    /// bound for a room would come home fenced, and on a Mac, which
    /// starts no fenced agent held, not at all. Where the line keeps
    /// no `ran` that can be read, as one kept before 8 December 2026,
    /// or one told by the person, whose `fence` is what it ran in, or
    /// where a carry told since kept no line, it is what its arrival
    /// would declare ([`Self::arrives_in`]): never looser, and strict
    /// where nothing can be read.
    fn back_in(&self, session: &str) -> crate::declared::Kind {
        use crate::declared::Kind;
        let newest = self
            .carries_looked_at()
            .into_iter()
            .find(|kept| kept.said("session") == session && kept.said("from") == self.machine);
        let told_since = |at: jiff::Timestamp| {
            self.carried_fences
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get(session)
                .is_some_and(|(told, _)| *told >= at)
        };
        let ran = newest
            .filter(|kept| !told_since(kept.at))
            .and_then(|kept| serde_json::from_value::<Kind>(kept.line.get("ran")?.clone()).ok());
        let Some(ran) = ran else {
            return self.arrives_in(session, false);
        };
        let seen = self.fences.strictest(session).unwrap_or(Kind::Strict);
        let sessions = self.lock().state.sessions();
        let claims = sessions
            .iter()
            .find(|one| easing::id(one) == session)
            .map(|one| {
                let said = one.presence.get("fence").cloned();
                said.and_then(|said| serde_json::from_value(said).ok())
                    .unwrap_or(Kind::Strict)
            });
        ran.max(seen).max(claims.unwrap_or(ran))
    }

    /// This node as it asks the start that brings a session back in
    /// `fence` ([`Self::back_start`]): as who asked its carry, but as
    /// an agent in that fence where the session ran in one, whoever
    /// asked. The person's own starts are fenced nowhere by the node,
    /// their fence being theirs to choose, and an agent shown
    /// unfenced starts unfenced whatever its start declares
    /// ([`starts_in`]); a declaration only raises an agent not shown
    /// so ([`asker::declaring`]). This start is the node's choice,
    /// not its asker's, so judged as either it would bring a fenced
    /// session back unfenced. As a fenced agent's, shown unfenced by
    /// nothing, it starts in that fence as this machine runs one, or
    /// not at all.
    fn asking_in(&self, fence: Option<DeclaredFence>) -> Self {
        let mut asking = self.clone();
        let (Some(vouched), Some(said)) = (&self.vouched, fence) else {
            return asking;
        };
        let fence: crate::declared::Kind = said.kind.into();
        let (by, sprouted_from) = match vouched.by {
            By::Person => (By::Agent(fence), None),
            By::Agent(runs) => (By::Agent(runs.max(fence)), vouched.sprouted_from.clone()),
        };
        asking.vouched = Some(Arc::new(Vouched {
            by,
            charged: vouched.charged.clone(),
            unfenced: None,
            sprouted_from,
        }));
        asking
    }

    /// The one session among `sessions` standing by `address`, in capitals,
    /// where it runs here; refused where it runs elsewhere, nowhere or
    /// twice, since its inbox is the address's.
    pub(in crate::node) fn alone_here<'a>(
        &self,
        sessions: &'a [Session],
        address: &str,
    ) -> Result<&'a Session, String> {
        let carried: Vec<&Session> = sessions
            .iter()
            .filter(|session| session.address.eq_ignore_ascii_case(address))
            .filter(|session| stands(session))
            .collect();
        match carried.as_slice() {
            [one] if one.machine == self.machine => Ok(*one),
            [one] => Err(format!(
                "{address} runs on {}, and a carry is ordered only on the machine its session \
                 runs on",
                one.machine
            )),
            [] => Err(format!("no session goes by {address} now")),
            _ => Err(format!("{address} runs twice, so it isn't carried")),
        }
    }

    /// The fence `target`, standing here by `address`, is judged to run
    /// in as it is carried for `for_whom`: the one its presence claims,
    /// refused where its process shows it stricter
    /// ([`ground::as_shown`]), and never looser than any it was seen
    /// in, since what a process shows comes and goes. An agents' machine's
    /// session proved by its hold ([`ForWhom::AHold`]) is judged in the
    /// fence this node said it started that hold in, and no process is read
    /// for it: the owner its presence names is this node, as an agents'
    /// machine's node writes of each presence it keeps for a worker, so
    /// none is proved the session's own to show a fence. That word is the
    /// node's alone and only ever tightens. A stricter fence its presence
    /// says, or one it was seen in, still holds; a looser one loosens
    /// nothing; and one it says that this build can't read is taken as
    /// strict, as the node says of the hold of a presence that says one
    /// ([`worker`]), never as no claim. With it, for any other carry, what
    /// the look at its process proved of the hold it runs in ([`Owned`]);
    /// none for such a session, whose process isn't read.
    pub(in crate::node) async fn fence_carried_in(
        &self,
        target: &Session,
        for_whom: ForWhom,
        address: &str,
    ) -> Result<(Option<crate::declared::Kind>, Option<Owned>), String> {
        let session = easing::id(target);
        let claimed = target
            .presence
            .get("fence")
            .and_then(|kind| serde_json::from_value::<crate::declared::Kind>(kind.clone()).ok());
        let seen = self.fences.strictest(session)?;
        if let ForWhom::AHold(_, started) = for_whom {
            return Ok((Some(session_runs_in(target, started, seen)), None));
        }
        let (shown, owned) = self.shown_owned(session).await?;
        let ran = ground::as_shown(claimed, shown.max(seen), address)?;
        Ok((ran, Some(owned)))
    }
}
