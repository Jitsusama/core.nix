//! The person's marks at the node's own socket: a line said typed is
//! taken from the one process the node proves owns its session, a
//! steer's mark is answered to the one it proves goes by the address
//! the steer was sent to, a start's mark to a process it proves
//! owns the session it asks for, and a steer that crossed a link is
//! marked for the end of the node's own link with the machine that
//! made this one. Whether a line was typed is answered to whoever
//! asks. The portal's word that the person's keys went to a cell is
//! handed on from here (`keyed.rs`).
//!
//! Each refusal here is one line under 240 characters that ends on
//! what its asker does next, in the words the protocol's page says,
//! and none opens as an unknown word's does. A name its asker chose
//! is said back cut short ([`named`]).

use std::path::PathBuf;
use std::sync::Arc;

use super::super::uncounted::Hosted;
use super::super::{Processes, Shared, asker, hold_run_in, sessions_going_by, worker};
use super::Share;
use crate::declared::Kind;
use crate::hold;
use crate::store::Store;
use crate::wire::marked::{self, SteerCrossed, SteerMark, TypedLine, TypedMark};
use crate::wire::marked::{WasStarted, WasSteered};
use crate::wire::{Reply, Request, Response};

/// How far from the node's clock the time a line is said typed at
/// may be, in milliseconds: its pi says it as the line is typed.
const AT_WITHIN: u64 = 60_000;

/// Why a line is marked for no asker the kernel names no process
/// for.
const NO_PROCESS: &str = "the node can't tell which process is at the other end, so it marks no \
                          line typed: say it from the session's own pi on this machine";

/// Why a steer's mark is answered to no asker the kernel names no
/// process for.
const NO_PROCESS_ASKS: &str = "the node can't tell which process is at the other end, so it is \
                               told nothing of a steer: ask from the session's own pi on this \
                               machine";

/// Why a start's mark is answered to no asker the kernel names no
/// process for.
const NO_PROCESS_STARTED: &str = "the node can't tell which process is at the other end, so \
                                  it is told nothing of a start: ask from the session's own pi \
                                  on this machine";

/// Why nothing is proved of an asker while the node's look at its
/// processes gives no answer ([`super::super::looks`]).
const NO_LOOK: &str = "this node's look at its processes gave no answer in time, so who asks \
                       isn't proved: ask again";

/// What follows the refusal of an asker whose number another process
/// may have taken ([`worker::still_the_asker`]).
pub(super) const AGAIN: &str = "say it again on a new connection";

/// What each look at an asker is asked for, as the log names one
/// given up on.
const LOOKED: &str = "which process asks of a mark";

/// A name its asker chose, as a refusal says it back: its first 64
/// characters, each control character escaped
/// ([`asker::host::named`]), and no more than 64 characters once
/// they are, so no refusal is as long as a name.
pub(in crate::node) fn named(chosen: &str) -> String {
    asker::host::named(chosen).chars().take(64).collect()
}

/// Whether `at`, a time in milliseconds since 1970, is within
/// [`AT_WITHIN`] of this machine's clock.
pub(in crate::node) fn within_the_clock(at: i64) -> bool {
    at.abs_diff(jiff::Timestamp::now().as_millisecond()) <= AT_WITHIN
}

/// What a look at the machine's processes reads from.
struct Read {
    claims: Vec<asker::Claim>,
    processes: Arc<Processes>,
    hosts: PathBuf,
    logs: PathBuf,
    held: PathBuf,
}

impl Read {
    /// The process proved to own `session`, where it is `client`,
    /// its number and its start as read as its connection was taken
    /// up, and is still that process; with the processes proved to
    /// own the other sessions here.
    ///
    /// # Errors
    ///
    /// Nothing, where another process owns `session` or its owner
    /// can't be proved; and why, where `client`'s number may be
    /// another process's by now.
    fn owns(&self, client: (i32, Option<u64>), session: &str) -> Result<Vec<i32>, Option<String>> {
        let (claims, processes) = (&self.claims, &*self.processes);
        let owned = asker::one::owned_alone(claims, processes, &self.hosts, &self.logs, session);
        let (_, beside) = owned
            .ok()
            .filter(|(owner, _)| *owner == client.0)
            .ok_or(None::<String>)?;
        worker::still_the_asker(client, processes)
            .map_err(|why| Some(format!("{why}: {AGAIN}")))?;
        Ok(beside)
    }

