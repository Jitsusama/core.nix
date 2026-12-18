//! An agents' machine's starts, stopped, resumed or listed at the word of
//! the machine that made it ([`crate::starts_of`]).
//!
//! A node takes the person's stop of agents' starts only from their
//! own login ([`Shared::starts_asked`]), and an agents' machine has none.
//! So a machine's node does the same for one more asker: the end of its
//! link with the machine that made it, believed as it is for a stop's
//! record ([`Shared::makers_word`]). Where the person works, the node takes
//! the ask only from the person's own login or an agent shown unfenced
//! ([`Shared::person_or_unfenced`]), and puts it to the link that reaches
//! the machine now: it dials none and asks nothing again. The stop the
//! person says of that machine's own starts reaches each machine by the
//! same ask ([`super::machines_stopped`]).
//!
//! An agent lifts no stop the person laid: it resumes by name only
//! the starts an agent's word stopped by name, and none while the
//! person's stop said here stands ([`super::machines_stopped::said_by`]).
//! Its stop of starts found stopped already is kept as no agent's
//! word, so whoever stopped them resumes them.
//!
//! A worker machine's session has no node socket to ask at. Its
//! node hands the ask up the link to the machine that made it
//! ([`super::worker`]), whose node takes it from the end of that
//! link as an agent's, with all an agent's ask is held to
//! ([`Shared::starts_for_a_worker`]).

use super::asker::{self, Processes};
use super::braked::ItsMakers;
use super::machines_stopped::said_by::Of;
use super::unfenced_asking::Asks;
use super::{STARTS_LISTED, Shared, link_end};
use crate::starts_of::{
    AN_OLDER_END_CANNOT, AN_OLDER_LINK_CARRIES_NO, Answered, Asked, Ended, word,
};
use crate::stop_kept::UNREAD_BY_AN_OLDER_NODE;
use crate::store::Store;
use crate::take::told;
use crate::wire::{Reply, Response, StartsAct};

/// What a refusal says only the person or an unfenced agent has.
const HAD: &str = "a machine's starts stopped, resumed or listed";

impl<S: Store> Shared<S> {
    /// Stops, resumes or lists the starts of the machine `asked`
    /// names, and answers how that ended; its `from` is the machine
    /// a link's end says asked.
    ///
    /// Asked of another machine, this node takes it only from the
    /// person's own login or an agent shown unfenced, a list too,
    /// since it names the folders of the sessions begun there, and
    /// puts it to the link reaching that machine now. Asked of its own, it acts only
    /// where the asker hands on the word of the machine that made
    /// it. Each ask and how it ended is said in the log with who
    /// asked.
    pub(super) async fn starts_of(&self, asked: Asked) -> Reply {
        let Asked { machine, act, from } = asked;
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let who = told::Asker::of((self.client, self.client_user), procs, from.clone());
        let named = told::plain(&machine);
        said!("starts asked of {named}: to {}, by {who}", word(act));
        let ended = if machine == self.machine {
            self.starts_here(act, from.as_deref()).await
        } else if let Some(from) = from.as_deref() {
            self.starts_for_a_worker(&machine, act, from).await
        } else {
            match self.person_or_unfenced(HAD).await {
                Ok(by) => self.starts_there(&machine, (act, by)).await,
                Err(why) => Ended::Unasked { why },
            }
        };
        let how = ended
            .why()
            .map_or_else(String::new, |why| format!(": {}", told::plain(why)));
        said!(
            "starts of {named} ended: {}{how}, asked by {who}",
            ended.word()
        );
        Ok(Response::StartsOf(Answered { machine, ended }))
    }

    /// Stops, resumes or lists this machine's own starts, at the
    /// word of the machine that made it, which `from` names where
    /// the asker says one.
    async fn starts_here(&self, act: StartsAct, from: Option<&str>) -> Ended {
        let here = &self.machine;
        let what = ItsMakers {
            does: "stops, resumes and lists agents' starts asked of it by name",
            asked_there: format!("mycelium starts {} {here}", word(act)),
            logged: "starts",
        };
        if let Err(why) = self.makers_word(from, &what).await {
            return Ended::NotItsMaker { why };
        }
        let changed = match act {
            StartsAct::Stop => self.starts.stop(),
            StartsAct::Resume => self.starts.resume(),
            StartsAct::List => Ok(()),
        };
        if let Err(error) = changed {
            return Ended::Refused {
                why: format!(
                    "{here}'s stop of agents' starts couldn't be changed, so they are as \
                     they were: {error}"
                ),
            };
        }
        let newest = self
            .starts
            .newest(STARTS_LISTED)
            .iter()
            .filter_map(|start| serde_json::to_value(start).ok())
            .collect();
        Ended::stands(self.starts.stopped(), newest)
    }

