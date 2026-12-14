//! A room's starts, stopped, resumed or listed at the word of the
//! machine that made it ([`crate::starts_of`]).
//!
//! A node takes the person's stop of agents' starts only from their
//! own login ([`Shared::starts_asked`]), and a room has none. So a
//! room's node does the same for one more asker: the end of its link
//! with the machine that made it, believed as it is for a stop's
//! record ([`Shared::makers_word`]). Where the person works, the node
//! takes the ask only from an asker it judges the person, and puts it
//! to the link that reaches the room now: it dials none and asks
//! nothing again. The stop the person says of that machine's own
//! starts reaches each room by the same ask ([`super::machines_stopped`]).

use super::asker::Processes;
use super::braked::ItsMakers;
use super::{STARTS_LISTED, Shared};
use crate::starts_of::{
    AN_OLDER_END_CANNOT, AN_OLDER_LINK_CARRIES_NO, Answered, Asked, Ended, word,
};
use crate::stop_kept::UNREAD_BY_AN_OLDER_NODE;
use crate::store::Store;
use crate::take::told;
use crate::wire::{By, Reply, Response, StartsAct};

impl<S: Store> Shared<S> {
    /// Stops, resumes or lists the starts of the machine `asked`
    /// names, and answers how that ended; its `from` is the machine
    /// a link's end says asked.
    ///
    /// Asked of another machine, this node takes it only from an
    /// asker it judges the person, a list too, since it names the
    /// folders of the sessions begun there, and puts it to the link
    /// reaching that machine now. Asked of its own, it acts only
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
        } else if from.is_some() {
            Ended::Refused {
                why: format!(
                    "a link's end asks of its own machine's starts alone, and this names \
                     another than {}",
                    self.machine
                ),
            }
        } else {
            self.starts_there(&machine, act).await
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

    /// Asks `machine`, a room this machine made, to stop, resume or
    /// list its starts, through the link that reaches it now, where
    /// the asker is judged the person: an agent that could ask it
    /// would lift the person's stop on whichever room it chose, and
    /// read the folders of the sessions begun there. An asker it
    /// doesn't take is answered before the link is tried
    /// ([`Ended::Unasked`]).
    async fn starts_there(&self, machine: &str, act: StartsAct) -> Ended {
        match self.judged().await {
            Ok((By::Person, _)) => {}
            Ok((by, _)) => {
                return Ended::Unasked {
                    why: format!(
                        "only the person has a room's starts stopped, resumed or listed, \
                         and this asks as {by}"
                    ),
                };
            }
            Err(why) => {
                return Ended::Unasked {
                    why: format!(
                        "who asks couldn't be judged, so it is taken as no person's: {why}"
                    ),
                };
            }
        }
        // On the room's turn, so the word the person says of it by
        // name and what their stop said here asks of it never cross.
        let turn = self.machines_stopped.turn(machine);
        let _turn = turn.lock().await;
        let ended = self.asked_of(machine, act).await;
        self.machine_said_by_name(machine, act, &ended);
        ended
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
fn from_before(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
        || why == format!("{machine}'s mycelium is too old to {AN_OLDER_END_CANNOT}")
}