    /// Whether what `session` runs is read as fenced away from its
    /// pi `owner` at this look: on a machine whose kernel tells when
    /// a process started and lets none trace another of its user,
    /// where the session shows the agent fence or a stricter one, as
    /// a carry's fence is read of it.
    fn fenced(&self, owner: i32, session: &str) -> bool {
        let (claims, processes) = (&self.claims, &*self.processes);
        asker::host::heard(processes).is_ok()
            && asker::shown_fence_by(claims, processes, &self.hosts, &self.logs, session)
                .is_ok_and(|shown| shown.pid == owner && shown.fence >= Kind::Fence)
    }

    /// Whether the hold `owner` runs in, `beside` the processes
    /// proved to own the other sessions here, counted a terminal
    /// joined; none where it runs in no hold kept here or its holder
    /// counts none.
    fn joined(&self, owner: i32, beside: &[i32]) -> Option<bool> {
        let holds = hold::held(&self.held);
        let id = hold_run_in(&holds, (owner, beside), &self.processes).ok()?;
        let held = holds.into_iter().find(|one| one.id == id)?;
        held.joined.map(|joined| joined > 0)
    }
}

impl<S: Store> Shared<S> {
    /// Answers an ask to lay a mark or of one ([`super::is_one`]),
    /// each as the protocol's The Person's Marks says: one of the
    /// wrong shape in the words it was read as ([`marked::Said`]).
    pub(in crate::node) async fn of_a_mark(&self, asked: Request) -> Reply {
        match asked {
            Request::Typed(said) => self.typed(said.0?).await,
            Request::WasTyped(said) => {
                let asked = said.0?;
                let mark = self.marks.was_typed(&asked.sha, asked.session.as_deref());
                Ok(Response::WasTyped(mark))
            }
            Request::WasSteered(said) => self.was_steered(said.0?).await,
            Request::WasStarted(said) => self.was_started(said.0?).await,
            Request::SteerCrossed(said) => match said.0 {
                // The one refusal of a shape that says its machine.
                Err(marked::SURFACE) => {
                    Err(format!("{} {}", named(&self.machine), marked::SURFACE))
                }
                said => self.steer_crossed(said?).await,
            },
            Request::SteerPassed(said) => self.steer_passed(said.0?).await,
            Request::Keyed(said) => self.keyed(said.0?).await,
            _ => Err("only an ask to lay a mark or of one is answered so".to_owned()),
        }
    }

    /// What a look at this machine's processes reads from, as the
    /// sessions here stand now.
    fn read_for_a_mark(&self) -> Read {
        Read {
            claims: self.claims(),
            processes: Arc::clone(&self.processes),
            hosts: self.hosts.clone(),
            logs: self.logs.clone(),
            held: self.held.clone(),
        }
    }

    /// What `look` answers, on a thread for work that blocks and by
    /// the bounds every look at the machine's processes keeps
    /// ([`super::super::looks::Looks`]).
    ///
    /// # Errors
    ///
    /// [`NO_LOOK`], where the look gave no answer in time.
    pub(super) async fn looked_for_a_mark<T, L>(&self, look: L) -> Result<T, String>
    where
        T: Send + 'static,
        L: FnOnce() -> T + Send + 'static,
    {
        let looked = self.looks.answered_or_why(LOOKED, move || Ok(look()));
        looked.await.map_err(|_| NO_LOOK.to_owned())
    }

    /// Marks `line` as typed, where the process at the connection's
    /// other end is the one this node proves owns its session, as a
    /// carry's owner is proved, at this line and not once for the
    /// connection: one pi owns one session after another. What the
    /// mark says of the session's fence and of a terminal joined is
    /// this node's own reading at the same look, never its asker's
    /// word. Where it read the session's commands as fenced away
    /// from its pi, it keeps too that the person wrote to that
    /// session, by the address it lists the session under
    /// (`written.rs`): unfenced, a command could have been the pi.
    async fn typed(&self, line: TypedLine) -> Reply {
        if !within_the_clock(line.at) {
            return Err(marked::AT.to_owned());
        }
        let client = (self.client.ok_or(NO_PROCESS)?, self.client_started);
        let refused = format!(
            "process {} isn't the pi this node proves owns {}, so it marks no line typed for \
             it: only that session's own pi says `Typed`, never a command it runs",
            client.0,
            named(&line.session)
        );
        let (read, session) = (self.read_for_a_mark(), line.session.clone());
        let look = move || -> Result<(bool, Option<bool>), Option<String>> {
            let beside = read.owns(client, &session)?;
            let joined = read.joined(client.0, &beside);
            Ok((read.fenced(client.0, &session), joined))
        };
        let looked = self.looked_for_a_mark(look).await?;
        let (fenced, held_joined) = looked.map_err(|why| why.unwrap_or(refused))?;
        let hosted = (self.standing().iter())
            .find(|presence| presence.session == line.session)
            .and_then(|presence| Hosted::said_by(&presence.body));
        let joined = match hosted {
            Some(Hosted { host, conversation }) => (self.lock().joins)
                .hosted(&self.machine, &host, &conversation)
                .map(|(stand, _)| stand > 0),
            None => held_joined,
        };
        let mark = TypedMark {
            at: line.at,
            session: line.session.clone(),
            machine: self.machine.clone(),
            joined,
            fenced,
        };
        if fenced {
            let listed = self.lock().state.sessions();
            if let Some(address) = self.known_address(&listed, &line.session) {
                self.marks.wrote_to(address, &self.machine);
            }
        }
        let share = Share::Session(line.session);
        self.marks.typed(share, line.sha, mark).await;
        Ok(Response::Typed)
    }