    /// Asks `machine`, an agents' machine this machine made, to stop,
    /// resume or list its starts, through the link that reaches it now, for
    /// `by`: the person's own login, or an agent shown unfenced or
    /// taken as one, since a fenced agent that could ask it would stop
    /// whichever machine it chose, and read the folders of the sessions
    /// begun there. An agent's resume is taken only of starts an
    /// agent's word stopped by name, and never while the person's
    /// stop said here stands. An ask it doesn't take is answered
    /// before the link is tried ([`Ended::Unasked`]).
    async fn starts_there(&self, machine: &str, (act, by): (StartsAct, Asks)) -> Ended {
        // On the machine's turn, so a word said of it by name and what
        // the person's stop said here asks of it never cross.
        let turn = self.machines_stopped.turn(machine);
        let _turn = turn.lock().await;
        let (machines, of) = (&self.machines_stopped, Of::Starts(machine));
        match (by, act) {
            (Asks::Unfenced, StartsAct::Resume) => {
                if let Some(why) = machines.agent_resumes_none(&self.machine, machine) {
                    return Ended::Unasked { why };
                }
            }
            // Starts found stopped are another word's, which an
            // agent's stop over them takes nothing from.
            (Asks::Unfenced, StartsAct::Stop) => {
                match self.asked_of(machine, StartsAct::List).await {
                    // No stop stands there, so no word kept of one does.
                    Ended::Allowed { .. } => self.word_written(of, machines.word_undone(of)),
                    Ended::Stopped { .. } => return self.asked_of(machine, act).await,
                    unlisted => return unlisted,
                }
            }
            _ => {}
        }
        let ended = self.asked_of(machine, act).await;
        self.starts_word_kept(machine, (act, by), &ended);
        self.machine_said_by_name(machine, (act, by), &ended);
        ended
    }

    /// Has `machine`'s starts stopped, resumed or listed for a
    /// session on `from`, a worker machine this one dialled, whose
    /// node handed the ask up its link: taken as an agent's, so it
    /// lifts no stop the person laid.
    ///
    /// The end of that link hands it on only for a worker this
    /// machine dialled, and that worker's node only for a session it
    /// started looser than strict itself, so this node judges one
    /// thing more: that the asker is a link's end, as it judges one
    /// that asks a session's entries. The machine that made this one
    /// asks of this one's starts alone, as it did.
    async fn starts_for_a_worker(&self, machine: &str, act: StartsAct, from: &str) -> Ended {
        let here = &self.machine;
        if self.unread_as_its_maker(from).is_none() {
            return Ended::Refused {
                why: format!(
                    "a link's end asks of its own machine's starts alone, and this names \
                     another than {here}"
                ),
            };
        }
        let speaks = match self.judged().await {
            Err(_) => false,
            Ok((_, claims)) if self.processes.is_unattended() => {
                let (client, began) = (self.client, self.client_started);
                self.starts_apart
                    && link_end::speaks_for_a_link(client, began, &claims, &self.processes)
            }
            Ok((by, _)) => asker::relays(self.client, by),
        };
        if !speaks {
            return Ended::Refused {
                why: format!(
                    "{here} takes a worker machine's ask of another machine's starts only \
                     from the end of its link with that worker, and this asker isn't \
                     proved that end; ask from a session on the worker machine"
                ),
            };
        }
        self.starts_there(machine, (act, Asks::Unfenced)).await
    }

    /// Keeps whose word stopped `machine`'s starts by name, as `by`
    /// asked `act` of them and that `ended`: kept at a stop that was
    /// put to the link, and taken away at a resume that let them go,
    /// or at the person's that may have.
    fn starts_word_kept(&self, machine: &str, (act, by): (StartsAct, Asks), ended: &Ended) {
        let of = Of::Starts(machine);
        let written = match (act, ended) {
            (StartsAct::Stop, Ended::Stopped { .. } | Ended::Unknown { .. }) => {
                self.machines_stopped.word_kept(of, by)
            }
            (StartsAct::Resume, Ended::Allowed { .. }) => self.machines_stopped.word_undone(of),
            (StartsAct::Resume, Ended::Unknown { .. }) if by == Asks::Person => {
                self.machines_stopped.word_undone(of)
            }
            _ => Ok(()),
        };
        self.word_written(of, written);
    }

    /// Puts `act` to the link that reaches `machine` now and says
    /// how that ended, judging nobody: its callers say for whom it
    /// is asked, the person by name ([`Self::starts_there`]) or
    /// their stop said at this node ([`Self::machine_asked`]).
    pub(super) async fn asked_of(&self, machine: &str, act: StartsAct) -> Ended {
        match self.asks.starts_of(machine, act).await {
            Ok(Ok(Response::StartsOf(Answered { ended, .. }))) => ended,
            // It says nothing of its starts, which may be stopped by now.
            Ok(Ok(_)) => Ended::Unknown {
                why: format!(
                    "{machine} answered something other than how its starts stand, so they \
                     may be stopped or allowed or as they were"
                ),
            },
            // Each says whose build is from before the ask, first.
            Ok(Err(why)) if why.starts_with(UNREAD_BY_AN_OLDER_NODE) => Ended::TooOld {
                why: format!("{machine}'s node is from before the ask ({why})"),
            },
            Ok(Err(why)) if from_before(machine, &why) => Ended::TooOld { why },
            Ok(Err(why)) => Ended::Refused { why },
            Err(unsent) if unsent.sent => Ended::Unknown {
                why: unsent.of_an_end(),
            },
            Err(unsent) => Ended::Unreached { why: unsent.why },
        }
    }
}

/// Whether `why`, what came back for an ask of `machine`, is what
/// this machine says of a build there from before the ask: this
/// node, of a link here that never said it carries one, or this
/// machine's end of the link, of an end there that never said it
/// takes one.
pub(super) fn from_before(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
        || why == format!("{machine}'s mycelium is too old to {AN_OLDER_END_CANNOT}")
}