    /// Answers the mark of the steer `asked` names, and drops it, to
    /// the process this node proves owns a session here that goes by
    /// the address the steer was sent to, and to no other. A refusal
    /// drops no mark, and one whose dropping can't be written is
    /// answered as none and stands.
    async fn was_steered(&self, asked: WasSteered) -> Reply {
        let client = (self.client.ok_or(NO_PROCESS_ASKS)?, self.client_started);
        let refused = format!(
            "process {} isn't the pi this node proves goes by {}, so it is told nothing of a \
             steer sent there: ask from that session's own pi",
            client.0,
            named(&asked.address)
        );
        let all = self.lock().state.sessions();
        let going: Vec<String> = sessions_going_by(&all, &asked.address)
            .into_iter()
            .filter(|session| session.machine == self.machine)
            .map(|session| session.id.clone())
            .collect();
        let read = self.read_for_a_mark();
        let look = move || -> Result<(), Option<String>> {
            let mut taken = None;
            for session in &going {
                match read.owns(client, session) {
                    Ok(_) => return Ok(()),
                    Err(why) => taken = taken.or(why),
                }
            }
            Err(taken)
        };
        let looked = self.looked_for_a_mark(look).await?;
        looked.map_err(|why| why.unwrap_or(refused))?;
        let mark = (self.marks).was_steered(&asked.address, &asked.name, &asked.sha);
        Ok(Response::WasSteered(mark.await))
    }

    /// Answers the mark of the start that handed its session the
    /// first words `asked` sums to the process this node proves owns
    /// the session `asked` names, and to no other, and binds it to
    /// that session, which alone is answered it again. The mark is
    /// named by the sum alone: which session a start made the node
    /// can't tell before that session stands, so the first proved
    /// pi that asks of the sum is told. A refusal binds no mark.
    async fn was_started(&self, asked: WasStarted) -> Reply {
        let client = (self.client.ok_or(NO_PROCESS_STARTED)?, self.client_started);
        let refused = format!(
            "process {} isn't the pi this node proves owns {}, so it is told nothing of its \
             start: ask from that session's own pi",
            client.0,
            named(&asked.session)
        );
        let (read, session) = (self.read_for_a_mark(), asked.session.clone());
        let look = move || read.owns(client, &session).map(drop);
        let looked = self.looked_for_a_mark(look).await?;
        looked.map_err(|why| why.unwrap_or(refused))?;
        let mark = self.marks.was_started(&asked.sha, &asked.session);
        Ok(Response::WasStarted(mark.await))
    }

    /// Marks the steer `asked` names, which crossed a link and which
    /// that link's end is about to name into an inbox here. It is
    /// taken only from the end of this node's own link with the
    /// machine the steer crossed from, proved as an end that hands
    /// it a secret is ([`Self::relays_as_end_of`]), and only where
    /// that machine is the one this node's record says made this
    /// one: a session's process can say a link's words at this
    /// socket. The mark bears the surface the end says, which the
    /// node of that machine proved and its link carried, and none
    /// where it says none: this node proves no surface of it.
    async fn steer_crossed(&self, asked: SteerCrossed) -> Reply {
        let refused = || {
            format!(
                "{} marks a steer that crossed only for the end of its link with the machine \
                 that made it, and this asker isn't proved that end: deliver it unmarked",
                named(&self.machine)
            )
        };
        let maker = (self.shares.as_ref()).and_then(|shares| shares.maker().ok().flatten());
        if maker.as_deref() != Some(asked.from.as_str()) {
            return Err(refused());
        }
        let Ok((_, claims)) = self.judged().await else {
            return Err(refused());
        };
        if !self.relays_as_end_of(&asked.from, &claims).await {
            return Err(refused());
        }
        let mark = SteerMark {
            surface: asked.surface,
            at: jiff::Timestamp::now().as_millisecond(),
            typed: asked.typed,
        };
        let marks = &self.marks;
        (marks.steered(&asked.address, &asked.name, &asked.sha, mark)).await;
        Ok(Response::SteerCrossed)
    }
}
